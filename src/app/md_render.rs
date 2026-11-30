use super::*;

#[cfg(test)]
#[path = "diff_frame_tests.rs"]
mod diff_frame_tests;
#[cfg(test)]
#[path = "inline_overlay_tests.rs"]
mod inline_overlay_tests;
#[cfg(test)]
#[path = "rendered_diff_body_tests.rs"]
mod rendered_diff_body_tests;
#[cfg(test)]
#[path = "rendered_diff_fallback_tests.rs"]
mod rendered_diff_fallback_tests;
#[cfg(all(test, feature = "git"))]
#[path = "rendered_diff_screen_bridge.rs"]
mod rendered_diff_screen_bridge;
use crate::preview::image::ImageFailureMessage;
use konoma_plugin::host::project::preview_gutter::FilePreviewGutter;
use konoma_plugin::host::project::rendered_diff::{render_diff_document, RenderedDiffInput};

/// Which document(s) `App::build_decorated` renders from — the seam that lets the diff's
/// `Rendered` presentation (`docs/FEATURE-MD-RENDERED-DIFF.md` §2) share the **entire** decorated-
/// Markdown pipeline (image/mermaid/math resolution included) with an ordinary preview, instead of
/// a parallel cache/render path of its own with its own, deliberately degraded image handling.
enum DecoratedSource<'a> {
    /// The file's current on-disk content at `path` (the ordinary, non-diff preview).
    File,
    /// Both versions' text, already through the pre-pass chain (front matter stripped, footnotes/
    /// inline HTML already rewritten) — never read from disk inside `build_decorated` itself.
    /// `App::ensure_md_cache` is the one caller that produces this, cloned out of the landed
    /// `MdDiffOutcome::Ready` a background worker computed (`md_diff.rs`).
    Diff { old_pre: &'a str, new_pre: &'a str },
}

/// `App::compute_gutter_align`'s result: the block-level alignment for the current build's
/// `DecoratedSource`, reused (rather than recomputed) by whichever of `build_decorated`'s `Diff`
/// arm or the final `File`-preview marks step actually needs it — see `compute_gutter_align`'s own
/// doc comment for the full "why".
enum GutterAlign<'a> {
    /// Gutter off, non-Markdown, or no baseline: nothing to align, nothing to draw.
    None,
    /// `File` source: only `ops` survives past the pre-render decision — its later use
    /// (`preview::markdown::preview_marks`) needs `ops` plus the render's own `block_rows`, never
    /// the parsed `Doc`s themselves, so those are dropped the moment `ops` is computed.
    File {
        ops: Vec<crate::preview::markdown::BlockOp>,
    },
    /// `Diff` source: the parsed `Doc`s are kept alive too — the later use is the actual render
    /// (`preview::markdown::render_markdown_diff_from_parts`), which needs them, not just `ops`.
    Diff(RenderedDiffInput<'a>),
}

impl GutterAlign<'_> {
    /// Whether this alignment marks any change at all — `ensure_md_cache`'s pre-render "will the
    /// gutter be non-empty" decision.
    fn is_active(&self) -> bool {
        match self {
            GutterAlign::None => false,
            GutterAlign::File { ops } => FilePreviewGutter::new(ops).has_changes(),
            GutterAlign::Diff(input) => input.has_changes(),
        }
    }
}

/// The text `DecoratedSource::File` parses — `content.lines` joined, with the same truncation
/// notice `build_decorated_file` has always appended when the display cap fired. The **one** place
/// this join+suffix happens: `App::compute_gutter_align`'s `File` branch used to build this same
/// string inline, without the suffix, so its yes/no prediction (made before the width-dependent
/// render — `App::ensure_md_cache`'s own doc comment on why the decision has to happen first) could
/// read a *different* string than the render that follows actually parses. The suffix is itself
/// Markdown text ("— (省略...) —" is its own paragraph), so appending it in one place and not the
/// other could change `Doc::parse`'s block layout between the two — e.g. the gutter predicted empty
/// against the un-suffixed text while the real render (parsing the suffixed text) produced one more
/// block than the prediction accounted for, so the gutter column the render then reserves doesn't
/// match what was decided, and a change on the file's last line loses the `width - 1` the gutter
/// needs (`docs/FEATURE-MD-RENDERED-DIFF.md`'s own "ガター 1 セルを後付けすると...wrap して図が
/// 下線に重なる" class of bug — the same failure mode this closes off a second entry point for).
pub(super) use konoma_plugin::host::project::md_diff::decorated_file_text;

/// The notice appended to a Markdown file cut at the display cap (its own paragraph).
pub(super) use konoma_plugin::document_render::TRUNCATED_NOTE;

impl App {
    /// Build (or reuse) the decorated cache for a Markdown/Mermaid/code preview, **or** the diff's
    /// `Rendered` presentation, at display width `width`. Which of the two `self.tab.preview_kind`/
    /// `self.tab.diff_view` currently call for is `MdCacheSource` — part of the cache key alongside
    /// `path`/`width` (see that type's own doc comment for why: `R` cycling within
    /// `Surface::PreviewGitDiff` changes `diff_view` for the *same* `path`/`width` without going
    /// through `App::open_git_diff` again). On a miss this renders, collapses links, collects the
    /// Tab items (skipped for the `Rendered` presentation — it has none), and precomputes the wrap
    /// layout (row prefix sums via ratatui's own per-line reflow) — all the per-document work, done
    /// once. Frames then only slice the visible range (`md_slice`).
    pub(super) fn ensure_md_cache(&mut self, width: u16) {
        self.ensure_md_cache_built(width);
        // A search the tab came back with is found again on the lines now built.
        self.rescan_stale_search();
    }

    fn ensure_md_cache_built(&mut self, width: u16) {
        let Some(path) = self.tab.preview_path.clone() else {
            return;
        };
        let want_diff_rendered = matches!(self.tab.preview_kind, Some(PreviewKind::GitDiff(_)))
            && self.tab.diff_view == DiffView::Rendered;
        let want_source = if want_diff_rendered {
            MdCacheSource::Diff
        } else {
            MdCacheSource::File
        };
        // If the fence diagram's target row count (fit-to-view) changed, only rebuild documents
        // that contain a diagram (a viewport height change does not rebuild every md every time).
        let fence_rows = self.mermaid_fit_rows();
        // The same for slide pictures: their height is fitted to the viewport.
        let slide_rows = self.slide_fit_rows();
        if matches!(&self.md_cache, Some(c) if c.path == path && c.width == width && c.source == want_source
            && (c.fence_rows == fence_rows
                || !c.images.iter().any(|p| crate::preview::markdown::is_mermaid_fence_url(&p.url)))
            && (c.slide_rows == slide_rows
                || !c.images.iter().any(|p| self.document_picture_is_slide(&p.url))))
        {
            return;
        }

        // The block-diff itself (I/O + preprocessing + `diff_align`) now runs on a separate thread
        // (`docs/STATUS.md` ★未修正 item 4, `md_diff.rs`); this only polls the last landed result
        // (`App::poll_md_diff`, which also kicks a fresh computation when none is in flight yet).
        // `None` = not ready for this frame — degrade rather than block (see the two branches
        // below), matching the render path's long-standing "never block the UI" contract.
        let want_gutter = self.cfg.ui.git_gutter
            && self
                .tab
                .preview_kind
                .as_ref()
                .is_some_and(PreviewKind::is_markdown);
        let outcome: Option<MdDiffOutcome> = if want_diff_rendered {
            self.poll_md_diff(&path, MdDiffKind::Rendered)
        } else if want_gutter {
            self.poll_md_diff(&path, MdDiffKind::Gutter)
        } else {
            None
        };

        if want_diff_rendered {
            match &outcome {
                Some(MdDiffOutcome::Ready { .. }) => {} // fall through to the real render below
                None => {
                    // Not ready yet: draw a single centered "computing…" line through the
                    // ordinary md_layout/md_slice pipeline (§1's "本文中央に1行「差分を計算中…」")
                    // instead of a parallel render path. `App::apply_md_diff` clears `md_cache`
                    // once the result lands, so the next frame rebuilds for real.
                    self.md_cache = Some(Self::md_diff_computing_cache(path, width, self.lang));
                    return;
                }
                Some(MdDiffOutcome::Unavailable) | Some(MdDiffOutcome::NoBaseline) => {
                    // `App::apply_md_diff` already routes `Unavailable` away from `Rendered` the
                    // moment it lands (and `Rendered` never actually produces `NoBaseline` —
                    // `App::compute_md_diff`'s own doc comment). This remains only for the narrow
                    // window between landing and the next event-loop tick — degrade silently by
                    // leaving whatever was already on screen (the pre-worker "a None here can
                    // only be a narrow race" contract).
                    return;
                }
            }
        }

        let owned_diff_src: Option<(String, String)> = match &outcome {
            Some(MdDiffOutcome::Ready {
                old_pre, new_pre, ..
            }) if want_diff_rendered => Some((old_pre.clone(), new_pre.clone())),
            _ => None,
        };
        let cache_source = if owned_diff_src.is_some() {
            MdCacheSource::Diff
        } else {
            MdCacheSource::File
        };
        let source = match &owned_diff_src {
            Some((old_pre, new_pre)) => DecoratedSource::Diff { old_pre, new_pre },
            None => DecoratedSource::File,
        };

        // The block-level alignment for this build: `outcome`'s own `ops` (already computed by
        // the worker) plus a fresh `Doc::parse` of `old_pre`/`new_pre` — cheap (~1.7ms at 20k
        // lines) next to the I/O + `block_ops` the worker already paid for. Deciding gutter
        // activity **before** any width-dependent rendering matters on its own terms too
        // (`App::compute_gutter_align`'s doc comment on `gutter_active`'s history — a real bug,
        // confirmed on a real terminal): rendering the body at the full `width` and only
        // prepending the 1-cell gutter afterwards let a full-width line (a heading's own underline
        // rule, a centered mermaid/image placeholder row) overflow by exactly 1 column — wrapping
        // into a spurious extra row, and desynchronizing `row_prefix`/`ImagePlacement.line` from
        // what `md_slice` actually draws (a diagram ending up drawn *over* the heading-rule row
        // below it). Rendering 1 column narrower up front keeps the gutter+body total at exactly
        // `width`, matching what the previous — no-gutter — layout already fit into.
        let align = Self::compute_gutter_align(&source, outcome.as_ref());
        let gutter_active = align.is_active();
        let render_width = if gutter_active {
            width.saturating_sub(1)
        } else {
            width
        };

        self.forget_scope_verdicts();
        let decorated = self.build_decorated(&path, render_width, &source, &align);
        self.flash_md_scope_refusals();
        // Kick off background downloads for any remote images shown as "loading". Each completes
        // by invalidating md_cache (apply_remote_fetch) so this rebuilds with the cached file.
        // A *synchronous* failure (remote images disabled: `ensure_remote_md_fetch` returns true
        // the first time it marks the URL failed, since nothing else would ever invalidate the
        // cache to un-stick the Loading placeholder) also asks for a resync below, the same way a
        // synchronous mermaid/math completion does.
        let mut resync = false;
        for url in &decorated.remote_urls {
            resync |= self.ensure_remote_md_fetch(url);
        }
        // Kick off background renders for any ```mermaid fences not yet in the diagram cache
        // (content-hash keyed). Completion invalidates md_cache (apply_md_image), so the loading
        // line re-lays out into the real inline diagram — the remote-image pattern exactly. Applies
        // identically to the `Rendered` presentation now: `decorated.mermaid_fences` was collected
        // from *both* versions' text (`build_decorated`'s own `DecoratedSource::Diff` arm), so a
        // diagram that only exists in the old version still gets an encode request here.
        // Synchronous completions (no loader tx = tests) land *before* we store the cache below,
        // so the just-built decoration is already stale — rebuild once with the results in.
        for code in &decorated.mermaid_fences {
            if code.trim().is_empty() {
                continue; // an empty fence (mid-typing) never becomes a diagram = don't kick off rendering
            }
            resync |= self.ensure_mermaid_fence_render(code.clone());
        }
        // Math expressions follow the same pattern: kick off rendering for any not-yet-arrived
        // latex+display key (the same path as mermaid fences).
        for (latex, display) in &decorated.math_exprs {
            if latex.trim().is_empty() {
                continue;
            }
            resync |= self.ensure_math_render(latex.clone(), *display);
        }
        // Reclaim fence/math keys that **no longer exist** in the current document. Since the key
        // is a content hash, an external edit (agent-watch's repeated edits) generates a new key
        // every time the content changes, and the old key's decoded raster/protocol/SVG grow
        // monotonically until the file is switched, unreferenced by anything.
        {
            let live = konoma_plugin::document_pictures::live_synthetic_keys(
                &decorated.mermaid_fences,
                &decorated.math_exprs,
            );
            self.doc_pictures().sweep(&live);
        }
        let mut decorated = if resync {
            self.forget_scope_verdicts();
            let d = self.build_decorated(&path, render_width, &source, &align);
            self.flash_md_scope_refusals();
            d
        } else {
            decorated
        };
        let (mut lines, targets) = match cache_source {
            // The shared diff adapter already ran the post-pass, including math columns.
            MdCacheSource::Diff => (decorated.lines, Vec::new()),
            MdCacheSource::File => konoma_plugin::document_render::postprocess(
                decorated.lines,
                &mut decorated.images,
                &self.doc_options(),
                self.cfg.ui.icons,
            ),
        };
        // Re-resolve every inline math placement's own `col` against these **decorated** lines — see
        // `render_inline_math`'s own doc comment ("`col` recorded here is *provisional*") for the full
        // reasoning and the real, confirmed bug this closes (a link/checkbox/emoji/autolink earlier on
        // the same line changing width during `postprocess_md` left the math visibly offset from its
        // own reserved cells). Must run after `postprocess_md`, before `lines`/`decorated.images` are
        // stored into the cache below.
        // The `Rendered` presentation has no Tab-focus interactivity at all (`docs/
        // FEATURE-MD-RENDERED-DIFF.md` §3: "items は Diff では空") — reading/toggling a checkbox or
        // opening a link would have to pick one of the two versions to write back to, which this
        // view has no sensible answer for. Everything else about the render (images, mermaid,
        // math, block coloring) is otherwise identical to an ordinary preview.
        let items = match cache_source {
            MdCacheSource::Diff => Vec::new(),
            MdCacheSource::File => {
                let mut items = build_md_items_from_render(
                    &lines,
                    &targets,
                    &decorated.images,
                    &decorated.extras,
                );
                // A document that cannot be written back (a Word document: the toggle would write
                // to the .docx) shows a checkbox glyph as only text, so it is not a focusable,
                // toggleable item.
                if !self.doc_tasks_writable() {
                    items.retain(|it| !matches!(it.kind, MdItemKind::Task { .. }));
                }
                items
            }
        };
        // The items now hold each checkbox's source position; the record numbers the markers
        // carried must not reach the terminal.
        crate::preview::markdown::strip_task_records(&mut lines);
        let anchors = compute_md_anchors_with_math(&lines, &decorated.images);
        // `lines` was rendered at `render_width` (1 narrower than `width` when `gutter_active` —
        // see this function's own doc comment above). `max_line_cols` measures those lines as
        // rendered, so it must gain the same 1 column back once the gutter is actually prepended
        // (`md_slice`'s own `with_diff_gutter`/`with_preview_diff_gutter`), or the horizontal-scroll
        // ceiling (`max_line_cols.saturating_sub(inner.width)`) would under-count by exactly the
        // gutter's own width.
        let max_line_cols =
            lines.iter().map(|l| l.width()).max().unwrap_or(0) + usize::from(gutter_active);
        // Wrapped at `render_width`, matching what `lines` was actually rendered at — equivalent to
        // wrapping the gutter-prepended line at the full `width` (a single leading, non-breaking
        // 1-cell glyph shifts every wrap point by exactly 1 column either way), which is what
        // `md_slice`'s per-frame `Paragraph` (given the *real*, gutter-prepended line) wraps at.
        let row_prefix = if self.cfg.ui.wrap && render_width > 0 {
            konoma_plugin::document_render::wrap_row_prefix(&lines, render_width)
        } else {
            Vec::new()
        };
        // Mirror the items into the live field (the same refresh decorate_md_items used to do per
        // frame — items only change when the cache is rebuilt) and keep the focus index in range.
        self.md_items = items.clone();
        match self.tab.focused_item {
            Some(_) if self.md_items.is_empty() => self.tab.focused_item = None,
            Some(f) if f >= self.md_items.len() => {
                self.tab.focused_item = Some(self.md_items.len() - 1)
            }
            _ => {}
        }
        // The two kinds of change gutter this cache can carry — never both at once (one `MdCache`
        // is either an ordinary preview or a `Rendered` diff, never both). `preview_gutter_marks`
        // (§3) is the ordinary decorated Markdown preview's own gutter against its committed state;
        // `diff_marks` (§2) is simply `decorated.diff_marks` — `App::build_decorated`'s
        // `DecoratedSource::Diff` arm already computed it via `render_markdown_diff_from_parts`.
        //
        // `File`'s own marks are derived straight from `align`'s already-computed `ops` (`preview::
        // markdown::preview_marks(&ops, block_rows)`) rather than re-parsing/re-diffing anything
        // here: `align`'s `new_pre` (the worker's own `MdDiffOutcome::Ready::new_pre`) and
        // `decorated.pre_src` are the identical string (both derived from the same on-disk bytes
        // through the identical `decorated_file_text` + preprocessing chain — `App::compute_md_diff`
        // and `App::build_decorated_file` respectively), so `ops`'s block indices line up with
        // `decorated.extras.block_rows` exactly as if they'd been computed from `decorated.pre_src`
        // directly.
        let (diff_marks, preview_gutter_marks) = match cache_source {
            // §5's "front matter だけの変更" degeneration (the block-diff finds nothing because
            // front matter is stripped before either side ever reaches `Doc::parse`, yet the raw
            // file bytes do differ) is explained with a flash — but that decision was already made
            // when the result landed (`App::apply_md_diff`, `md_diff.rs`), not here (see this
            // function's own doc comment on `outcome` above for why the render path itself never
            // writes `self.flash`).
            MdCacheSource::Diff => (std::mem::take(&mut decorated.diff_marks), Vec::new()),
            MdCacheSource::File => {
                let pgm = match &align {
                    GutterAlign::File { ops } => {
                        FilePreviewGutter::new(ops).project(&decorated.extras.block_rows)
                    }
                    // `GutterAlign::None`: no baseline to compare (gutter off / non-Markdown / no
                    // committed version) — matches `preview_diff_marks`'s old "no baseline = no
                    // marks" contract. `GutterAlign::Diff` cannot occur here (`cache_source` is
                    // `File`, and `compute_gutter_align`'s own match mirrors `source` exactly).
                    _ => Vec::new(),
                };
                (Vec::new(), pgm)
            }
        };
        self.md_cache = Some(MdCache {
            path,
            width,
            lines,
            items,
            images: decorated.images,
            src_lines: decorated.src_lines,
            max_line_cols,
            row_prefix,
            fence_rows,
            slide_rows,
            anchors,
            details_states: crate::preview::markdown::current_details_states(),
            pre_src: decorated.pre_src,
            pre_origin: decorated.pre_origin,
            body_line_offset: decorated.body_line_offset,
            render_width,
            preview_gutter_marks,
            diff_marks,
            source: cache_source,
        });
    }

    /// The block-level alignment for a build, derived from `outcome` (the landed `MdDiffOutcome`
    /// `App::poll_md_diff` returned — see `md_diff.rs`) rather than computed here: the worker
    /// already ran `diff_align`'s `block_ops` half, so this only redoes the `Doc::parse` half (a
    /// `Doc<'a>` borrows from `old_pre`/`new_pre`, so it cannot itself cross the channel —
    /// `MdDiffOutcome`'s own doc comment). `None`/`Unavailable`/`NoBaseline` all mean "nothing to
    /// align, nothing to draw" — `ensure_md_cache`'s own branches already route `want_diff_rendered`
    /// away from calling this at all in the `Unavailable`/`NoBaseline` cases, so in practice only
    /// `File` sources reach this match arm with anything other than `Ready`.
    fn compute_gutter_align<'a>(
        source: &DecoratedSource<'a>,
        outcome: Option<&'a MdDiffOutcome>,
    ) -> GutterAlign<'a> {
        match source {
            DecoratedSource::Diff { old_pre, new_pre } => match outcome {
                Some(MdDiffOutcome::Ready { ops, .. }) => {
                    GutterAlign::Diff(RenderedDiffInput::new(old_pre, new_pre, ops))
                }
                _ => GutterAlign::None,
            },
            DecoratedSource::File => {
                FilePreviewGutter::from_outcome(outcome).map_or(GutterAlign::None, |input| {
                    GutterAlign::File {
                        ops: input.ops().to_vec(),
                    }
                })
            }
        }
    }

    /// A single centered "computing…" line, shown in place of the diff's `Rendered` presentation
    /// while its block-diff is still in flight (`docs/STATUS.md` ★未修正 item 4) — built through
    /// the ordinary `MdCache` shape so `md_layout`/`md_slice` render it with no code of their own.
    fn md_diff_computing_cache(path: PathBuf, width: u16, lang: crate::i18n::Lang) -> MdCache {
        MdCache {
            path,
            width,
            lines: vec![Line::from(tr(lang, crate::i18n::Msg::DiffComputing))],
            items: Vec::new(),
            images: Vec::new(),
            src_lines: 0,
            max_line_cols: 0,
            row_prefix: Vec::new(),
            fence_rows: 0,
            slide_rows: 0,
            anchors: Vec::new(),
            details_states: Vec::new(),
            pre_src: String::new(),
            pre_origin: crate::preview::markdown::identity_origin(""),
            body_line_offset: 0,
            render_width: width,
            preview_gutter_marks: Vec::new(),
            diff_marks: Vec::new(),
            source: MdCacheSource::Diff,
        }
    }

    /// Sets `tab.diff_view` to `view` for `path`'s diff. Every site that *decides* the presentation
    /// calls this instead of assigning `tab.diff_view` directly: `App::open_git_diff` (a fresh
    /// open), `App::cycle_diff_view` (`R`), `diff_jump_changed`'s own restore (`n`/`N`), and
    /// `App::follow_jump`'s re-validation after it corrects `diff_follow_scope` (that fn's own doc
    /// comment explains why it must run again there — `open_git_diff` always resets the scope to
    /// `false` itself before this runs the first time).
    ///
    /// For `Rendered`, this only **kicks** the block-diff computation (`App::poll_md_diff`) so it is
    /// already in flight by the time the first frame draws — it no longer validates synchronously.
    /// Whether the presentation turns out `Unavailable` (rounds down to `Source` with a flash) or
    /// has nothing to mark but front matter (`DiffRenderedFrontMatterOnly`) is decided once the
    /// result actually lands (`App::apply_md_diff`, run from the event loop's message-draining
    /// step), not here and not from the render path (`docs/FEATURE-MD-RENDERED-DIFF.md` §5's "描画
    /// 中に状態を変えて表示に頼る設計をやめる" — a flash/`tab.diff_view` rewrite set mid-render was
    /// confirmed, on a real terminal, not to show reliably before the next keypress).
    pub(super) fn apply_diff_view(&mut self, view: DiffView, path: &Path) {
        #[cfg(test)]
        crate::test_support::note_apply_diff_view_call();
        self.tab.diff_view = view;
        if view != DiffView::Rendered {
            return;
        }
        // `Rendered` means two different things depending on the target
        // (`docs/FEATURE-MEDIA-DIFF.md` §1): decorated Markdown blocks (this fn's own original
        // job, below) for a Markdown file, or the image/PDF/SVG side-by-side view
        // (`ui/preview.rs::render_gitdiff_media`, driven entirely by `App::poll_media_diff` from
        // the render path, not from here) for a media-capable one — including a deleted file
        // whose kind isn't classifiable yet (`App::diff_representations`' own "ambiguous, treat as
        // `[Rendered]` until the worker lands" case). Kicking the *block*-diff computation for the
        // latter would be pure waste (it can never produce marks for a target with no text to
        // diff at all) and — worse — lands `MdDiffOutcome::Unavailable` and flashes
        // `DiffRenderedUnavailable`, which is simply false for a target whose `Rendered` never
        // meant "decorated blocks" in the first place. `App::diff_media_active` is exactly this
        // gate: it reads `self.tab.diff_view`, already updated to `Rendered` on the line above, so
        // it reports the *new* state correctly here, not a stale one.
        if self.diff_media_active() {
            return;
        }
        self.poll_md_diff(path, MdDiffKind::Rendered);
    }

    /// The current decorated Markdown cache's first change-gutter mark, as a **visual** (post-wrap)
    /// display row — where `ui/preview.rs`'s shared decorated-preview body scrolls to on the first
    /// draw after `App::take_diff_scroll_pending_for` returns `true` (either a follow jump into a
    /// decorated Markdown document, §3, or a fresh `Rendered` diff open/cycle, §2 — whichever kind
    /// of mark the current cache actually carries, `MdCache::source` says which). Must be called
    /// after `md_layout`/`ensure_md_cache` has already built the cache for the current width
    /// (`md_visual_span` reads its wrap-row prefix sums); `None` when there is no cache yet or no
    /// mark at all.
    pub(crate) fn md_first_diff_mark_row(&self) -> Option<usize> {
        let c = self.md_cache.as_ref()?;
        let logical = match c.source {
            MdCacheSource::Diff => c.diff_marks.first()?.0.start,
            MdCacheSource::File => c.preview_gutter_marks.first()?.0.start,
        };
        Some(self.md_visual_span(logical).0)
    }

    /// Whether the current decorated Markdown cache carries a change-gutter column at all (either
    /// kind — `docs/FEATURE-MD-RENDERED-DIFF.md` §2's `diff_marks` or §3's `preview_gutter_marks`)
    /// — `ui/preview.rs::overlay_inline_images` reads this to shift every inline image one column
    /// right, matching the 1-cell gutter `App::md_slice` prepends to each line whenever either kind
    /// is non-empty (`with_diff_gutter`/`with_preview_diff_gutter`'s shared "no marks = no column"
    /// contract).
    pub(crate) fn md_gutter_active(&self) -> bool {
        self.md_cache
            .as_ref()
            .is_some_and(|c| !c.diff_marks.is_empty() || !c.preview_gutter_marks.is_empty())
    }

    /// `Space`/`Enter` on a focused `<details>` summary: flip its open state and rebuild the cache.
    pub fn toggle_details(&mut self, ordinal: usize) {
        let cur = self
            .md_cache
            .as_ref()
            .and_then(|c| c.details_states.get(ordinal).copied())
            .unwrap_or(true);
        self.details_open.insert(ordinal, !cur);
        self.md_cache = None; // reflect the open/closed change on the next rebuild
    }

    /// Scroll the current Markdown preview so the heading matching `slug` (a GitHub-style in-page
    /// anchor, minus the leading `#`) is at the top of the view. Returns false if there is no such
    /// heading (so the caller can flash). Keeps the decorated view (unlike a raw-source line jump).
    pub(super) fn md_scroll_to_anchor(&mut self, slug: &str) -> bool {
        let target = slug.trim().to_lowercase();
        let Some(logical) = self.md_cache.as_ref().and_then(|c| {
            c.anchors
                .iter()
                .find(|(s, _)| *s == target)
                .map(|(_, i)| *i)
        }) else {
            return false;
        };
        let (row, _) = self.md_visual_span(logical);
        // The draw path clamps preview_scroll against the document height, so an anchor near the
        // end simply scrolls as far as it can.
        self.tab.preview_scroll = row.min(u16::MAX as usize) as u16;
        true
    }

    /// Ensure the decorated cache for `width` and return (total display rows, widest line in cells).
    /// The total is wrap-aware via the cached prefix sums, so the scroll clamp matches what the
    /// renderer draws without re-laying-out the whole document every frame.
    pub fn md_layout(&mut self, width: u16) -> (usize, usize) {
        self.ensure_md_cache(width);
        let Some(c) = &self.md_cache else {
            return (0, 0);
        };
        let total = if self.cfg.ui.wrap {
            c.row_prefix.last().copied().unwrap_or(c.lines.len())
        } else {
            c.lines.len()
        };
        (total, c.max_line_cols)
    }

    /// The visible slice of the decorated lines for the (already clamped) display-row `scroll`,
    /// plus the residual scroll offset to pass to Paragraph (the first sliced line may start above
    /// the viewport when wrapped). Only on-screen lines are cloned and the focus inversion touches
    /// only the focused line — O(viewport) per frame instead of O(document).
    pub fn md_slice(&self, scroll: u16, height: u16) -> (Vec<Line<'static>>, u16) {
        let Some(c) = &self.md_cache else {
            return (Vec::new(), 0);
        };
        let prefix = if self.cfg.ui.wrap {
            c.row_prefix.as_slice()
        } else {
            &[]
        };
        let (range, local) = konoma_plugin::document_render::visible_line_range(
            c.lines.len(),
            prefix,
            scroll.into(),
            height,
        );
        let (lo, hi) = (range.start, range.end);
        let mut out: Vec<Line<'static>> = c.lines[range].to_vec();
        // While searching, emphasize matches on visible lines (the current match = orange / others
        // = yellow), using the same look and the same function as windowed reads. Since it only
        // touches the visible range, this is O(viewport) regardless of document size.
        if let Some(q) = self.tab.preview_search.as_deref() {
            let cur = self.tab.search_matches.get(self.tab.search_idx).copied();
            for (i, line) in out.iter_mut().enumerate() {
                let li = lo + i;
                // Skip this line if it has no match (avoids a clone/rebuild).
                if !self.tab.search_matches.iter().any(|(_, l, _)| *l == li) {
                    continue;
                }
                // If the current match is on this line, pass its within-line occurrence rank so only that one is orange.
                let rank = cur.and_then(|(_, cl, _)| {
                    (cl == li).then(|| {
                        self.tab.search_matches[..self.tab.search_idx]
                            .iter()
                            .filter(|(_, l, _)| *l == li)
                            .count()
                    })
                });
                *line = highlight_query_in_line(std::mem::take(line), q, rank);
            }
        }
        // Invert only the focused item's line (does nothing if it's off-screen = looks identical to inverting the whole document).
        if let Some(f) = self.tab.focused_item {
            if let Some(it) = c.items.get(f) {
                if it.line >= lo && it.line < hi {
                    // Only a code block inverts the whole line (its header band is already full-width).
                    // A fence diagram inverts only the caption span (inverting the whole line would
                    // also invert the centered indentation whitespace into a huge white bar — caught
                    // on a real Ghostty).
                    let whole = matches!(it.kind, MdItemKind::CodeBlock { .. });
                    // The marker's within-line ordinal = the count of items on the same line that come before it.
                    let first_on_line = c.items.partition_point(|x| x.line < it.line);
                    let ordinal = f - first_on_line;
                    out[it.line - lo] = invert_focused_line(&c.lines[it.line], ordinal, whole);
                }
            }
        }
        // The change gutter — the very last pass, after search highlight/focus inversion have
        // already touched the visible lines, matching `render_doc_diff`'s own "marks applied after
        // decoration" ordering. Exactly one of the two mark lists is ever non-empty for a given
        // cache (`MdCache::source`), so exactly one of these two calls ever actually does anything;
        // the other is a no-op via each helper's own "no marks = no column" early return.
        let out = with_diff_gutter(out, lo, &c.diff_marks);
        let out = with_preview_diff_gutter(out, lo, &c.preview_gutter_marks);
        (out, local as u16)
    }

    /// Test-only view of the cached decorated lines (link-collapsed form, the same lines the
    /// renderer slices from). Production rendering goes through `md_layout` + `md_slice`.
    /// NOTE: the return value is already collapsed — feeding it into `decorate_md_items` runs
    /// `collapse_links` a second time, which finds no "(URL)" spans and leaves every rebuilt
    /// link item with an empty target. Fine for render/inversion assertions; do NOT use that
    /// combination to test link activation (use the cache built by `md_layout` instead).
    #[cfg(test)]
    pub fn decorated_lines(&mut self, width: u16) -> Vec<Line<'static>> {
        self.ensure_md_cache(width);
        self.md_cache
            .as_ref()
            .map(|c| c.lines.clone())
            .unwrap_or_default()
    }

    /// Block-level inline images reserved in the current decorated Markdown (empty for other kinds
    /// or when there is no image backend). `decorated_lines` must be called first (it fills the cache).
    pub fn md_images(&self) -> Vec<crate::preview::markdown::ImagePlacement> {
        self.md_cache
            .as_ref()
            .map(|c| c.images.clone())
            .unwrap_or_default()
    }

    /// Read the file with a cap and generate decorated lines (plus inline-image placements and the list
    /// of remote image URLs to fetch) according to its kind. A read failure becomes a single safe line.
    /// Only Markdown yields image placements / remote URLs.
    ///
    /// `source` picks which document(s) to render (`DecoratedSource`'s own doc comment). The
    /// image/mermaid/math resolution setup below — `font`/`base_dir`/`avail` and the `slot_of`/
    /// `mermaid_slot`/`math_slot` closures — is built exactly **once**, shared verbatim by both
    /// branches: resolving a picture, a ```mermaid fence, or a LaTeX expression depends only on
    /// `path`'s own directory and content-hash-keyed caches (`self.md_images.cache`), never on which
    /// of the diff's two versions a particular block happens to come from — so the `Rendered`
    /// presentation draws real images/diagrams/equations exactly the way an ordinary preview does,
    /// not a text-only fallback of its own.
    ///
    /// `align` is `ensure_md_cache`'s own single `compute_gutter_align` result for this build
    /// (`GutterAlign`'s own doc comment): for a `Diff` source it is always `GutterAlign::Diff`
    /// (already-parsed `Doc`s + their `block_ops`), rendered from directly
    /// (`preview::markdown::render_markdown_diff_from_parts`) instead of re-parsing/re-aligning
    /// `old_pre`/`new_pre` a second time here. `File` sources ignore `align` entirely (their own
    /// gutter marks are derived afterward, in `ensure_md_cache`, from `align` plus this call's own
    /// `extras.block_rows` — not from anything `build_decorated` itself does).
    fn build_decorated(
        &self,
        path: &Path,
        width: u16,
        source: &DecoratedSource<'_>,
        align: &GutterAlign<'_>,
    ) -> DecoratedMarkdown {
        let code = self.decorated_code_style();
        self.with_picture_slots(path, width, &self.md_scope_refusals, |slots| match source {
            DecoratedSource::File => self.build_decorated_file(path, width, code, slots),
            DecoratedSource::Diff { old_pre, new_pre } => {
                let fallback_ops;
                let fallback_input;
                let input = match align {
                    GutterAlign::Diff(input) => input,
                    // Preserve the old fallback if the caller has no landed alignment.
                    _ => {
                        let (old, new, ops) =
                            crate::preview::markdown::diff_align(old_pre, new_pre);
                        fallback_ops = ops;
                        fallback_input = RenderedDiffInput {
                            old_pre,
                            new_pre,
                            old,
                            new,
                            ops: &fallback_ops,
                        };
                        &fallback_input
                    }
                };
                let body = render_diff_document(
                    input,
                    &self.doc_options(),
                    &konoma_plugin::document_render::RenderSettings {
                        width,
                        code,
                        code_theme: &self.cfg.ui.theme.code_theme,
                        icons: self.cfg.ui.icons,
                        mermaid_caption: tr(self.lang, crate::i18n::Msg::MermaidCaption),
                        details_open: &self.details_open,
                    },
                    slots,
                );
                DecoratedMarkdown {
                    lines: body.lines,
                    images: body.images,
                    remote_urls: body.remote_urls,
                    mermaid_fences: body.mermaid_fences,
                    math_exprs: body.math_exprs,
                    src_lines: body.src_lines,
                    pre_src: body.pre_src,
                    pre_origin: Vec::new(),
                    body_line_offset: 0,
                    extras: crate::preview::markdown::MdRenderExtras::default(),
                    diff_marks: body.diff_marks,
                }
            }
        })
    }

    /// The code block style of the decorated view.
    pub(super) fn decorated_code_style(&self) -> crate::preview::markdown::CodeStyle {
        let theme = &self.cfg.ui.theme;
        konoma_widgets::colors::code_style(
            (
                &theme.code_bg,
                &theme.code_label_align,
                &theme.code_label_bg,
            ),
            self.cfg.ui.tab_width,
            self.cfg.ui.wrap,
        )
    }

    /// Calls `f` with the picture answers the decorated view of `path` is drawn with at `width`.
    /// They only read the picture cache (nothing is fetched or rendered here); a file refused by
    /// the read scope is recorded in `refusals`.
    pub(super) fn with_picture_slots<R>(
        &self,
        path: &Path,
        width: u16,
        refusals: &std::cell::RefCell<Vec<String>>,
        f: impl FnOnce(&konoma_plugin::document_render::PictureSlots<'_>) -> R,
    ) -> R {
        // Decide how to render each image URL. A local file or a cached remote fetch resolves to
        // a path → Inline (with its display size in cells). An uncached remote URL is Loading
        // (a fetch is kicked off separately, in `ensure_md_cache`) unless it has already failed.
        // Anything else (no backend / missing file / data: URL) degrades to text (principle #3).
        let font = self.picker.as_ref().map(|p| p.font_size());
        let slide_rows = self.slide_fit_rows();
        let base_dir = path.parent().map(|p| p.to_path_buf());
        let avail = width.saturating_sub(2);
        // `max_cols`: the caller's own width budget for *this one* image, when it has a
        // narrower one than the page's. `None` — every standalone block image, i.e. every
        // caller that existed before table cells could hold real pixels — means "the whole
        // page", `avail`, exactly as before. `Some(w)` comes from a table cell
        // (`render_table_cells`), whose column is far narrower than the page: the very same
        // `md_image_cells` fit runs, just against `w` instead of `avail`, so a cell image is
        // sized by the one sizing rule in this file rather than by a second, cell-only one.
        use crate::preview::markdown::ImageSlot;
        let lang = self.lang;
        let plugin_id = self.shown_plugin_id().unwrap_or("").to_string();
        let mermaid_on = self.mermaid_image_mode();
        let fence_target_rows = self.mermaid_fit_rows();
        let math_on = font.is_some() && self.math_image_mode();
        // A picture of the open Word document: its bytes are in memory and its size was read
        // when the document was converted, so there is no file to resolve or stat. Asked before
        // the shared rules (`PictureLookup::other`); `None` is "not a document picture".
        let office_message = |f: crate::preview::image::ImageFailure| f.message(lang, &plugin_id);
        let no_pictures = std::collections::HashMap::new();
        let office_slot = |url: &str, max_cols: Option<u16>| -> Option<ImageSlot> {
            let font = font?;
            konoma_plugin::document_pictures::ResourceSlots {
                pictures: self.document.as_ref().map_or(&no_pictures, |d| &d.pictures),
                cache: &self.md_images,
                font: (font.width, font.height),
                avail,
                slide_rows,
                message: &office_message,
            }
            .slot(url, max_cols)
        };
        let refused = |url: &str, p: &Path| self.md_image_refused(url, p);
        let message = |f: crate::preview::image::ImageFailure, pid: &str| f.message(lang, pid);
        // Decide how much room each picture takes (`konoma_plugin::document_pictures`, the rules
        // the standalone app shares): a local file or a cached remote fetch is Inline, an uncached
        // remote URL is Loading (its fetch is kicked off in `ensure_md_cache`) unless it failed,
        // and anything else degrades to text (principle #3).
        let lookup = konoma_plugin::document_pictures::PictureLookup {
            cache: &self.md_images,
            remote_failed: &self.md_remote_failed,
            font: font.map(|f| (f.width, f.height)),
            avail,
            base_dir: base_dir.clone(),
            fence_target_rows,
            mermaid_on,
            math_on,
            plugin_id: &plugin_id,
            refused: &refused,
            refusals,
            message: &message,
            other: &office_slot,
        };
        let slot_of = |url: &str, max_cols: Option<u16>| lookup.image(url, max_cols);
        let mermaid_slot = |code: &str| lookup.mermaid(code);
        let math_slot = |latex: &str, display: bool| lookup.math(latex, display);

        f(&konoma_plugin::document_render::PictureSlots {
            image: &slot_of,
            mermaid: &mermaid_slot,
            math: &math_slot,
            mermaid_on,
            math_on,
            remote_on: font.is_some(),
        })
    }

    /// `src` drawn the way the open document is: the one shared renderer (also the standalone
    /// app's), with the options the document's plugin returned and the tab's `<details>` state.
    /// Sets the renderer's thread-local `<details>` state.
    pub(super) fn render_as_shown(
        &self,
        src: &str,
        width: u16,
        code: crate::preview::markdown::CodeStyle,
        slots: &konoma_plugin::document_render::PictureSlots<'_>,
    ) -> konoma_plugin::document_render::RenderedDocument {
        konoma_plugin::document_render::render_document(
            src,
            &self.doc_options(),
            &konoma_plugin::document_render::RenderSettings {
                width,
                code,
                code_theme: &self.cfg.ui.theme.code_theme,
                icons: self.cfg.ui.icons,
                mermaid_caption: tr(self.lang, crate::i18n::Msg::MermaidCaption),
                details_open: &self.details_open,
            },
            slots,
        )
    }

    /// `DecoratedSource::File`'s own body — reads `path` from disk and dispatches on
    /// `self.tab.preview_kind` (Markdown/Mermaid/Code/other), exactly as `build_decorated` always
    /// did before the `Rendered` presentation started sharing this function. `code`/`slots` are
    /// `build_decorated`'s own shared setup, threaded straight through (never re-derived here).
    fn build_decorated_file(
        &self,
        path: &Path,
        width: u16,
        code: crate::preview::markdown::CodeStyle,
        slots: &konoma_plugin::document_render::PictureSlots<'_>,
    ) -> DecoratedMarkdown {
        // A Markdown file, a Word document and a presentation draw the text their plugin handed
        // over (a Word document: the Markdown it was converted to, never the .docx on disk).
        let is_doc = self.holds_document();
        let loaded = if is_doc {
            Ok(self.document_source_text())
        } else {
            crate::preview::text::load(path).map(|content| decorated_file_text(&content))
        };
        let src = match loaded {
            Ok(src) => src,
            Err(e) => {
                return DecoratedMarkdown {
                    lines: vec![Line::from(format!(
                        "{} {e}",
                        tr(self.lang, crate::i18n::Msg::DecoratedReadFailed)
                    ))],
                    images: Vec::new(),
                    remote_urls: Vec::new(),
                    mermaid_fences: Vec::new(),
                    math_exprs: Vec::new(),
                    src_lines: 0,
                    pre_src: String::new(),
                    pre_origin: Vec::new(),
                    body_line_offset: 0,
                    extras: crate::preview::markdown::MdRenderExtras::default(),
                    diff_marks: Vec::new(),
                }
            }
        };
        // Source line count, used to map the scroll position back to an approximate source line.
        let src_lines = src.lines().count();
        match &self.tab.preview_kind {
            Some(_) if is_doc => {
                // The same road the checkbox toggle takes to check the whole file.
                let body_line_offset = front_matter_lines(&src, self.doc_options().front_matter);
                let r = self.render_as_shown(&src, width, code, slots);
                DecoratedMarkdown {
                    lines: r.lines,
                    images: r.images,
                    remote_urls: r.remote_urls,
                    mermaid_fences: r.mermaid_fences,
                    math_exprs: r.math_exprs,
                    src_lines,
                    pre_src: r.pre_src,
                    pre_origin: r.pre_origin,
                    body_line_offset,
                    // `y c`/the checkbox toggle read a focused item's source straight off this
                    // list, by ordinal, with no re-scan — see `MdRenderExtras`'s own doc comment.
                    extras: r.extras,
                    diff_marks: Vec::new(),
                }
            }
            Some(k) if k.is_mermaid_file() => DecoratedMarkdown {
                lines: self.mermaid_text_lines(&src, width),
                images: Vec::new(),
                remote_urls: Vec::new(),
                mermaid_fences: Vec::new(),
                math_exprs: Vec::new(),
                src_lines,
                pre_src: String::new(),
                pre_origin: Vec::new(),
                body_line_offset: 0,
                extras: crate::preview::markdown::MdRenderExtras::default(),
                diff_marks: Vec::new(),
            },
            // A standalone code file is syntax-highlighted via syntect.
            Some(k) if k.is_file_text() => DecoratedMarkdown {
                lines: crate::preview::code::highlight(&src, path, &self.cfg.ui.theme.code_theme),
                images: Vec::new(),
                remote_urls: Vec::new(),
                mermaid_fences: Vec::new(),
                math_exprs: Vec::new(),
                src_lines,
                pre_src: String::new(),
                pre_origin: Vec::new(),
                body_line_offset: 0,
                extras: crate::preview::markdown::MdRenderExtras::default(),
                diff_marks: Vec::new(),
            },
            _ => DecoratedMarkdown {
                lines: Vec::new(),
                images: Vec::new(),
                remote_urls: Vec::new(),
                mermaid_fences: Vec::new(),
                math_exprs: Vec::new(),
                src_lines,
                pre_src: String::new(),
                pre_origin: Vec::new(),
                body_line_offset: 0,
                extras: crate::preview::markdown::MdRenderExtras::default(),
                diff_marks: Vec::new(),
            },
        }
    }
}

/// The default open state of a `<details>` block now lives in the shared renderer
/// (`konoma_plugin::document_render`); the golden-snapshot harness reaches it by this path so it
/// applies the rule the app applies rather than a hand-copied mirror.
#[cfg(test)]
pub(super) use konoma_plugin::document_render::details_default_open;

/// How many lines at the top of `text` are front matter, by the same rule the renderer strips it
/// with (0 with none, or the setting off). Counted against the body's `split`, since the body keeps
/// blank lines at its end that `lines` would not count.
pub(super) fn front_matter_lines(text: &str, enabled: bool) -> usize {
    if !enabled {
        return 0;
    }
    match crate::preview::markdown::strip_front_matter(text) {
        (Some(_), body) => text
            .lines()
            .count()
            .saturating_sub(body.split('\n').count()),
        (None, _) => 0,
    }
}
