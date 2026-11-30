//! Markdown task-list checkboxes: toggling the focused checkbox writes the new state back to the
//! source file — methods on `App`. This is a structured one-char edit (like a rename), not an
//! in-app editor: the write happens only after re-scanning the current file and confirming the
//! target marker still matches what is on screen, so it cannot clobber a concurrent external edit.

use super::md_render::front_matter_lines;
use super::*;
use crate::preview::markdown::{is_task_space, is_task_state, normalize_task_state};
use pulldown_cmark::{Event, Parser, Tag, TagEnd};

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
    ///   4. require the file's own bytes, all of them, to have a task box there as pulldown-cmark
    ///      reads them (`source_has_task_box`). Nothing the renderer does to the text before parsing
    ///      it is applied here, and neither is the display cap.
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
            .filter(|&at| source_has_task_box(&full_src, opts.front_matter, at));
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
    /// checkbox is there.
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

/// How many `<details>` blocks written without blank lines, one inside another, are followed.
const MAX_DETAILS_DEPTH: usize = 64;

/// Whether the file's own text has a task box whose state character is at byte `off` of line
/// `line_no`: not in the front matter, and its `[` is the first thing a bullet item holds, as
/// pulldown-cmark reads the bytes with the preview's parser options. The one exception is the body
/// of a `<details>` written without blank lines, which is raw HTML in the file and which the
/// preview reads as Markdown: what follows the opening tags is read again by the same rule, and the
/// box is refused unless the raw block up to it is only text and whole ordinary tags
/// (`only_whole_tags_before`).
/// Works from the event stream alone (no tree, no recursion), so nesting depth costs no stack.
pub(super) fn source_has_task_box(
    src: &str,
    front_matter: bool,
    (line_no, off, _): (usize, usize, char),
) -> bool {
    if line_no < front_matter_lines(src, front_matter) {
        return false;
    }
    let line_start: usize = src.split('\n').take(line_no).map(|l| l.len() + 1).sum();
    let Some(mut at) = (line_start + off).checked_sub(1) else {
        return false;
    };
    let mut text = std::borrow::Cow::Borrowed(src);
    // The file itself, then one more reading per `<details>` level.
    for level in 0..=MAX_DETAILS_DEPTH {
        let block = match read_at(&text, at) {
            ReadAt::TaskBox => return true,
            ReadAt::Other => return false,
            ReadAt::Html(block) => block,
        };
        let Some((body, inside)) = block.after_details_tags(at) else {
            return false;
        };
        // Once, on the file's own block: deeper blocks are parts of it.
        if level == 0 && !only_whole_tags_before(&block.text, body + inside, body) {
            return false;
        }
        let Some(rest) = block.text.get(body..) else {
            return false;
        };
        text = std::borrow::Cow::Owned(rest.to_string());
        at = inside;
    }
    false
}

/// What one parse of a text says about the `[` at a byte of it.
enum ReadAt {
    /// The first content of a bullet item.
    TaskBox,
    /// Inside a block of raw HTML.
    Html(HtmlText),
    Other,
}

fn read_at(text: &str, at: usize) -> ReadAt {
    let mut item = false;
    let mut html: Option<HtmlText> = None;
    let options = konoma_markdown_core::model::parse_options();
    for (event, range) in Parser::new_ext(text, options).into_offset_iter() {
        if let Some(block) = html.as_mut() {
            match event {
                Event::Html(piece) | Event::Text(piece) => block.push(text, &piece, range),
                Event::End(TagEnd::HtmlBlock) => break,
                _ => {}
            }
            continue;
        }
        // Events come in the order they start: nothing from here on can hold the byte.
        if range.start > at {
            break;
        }
        let covers = range.contains(&at);
        match event {
            Event::Start(Tag::Item) => item |= bracket_opens_item(text, range.start, at),
            Event::Start(Tag::HtmlBlock) if covers => html = Some(HtmlText::default()),
            Event::Start(Tag::CodeBlock(_) | Tag::MetadataBlock(_))
            | Event::Code(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
                if covers =>
            {
                return ReadAt::Other;
            }
            _ => {}
        }
    }
    match html {
        Some(block) => ReadAt::Html(block),
        None if item => ReadAt::TaskBox,
        None => ReadAt::Other,
    }
}

/// Whether the item whose range starts at `start` has a bullet followed, after spaces and tabs
/// only, by the `[` at byte `at`. The range can begin before the bullet (indentation, a blank
/// line, the `>` of a quote).
fn bracket_opens_item(text: &str, start: usize, at: usize) -> bool {
    let Some(from) = text.get(start..) else {
        return false;
    };
    let marker = from.trim_start_matches([' ', '\t', '\r', '\n', '>']);
    let Some(after) = marker.strip_prefix(['-', '*', '+']) else {
        return false;
    };
    let content = after.trim_start_matches([' ', '\t']);
    content.len() < after.len()
        && content.starts_with('[')
        && text.len() - content.len() == at
        && !tabs_to_indented_code(text, text.len() - after.len(), at)
}

/// Whether the whitespace from `from` to `to`, after a bullet, holds a tab and spans five columns
/// or more (tab stops of four, counted from the line's start). That is indented code in the item,
/// but pulldown-cmark reports a task marker there for some of these.
fn tabs_to_indented_code(text: &str, from: usize, to: usize) -> bool {
    let (Some(head), Some(gap)) = (text.get(..from), text.get(from..to)) else {
        return true;
    };
    let column = |start: usize, s: &str| {
        s.chars().fold(
            start,
            |c, ch| if ch == '\t' { c / 4 * 4 + 4 } else { c + 1 },
        )
    };
    let marker_end = column(0, &head[head.rfind('\n').map_or(0, |i| i + 1)..]);
    gap.contains('\t') && column(marker_end, gap) - marker_end >= 5
}

/// Elements whose content a browser does not read as markup, or does not show.
const RAW_TEXT_ELEMENTS: [&str; 12] = [
    "script",
    "style",
    "pre",
    "textarea",
    "title",
    "xmp",
    "iframe",
    "noembed",
    "noframes",
    "noscript",
    "plaintext",
    "template",
];

/// Whether `block[..end]`, a raw HTML block up to a box, is only text and whole ordinary tags.
/// Refused: anything starting `<!` or `<?`, any tag of `RAW_TEXT_ELEMENTS` (closed or not), `</`
/// without a letter, and a tag that cannot be read or does not end before `end`. No closer is
/// searched for, and Markdown code gets no exemption: the file holds this as raw HTML. Past
/// `body`, where lines may carry quote markers, a tag may not end with a `>` that is first on its
/// line. One pass.
fn only_whole_tags_before(block: &str, end: usize, body: usize) -> bool {
    let Some(text) = block.get(..end) else {
        return false;
    };
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(found) = text.get(i..).and_then(|rest| rest.find('<')) {
        i += found;
        let name_at = match bytes.get(i + 1) {
            Some(b'!' | b'?') => return false,
            Some(b'/') if bytes.get(i + 2).is_some_and(u8::is_ascii_alphabetic) => i + 2,
            Some(b'/') => return false,
            Some(c) if c.is_ascii_alphabetic() => i + 1,
            _ => {
                i += 1;
                continue;
            }
        };
        let Some(name_len) = bytes[name_at..]
            .iter()
            .position(|&c| c.is_ascii_whitespace() || matches!(c, b'/' | b'>'))
        else {
            return false;
        };
        let name = &bytes[name_at..name_at + name_len];
        if name.iter().any(|c| b"<\"'=".contains(c))
            || RAW_TEXT_ELEMENTS
                .iter()
                .any(|raw| name.eq_ignore_ascii_case(raw.as_bytes()))
        {
            return false;
        }
        let Some(after) = tag_end(text, name_at + name_len) else {
            return false;
        };
        let before_close = text[..after - 1].trim_end_matches([' ', '\t', '\r']);
        if i >= body && before_close.ends_with('\n') {
            return false;
        }
        i = after;
    }
    true
}

/// The content of one HTML block, without the markers of the containers around it, and where each
/// of its pieces stands in the text it was read from.
#[derive(Default)]
struct HtmlText {
    text: String,
    /// `(start in `text`, start in the parsed text, length)`.
    pieces: Vec<(usize, usize, usize)>,
}

impl HtmlText {
    fn push(&mut self, source: &str, piece: &str, range: std::ops::Range<usize>) {
        // A piece the parser made up (what is left of a split tab) stands nowhere.
        if source.get(range.clone()) == Some(piece) {
            self.pieces
                .push((self.text.len(), range.start, piece.len()));
        }
        self.text.push_str(piece);
    }

    /// For a block that opens with `<details>`: where what follows its opening tags (and
    /// summaries) begins, and where the byte at `at` of the parsed text stands in that. `None` for
    /// any other block, for tags that cannot be read for certain, and when `at` is within the tags
    /// themselves.
    fn after_details_tags(&self, at: usize) -> Option<(usize, usize)> {
        let body = details_body_start(&self.text)?;
        let &(here, from, _) = self
            .pieces
            .iter()
            .find(|&&(_, from, len)| (from..from + len).contains(&at))?;
        let inside = (here + (at - from)).checked_sub(body)?;
        Some((body, inside))
    }
}

/// Where the body begins in a block that starts with `<details …>`: after that tag and any further
/// `<details …>` tags and `<summary>…</summary>` elements that follow it with only whitespace in
/// between.
fn details_body_start(block: &str) -> Option<usize> {
    let skip_space = |from: usize| block.len() - block[from..].trim_start().len();
    let mut end = open_tag_end(block, skip_space(0), "details")?;
    loop {
        let next = skip_space(end);
        if starts_tag(&block[next..], "details") {
            end = open_tag_end(block, next, "details")?;
        } else if starts_tag(&block[next..], "summary") {
            let inner = open_tag_end(block, next, "summary")?;
            // Reads only as far as the closer, so that many summaries stay linear.
            let (close, _) = block[inner..].match_indices("</").find(|&(i, _)| {
                block
                    .as_bytes()
                    .get(inner + i + 2..inner + i + 10)
                    .is_some_and(|name| name.eq_ignore_ascii_case(b"summary>"))
            })?;
            end = inner + close + "</summary>".len();
        } else {
            return Some(end);
        }
    }
}

/// Whether `s` starts with an opening tag of that name (any case).
fn starts_tag(s: &str, name: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.first() == Some(&b'<')
        && bytes
            .get(1..=name.len())
            .is_some_and(|n| n.eq_ignore_ascii_case(name.as_bytes()))
        && bytes
            .get(name.len() + 1)
            .is_none_or(|&c| c.is_ascii_whitespace() || matches!(c, b'>' | b'/'))
}

/// The byte after the `>` of the opening tag `name` at `from`. `None` when there is no such tag or
/// it is not plainly well formed.
fn open_tag_end(block: &str, from: usize, name: &str) -> Option<usize> {
    if !starts_tag(block.get(from..)?, name) {
        return None;
    }
    tag_end(block, from + 1 + name.len())
}

/// The byte after the `>` that ends a tag whose name ends at `from`, splitting attributes as a
/// browser does: a quote opens a value only right after `name=`, and a `>` inside it does not end
/// the tag. `None` for a quote or `<` anywhere else, or no end.
fn tag_end(text: &str, from: usize) -> Option<usize> {
    #[derive(Clone, Copy)]
    enum Part {
        Gap,
        Name,
        AfterName,
        Equals,
        Unquoted,
        Quoted(u8),
    }
    let mut part = Part::Gap;
    for (i, &c) in text.as_bytes().iter().enumerate().skip(from) {
        let space = c.is_ascii_whitespace();
        part = match (part, c) {
            (Part::Quoted(q), c) if c == q => Part::Gap,
            (Part::Quoted(q), _) => Part::Quoted(q),
            (_, b'>') => return Some(i + 1),
            (Part::Equals, b'"' | b'\'') => Part::Quoted(c),
            (_, b'"' | b'\'' | b'<') => return None,
            (Part::Equals, _) if space => Part::Equals,
            (Part::Equals, _) => Part::Unquoted,
            (Part::Unquoted, _) if space => Part::Gap,
            (Part::Unquoted, _) => Part::Unquoted,
            (Part::Name | Part::AfterName, b'=') => Part::Equals,
            (Part::Name | Part::AfterName, _) if space => Part::AfterName,
            (Part::Gap, _) if space => Part::Gap,
            (_, b'/') => Part::Gap,
            _ => Part::Name,
        };
    }
    None
}
