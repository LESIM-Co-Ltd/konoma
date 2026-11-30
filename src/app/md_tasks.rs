//! Markdown task-list checkboxes: toggling the focused checkbox writes the new state back to the
//! source file — methods on `App`. This is a structured one-char edit (like a rename), not an
//! in-app editor: the write happens only after re-scanning the current file and confirming the
//! target marker still matches what is on screen, so it cannot clobber a concurrent external edit.

use super::md_render::front_matter_lines;
use super::*;
use crate::preview::markdown::{is_task_space, is_task_state, normalize_task_state};

impl App {
    /// Space/Enter on a focused checkbox: cycle its state to the next entry of the document's `task_states` option
    /// and write the single state char back to the file. On any mismatch with the file on disk
    /// (changed externally) nothing is written — flash + reload instead (safe fallback, principle #3).
    ///
    /// The final step of the `md-block-walk` migration: `MdItemKind::Task::state_at` is the model
    /// render pass's own byte offset for *this exact checkbox*, into `MdCache::pre_src` — pushed by
    /// `render_item` at the moment it drew this checkbox's own marker (`render::RenderOut::tasks`)
    /// and carried to the cache as `DecoratedMarkdown::extras` — see that field's own doc comment.
    /// There is no second, independent re-scan of `pre_src` left to reconcile by count against
    /// what is on screen (what the old `task_source_locs`-based "drawn" scan here used to be): the
    /// **position** this function starts from is not a re-derivation, it is the render pass's own
    /// record — the count-based correspondence bug this closed (v0.23.5 — a document could hide one
    /// checkbox from the screen and reveal a different one to a re-scan of the file while both totals
    /// and state characters stayed equal, silently writing the wrong line) cannot recur, because there
    /// is no second count left to *agree by coincidence*.
    ///
    /// What **is** still verified, at write time, is position-based too:
    ///   1. `state_at` → `(line, byte offset within that line)` in `pre_src` (`byte_to_line_offset`);
    ///   2. follow `pre_origin` back to the body line that line came from — a line a pre-pass invented
    ///      (the footnotes section, the tail of a `<br>` split) has no origin at all — and add the
    ///      front matter lines taken off above the body when it was drawn;
    ///   3. require the line of the file that would be rewritten, **read fresh from disk right now**,
    ///      to be byte-identical up to and including the state char, which both proves the byte offset
    ///      transfers verbatim and catches an external edit since the render, and to hold a checkbox
    ///      there (`is_checkbox_state`) — steps 1 to 3 are `DrawnText::write_target`;
    ///   4. require the **whole** file, drawn the same way as the screen but without the display cap,
    ///      to have a checkbox that the same steps lead to exactly that line, byte and state
    ///      (`whole_file_has_task`). The screen shows only a prefix of a long file, which can parse
    ///      differently from the whole.
    ///
    /// Anything that cannot be matched refuses (principle #3) — refusing costs the reader one
    /// keypress, writing to the wrong line costs them their file.
    pub fn md_toggle_focused_task(&mut self) {
        if self.is_raw_source() {
            return; // the raw-source view is the 2D-caret surface (md_items belongs to the decorated view)
        }
        let Some(f) = self.tab.focused_item else {
            return;
        };
        // `state_at: None` means the render pass's record held fewer checkboxes than the screen drew
        // (see `MdItemKind::Task`'s own doc comment — asserted against over the whole corpus) — a
        // quiet no-op, the same as focusing nothing: never write against a position that isn't known.
        let Some(MdItem {
            kind:
                MdItemKind::Task {
                    state_at: Some(byte_off),
                    ..
                },
            ..
        }) = self.md_items.get(f)
        else {
            return;
        };
        let byte_off = *byte_off;
        let Some(path) = self.tab.preview_path.clone() else {
            return;
        };
        // A document that did not come from this file (or whose plugin says it cannot be written
        // back) is never written: the toggle would change another file.
        if !self.doc_tasks_writable() {
            return;
        }
        let opts = self.doc_options();
        let states = opts.task_states.clone();

        // Read the full text once: the write is done against the full text (writing back a
        // truncated prefix would blow away the end of the file).
        let full_src = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                self.flash = Some(format!(
                    "{}{e}",
                    crate::i18n::tr(self.lang, crate::i18n::Msg::OperationFailed)
                ));
                return;
            }
        };
        let Some(cache) = self.md_cache.as_ref() else {
            self.flash = Some(crate::i18n::tr(self.lang, crate::i18n::Msg::TaskFileChanged).into());
            self.reload_preview();
            return;
        };
        let disk: Vec<&str> = full_src.split('\n').collect();
        let drawn = DrawnText {
            pre_src: &cache.pre_src,
            pre_origin: &cache.pre_origin,
            body_line_offset: cache.body_line_offset,
        };
        let matched = drawn
            .write_target(byte_off, &disk, &states)
            .filter(|&at| self.whole_file_has_task(&path, &full_src, cache.render_width, at));
        let Some((line_no, state_off, cur)) = matched else {
            self.flash = Some(crate::i18n::tr(self.lang, crate::i18n::Msg::TaskFileChanged).into());
            self.reload_preview();
            return;
        };
        let loc = crate::preview::markdown::TaskLoc {
            line: line_no,
            state_off,
            state: cur,
        };
        let loc = &loc;
        // The exact character first: a space and a tab compare equal once normalized, and a list
        // holding both would otherwise stay on the first of them for ever.
        let position = states.iter().position(|&s| s == cur).or_else(|| {
            states
                .iter()
                .position(|s| normalize_task_state(*s) == normalize_task_state(cur))
        });
        let next = match position {
            Some(i) => states[(i + 1) % states.len()],
            None => states[0], // normalize an out-of-array state to the first entry
        };
        // Replace only the single state character (all other bytes are unchanged; CRLF/trailing
        // newline are also preserved). Since it writes against the full text (full_src), the range
        // that's invisible due to truncation/front matter is preserved as-is.
        let mut lines: Vec<String> = full_src.split('\n').map(str::to_string).collect();
        let Some(line) = lines.get_mut(loc.line) else {
            return; // unreachable: `loc.line` came from `full_src.split('\n')` itself (defensive)
        };
        line.replace_range(
            loc.state_off..loc.state_off + cur.len_utf8(),
            &next.to_string(),
        );
        let new_src = lines.join("\n");
        if let Err(e) = std::fs::write(&path, new_src) {
            self.flash = Some(format!(
                "{}{e}",
                crate::i18n::tr(self.lang, crate::i18n::Msg::OperationFailed)
            ));
            return;
        }
        // Redraw (discard md_cache). Since the item count is unchanged, focus stays on the same checkbox.
        self.reload_preview();
    }

    /// Whether the whole of `full_src` draws a checkbox whose state character `state` is at byte
    /// `off` of file line `line_no`. The text is prepared and drawn as the screen's is (line
    /// endings, options, `<details>` state, width), only without the display cap and its notice,
    /// and each of its boxes is traced to the file by the same rule as the screen's
    /// (`DrawnText::write_target`). Nothing is kept: no picture is requested and the renderer's
    /// `<details>` state is put back.
    pub(super) fn whole_file_has_task(
        &self,
        path: &Path,
        full_src: &str,
        width: u16,
        at: (usize, usize, char),
    ) -> bool {
        let text = full_src.lines().collect::<Vec<_>>().join("\n");
        let opts = self.doc_options();
        let body_line_offset = front_matter_lines(&text, opts.front_matter);
        let details = crate::preview::markdown::current_details_states();
        let refusals = Default::default();
        let drawn = self.with_picture_slots(path, width, &refusals, |slots| {
            self.render_as_shown(&text, width, self.decorated_code_style(), slots)
        });
        crate::preview::markdown::set_details_open(details);
        let disk: Vec<&str> = full_src.split('\n').collect();
        let whole = DrawnText {
            pre_src: &drawn.pre_src,
            pre_origin: &drawn.pre_origin,
            body_line_offset,
        };
        drawn.extras.tasks.iter().any(|&(c, byte)| {
            c == at.2 && whole.write_target(byte, &disk, &opts.task_states) == Some(at)
        })
    }
}

/// What a render pass says about the text it parsed, as far as tracing a checkbox to the file goes.
pub(super) struct DrawnText<'a> {
    /// The text the renderer parsed.
    pub(super) pre_src: &'a str,
    /// Per line of `pre_src`, the body line it came from.
    pub(super) pre_origin: &'a [Option<usize>],
    /// Lines of front matter above that body.
    pub(super) body_line_offset: usize,
}

impl DrawnText<'_> {
    /// Where in the file the checkbox whose state character is at `byte` of `pre_src` would be
    /// written: (file line, byte in that line, state). `None` when it has no such place: a line a
    /// pre-pass invented has no origin, the line on disk differs up to the state character, or no
    /// checkbox is there. The screen and the whole-file check both ask this, so they cannot differ.
    pub(super) fn write_target(
        &self,
        byte: usize,
        disk: &[&str],
        states: &[char],
    ) -> Option<(usize, usize, char)> {
        let (line, off) = crate::preview::markdown::byte_to_line_offset(self.pre_src, byte)?;
        let drawn_line = self.pre_src.get(byte - off..)?.split('\n').next()?;
        // Read off `pre_src` rather than trusting the record's own copy of the char, so a record
        // that drifted shows up as a refusal, not a write to the wrong byte.
        let cur = drawn_line.get(off..)?.chars().next()?;
        // An invented line stops here, so it can never stand for a line above the body.
        let origin = self.pre_origin.get(line).copied().flatten()?;
        // Everything below checks the very line that would be rewritten, whole: not the capped or
        // front-matter-stripped text the renderer saw.
        let line_no = origin + self.body_line_offset;
        let on_disk_line = disk.get(line_no)?;
        // The write replaces exactly one character at `off`, so what has to hold is that the bytes
        // up to and including it are the same in both texts — not that the whole line is. A
        // pre-pass may legitimately rewrite the line's *tail* (`- [ ] a[^1]` is drawn as
        // `- [ ] a¹`, `<kbd>x</kbd>` becomes a keycap), and demanding whole-line equality would
        // refuse those perfectly ordinary checkboxes.
        let end = off + cur.len_utf8();
        // Matching prefixes only say the two texts agree there, not that a checkbox is there: a
        // wrong position agrees with itself too.
        (drawn_line.get(..end)? == on_disk_line.get(..end)?
            && is_checkbox_state(on_disk_line, off, states))
        .then_some((line_no, off, cur))
    }
}

/// Whether the character at byte `off` of the whole line on disk is a task state between its
/// brackets, with the `]` ending the marker. Nothing else may ever be overwritten.
fn is_checkbox_state(line: &str, off: usize, states: &[char]) -> bool {
    let (Some(before), Some(rest)) = (line.get(..off), line.get(off..)) else {
        return false;
    };
    let mut rest = rest.chars();
    let Some(state) = rest.next() else {
        return false;
    };
    before.ends_with('[')
        && rest.next() == Some(']')
        && rest.next().is_none_or(|c| c == '\r' || is_task_space(c))
        && is_task_state(state, states)
}
