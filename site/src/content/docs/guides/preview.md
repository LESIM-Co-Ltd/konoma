---
title: Previews in depth
description: Markdown with interactive checkboxes, tables, images, PDF, CSV, spreadsheets, Word documents, slide decks, code — and how to search, select and copy from all of them.
sidebar:
  order: 2
---

Select a file, press `Enter`, and konoma picks the right renderer from its
rule table (see [Configuration](../../reference/configuration/)). `q` always
goes back. `?` shows the keys for the current preview type.

A few keys mean the same in every kind of preview:

- `R` cycles the **representation** of what you are looking at — decorated ⇄ raw source for Markdown
  and Word, slide pictures ⇄ text view for a presentation (the current slide is kept), the
  preview ⇄ the diff it was opened from.
- `J` / `K` turn the **page** — a PDF page, a spreadsheet sheet, a presentation slide.
- `,` opens the display options of the preview: `p` cycles the path style and, in text and documents,
  `w` switches line wrapping while it runs.
- `e` edits the file in your editor, at the line you are looking at; `o` opens it in another app
  (an Office file in Microsoft Office or LibreOffice, anything else in the OS default); `p` opens the
  project screen (Git) and `!` the project tool.
- `n` / `N` step through the matches of a search — or, when nothing is being searched, through the
  file's changes (the git gutter's blocks in code and text, the changed blocks of a rendered document).
- `Ctrl-n` / `Ctrl-p` move to the next / previous file in tree order, and `r` reads the file again.

## Markdown

Rendered with headings, full-width rules, tables (with column alignment and
inline styles), task lists, code fences (syntax-highlighted), Mermaid fences
(rendered as real diagram images), and inline images (local and remote, drawn
as real pixels).

- **Links**: `Tab` / `Shift-Tab` walk every link and checkbox in the document;
  `Enter` opens the focused link — local paths open inside konoma, URLs open in
  the browser.
- **Task checkboxes**: focus with `Tab`, toggle with `Enter`. The state
  character is written back to the file — verified against the file on disk
  first, so it never clobbers a concurrent edit (e.g. by an AI agent). The
  states cycle through `ui.md_task_states` (default `[ ]` ⇄ `[x]`; add a
  custom in-progress state like `[/]` if you like). At the start of a bullet
  item a configured custom state is always a checkbox, even if a `[/]: url`
  reference definition exists; write `[/][]` for a link there.
- **Mermaid diagrams**: ```` ```mermaid ```` fences render inline as real
  images — laid out and rasterized fully in-process (no browser or Node),
  dark-themed with a transparent background so they blend into the terminal.
  A diagram is drawn at its **natural size** (its own text matching the size
  of the surrounding body text) and is never enlarged; a small diagram stays
  small, while a genuinely busy one is wide and uses the pane. `ui.mermaid_rows`
  sets an upper limit on the height, not a target — the diagram only shrinks
  below that (aspect preserved) if its natural size exceeds it or the pane's
  width. `Tab` focuses a diagram; `+` / `-` zoom it in place (`h j k l` pan,
  `=` fits), and `Enter` opens it full screen (`q` returns to the same spot).
  Standalone `.mmd` files open full screen directly. `ui.mermaid = "text"`
  keeps the legacy Unicode rendering; unsupported diagrams fall back to it
  automatically. These options live in `[plugins.mermaid]` (`mode`, `theme`, `curve`,
  `routing`, `rows`); the old `[ui] mermaid*` names are still read.
- **Edge routing**: `ui.mermaid_routing` (default `"splines"`) picks how a
  flowchart's or state diagram's (`stateDiagram-v2`) edges are laid out; the
  default reproduces mermaid's own layout exactly, so nothing changes unless
  you set this. `"konoma-orthogonal"` is konoma's own router: every edge
  bends only at right angles with sharp corners, decision diamonds become
  chamfered rectangles so edges land on a flat face, and a straight-through
  edge across ranks aligns into a single unbent lane — a clean schematic
  look, for those two diagram kinds only. This mode also switches the
  diagram to konoma's own designed palette and style — dark node fill with
  rounded corners, dashed subgraph frames, neutral edges, and `classDef`/
  `style` colors applied consistently to a node's border, its edges, and its
  label — so `ui.mermaid_theme` has no effect here. Set it with
  `ui.mermaid_routing = "konoma-orthogonal"`.
- **LaTeX math**: `$…$` and `$$…$$` (or `\(…\)` / `\[…\]`) are typeset in pure
  Rust and drawn as images — no browser, no Node, no TeX installation. An
  inline formula is always drawn in the running text, like ordinary Markdown,
  also inside table cells, headings and quotes; one too wide for the line shrinks to fit instead of being lifted onto a line
  of its own. A display formula is centered. `$5` and anything inside code
  stays literal. Set `ui.math = "text"` to keep the raw LaTeX instead, and
  `ui.math_color` to match your terminal's foreground (also `[plugins.math] mode` /
  `color`).
- **Block alignment**: `ui.md_table_align` (default `"left"`) and
  `ui.md_image_align` (default `"center"`) place a table's box and a block image
  — a standalone `![alt](url)`, a row of badges, a Mermaid diagram — at the
  left, the center, or the right of the preview. The table setting moves the
  whole grid, including any picture inside a cell; it does not touch alignment
  *within* a cell, which a column's `:---:` still decides.
- **Raw source**: `R` toggles the decorated view against the raw Markdown
  source, where precise line/column selection works.
- **Outline**: `O` opens the heading outline; `Enter` jumps to a heading. On a PDF, a workbook or a presentation with two or more pages, `O` opens the list of its pages instead (the current one marked); `Enter` goes to the chosen page.
- **Change gutter**: a file with uncommitted changes shows the same
  editor-style git gutter (green added / blue modified / red deleted) as code
  and text previews, block-aware here — a changed paragraph or list item is
  marked as a whole. See [The git suite](../git/#diffs) for the full-screen
  diff's own `rendered` presentation of a Markdown file's changes.

## Code and text

Syntax highlighting resolves the grammar by extension, then file name
(`.bashrc`, `Makefile`, `Dockerfile`, …), then first line. Large files stream
through a windowed reader, so multi-hundred-MB logs open instantly.

- `/` searches; `n` / `N` jump between matches (with nothing searched, between the changed blocks of
  the git gutter).
- A 2D caret moves with `h j k l`; `v` selects by character, `V` by line;
  `y` copies the selection. `0` / `$` jump within the line, `g` / `G` to the
  ends.
- `Y` copies an `@path#L12-34` reference for the caret or selection.
- Files with uncommitted changes get an editor-style git gutter (green added /
  blue modified / red deleted).
- Wrap is configurable (`ui.wrap`, or `,` then `w` while running); with wrap off, long lines scroll
  horizontally.

## CSV / TSV tables

Comma- and tab-separated files render as an aligned grid with rainbow column
colors and a cell cursor:

- `h j k l` move by cell; `g`/`G` first/last row; `0`/`$` first/last column.
- `y` opens a copy menu: cell, row, column, or full path.
- `Enter` opens the cursor cell in a popup — the full, untruncated value,
  wrapped and scrollable (`Enter` / `q` / `Esc` closes it).
- Quoted fields, CJK widths, ragged rows and non-UTF-8 input are all handled;
  parsing failures fall back to plain text.

### Archives

`.zip`, `.tar` and `.tar.gz` open in the same grid: one row per entry with its
name, size and modified date. **Nothing is extracted** — konoma only reads the
archive's index — so cell search (`/`), the cell cursor and the `y` copy menu
all work exactly as they do for CSV, on a listing that never touches your disk.

## Spreadsheets

`.xlsx`, `.xlsm`, `.xltx`, `.xltm`, `.xlsb`, `.xls` and `.ods` open in the same
grid, read by konoma itself — no Excel, LibreOffice or other tool needed:

- Every cell is shown **the way Excel shows it**: thousands separators,
  percentages, currency, dates, times and Japanese eras follow the cell's own
  number format. Columns are headed `A`, `B`, `C…` and rows are numbered.
- The title shows the sheet name and position `(1/3)`, `+N hidden` when sheets
  are hidden, and the cursor's address (e.g. `C4`).
- Rows and columns you hid in Excel, and rows hidden by a filter, are still shown
  (konoma shows what is stored); hidden *sheets* are not.
- `J` / `K` switch to the next / previous sheet (only when the workbook has two
  or more visible sheets). The cursor goes back to `A1` on each sheet. Rebind them
  with the `page_next` / `page_prev` actions (the old names `sheet_next` / `sheet_prev` still work).
- `Enter` opens the cell popup: address, displayed text, raw value, type,
  formula and format. `/` search and the `y` copy menu (`c` / `r` / `C`) work on
  the displayed text. Search covers the sheet on screen only, and keeps at most
  5,000 hits: the footer reads `[1/5000+]` when it was cut. A cell's displayed text
  is cut at 1,024 characters.
- A sheet beyond the limits (100,000 rows, 4M cells, 128 MiB of text) shows its
  beginning, marked `(capped)`, instead of being refused. Only the sheet on screen
  is read; `J` / `K` read the next one in the background.
- Password-protected or corrupt files, files over 256 MiB, and `.ods` / `.xls`
  files too large to open safely (they cannot be read in part) show a reason
  instead of a preview.

Limits to know: formulas are not evaluated (the stored result is shown; an `.ods`
formula is written in Excel's notation) and macros never run. Excel 365 error values
(`#SPILL!`, `#CALC!`, …) are shown as they are, and a pivot table shows the totals
Excel saved (it is not recalculated); a merged cell shows its value in the top-left cell only; the
sheet you were on is not saved by session restore; `.xlsb` is supported but has
not yet been checked against files made by the real application.

Press `e` to open the file in an Office app instead — see
[Open Office documents](#open-office-documents-in-their-app) below.

### Open Office documents in their app

On a Word (`docx docm dotx dotm doc odt ott`), Excel (the seven spreadsheet types
above) or PowerPoint (`pptx pptm ppsx ppsm potx potm ppt odp otp`) file, `e` and `o` open it in a GUI
app rather than handing the zip to `$EDITOR` (`e`) or the OS default (`o`): on macOS Microsoft Office, then
LibreOffice, then the default app (`open`); on Linux `libreoffice`, then
`soffice`, then `xdg-open`. The terminal is not blocked. An `[editor] ext` entry
for the extension takes priority, and `[external] office_apps = false` turns this
off (it does not fall back to `$EDITOR`). The old binary `.doc` and `.ppt`
have no in-terminal preview — `e` or `o` is how you open them. (`o` opens any other file in its OS
default app too.)
An Office app is optional; the spreadsheet, Word and presentation previews work without one.

## Word and OpenDocument documents

`.docx`, `.docm`, `.dotx`, `.dotm`, `.odt` and `.ott` are converted to Markdown by
konoma itself — no Word, LibreOffice or other tool needed — and drawn like any
`.md`, so `O` (outline), `Tab` (links), `/` (search) and math all work:

- Headings, **bold** / *italic* / ~~strikethrough~~, bullets and numbering **as the
  document shows them** (`(a)`, `ア`, `①`, `第1条` ...), tables (a merged cell
  shows its value in the top-left cell), pictures, footnotes and endnotes, and
  text boxes.
- Links work: external URLs open in the browser, and a link to a heading in the
  document jumps there. Fields such as a table of contents show the text Word
  saved.
- **Tracked changes show the final text.** Comments and headers / footers are
  **not shown**.
- **Equations become LaTeX and are drawn as math** (Word's OMML, ODF's MathML);
  one konoma cannot convert stays as text.
- `R` shows the converted Markdown instead. Select with `v` / `V` and copy with
  `y` — handy for handing a document to an AI.

Limits worth knowing: the file itself is never written (so checkboxes cannot be
toggled), a password-protected, damaged or too-large file says why it cannot be
shown, and a conversion cut at its size limit (1,000,000 bytes / 5,000 lines of
Markdown, 300 pictures, 20,000 table cells) shows the start and says so in the
title. Inside a table cell, `*`, `` ` `` and `~~` that appear two or more times are
replaced by look-alike characters. The old binary `.doc` is not previewed (`e`
opens it). So far this has been checked against LibreOffice-made files, not files
made by Microsoft Word.

## PowerPoint and OpenDocument presentations

`.pptx`, `.pptm`, `.ppsx`, `.ppsm`, `.potx`, `.potm`, `.odp` and `.otp` open as
**pictures of the slides**, drawn by konoma itself — no PowerPoint or LibreOffice
needed. Each slide sits under its heading line (`## Slide 3: Title`), with its
speaker notes as a quote under the picture:

- **What is drawn**: shapes (all the preset shapes and freeform geometry), text
  (bullets, autofit, vertical text), pictures including EMF / WMF, solid, gradient,
  pattern and picture fills, shadows, glow and reflection, groups, connectors,
  tables, charts (bar, line, pie, area, scatter, radar, bubble ...), SmartArt (from
  the drawing PowerPoint saves with it), backgrounds, layouts and masters. OpenDocument
  presentations are drawn the same way. **Hidden slides** are shown and marked `(hidden)`.
- `J` / `K` jump to the next / previous slide, and the status line shows `slide 3/12`.
  On a one-slide deck, or anywhere that is not a presentation, they do nothing (and the
  footer does not offer them). They are the `page_next` / `page_prev` actions — the same
  ones that turn a PDF page or a sheet.
- `R` switches between the pictures and the **text view**, keeping the current slide.
  The text view is the slides as Markdown: the title first, then text, bullets, tables,
  pictures, equations and `[chart: title]` markers in reading order (by position on the
  slide, a two-column slide column by column), so `v` / `V` select and `y` copies text
  (handy for handing a deck to an AI). On a half-block terminal (no kitty, iTerm2 or
  sixel graphics) a slide picture is unreadable, so the text view is the default there
  and `R` shows the pictures anyway.

Limits to know:

- **Fonts are substituted.** Office fonts (Calibri, Yu Gothic ...) are replaced by faces
  that exist on macOS and Linux, so text can be a little wider or narrower and lines can
  break in a different place than in PowerPoint. For Calibri and Cambria, the most common ones,
  install the free Carlito and Caladea (same widths; `brew install --cask font-carlito font-caladea`,
  or `fonts-crosextra-carlito` / `fonts-crosextra-caladea` on Debian / Ubuntu): konoma uses them by itself
  and the lines then break where PowerPoint breaks them.
- 3-D charts are drawn with depth but without perspective, and 3-D shape effects are not drawn. A SmartArt diagram is
  drawn from the drawing part PowerPoint saves with it; a file without one shows its text
  in the text view only. LibreOffice's own `svm` pictures and EMF+-only pictures are not drawn.
- The file itself is never written. A password-protected, damaged or too-large file says
  why it cannot be shown, and a deck cut at its limits (1,000 slides, 5,000 shapes on a
  slide) shows what it could and says so in the title. A slide too heavy to draw within the
  drawing budgets (huge freeform shapes, thousands of effects) is drawn smaller on a big
  terminal; effects or shapes past the budget are left out, and the title then says so.
  The old binary `.ppt` is not previewed (`e` opens it).
- Compared against LibreOffice's renderings of PowerPoint- and LibreOffice-made decks, not
  against PowerPoint itself.

## Images, SVG, GIF, video, PDF

Drawn as real pixels in any terminal that speaks a graphics protocol — kitty
graphics (Ghostty, kitty, WezTerm, Konsole), iTerm2, or sixel. konoma has its
own compressed transfer for the kitty protocol, so those terminals are the
fastest; anywhere else the picture degrades to a coarse but visible half-block
approximation.

- `+` / `-` zoom, `=` resets to fit, `h j k l` pan.
- GIFs animate automatically. SVGs rasterize in-process (no external tools).
- Videos show a representative frame. **H.264 and HEVC inside
  `.mp4`/`.m4v`/`.mov` and `.mkv`/`.webm` are decoded natively in Rust —
  nothing to install**, which covers an iPhone's default recording format as
  well as the container most ripped or re-encoded files arrive in. VP9, AV1,
  the older codecs (Xvid, MPEG-2, WMV, …), the `.avi` container, and the
  uncommon profiles (H.264 in 10-bit / 4:2:2 / 4:4:4 / monochrome, HEVC outside
  Main / Main 10 4:2:0) use `ffmpegthumbnailer`/`ffmpeg` if installed, and show
  a hint if not. Want playback? Delegate to `mpv` with one config rule.
- PDFs render page by page, natively in Rust (`hayro`, no external tool
  needed) — `J` / `K` (or PageDown/PageUp) turn any page. On macOS only, the
  rare PDF `hayro` can't render (encrypted, corrupt, or otherwise unsupported)
  falls back to the system's own `qlmanage`/`sips` — already installed —
  though those can only produce the **first** page.

### Images that are too large, damaged or hostile

konoma reads an image's header before it decodes anything, so a crafted or simply enormous
file cannot crash it, freeze it or fill the memory. What you will see:

- **A reason instead of a picture.** A still image or GIF is refused when it is over 32,768 px
  on a side, over 150 megapixels, or over 512 MiB once decoded. The preview (and the
  placeholder line of a Markdown image) then says which — *too large to display (limits …)*,
  *the file is damaged or could not be read*, or *unsupported image format*. The generic
  "this terminal cannot show images" message is kept for when nothing more is known (no
  graphics support).
- **Long animations are not played.** A GIF whose screen is over 36 megapixels (6000 × 6000),
  that has more than 5,000 frames, or whose frames × screen is over 400 million pixels
  (1080p: about 190 frames) is not animated; its first frame is shown as a still image if it
  can be.
- **Pictures inside Markdown are kept at most 4096 px on the long side.** A terminal cannot
  show more detail than that, so a bigger picture is shrunk when the document is opened
  (the file is untouched, and an image opened on its own is not shrunk).
- **The pictures and rendered formulas of one document share 512 MiB.** The ones shown
  longest ago are dropped and rebuilt from the file when they scroll back into view — the
  layout does not move, and you may see *loading* for a moment. Large images are decoded one
  after another rather than all at once, the ones on screen first.
- **These limits are fixed** — no setting changes them.
- **An SVG from a file is drawn by a separate process.** konoma starts a helper copy of
  itself to draw any SVG that comes from a file (the one you open, a picture in a Markdown
  document, an old version in a diff), checks its nesting depth, size and element count
  first, and stops the helper if the drawing takes longer than 5 seconds or more than
  1 GiB of memory — so a crafted SVG can never crash or freeze konoma. The picture is then
  shown as not drawn, with the reason (nested too deeply, too large, too many elements,
  too much drawing work, took too long, needed too much memory, the renderer stopped, or
  damaged) above the XML source in full screen, or under the picture's text in a Markdown
  document. A few helpers are kept for the next picture and stop when konoma exits.
  Mermaid diagrams and formulas, which konoma writes itself, are drawn in-process.

## Everything else

Files matching no rule that look like text open as text; anything else shows a
safe `[can not preview]` screen. konoma never crashes on unknown input —
add a rule in the config to teach it new formats, including delegation to any
external command.
