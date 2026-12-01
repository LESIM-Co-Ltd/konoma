# Changelog

All notable changes to konoma are documented in this file. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.32.1] - 2026-12-01

### Changed

- `THIRD-PARTY-LICENSES.md` now also carries notices for material inside dependencies that the crate license list does not describe (among others libgit2 and the code bundled with it, the PDF renderer's fonts, character maps and color profiles, Unicode data, the Wayland protocols, the syntax definitions and themes, and the KaTeX and gemoji material), and the release archives now include the file. It is regenerated with `sh licenses/third-party-licenses.sh`.
- `THIRD-PARTY-LICENSES.md` now carries the copyright and license notices for the code in `konoma-mermaid-core` that is ported from or reproduces `dagre.js`, `graphlib`, `dagre-d3-es`, `d3-shape`, `mermaid` and `d3-sankey`, and includes the OFL 1.1 text and copyright notice of the embedded KaTeX fonts.
- konoma now depends on the split plugin and core crates (`konoma-table`, `konoma-code`, `konoma-markdown`, `konoma-mermaid`, `konoma-math`, `konoma-media`, `konoma-office`, `konoma-vcs` and their `*-core` crates) by their crates.io version, and their sources are removed from this repository.

### Fixed

- Toggling a checkbox in a Markdown preview could overwrite an unrelated character or tick a different box. In a `<details>` block with no blank line after `</summary>` the position was recorded relative to the block instead of the file (so `# title` could become `# ti le`), and text that only looks like a checkbox (inside raw HTML, with an escaped or code-span `[ ]`, or a `[x]` table header cell) was drawn or counted as one and shifted the boxes after it. Below front matter, blank lines at the end of the file moved the write to a later line (or crashed konoma), and where the preview's size limit cut a line right after `]`, the cut-off text was shown as a task and could be rewritten. Positions are now translated back to the file, each box on screen carries the number of its own recorded position (look-alike text stays as written), and nothing is written unless the line on disk holds a task state between `[` and a `]` followed by whitespace or the end of the line. Tabs now work wherever a space does in a task marker (`- [\t]`, `-\t[/]`), including when a tab is one of the states in `md_task_states`. A toggle also parses the file's own bytes, all of them after any front matter the preview takes off and without the preview's rewrites, and writes only where the `[` is the first thing of a bullet item there (in a `<details>` without blank lines, of an item in its body; that body is the one the preview's own block model finds, what follows `<summary>…</summary>`, or the line after the opening line when no summary is found there, up to the closing `</details>` line). Only quotes, lists, items and paragraphs may be the blocks that cover that `[`, and the text on screen must read the box the same way as the file: directly, or through as many re-read bodies. Besides a `<details>` body, an alert body that the preview parses without its quote markers is read again that way when the tab columns counted with the markers would refuse the box (`> - \t[ ]`; a tabbed box nested one level deeper behind the markers is still refused). Nothing outside such a body is read again. A lone CR counts as a line ending there. Text that only the preview turns into a checkbox is not written, nor is a box in a front matter or metadata block whose closing line is past the size limit. A `<details>` body written without blank lines is treated as Markdown, as konoma shows it: a toggle there changes only the state character of the selected box, whatever an HTML reading of the file would make of that line.
- A link with an empty label (`[](/url)`) in a Markdown preview took the text or checkbox before it as its label, so toggling a later checkbox could change an earlier one. It now shows its URL as the label.
- A custom task state from `md_task_states` at the start of a bullet item (`- [/] …`) stays a checkbox even when a reference definition such as `[/]: /url` appears anywhere in the file (another syntax that uses the state character can still leave no box: a `$` state with math on, or an item whose first line is a table header); before, it was drawn as a link and still counted as a checkbox, which shifted the boxes after it. To put a link there, write `[/][]`.
- A wrapped text or code preview with long lines no longer hides the last lines: `G` ends with the end of the last line on the bottom row, in konoma and in the standalone app. The position now counts screen rows, so the window follows the caret through `j`/`k`, the page and half-page keys, column moves, search matches and line jumps, and a line taller than the screen can be read through.
- A pasted line number past the end of a file (`path:999`) now goes to the last line; before, the line numbers beside the text could stop matching it.
- The process that draws SVG files now sends one "out of memory" reply when more than one of its threads reaches the memory limit, and that reply can no longer be written into, or cut off, another reply. The doubled reply was seen once in CI on Linux; konoma reads the first one and does not reuse that process, so the preview showed the same result.

## [0.32.0] - 2026-11-25

- Plugin architecture, stage 5: the standard feature crates are published on crates.io (`konoma-base`, `konoma-svg`, `konoma-plugin`, `konoma-widgets` and the `*-core` / plugin crates). Eight of them (table, code, markdown, mermaid, math, media, office, vcs) also live in their own repositories under LESIM-Co-Ltd, split with their history.
- `mermaid-text` moves to upstream 0.58 and the vendored fork is removed (the CJK class-diagram guard is now upstream).
- `konoma-test-support` resolves sample files and the repository root from the run-time package directory, so tests in a split repository no longer skip silently.
- `THIRD-PARTY-LICENSES.md` is regenerated and now lists `rmp-serde`, `semver` and `toml_edit`.

- Host VCS features now use the version-control capability; Agent Watch also pins Jj follow baselines through read-only CLI queries. Git-screen operations are grouped behind the Git backend.
- `[project] vcs` replaces `[external] vcs` (still accepted with a rename notice); the new setting wins when both are present. With Git disabled, colocated repositories use Jj only under `auto` or `jj`, as identified by the tree chip.
- Internal: move the Git/jj log and detail commit-copy menus into `konoma-vcs` alongside the legacy hub; plugins declare copy-menu actions and return exact text through `Outcome::Copy`, with host clipboard notices and localized menu/help hints.
- Internal: move the graph's branch panel into a pushed `konoma-vcs` screen alongside the legacy hub. Graph `b` takes precedence over the shared branches-tab key; changes/log retain that tab shortcut. The panel preserves legacy rows, tentative visibility, HEAD protection, priority reordering (including order retained on cancel), apply/base derivation, navigation, and localized footer/help. It has no filter and closes on tab changes. SDK screens can disable filtering and declare a transient lifetime; `PopScreen` returns to the underlying cursor. Project-screen actions may use Enter and J/K. The host still supplies title/tabs/frame; graph preferences retain the plugin settings described below.

- Internal: full-screen project views now refetch on a second tab because their cache keys include the tab; movement on every project list now skips non-selectable rows and uses the keymap. Graph Left returns like `h` (legacy Left was a no-op); non-graph lists retain the prior fallback and detail keeps horizontal panning. Closing an active or inactive tab evicts its cached project views and notifies shared sessions to release only that tab's state; late view replies cannot recreate those entries. Protocol-2 children opt into `TabClosed` notices, and list-strip wire data has explicit chip and width limits.

- Internal: move the Git/jj commit graph into `konoma-vcs` alongside the legacy hub, with styled lanes, a fixed legend, per-tab base/branch/range state and shared detail/copy actions. The SDK carries list titles/strips and tab/icon contexts. The project host supplies the tabs, frame, title and footer; `g` keeps its reserved top-of-list meaning, git omits the no-op `a`, empty repositories show a non-selectable message, worktree-row copy is silent, and `q` follows project-screen navigation. Graph preferences live under `[plugins.git]` / `[plugins.jj]`; legacy `[ui]` aliases follow in PR 5.

- Internal: move the Git/jj log and detail commit-copy menus into `konoma-vcs` alongside the legacy hub; plugins declare copy-menu actions and return exact text through `Outcome::Copy`, with host clipboard notices and localized menu/help hints.

- Project confirmations keep cancellation visible when fitting narrow/CJK status lines, safely cancel malformed prompt stages, and color choices by an explicit `ConfirmChoice::destructive()` declaration instead of their key. Child-process fallback rows are always non-selectable and all appear when filtering has no matches; VCS builds without the `git` feature omit write actions on every screen.

- Worktree changes compute once per `d` and reuse that snapshot for the first diff view; empty refreshes show a message. Worktree filters match branch and path separately, and vanished switch targets keep the project screen. Project help keeps open-key aliases not covered by plugin help. Project list filters ignore control/Alt chords and control characters while preserving Shift text; the legacy hub already ignores Ctrl chords and is unchanged.

- Project list help now lists `/` on log and changes screens, where it filters rows, and hides `V` on both because they do not enable marks. Markable project lists still show `V` and toggle row marks.

- Project confirmations now cancel with `n` / `N` / `Esc` and the host's localized cancellation flash, accept uppercase fallback keys, and ignore `Enter`; `n` and `N` are reserved for cancelling.

- Plugin actions can declare hint groups to share one footer token and help row, with enabled, rebound keys and independent `Space` menu entries.

- Project actions can opt into `TextInput::keep_on_failure()` to reopen a failed action's text prompt with its submitted text and original context when focus permits a retry.

- Project confirmations can include the invoked row's short `ListRow::name` through `{row}`, and non-destructive confirmations can use `Confirmation::setting` to respect a boolean plugin preference.

- Host VCS features now use the version-control capability; Agent Watch also pins Jj follow baselines through read-only CLI queries. Git-screen operations are grouped behind the Git backend.
- `[project] vcs` replaces `[external] vcs` (still accepted with a rename notice); the new setting wins when both are present. With Git disabled, colocated repositories use Jj only under `auto` or `jj`, as identified by the tree chip.

### Added
- **Project host API data.** Project view requests carry the screen and pushed selection; action contexts carry row values, marked rows and dialog answers. Plugins can declare static read-only mode and typed refresh targets. These fields require protocol 2, preserve legacy bytes when absent, and validate named refresh screens.
- **Project host API data.** Project view requests carry the screen and pushed selection; action contexts carry row values, marked rows and dialog answers. Plugins can declare static read-only mode and typed refresh targets. These fields require protocol 2, preserve legacy bytes when absent, and validate named refresh screens.
- **Project declaration checks.** The plugin registry bounds and validates project paths, markers, screen keys and choice prompts, with typed English/Japanese refusals. Project screen key contexts no longer collide with host context names. Standalone apps report unsupported project navigation; protocol refusals report the actual supported versions and handle manifest panics. The expanded SDK data types are non-exhaustive and list rows have field builders.

- **Git and jj project screens.** `p` now opens version-control screens supplied by the standard `git` and `jj` plugins (crate `konoma-vcs`) instead of the built-in hub, with the same frame, titles, footers and help. The screens are tabs drawn on the right of the top edge; `Tab` / `Shift-Tab` walk them, and each has a jump key (`p` changes, `b` branches, `w` worktrees; the log and the graph have none by default) that you rebind in `[keys.git]` / `[keys.jj]` as `goto_changes`, `goto_log`, `goto_graph`, `goto_branches`, `goto_worktrees`. `q` / `h` on a top-level screen return to where `p` was pressed (on a pushed screen such as a commit's detail, `q` returns to the screen below it, and on the Git detail `h` scrolls sideways), and `Esc` on a preview opened from a project returns to the project.
- The log and the branches screens show an empty row (`(no commits)`, `(no branches)`) instead of refusing to open; checkout and create on the branches screen stay there; a discard from a diff opened in the tree goes to the changes screen.
- While a write runs, the other action keys are hidden and do nothing, and quitting konoma asks first.
- The standalone program `konoma-vcs [directory]` opens the version-control project of a directory (the current one if omitted); it exits with 2 when the directory does not exist, is not a directory or holds no project (or the arguments are wrong), and with 1 when reading the directory fails, the project cannot be opened, or the terminal is unusable.
- Project input received during a view fetch is retained for the current screen and dispatched
  after its reply, including dialogs and navigation. Refreshes preserve row identities, queued
  actions recheck their guards, and screen-jump collisions only suppress keys in project screens.
- Project providers now open from `p`, with declared screen tabs, row actions and pushed screens.
  The host renders their lists, diffs, text and documents, supplies selection and prompt answers,
  runs one worker per project and refreshes only the action's declared targets. The shared write
  policy also respects a plugin's own read-only declaration.
- Static project marker discovery runs on a worker and keeps its results with each host tab.
  Project watch paths and ancestor marker changes trigger discovery again.
- Plugin navigation outcomes open files at a line, full-screen diffs, worktree roots and new tabs
  through the host's existing navigation paths.
- One host write policy checks plugin actions and the existing git/jj write executors, including
  checkout through Enter and writes resumed after dialogs. `[plugins.git] read_only = true` and
  `[plugins.jj] read_only = true` also cover the host's current version-control screens.
- **Project plugin API.** Plugins can declare detection markers, screens and row kinds, a chip, watch paths and a static-only version-control capability flag. Actions gain typed project contexts and confirmation, text and list prompts; list rows gain an independent multi-selection mark. Project input and five navigation outcomes use protocol 2, while ordinary file plugins retain protocol 1 support. Host project screens and the write guard follow in a later change.
- **Plugin update status.** Startup checks the public crates.io sparse index at most once per day and reports compatible updates separately from versions requiring a newer konoma. `konoma plugin list` also lists standard plugins and queries their current update status with a bounded timeout, without changing the saved startup check time. It reports unavailable or disabled checks; `[external] update_check = false` disables both startup and list queries.
- **Extensible SDK validation errors.** The registry error and manifest reason enums are non-exhaustive, allowing new rejection reasons without breaking callers' matches.
- **Plugins that are programs of their own.** `[plugins.<id>] command = "my-viewer"` (with optional `args`) registers a program
  that speaks konoma's plugin protocol over a pipe, and `konoma --plugin PATH` loads one for a single run (repeatable, for
  developing a plugin). konoma asks the program for its manifest once and keeps it in its cache directory (keyed by the
  program's real path and its `args`; a change of the program's size, mtime or inode makes it stale, and a script edited under
  an unchanged interpreter is corrected when the program next starts), so starting konoma does not run it; the program is started when a file it
  takes is opened, stopped when idle, started again after it is rebuilt (`r`), and stopped when konoma exits. A program that
  is missing, does not start, does not answer in 5 seconds or whose id is taken is left out, and the start-up message says
  why. konoma starts the program as `<command> <args> --serve` (it adds `--serve` itself, last, so a program run through an
  interpreter works too; `args` are passed as written, and the program runs in a folder of its own, so name files by absolute path). It is a user's plugin: it reads only the tab's folder, the shown file's folder and `read_dirs`. `konoma --plugins`
  lists these programs and their commands.
- **Plugins.** The viewers are now standard plugins built into konoma: `markdown`, `mermaid`, `math` (formulas inside Markdown),
  `svg`, `image`, `csv` (CSV and TSV), `spreadsheet`, `document` (Word), `presentation`, `archive`, `code`, `video` and `pdf`.
  What you see does not change. `konoma --plugins` lists which plugin shows which files (your `[[preview.rules]]` first,
  then the standard plugins), and `[plugins.<id>] enabled = false` switches one off: its files go on to plain text if they
  read as text, otherwise to `[can not preview]`. An unknown id in `[plugins.*]` is reported at startup. A plugin's own
  settings live in its table and replace the matching `[ui]` keys, which are still read when the plugin table does not set
  the value: `[plugins.csv] rainbow` (and `[plugins.spreadsheet] rainbow`), `[plugins.code] syntax_highlight`,
  `[plugins.svg] max_px`, `[plugins.mermaid] mode` / `theme` / `curve` / `routing` / `rows`, `[plugins.math] mode` / `color`.
  A value of another type than the plugin declares (`[plugins.csv] rainbow = "yes"`) is named at startup and the plugin's
  default is used.
- **A plugin's own actions are part of konoma's key system.** What a plugin declares (`Manifest::actions`: a key, a short label, a
  help text, a footer priority, whether it writes) now gets its key, its `w:width`-style entry in the footer, a section of the
  `?` help under the plugin's name and a place in the `Space` menu, with no code of the plugin's own. Whether an action works
  now is the open session's word (`Session::enabled`), asked once when the session comes back from a job and used by the key
  handler, the footer, the help and the menu alike, so a hint is shown only while its key acts. The action runs on the worker
  and `Outcome::Redraw` asks for the view again. `[keys.<plugin id>]` rebinds an action's key (`W = "width"`) or takes it away
  (`w = "noop"`). A plugin cannot take a key of the host's layers: the action is registered without the key, stays in the
  `Space` menu, and the startup message says so. A plugin built for another plugin API version is switched off with a message.
  `[plugins.<id>] read_only = true` stops the actions a plugin declares as writing (the standard plugins declare no actions yet,
  so it does not touch them). The plugin API gained `Manifest::shows` (what the main
  view shows, so a text-only plugin can use `s`), `Act::context`, function keys `F1` to `F12`, `&str` where a translated text is
  expected, and test helpers (`view_table`, `view_document`, `view_image`, `open_bytes`, `check_hints`).
  The host draws a plugin by what it declares (`Manifest::shows`, `converts`, `file_text`, `unavailable`) and by the type of view
  it returns, not by its id, so another plugin can stand in for a standard one (a text view a plugin makes is read in windows
  like a file; what the host shows when a plugin cannot show a file is the plugin's own `Manifest::unavailable`); how to add a
  plugin of your own is described in the "Write a plugin" guide. Only the standard `mermaid` and `math` plugins' own SVG is trusted: any other
  plugin's SVG is drawn by the supervised child process, and an SVG that names no directory reads no file. `[plugins.math] color`
  is checked inside the `math` plugin as well. A plugin that reads heavily (one that names a work group) is read again only when
  its file changed (its modification time, size, inode or change time), or when an event names the file itself and the file was
  modified within 2 seconds of when it was last read (see *Reading again* below). A plugin that assigns files but declares no `shows` is
  named at startup (and by `testing::check_manifest`), and a view of a type it did not declare is explained on screen. The
  side-by-side image diff and follow's handling of videos go by what a plugin declares and the file's format, so they work for
  a plugin that stands in for a standard one too. `R` cycles any representations a plugin declares, whatever they are called;
  only a document whose two representations are `rendered` and `source` gets the host's own source view.
- **`O` lists the pages** of a PDF, a workbook and a presentation with two or more pages ("Page n", the sheet names, "Slide n: title"; the current page is marked and selected), and `Enter` goes to the chosen one. On a Markdown or Word document `O` is still the heading outline; on a one-page file it does nothing (and the hint is not shown).
- **`konoma <file>`** opens the file's folder as the tree with the file selected and previewed at once (`q` goes back to the
  tree, as for any preview). With saved tabs (`restore_tabs`) the tabs come back first and the file opens in the tab that is on
  screen. A pipe or a device is refused as before.
- **The startup message tells you about old setting names**, once: a `[ui]` setting that moved into `[plugins.<id>]`
  (`md_*`, `mermaid*`, `math`, `math_color`, `csv_rainbow`, `syntax_highlight`, `svg_max_px`) is still read, and the footer says
  `config: [ui] md_alerts is an old name — write [plugins.markdown] alerts instead` until you move it. A key a plugin does not
  have (`[plugins.markdown] foo = 1`) is reported and ignored. What is wrong comes first on the footer and the hints last; what
  does not fit the terminal width is counted as `(+n more)` instead of being cut off.
- **`o` opens the file in another app** (the `open` verb; `e` edits). In the tree, in every preview and diff, and on a row of the
  changes list: an Office file goes to the Office apps (Microsoft's, then LibreOffice, then the OS default, the same chain `e`
  already used for Office files), anything else to the OS default (`open` / `xdg-open`). It runs on a worker, so the screen
  never waits. `[external] office_apps` and `[external] open_links` stop it (the hint disappears with them); `[editor] ext` is
  `e`'s and does not reach `o`. A directory is not opened. Action name: `open_external`.
- **The project's screen and tool from everywhere**: `p` (the Git / jj hub) and `!` (lazygit / lazyjj, `[git] tool` / `[jj] tool`)
  now work in the tree and in every kind of preview and diff, not only in the hub. Outside a repository, with
  `[external] git_tool = false` for `!`, they are not offered and say why.
- **`Tab` / `Shift-Tab` walk the version-control screens**: changes, log, graph, branches, worktrees (jj has no worktree screen,
  so its cycle skips it), listed in the footer and the `?` help. `b` and `w` still go straight there. Action names:
  `git_screen_next`, `git_screen_prev`.
- **`/` filters the changes list, the log and the graph** by the text each row shows (case-insensitive), the way it already filtered
  the branch and worktree lists, with the same input line in the footer, `Enter` to keep the query and `Esc` to drop it (a second
  `Esc` leaves the screen). All five lists now share one filter, so a pasted text also reaches the worktree list's query.
  **The outline / page list, the tab list and the bookmark list filter the same way** (the query shows in the title and starts
  empty each time the list opens; in the bookmark list the letters are text while you type, and a hidden row cannot be deleted
  or edited). Action name: `list_filter_start`.
- **`n` / `N` step through the changes when nothing is being searched**: in a code or text preview to the next / previous block of
  the git change gutter, in a rendered document to the next / previous changed block, in a diff to the next / previous change
  block of the file (`diff_next_change`, `diff_prev_change`; moving between changed files is on `Ctrl-n` / `Ctrl-p` now). While a
  search is active they step through its matches as before. The footer offers `n/N:change` only when the file has a change.
- **`r` reads again everywhere** (it was the tree's only): a preview, a diff, and the changes list, the log, the graph, the branch
  and worktree lists.
- **`e` works in a diff and on the changes list**: in a diff it opens the editor at the line of the change block on screen (the
  block `n` / `N` last landed on), on the changes list at the file of the row. **`Ctrl-t` on a row of the changes list** opens
  that file in a new tab.
- **Line wrapping can be switched while running**: `,` then `w` in a text or document preview (action `toggle_wrap`).
- **Canvas views for plugin authors (free drawing).** A plugin that needs more than konoma's display types (a chart, a game, a form)
  can answer `View::Canvas(CanvasView)`: a grid of styled cells plus picture placements, as plain data that konoma copies to the
  screen (a plugin never draws into konoma's own buffer, so it works the same as a child process later). The size is the real one
  (`ViewReq::cols` / `rows` / `cell_px`, asked again after a resize) and the terminal's colour depth is in `TermCaps::colors`
  (konoma does not convert colours). A new key context `canvas`: konoma keeps the global keys, `q`, `Esc`, the menus (`Space`,
  `,`), `e` `o` `p` `!`, `R` `J` `K` `O` and the keys every file preview shares (`y` `Y` `m` `'` `r` `Ctrl-n` `Ctrl-p`, and `Ctrl-t`, which is only reserved: it does nothing in a canvas);
  everything else is the plugin's, through the actions it declares (they show in the footer, the `?` help and the `Space` menu
  like any plugin action). A canvas can ask for text input (`CanvasView::text_input`): every key but `Esc` then goes to the new
  `Session::key`, and `Esc` always leaves. It can ask to be drawn again (`redraw_after`, 33 ms to 24 h, only while it is fully
  visible) and place pictures over the cells (`CanvasImage`: raw pixels, encoded images, SVG in the supervised child process,
  files, animations; the plugin's `id` is the picture's identity, so a redraw that only moves it sends nothing and `None` means
  unchanged), decoded on the worker with memory and count limits. `CanvasView::check` is the one contract of "plain data is safe",
  and a canvas that fails it is refused with a message. The new crate `konoma-plugin-ratatui` converts a ratatui `Buffer`
  into a canvas, so a plugin can draw with ratatui widgets (`examples/clock.rs` is a complete plugin). None of the standard plugins draws a canvas, and what they show does not change, with one
  exception: the text mermaid diagram (`[ui] mermaid = "text"`, and `R` on a `.mmd` file) is laid out at the preview's real
  width again, as it was in v0.31.0, instead of a fixed 80 columns (it is laid out again at the new width when the window is
  resized).
- **How a canvas and the plugin API behave around it (details for plugin authors).**
  - *Reading again.* A plugin that keeps a state of its own (a canvas) or reads heavily (a work group) is opened again only when
    its file's stamp (modification time, size, inode, change time) changed, so an event for `.git`, another file or an unknown
    cause no longer throws a canvas's state away. An FS event that names the shown file itself reads it again too when the stamp
    cannot be trusted yet -- the file was modified within 2 seconds of the moment the stamp was taken (git's "racily clean" rule: a
    file system with coarse time cannot hide a rewrite made in the same tick). A late second event for a save that was already
    read finds an old modification time and an equal stamp, and does not read a large workbook again. `r` reads a **canvas** file again even when nothing changed (it is you
    asking); every other plugin keeps the rule above, so `r` on an unchanged workbook reads nothing.
  - *`Manifest::sized`.* A plugin whose view depends on the width (a text diagram) says so and is asked again after a resize;
    the answer comes through the worker and is drawn without another key.
  - *Texts.* What a plugin says to the interface at run time (a failure's message and detail, a flash, a representation or page
    name, a table's frame title) and the texts of its declarations that are shown (its name, an action's label and help, a
    setting's help, a verb label) is cut at 512 characters and has its control characters (a newline and a tab stay) and the
    kitty placeholder character U+10EEEE removed; a `Tr` keeps at most 16 other languages, a layout at most 64 representations
    and 100,000 pages (a bigger count is read as that).
  - *Declarations.* A manifest whose plugin id, action id, setting name, screen name, the screen an action names or work group is
    not 1 to 64 characters of `[a-z0-9._-]`, or that declares more than 256 actions, 256 settings, 1,024 binds or 64 screens, is
    refused when it is registered (the plugin does not run) and named in the startup message; the version string is cut at 64
    characters and loses control characters.
  - *Pictures.* `ImageData::File` is opened by one door for a canvas and for `View::Image`: a regular file only (checked before
    and after opening, never a pipe or a device), opened without blocking, a relative path read from the folder of the file being
    previewed. One picture id is placed at one size on a canvas (`CanvasIssue::ImageSizeMismatch`), and an animation that alone
    costs more than one answer may do (over 32 SVG or file frames, which are decoded one by one; over 64 MiB of input) is
    refused as too large, while ready `Rgba` frames are not counted, so a 100-frame animation of them runs (an `Encoded` frame is a decode like a file's,
    however few bytes it is). At most four screens' worth of picture area (the sum of the placements, overlapping ones too) is
    encoded per canvas; the placements past it, in the plugin's order, keep their cells. A picture placed several times on a canvas
    taller than the area (each clipped differently) gets an encoding per placement. Leaving konoma (a quit, a
    signal, a panic) deletes the canvas pictures from a kitty terminal, without landing inside a frame being written.
  - *API.* `testing::send_keys` returns a `KeyRun` and goes on after a failed key; `Key`, `CanvasCell`, `Outcome`, `ImageData`
    and `Style` are `#[non_exhaustive]`, so a plugin matches them with a `_` arm.
- **A demo plugin that is a program of its own.** `crates/konoma-demo-clock` (not published) shows `*.konoma-demo` files as a canvas drawn with ratatui widgets (a clock with a gauge, a picture and a line editor): `cargo build -p konoma-demo-clock`, then `konoma --plugin target/debug/konoma-demo-clock samples/demo.konoma-demo`. It replaces the temporary `demo-canvas` build feature and its `KONOMA_CANVAS_TRACE` log, which are gone.

### Changed
- The old per-screen key tables (`[keys."git.changes"]`, `[keys."jj.log"]`, `[keys.git_log]`, ...) are still read: the plugin operations written there (`git_stage`, `git_open_branches`, ...) move to `[keys.git]` / `[keys.jj]` with a rename notice, while host actions written there (`git_close`, `git_launch_tool`, `refresh`, `noop` on a key several screens share) stay in the table and act on that screen only. A few old hub names are also routed when bound in another table such as `[keys.tree]` (no rename notice): `git_open_log`, `git_open_graph`, `git_open_branches`, `git_open_worktrees`, `git_worktree_diff`, `git_commit`, `git_stage_all`, `git_unstage_all`, `jj_sync`, `git_graph_toggle_all`, `branch_create` and `worktree_create` open the project like `p` and run the operation when the repository's plugin has it (on a project screen they run the open project's operation), and `worktree_close` opens the project like `p`. The other old names, which needed a row or a list of the old screens (`git_stage`, `git_open_detail`, `branch_checkout`, ...), do nothing outside a project screen.
- The Git and jj settings moved into the plugin tables: `[plugins.jj] confirm_sync` (was `[ui] confirm_jj_sync`), `commit_meta_align`, `graph_max_branches` and `graph_base_branches` (were in `[ui]`) in `[plugins.git]` / `[plugins.jj]`, and `[plugins.git] worktree_dir` (was `[git] worktree_dir`). The old names are still read and the new name wins; a notice names the rename. `[plugins.git] read_only = true` makes the git screens read-only and `[plugins.jj] read_only = true` the jj screens. `[plugins.git]` / `[plugins.jj] path_style` is not a rename: it overrides `[ui] path_style` for the project screens (falling back to it), and no notice is shown for it.
- jj bookmarks are read-only (only copying a name); jj `w` and git `R` do nothing on these screens; `y` with nothing to copy does nothing.
- Internal: the git/jj reading core (`konoma-vcs-core`) no longer depends on ratatui; it describes graph colors with its own small types and the host converts them when drawing. No user-visible change.
- **Default keys are rearranged by layer** (the key redesign; every key can be put back in `[keys]`, and each operation keeps its
  name). The ones that moved: the Git hub is `p` in the tree (it was `o`); the heading outline is `O` (it was `o`); `t` opens the
  new tab right of the current one (it was `I`; appending at the end, `tab_new`, and `I` have no default key); the diff switches
  the changed file with `Ctrl-n` / `Ctrl-p` (it was `n` / `N`, which step through the change blocks of the file now); an image's `0` is gone (`=` resets the
  fit); in the tree's range selection `q` cancels the selection like `Esc` (it quit the app; `Q` still quits); in a jj changes
  screen `s` syncs (it was `R`, and git's `s` still stages); the branch list's `y` opens a menu whose item copies the
  branch name; `Space` is no longer the key that toggles a checkbox or `<details>` (`Enter` does, as it already did) or pages
  down under `ui.keys = "less"` (`f` does); the branch and worktree lists create with `c` (it was `n`, the next match);
  the graph's base is cleared by `x` only (`0` is the line start); the graph's branch panel shows the current branch only
  with `c` (it was `n`) and applies with `l`; in every list of the Git screens `l` opens (what `Enter` does) and `h` goes
  back, and so it is in the outline / page list and the tab list (the bookmark list keeps `h` and `l` as bookmark names, like
  every other letter). The tree's `s` (sort menu) and `p` (path style), the diff's `f` (the follow scope) and the hub's `g` / `l` (graph, log)
  have no default key: the first three are in the `,` menu and the log and the graph are reached with `Tab`, and `[keys]`
  can still bind them (`open_sort_menu`, `cycle_path_style`, `toggle_follow_diff_scope`, `git_open_graph`, `git_open_log`).
  The footer and the `?` help show the new keys by themselves, as they are set.
- **Three menus, each with the content of where you are.** `,` opens the sort and display options (the tree: name / size /
  modified / extension, reverse, folders first, path style, hidden files; a text or document preview: path style and line
  wrapping; a table or image: path style; a diff: the follow scope and path style), replacing the tree's `s` and the previews'
  `p`. `Space` outside the tree opens a menu of every operation that acts on that screen, each under its own key where it has a
  single one and a letter otherwise, so an operation whose key was moved or lost is still one keystroke away; in the tree it is
  still the file menu. `y` opens the copy menu of the screen (paths, a table's cell / row / column, a commit's fields, a branch
  name). A chord in `[keys.<context>]` (`"y x"`, `", x"`, `"space x"`) changes the menu of that context only; the old
  `[keys.global]` spelling still reaches them all, and `[keys.sort]` is read as the tree's `,` menu. The `Space` menu lists its
  operations in the order of the screen's footer (the ones used most first, then the rest in the help's order) and calls them by the
  footer's short labels. The old sort overlay is gone: `open_sort_menu` opens the `,` menu of the screen you are on, which closes
  after one choice (the overlay stayed open for reverse and folders-first). The bookmark list deletes
  with `Space` `d` (`Ctrl-d` is the half page), and the graph's branch panel toggles a branch with `x` (`Space` is the menu).
- **`R` is the operation `cycle_representation`** (it was `toggle_markdown_raw`): it cycles whatever the preview can be shown as — a
  Markdown document's rendering and its source, a presentation's pictures and its text, a diff's presentations, and the representations a plugin declares when it declares two or more (the standard tables have one, so `R` is not offered there). `toggle_markdown_raw`
  is still read in `[keys]` and does the same; the startup message says to write the new name.
- **The `Space` menu names a pair of operations by direction.** Where the footer has room for only `[ ]:tab`, the menu says
  `previous tab` / `next tab` / `tab list`, `previous page` / `next page` (`sheet`, `slide`), `next changed file`, `zoom in` /
  `zoom out`, `stage the file` / `stage all` and so on; no two items of a menu read the same any more. The footer's short labels are unchanged.
- **The `?` help names only what works now.** The copy section lists `y c` (copy the code block) only while a code block is focused,
  the titles of the log and graph screens no longer carry the `l` / `g` keys they do not have, and the descriptions of `/ n N`, `o`
  and the `Tab` screen cycle were shortened so they are not cut off at the popup's width.
- **Key tables are per context, not per screen.** `[keys.<context>]` is keyed by what you are looking at: `text` (source and
  plain text) and `document` (rendered Markdown, Word, slides, a mermaid diagram) are separate, and the version-control screens
  exist per backend (`"git.changes"` / `"jj.changes"`, quoted because of the dot). A key is looked up in the context's own table,
  then the keys shared by that kind of view, then `j`/`k`, then `global`. The old names (`preview_text`, `preview_text_visual`,
  `preview_image`, `preview_table`, `preview_git_diff`, `git_changes` ...) are still read and apply to every context they now
  cover; if both are written the new name wins. At startup the notice says *which* old name to rename to what, and shows the
  first conflicting or ignored key setting instead of only a count.
- **`[[preview.rules]]` now adds to the defaults instead of replacing them.** Which plugin shows a file is settled by
  one rule order: your `[[preview.rules]]` first (top to bottom), then the standard plugins, then plain text, then
  `[can not preview]`. With no rules of your own every file is decided exactly as before. If your config wrote
  `[[preview.rules]]`, the files you did not name used to fall to plain text and now keep their standard viewer; to
  keep the old effect for one kind, switch the standard plugin off with `[plugins.<id>] enabled = false`.
  `builtin = "tsv"` reads as the CSV viewer with a tab separator, and `builtin = "document"` as Word or presentation
  by extension.
- **Plugin checks follow the host's manifest rules.** The checker rejects invalid ids, declarations and globs,
  and reports a failed hints check when the view connection breaks or sends an unexpected reply.
- **Linked plugins keep SVG rendering independent of their startup code.** Internal drawing processes start before
  plugin factories, so a factory's stdout cannot corrupt their replies. Chained replacements resolve in either call order.
- **Relative Cargo paths work for plugin installation and updates.** A relative `CARGO` value or `PATH` entry is
  resolved before Cargo runs in the generated build directory.
- **Plugin builds stop when konoma is killed.** A separate watcher stops Cargo and its process group even after
  SIGKILL or an out-of-memory kill, on both macOS and Linux. Metadata queries and new-build checks use the same supervision.
- **Plugin commands follow the configured language.** Confirmation prompts, permissions, lists, cleanup messages and
  failure explanations use `ui.lang`, including the build watcher. Command usage stays English like the main help;
  Cargo output and underlying system diagnostics retain their original text.
- **External preview commands leave no background helpers.** A command that captures output stops its entire process
  group when it finishes, including successful exits, so helpers do not remain between previews. It also stops when
  either stdout or stderr exceeds the output limit. Running captures are also stopped when konoma exits, including
  terminal hangup and SIGTERM; no new capture is started once exit cleanup begins.
- A PDF's page count reaches the viewer as soon as the file is opened, before page 1 is drawn, so `J` / `K` work from the
  first frame.
- **The repository is now a Cargo workspace.** The parts that do not depend on the application moved into library crates
  under `crates/`: `konoma-svg` (SVG drawing and fonts), `konoma-mermaid-core`, `konoma-math-core`, `konoma-media-core`
  (PDF and video), `konoma-office-core`, `konoma-vcs-core` (git and jj), `konoma-markdown-core` (the Markdown block model)
  and `konoma-code-core` (syntax coloring), on top of `konoma-base`, plus `konoma-plugin` (the plugin API) and the plugin
  crates `konoma-table`, `konoma-media`, `konoma-code`, `konoma-mermaid`, `konoma-math` and `konoma-office`, and
  `konoma-widgets` (display parts for ratatui: the Markdown document renderer, windowed file reading, kitty graphics
  transmit, image layout, diff rows and icon glyphs) and `konoma-test-support` for tests. The `konoma` binary behaves as before. They are not published to crates.io yet. To check
  from source, use `cargo test --workspace` (a plain `cargo test` only covers the `konoma` package).

### Security
- Updated `calamine` to 0.38 (RUSTSEC-2026-0436: malformed compound files could panic or cause unbounded allocation in its CFB reader). The XLS preview already checked the original CFB with its own guarded reader and passed only a newly built container holding the checked workbook bytes to `calamine`; the original malformed container did not reach that reader. Those checks remain. The formula and text budgets now follow 0.38's BIFF5 string literals and ODS text, including displayed error text, tabs and line breaks; malformed XLSB defined-name records are checked before `calamine` opens them.

### Removed

- The built-in Git/jj hub (its screens, controllers and state) is gone; the plugin screens above replace it. The old per-screen key tables and the old action names are still read (see Changed).

### Plugin SDK

Source breaks (a plugin that builds or matches these must change; none of the types is `#[non_exhaustive]`):
- Struct literals and exhaustive field patterns. No feature: `ListView.heading` (`Option<ListHeading>`), `DiffView.title` (`Option<Line>`). `proc`: `WDiffView.title`, and `WView::ListDecorated.heading` (`Option<WListHeading>`). `app`: `app::Display.combined_status`, `app::AppActs.jumps`. `app` + `test-hooks`: `app::LaunchCx.gui_published`. Add the new fields (or `..Default::default()` where the type has one).
- `app`: `app::AppError` gained the variants `NoDirectory`, `NotADirectory`, `NoProject`, `ProjectDetection` and `ProjectOpen`; an exhaustive `match` on it needs arms for them.
- `app`: `Pictures::draw_document` takes two more arguments, `gutter: u16` and `focus: Option<DocPictureFocus>`.

Source-compatible additions (new fields on `#[non_exhaustive]` types, default trait methods, re-exports): `ListRow.counted`, `ProjectScreen.jump_hint` / `new_tab_hint`, `HintGroup.members`; with `proc`, the wire fields `WProjectScreen.jump_footer` / `jump_label` / `new_tab_footer` and `WListRow.counted`. `EventSource` gained the default methods `project_fenced` / `project_idle` (`app` + `test-hooks`). `canvas_pictures::overlay::OverlaySig` is now a re-export of the `konoma-widgets` type and `add` takes `impl Hash` (`pictures`).

New API, by gate:
- No feature: `ListHeading` (and `ListRow::counted`, `DiffView::title`, `ProjectScreen::jump_hint` / `new_tab_hint`).
- `proc`: `WListHeading`. `app` + `proc`: `cli_main_projects`.
- `config`: `MovedProjectSetting`, `MOVED_PROJECT_SETTINGS`, `OldNameReading`, and the readers `confirm_jj_sync`, `commit_meta_align`, `graph_base_branches`, `graph_max_branches`, `worktree_dir`.
- `host`: `FixedMenuLabel` / `fixed_menu_items`, `WriteVerdict` / `write_policy`, `JumpBinding` / `jump_op_id` / `jump_target` / `jump_key_of` / `bind_jumps`.
- `widgets` + `ratatui`: `PictureRequests`, `RenderedDocument::requests`, `visible_line_range`. `pictures` + `project-host`: `DocumentPictures::place_media_diff_picture` / `rebuild_media_svg`.
- `app`: the modules `app::project` (`prepare_projects`, `run_projects`, `run_project_with`, `ProjectServices`, `PreparedProjects`, `ProjectLaunchTarget`, `ProjectLoopCx`, `ProjectSettings`, `StandaloneSurface`, ...) and `app::diff_screen` (`DiffScreenState`, `FileDiffRequest`, `FileDiffData`, `DiffScreenAction`, ...); newly exported `DocPics`, `Laid` and the new `DocPictureFocus`.
- `project-host`: `host::project` (project detection, the project screens' actions, input, drawing, presentation, runtime and the diff / Markdown-diff / media-diff workers, in submodules; main types `ProjectHost`, `ProjectDetection`, `ProjectPresentation`, `ProjectDrawValues`, `ProjectRuntime`, `MdDiffWorker`, `MediaDiffWorker`) and `host::file_preview` (`FilePreviewSource`, `FilePreviewPlan`, `resolve_file_preview`).
- `test-hooks` adds test-only probes (`*_for_test` functions, `test_hooks` / `media_test_hooks` / `test_facts` modules, `TestCanvas`); they are not part of the supported API.

### Fixed
- A dialog or popup (the input and confirm dialogs, the batch rename preview, the tab list, the bookmark list, the outline, the file info, the table cell popup and the `?` help) drawn over a wide character (CJK) that its left edge cut in two showed half of that character where its left border should be, in a real terminal. The character is now blanked before the overlay is drawn.
- In a jj repository, a file moved into place with an old modification time was missed until some jj command took a new snapshot: after `mv a b` the tree showed `a` as deleted and no `b` at all (the same for `cp -p`, `tar x`, `rsync -t` and files restored from a backup). konoma decided whether a file was newer than the last snapshot from its modification time alone, which the writer can set back, and a directory moved with `mv dirA dirB` leaves every file inside with its old times. A path that is on disk but absent from the parent commit and from jj's own diff is now always shown as added, whatever its times; for a path the parent commit already tracks, konoma now reads the inode change time as well (which a rename, a write or a chmod sets) and uses the later of the two times.
- With `[ui] wrap` on, a preview drawn as one block of plain text (not the line-windowed text view) scrolled two rows past its end on `G` and left a blank gap under the last line: the scroll limit counted the frame's top and bottom border as rows of text. It now counts only the wrapped rows of the text at the width inside the frame.
- BIFF5 `.xls` text in multibyte code pages (including Japanese Shift-JIS) no longer acquires stray NUL or replacement characters. Formula string literals without a BIFF8 flags byte are read and charged to the formula budget correctly.
- `.xlsx` previews now combine escaped UTF-16 surrogate pairs into one character and replace an unpaired surrogate with U+FFFD, matching `calamine` 0.38. Workbooks whose main part is named somewhere other than `xl/workbook.xml` now open with the sheets, date system, styles and shared strings of the part selected by `_rels/.rels`.
- Whole-number RK cells in `.xlsb` with a date or duration format now have the date/time type in the cell detail. Their displayed value and date system are unchanged.
- ODS cells longer than the former 1 MiB text-repair limit now keep their tabs and soft line breaks too. `calamine` 0.38 preserves these itself, so the format pass no longer collects a second copy of string cells to repair them.
- The first keys typed after starting konoma were lost when the terminal did not answer the startup graphics query (a detached tmux, or a tmux pane without `allow-passthrough`, even inside Ghostty). The query ran on a helper thread inside `ratatui-image` that, after the 2 second timeout, stayed blocked reading stdin: it swallowed the next key, it could leave the main loop's own read waiting until the key after that (so a plugin redraw also stalled), and it later called `disable_raw_mode()` on its own. konoma now asks the terminal itself, on the main thread, with `poll(2)` and a hard deadline, using `ratatui-image`'s own query and reply parser, and reads exactly up to the final status report, so nothing is left reading stdin and keys typed after the reply (or typed while it was in flight) are kept.
- The reason a file could not be read (a Markdown file, or a diagram file drawn as text) was always shown in Japanese,
  whatever `[ui] lang` said (`[can not preview: 読み込み失敗] …`). It now follows the language setting.
- A picture that was drawn again sharper (an inline mermaid diagram or formula that grew past its first
  drawing, a GIF frame) could keep showing the encoding made from its old pixels: an encode that was already running
  when the new pixels landed cleared the "needs encoding again" mark when it finished. Which pixels stayed depended only
  on which thread finished first. An encode of replaced pixels is now shown but left marked, and the next pass encodes the
  current pixels.
- A `.mmd` / `.mermaid` file was read whole, however large. It is now refused above 1 MiB (the same limit as a Markdown file)
  and when it is not a regular file, with the reason shown.

## [0.31.2] - 2026-10-21

### Security
- Updated `rustls-webpki` to 0.103.16 (RUSTSEC-2026-0382: certificate verification could accept distrusted intermediates) and `webpki-roots` to 1.0.10 (RUSTSEC-2026-0381: the bundled roots trusted distrusted emSign intermediates). Both are used when konoma fetches remote Markdown images over HTTPS.
- Updated `rustls` to 0.23.46 (the TLS library used to fetch remote Markdown images over HTTPS; RUSTSEC-2026-0346 to 0349) and `zip` to 9 (RUSTSEC-2026-0367 to 0369; `calamine` moved to 0.37 because it pulls `zip`). konoma only reads archives and never extracts them, so the zip extraction advisories did not affect it. `zip` 9 decodes entry names as UTF-8 first, even without the UTF-8 flag (zip 8 used CP437), so the archive listing shows such names correctly instead of as mojibake. `calamine` 0.37 also reads the East Asian built-in date formats (27 to 36 and 50 to 58, the Japanese era formats among them) of `.xls` and `.xlsb` as dates: the grid looks the same, the cell detail now says date/time like it does for `.xlsx`. `zip` 9 also enforces an entry's declared size while reading, so a crafted package whose entries inflate past what they declare is now shown as a damaged file (`zip entry: File is larger than its declared uncompressed size`) instead of "too large"; konoma's own byte count stays as a second line of defence.
- Moved `quick-xml` (the XML reader of the Office previews) to 0.42, so konoma and `calamine` share one copy (`plist`, through the syntax highlighter, still pulls 0.41). quick-xml 0.42 refuses input that is not valid UTF-8, where 0.41 passed it through; a part with a stray byte (a single bad character in a cell, a run of text or a name) is still shown, with a replacement character in place of the byte, because every Office XML reader now goes through one lossy-UTF-8 adapter. Entity handling is unchanged: a DTD-defined entity is never expanded.

### Fixed
- A crafted compound file (`.xls`, or any Office file inside one) is refused before it can blow up memory: the `cfb` crate reads 128 FAT entries for every FAT sector the file lists before checking them and accepts the same sector listed again and again, so a file made of DIFAT sectors all naming one sector made its FAT ~127 times the file's size (an out-of-memory abort). konoma now walks the header and the DIFAT chain itself first (bounded by the file's length) and refuses a file listing more FAT sectors than it can hold, a sector twice, or one past its end; every compound file is opened through that one check, through a buffer (the crate read it 4 bytes at a time). The check refuses only what makes the FAT out of proportion to the file (an id twice, an id at or past the end, a DIFAT chain that loops or leaves the file); everything `cfb` itself accepts still opens, including a zero-padded DIFAT sector (the trailing zeros are stripped exactly when and in the order `cfb` strips them, so a forged header count cannot keep them as repeated references to sector 0) and ids after the first free slot of the header. The size limit of the `Workbook` stream of an `.xls` is unchanged (256 MiB); the container handed to `calamine` is built at its final size, so no extra copy is held while it opens.
- An `.xls` workbook with an embedded chart: the memory check before opening walked a sheet only up to the first end-of-stream record (the chart's), while `calamine` 0.37 skips the chart and reads on to the sheet's own end. A crafted file could hide a far-away cell or a huge declared size after the chart and get past the check; the check now walks the sheet exactly as `calamine` does. Cached values inside the chart no longer take part in the cell formats, and a 16-byte dimensions record (written by some producers) is accepted.
- An `.xls` workbook whose compound file holds more than one stream that looks like the workbook (or a malformed one): the memory check and `calamine` 0.37 each have their own rules for picking a stream out of a compound file (first directory entry by name wherever it sits, mini-stream walks, BOM-aware names, zero-padded short sectors), so a crafted file could show the check a harmless stream and `calamine` a hostile one. Instead of imitating those rules, konoma now reads the root `Workbook`/`Book` stream itself, runs the check on it, and hands `calamine` a fresh in-memory compound file holding only those bytes; `calamine` can no longer read anything that was not checked.
- In `.xls` and `.xlsb`, a later record for a cell with the General format now replaces an earlier record with a number format (the last record at a cell wins, as in the values). A sheet that follows a sheet whose embedded chart never closes is no longer refused, as `calamine` opens it; the work over such overlapping sheets is capped.
- A crafted `.xls` could make `calamine` 0.37 print gigabytes of formula text or spend minutes copying it (it turns every formula into a string while opening, with no limit: a 5-byte `PtgName` token can print a 765-byte name, and `PtgAttrSpace` inserts up to 255 spaces at the start of the text per 4-byte token, which is quadratic). konoma now works out, token by token and before `calamine` runs, how much text and how many byte moves each formula costs, and hands `calamine` a formula that prints nothing in place of one that is over a per-formula cap or over the workbook's budget (128 MiB of text, about 8.6 GB of byte moves; strings are counted at their worst case for any code page, 6 bytes per character; sheet-name prefixes of defined names, whatever the reference token, share a quarter of the text budget). The cell keeps its value; only its formula text in the cell detail is lost. Real workbooks are far under the budget and read exactly as before.
- In an `.xls`, a sheet is read with the BIFF version of the workbook globals' last `BOF`, and a version word of 0 or an unknown one is BIFF8, as `calamine` does (a sheet's own `BOF` was used before).
- An Office package whose part names are stored in a legacy code page (no UTF-8 flag) could not be read: the part was looked up by its decoded name but the archive looks up raw bytes. Parts of `.xlsx` and Word packages are now read by index.
- A formula's text result in an `.xlsx` (`t="str"`) is now decoded for Excel's `_xHHHH_` escapes (`CHAR(13)` is stored as `_x000D_`), as Excel and `calamine` do; it showed the escape as written.

### Changed
- Routine dependency updates with no visible change: `signal-hook` 0.4 (only its low-level pipe API changed, which konoma
  does not use), `tokio` 1.53.3, `libc` 0.2.191 and `ratex-katex-fonts` 0.1.15.

## [0.31.1] - 2026-10-14

### Fixed
- In a jj repository, pressing `Enter` on the bookmark list ran a git checkout, bypassing the read-only guard that refuses every
  other write. `Enter` now goes through the same guard as `l` and shows the usual "konoma only reads a jj repository" notice;
  git repositories still check out on `Enter`.
- Returning to a tab that showed page 3 of a PDF drew page 1 under a "3/3" page indicator whenever the tab's picture
  was no longer kept (for example after the other tab showed an image). The tab now loads the page it was on (or the last
  page, if the file was rewritten to fewer pages meanwhile).
- An untrusted SVG (for example the old side of an image diff) whose pixels were dropped by the picture-memory budget was
  redrawn in konoma's own process when it came back on screen, outside the guarded child process that draws every SVG from
  a file. Each kept SVG now remembers whether konoma made it (mermaid, math) or it came from a file or git object, and every
  redraw (rebuild after eviction, sharper redraw, zoom) uses the child process for the latter.

### Changed
- PDF pages are drawn with `hayro` 0.8 (and `hayro-syntax` 0.8 for the page count; the two move together). Pages look the
  same; a picture embedded in a page is resampled slightly differently, which is not visible at normal size. Drawing a page
  is faster.

## [0.31.0] - 2026-10-12

### Added
- **PowerPoint / OpenDocument presentation preview**: `.pptx`/`.pptm`/`.ppsx`/`.ppsm`/`.potx`/`.potm`/`.odp`/`.otp` open
  as **pictures of the slides**, drawn by konoma itself (no PowerPoint or LibreOffice needed): its own DrawingML / ODF to SVG
  renderer, drawn by the same supervised drawing process as any untrusted SVG. Shapes (all preset shapes, freeform
  geometry), text (font substitution, bullets, autofit, vertical text), pictures including EMF / WMF, solid / gradient /
  pattern / picture fills, shadows, glow and reflection, groups, connectors, tables, charts (bar, line, pie, area,
  scatter, radar, bubble ...; 3-D charts with depth, without perspective), SmartArt (from the drawing PowerPoint saves), backgrounds,
  layouts and masters. Each slide sits under its heading line (`## Slide 3: Title`, hidden slides marked `(hidden)`) with
  the speaker notes as a quote under it. `J` / `K` (`page_next` / `page_prev`) jump to the next / previous slide and the
  status line shows `slide 3/12`; the footer and `?` help offer `J/K:slide` only where it acts. `R` switches between the
  pictures and the **text view** (the slides as Markdown: title first, then text, bullets, tables, pictures, equations and
  `[chart: title]` markers in reading order — by position on the slide, a two-column slide column by column), keeping the
  current slide; on a half-block terminal (no kitty / iTerm2 / sixel graphics) the text view is the default and `R` shows
  the pictures anyway. A deck has no "converted Markdown" source view any more (a Word document's `R` still shows it).
  `e` opens a deck in PowerPoint / LibreOffice / the OS default. The default `document` rule matches these extensions.
  Known limits: Office fonts are substituted (Calibri, Yu Gothic ... by faces that exist on macOS / Linux), so line
  breaks can differ from PowerPoint (installing the free Carlito / Caladea, metric-compatible with Calibri / Cambria, fixes
  the common case; konoma uses them when present); 3-D charts have depth but no perspective and 3-D shape effects are not drawn; SmartArt is drawn only from
  its saved drawing part (a deck saved by PowerPoint 2007, which does not store that drawing, shows the SmartArt text in the
  text view only); LibreOffice's `svm` metafile and EMF+-only pictures are not drawn; the old binary `.ppt` is not
  previewed. A slide too heavy to draw within the drawing process's time and memory budgets (huge freeform geometry,
  thousands of effects) is drawn smaller on a big terminal; effects or shapes past the budget are left out, and the
  preview's title then says `truncated`; a very large deck keeps every slide's heading and picture but may leave out
  the text of the later slides in the text view. Compared against LibreOffice's renderings of PowerPoint- and LibreOffice-made decks, not against PowerPoint itself.
- **Word / OpenDocument preview**: `.docx`/`.docm`/`.dotx`/`.dotm`/`.odt`/`.ott` are converted to Markdown by konoma
  itself (no external tool) and drawn by the Markdown renderer, so `o`, `Tab`, `/` and math all work. Headings, bold /
  italic / strikethrough, bullets and numbering exactly as the document shows them (`(a)`, `ア`, `①`, `第1条` ...),
  tables (a merged cell shows its value in the top-left cell), pictures, footnotes / endnotes, links (external URLs
  and to headings in the document), text boxes, and the saved text of fields such as a table of contents. Tracked
  changes show the final text; comments and headers / footers are not shown. Equations (Word's OMML, ODF's MathML)
  are converted to LaTeX and drawn as math (one that cannot be converted stays as text). `R` shows the converted
  Markdown, selectable with `v`/`V` and copyable with `y` (handy for handing a document to an AI). The file is never
  written, so checkbox toggling is off. Password-protected, damaged or too-large files say why they cannot be shown;
  a conversion cut at its limits (1,000,000 bytes / 5,000 lines of Markdown, 300 pictures, 16 MiB per picture, 96 MiB
  of pictures, 20,000 table cells) says so in the title. Superscript and subscript, characters of Symbol / Wingdings /
  Webdings fonts (check boxes, ticks, bullets, Greek letters), legacy form fields (check box, drop-down, text) and ruby
  readings (after their base, `漢字（かんじ）`) are shown; charts, SmartArt and embedded documents leave a placeholder
  such as `[chart: Sales]`; a formula that cannot be drawn keeps its structure as text (`(1)/(x^2)`, `√(x)`). New `builtin = "document"` and a default rule for the six
  extensions. The old binary `.doc` is not previewed (`e` opens it). Known limit: inside a table cell, `*`, `` ` ``
  and `~~` that appear two or more times are replaced by look-alike characters. Checked against LibreOffice-made
  files, not yet against files made by Microsoft Word.
- **Spreadsheet preview**: `.xlsx`/`.xlsm`/`.xltx`/`.xltm`/`.xlsb`/`.xls`/`.ods` open in the table view, read by konoma
  itself (pure Rust, no external tool). Cells are shown the way Excel shows them (thousands separators, percent,
  currency, dates, times, Japanese eras), with column letters and row numbers; the title carries the sheet name
  `(1/3)`, `+N hidden` and the cursor's address. `J`/`K` (`page_next`/`page_prev`) switch sheets; the `Enter`
  popup shows address, displayed text, raw value, type, formula and format; `/` search and `y` copy use the displayed
  text. Password-protected, oversized (file > 256 MiB) or corrupt files say why they cannot be shown. Formulas are
  not evaluated and macros never run. New `builtin = "spreadsheet"` and a default rule for the seven extensions.
  Merged cells show their value in the top-left cell only; the sheet is not saved in session restore.
  Rows and columns hidden in Excel (or by a filter) are still shown, hidden sheets are not; `J`/`K` put the cursor back
  at A1; `/` search covers the sheet on screen (at most 5,000 hits, and the footer reads `[1/5000+]` when it was cut).
  A sheet over the limits (100,000 rows, 4M cells, 128 MiB of text) shows its beginning, marked `(capped)`, instead
  of being refused: xlsx/xlsb are read as a stream and reading stops at the limit. Only the sheet on screen is kept
  in memory; `J`/`K` read the next sheet in the background. (ods/xls cannot be streamed, so a file too large to open
  safely is still refused, with the reason; so are files with more than 4,096 sheets, XML nested deeper than 256
  levels, and an `.xls` whose sheets share the same records.)
  xlsx files are read by konoma itself (one pass for values, formats and formulas), so Excel 365 error values such
  as `#SPILL!`, `#CALC!` or `#FIELD!` are shown in their cells instead of making the sheet unreadable, and long
  integer IDs keep every digit. Pivot tables show the totals Excel saved in the cells (they are not recalculated). An `.ods` formula is shown in
  Excel's notation (`SUM(B3:B4)` rather than `of:=SUM([.B3:.B4])`). The "too large" messages quote the limits that are
  actually enforced, and the title's `(capped)` / the empty table's `(empty)` are translated on a Japanese screen.
- **`e` on an Office document opens it in a GUI app** (docx/docm/dotx/dotm/doc/odt/ott, xlsx/xlsm/xltx/xltm/xlsb/xls/ods,
  pptx/pptm/ppsx/ppsm/potx/potm/ppt/odp/otp) instead of handing the zip to `$EDITOR`: Microsoft Office (macOS only), then
  LibreOffice, then the OS default (`open` / `xdg-open`). The launch runs off the UI thread and the footer says
  which app opened it. `[external] office_apps = false` opens nothing (and the footer no longer offers `e` there); an explicit `[editor.ext]` entry wins.

### Changed
- **One action for "next / previous page"**: `page_next` / `page_prev` now turn a PDF's page, a spreadsheet's sheet and
  an image/PDF diff's PDF page (and, with the presentation preview above, a slide; what they turn depends on the
  preview on screen). The old action names
  (`pdf_next_page`, `pdf_prev_page`, `sheet_next`, `sheet_prev`, `media_diff_page_next`, `media_diff_page_prev`) still
  work in `[keys]` as aliases, and no default key changes (`J`/`K`, `PageDown`/`PageUp` on an image).
- **A table is now spaced like any other block**: a blank row separates a table from the block before it and from the block after it
  (GFM and HTML tables, also inside quotes, lists, alerts and `<details>`, and in Word / OpenDocument conversions). Until now a
  table owed no gap, so its top border sat directly under the previous paragraph, list or code block and the next paragraph,
  heading or list sat directly under its bottom border. The row above the table changes too, not only the one below.
- **Math in table cells, headings, emphasis and quotes is drawn**: `$…$` inside a table cell (GFM or HTML), a heading,
  a bold / italic / strikethrough run, or a quote, alert or open `<details>` body was left as literal LaTeX; it is now
  placed in the running text at inline size like other inline math. A heading's anchor and outline entry still read the
  `$…$` source, so `[x](#slug)` links do not change. Math inside a link label or an image's alt text stays literal.
- The busy indicator names what is being read ("loading document" / "loading spreadsheet" instead of "loading media").
- In Markdown, `\<` is a literal `<` and never the start of an HTML tag.
- An SVG's `<image href>` is checked like an embedded SVG (see Fixed) and reads only regular files of at most
  64 MiB; an SVG downloaded for a remote Markdown image, and an SVG embedded in a Word document, reads no local file at all.
- Pictures in a Word / OpenDocument file get the same protection as Markdown pictures: a still image is kept at 4096 px on
  its long side, an animated GIF has the GIF limits, an embedded SVG is drawn by the supervised child process, and a
  picture that cannot be shown says why in place of the picture. They count against the 512 MiB picture cache like any other
  picture: the least recently shown ones are dropped and decoded again (through the same checks) from the bytes the open document
  keeps when they scroll back into view, without the page moving; the bytes are freed when the document is closed.
- A SVG picture in a Word / OpenDocument file is no longer refused as "too large" for a big declared size (only raster pictures are
  refused from their header); like an SVG file, it is guarded by the drawing process.
- Ctrl-C while `e`'s editor or another program konoma started is running goes to that program; konoma keeps running.
- **SVG files are drawn by a supervised child process** (konoma's own binary, started with a hidden internal flag).
  A crafted SVG can no longer crash, hang or exhaust the memory of the preview: a drawing is stopped after 5 s or
  1 GiB and the picture is reported as not drawn, with the reason (nested too deeply / too large / too many
  elements / too much drawing work / took too long / needed too much memory / the renderer stopped / damaged).
  konoma's own mermaid and math SVGs are still drawn in-process. A few children are kept for the next picture, so a
  README with fifty badges draws as fast as before; they stop after 8 s idle and when konoma exits. A child also counts its own memory and stops itself at the limit, so a drawing that allocates quickly cannot overshoot it, and one that answers out of turn or without reading its request is dropped instead of held.
- Sizing a Markdown picture that is an SVG now reads only the root element's width, height and viewBox, so the UI
  thread never parses the file (a 200 KB `<text>` used to freeze it for 16 s on a Mac with 1,000 fonts installed; the time grows with the number of fonts).

### Fixed
- **Mixed Latin and CJK labels were measured narrower than drawn on Linux with CJK fonts installed** (Mermaid boxes,
  slide text wrapping): konoma added each missing character's fallback width one by one, while the renderer draws the
  whole run in the first fallback face that covers it (Latin and digits included). With Noto CJK the labels came out
  about 5% wider than their boxes; macOS hid it because Hiragino's Latin widths are close. Text is now measured the
  way it is drawn.
- The tab bar and the status rows are drawn after the preview body, so the busy label (the sign that work is in
  progress) no longer lags the preview by one frame.
- **Private temp directories could be taken over** (command output `{out}`, PDF pages, video thumbnails): their names
  are predictable, an existing directory was used as found and symlinks were followed, so on a shared `/tmp` another
  user could read or redirect what konoma wrote there. A directory is now used only when konoma created it (an existing
  one must be the user's own, a real directory and private, else a fresh unpredictable name is taken), files are created
  with `O_EXCL`/`O_NOFOLLOW` and mode 0600, and the directories are removed on every way out (normal exit, a fatal
  panic, SIGTERM / SIGHUP / SIGINT), never through a symlink. Closing the terminal ends konoma cleanly.
- Follow (`F`) no longer jumps to an Office owner file (`~$report.docx`) that Word or Excel creates while a file is open.
- An SVG that references another SVG file through `<image href>` is now checked like an embedded one (nesting depth,
  size, svgz bombs, `use` bombs); a 1000-level nested file used to abort konoma.
- The render budget now counts every link of a chain of clip paths or masks (1,000 chained clip paths used to need
  4 GB).
- A full-screen SVG that cannot be drawn says why above its source instead of showing the XML with no explanation, and a
  Markdown SVG shows the reason in place of the picture (one reason message for every kind of picture).
- **A hostile image could crash, freeze or exhaust memory**: an SVG nested a few thousand levels deep overflowed the
  stack and aborted konoma; a GIF declaring a 65535×65535 screen allocated ~16 GB; filter-heavy SVGs (huge blurs,
  morphology, turbulence, stacked layers) kept a core busy for minutes or took several GB; `<image href="/dev/zero">`
  read without end; large still images were cached at full size with no total limit. SVGs now pass one guard before
  parsing (nesting depth, `<use>` expansion, size) and one after (filter work, live layers, embedded rasters), GIFs and
  still images are checked against their header before any pixel buffer is allocated, concurrent decodes share a
  memory budget, Markdown images are kept at most 4096 px on their long side, and decoded Markdown images and rendered
  formulas share a 512 MiB cache whose least recently used pixels are dropped and rebuilt on demand (positions do not
  move). A refused image now says why — too large (with the limits: 32,768 px a side, 150 megapixels, 512 MiB
  decoded), damaged, or an unsupported format — in the full-screen preview and in place of the picture in a Markdown
  document, instead of the "this terminal cannot show images" message. Decoding is measured honestly (a resize no
  longer needs 17 bytes a pixel on top of the decode, and the shared budget is told each format's measured peak), the
  pictures on screen are decoded before the ones that scrolled away, and a decode whose document was closed never runs.
  Animated GIFs are limited to 4×10⁸ frame-pixels of compositing (1080p up to about 190 frames; the earlier 4×10⁹ let a
  crafted file run for a minute) and are refused from their block structure in milliseconds. Full-screen still images
  now decode off the UI thread, and the images that delegated preview commands, the macOS PDF fallback and the video
  tools hand back go through the same checks. Images up
  to 4096 px on the long side, mermaid diagrams and formulas render as before; a larger picture inside a Markdown
  document is now kept at 4096 px on its long side (a terminal cannot show more detail), and an image opened on its
  own is not shrunk. The limits are fixed (no setting changes them).

## [0.30.0] - 2026-09-28

### Added
- **A changed image, GIF, SVG, or PDF now shows a side-by-side "diff"** — the old and new versions
  drawn next to each other at one shared scale (`[ui] diff_view = "rendered"` on one of those
  kinds), instead of the misleading "(no changes)" it used to show (git/jj always return an empty
  line diff for binary content). `[git] media_diff` (default `"auto"`) picks side-by-side vs.
  stacked, whichever renders the picture larger; `s` cycles auto → side → stack while it's shown.
  Captions name the base actually compared (`HEAD` / jj's `@-` / a follow session's own snapshot),
  dimensions, file size, and the PDF page. A multi-page PDF turns both sides together with
  `J`/`K`/`PageDown`/`PageUp`. New/deleted/identical/undecodable sides and a missing PDF page each
  get their own placeholder. Follow mode (`F`) now opens a changed image/SVG/PDF this same way too
  (previously it fell back to the ordinary preview); video is the one kind that still does, since
  it has no side-by-side view of its own. Anything that can't be drawn side by side at all (video,
  archives, other binaries, or either side over 64 MiB) gets a one-line size/byte-delta summary
  instead.

### Changed
- Follow mode now keeps the diff presentation chosen with `R` (source / rendered / side by side /
  preview) when it jumps to the next changed file, the same way `n`/`N` already did — a Markdown
  diff picked as `source` stays `source` on the next follow jump instead of resetting to
  `[ui] diff_view`. A jump from the tree or an ordinary preview still starts from `[ui] diff_view`.

### Fixed
- PDF pages are now drawn on white paper — they were transparent, so on a dark terminal the text
  was barely readable, and on terminals without kitty graphics the page came out blank.
- A changed binary file (image, PDF, video, archive, …) no longer shows the false "(no changes)"
  — git/jj's line diff is always empty for binary content, which used to be read at face value.
- Footer and help no longer advertise keys that would do nothing on a binary diff (`j`/`k`, `h`/`l`,
  the text-diff layout `s`), and the diff help lists `f` (since follow-start ⇄ full) only for a
  follow-opened diff, where it actually acts.
- A follow-originated diff no longer mislabels a binary comparison as "since follow-start" when the
  follow session actually had no usable snapshot for that file (over the 5 MiB per-file cap) — the
  caption now honestly names `HEAD` instead.
- With `[ui] diff_view = "preview"`, a freshly opened diff now opens in its preview presentation. It
  used to stay on the diff screen and draw the source diff, with the footer offering `R:source`.
  (Present since v0.29.0.)
- Cycling files with `n`/`N` in the full-screen diff no longer loses the chosen presentation after
  passing a file that can show only one of the three — a Markdown file after a code file opened as
  source instead of rendered, an SVG after a binary opened as text instead of side by side. The bug
  exists since v0.29.0.

## [0.29.0] - 2026-09-24

### Added
- **The full-screen diff now has 3 presentations you can switch between with `R`.** `source` is
  the classic unified/split diff; `rendered` (the new default, `[ui] diff_view`) draws a Markdown
  file's diff as decorated blocks — removed content in red/dim, added in green, changed-to in
  amber — so an AI edit's *deletions* stay visible, not only its final result; `preview` is the
  file's ordinary preview with a change gutter on the current content (also wired into the
  **ordinary** decorated Markdown preview, not only the diff, so opening a changed `.md` file
  directly now shows the same gutter code/text previews already had). `R` cycles between whichever
  presentations a given file actually has: all 3 for Markdown, `source ⇄ preview` for any other
  text file, none at all for a non-text file (no hint is shown for those). `n`/`N` preserve the
  current presentation while cycling files. A file whose diff can't be compared as text at all
  (unreadable, non-UTF-8, or over 5 MB) falls back to `source` with a flash explaining why.
  The block-diff itself (reading the committed baseline, preprocessing, aligning blocks) now runs
  on a background thread rather than the UI thread: the ordinary preview's change gutter appears
  once the comparison finishes rather than on the very first frame, and `rendered` shows a brief
  "computing diff…" placeholder while its own comparison is still in flight. For a file over 5,000
  lines or 1 MiB, `rendered`/`preview` stop at the same position an ordinary preview would; press
  `R` to switch to `source` to see changes past that point.

### Changed
- **Dependency updates**: `toml` 1.1.6, `ureq` 3.4.2 (with `ureq-proto` 0.6.4: the TLS handshake now
  completes inside the connect timeout, timeouts no longer restart per phase, the next resolved
  address is tried when one is unreachable), `trash` 5.2.9 (on Linux, trashing a file on a volume
  whose root is not writable falls back to the home trash instead of failing) and `ratatui-image`
  11.1.0 (half-block images on a pane larger than 65,535 cells no longer alias their bottom rows
  onto the top). `ureq` is only used to fetch remote images in Markdown; konoma's own kitty
  transfer is unaffected by the `ratatui-image` change.

### Security
- **`rustls` 0.23.45** fixes RUSTSEC-2026-0285 (TLS 1.3 handshake messages accepted across
  encryption-level boundaries). `rustls` reaches konoma only through `ureq`, i.e. remote Markdown
  images.

## [0.28.6] - 2026-09-14

### Added
- `I` opens a new tab right after the current one (`tab_new_after`); `t` keeps appending at the end.

### Fixed
- **Markdown preview footer hints now follow the focused item.** `↵`/`C-t`/`Space` used to show
  unconditionally in the decorated Markdown footer whenever *any* item of that kind existed in the
  document, regardless of what was actually focused — `C-t:new tab` was shown even while a
  `#anchor` link was focused (`Ctrl-t` only scrolls to it in place for those; it can't sensibly
  open a same-document anchor in a new tab), and `Space:toggle` was shown for the whole document
  merely because it contained a checkbox somewhere. The footer now shows a hint iff the key would
  actually do that action for the item currently focused (no focus → none of those three hints;
  a local link → `↵:open` + `C-t:new tab`; an anchor link → `↵:jump`; an external link →
  `↵:browser`; a task or `<details>` → `Space/↵:toggle`; a code block → `y c:copy code`; a mermaid
  fence → `↵:full screen`). The `?` help no longer advertises `v`/`V` range selection in the
  decorated view either (it's windowed-only); its `Y` row there now says it copies the `@path`
  reference instead of the caret/selection-aware text that only applies to the raw source view.

## [0.28.5] - 2026-09-07

### Fixed
- **`konoma-orthogonal`: `flowchart RL` and `BT` drew the same picture as `LR` and `TB`.** The
  orthogonal post-layout passes re-assign every node's flow-axis coordinate from its rank and read
  the flow axis without its sign, so the mirroring the layout had applied for a reversed direction
  was overwritten — and dagre's edge waypoints stayed in the mirrored space, which also bent
  self-loops and long edges out of shape under `BT`/`RL`. The layout is now canonicalised to
  `LR`/`TB` before those passes and mirrored back along the flow axis once, so `RL`/`BT` are the exact
  mirror of `LR`/`TB` (cross-axis rules such as which side a branch takes are unchanged). Defaults
  (`"splines"`) are byte-identical as always.

### Changed
- **Dependency updates**: `flate2` 1.1.10, `toml` 1.1.5, `trash` 5.2.7 (orphaned-entry handling on
  the Cosmic desktop) and `ratatui-image` 11.0.7 (sliced-sixel raster size accounting; font size
  from `ioctl`/environment hints when a terminal does not answer the capability query). Only
  terminals without kitty graphics go through `ratatui-image`; konoma's own kitty transfer is
  unchanged.

## [0.28.4] - 2026-09-06

### Added
- **`konoma-orthogonal` now also routes `stateDiagram-v2` (state diagrams), not just flowcharts.**
  Composite states get the same frame/port rules as subgraphs; the start (`●`) and end (`◎`)
  markers take ports only on their pole face, duplicated when more than one transition ends at the
  same marker; the choice pseudostate draws as a 28×28 chamfered square; a self-transition is a
  fixed 20px loop on the face orthogonal to the flow, its label floating outside; fork/join bars
  size themselves to the span of the trunks they connect and take ports exactly at those trunks;
  and TB transition labels stay on-line plates. `"splines"` and every other diagram kind (class,
  ER, sequence, …) are unchanged.
- **`konoma-orthogonal` now draws diagrams in konoma's own designed palette and style, not the
  configured `mermaid_theme`.** Node fill is `#161b22` with 3px rounded corners and 1.5px
  strokes; body text is `#e6edf3` (14px, edge labels 11px on their on-line plates); subgraph
  frames draw as a 1px dashed `#484f58` outline with no fill and a small grey title; edges default
  to a neutral `#8b949e`; `classDef`/`style` colors apply consistently to a node's border, its
  edges, arrowheads, and label, with a dark tint of the node's own fill color. State diagrams
  share the same palette (start/end markers, composite-state frames, the choice pseudostate, and
  fork/join bars). `mermaid_theme` has no effect under `konoma-orthogonal`, exactly like
  `mermaid_curve` already doesn't.

### Changed
- **`konoma-orthogonal` draws the user-confirmed round-3 reference layout.** A fan-out's edges
  leave the flow-direction face on 16px ports with the trunk edge holding the node's centre and
  bend lanes stepping 8px outward; merge targets grow to receive their ports; rank-spanning edges
  use a clear inter-column lane (two bends) instead of a staircase; the straight trunk is selected
  end to end; where two ordinary edges cross, the horizontal one yields a 12px gap; and an edge
  with no explicit `linkStyle` takes its downstream node's class colour, lightened, so a diagram's
  paths can be followed by colour. Defaults (`"splines"`) are byte-identical as always.
- **`konoma-orthogonal` lays diagrams out to the design references' composition, under one rule:
  lines must not get complicated.** Subgraphs and composite states now take part in the
  as-soon-as-possible re-ranking and the straight-lane alignment as single units (a frame moves as a
  body and is redrawn around its members), so a branch beside a composite shares its sibling's row
  and a lane runs straight through a frame. A subgraph whose members are all dead ends fed from one
  straight lane hangs off that lane as a tier (each member directly below its source, straight
  drops) instead of taking a rank of its own. Author-dotted asides no longer pull nodes in the
  layout at all and ride the outer perimeter lane, choosing the faces that cross the fewest
  lines; an aside with a free direct route stays direct. A pure merge of three or more sources
  puts its median source on the target's lane; a fan's dead-end branches go to the far side and its
  continuing ones toward the flow. Label plates never cover another line, and merge hops keep 8px
  apart. Nodes follow the design's sizing: 36px high for one line (wrapping past 240px), text width
  plus 20px each side, at least 96px wide on an 8px grid; decision nodes add 6px a side for the
  chamfer; markers, choice, bars and frames keep their own sizes. Composite-state title strips no
  longer hide the frame's rounded corners. Defaults (`"splines"`) are byte-identical as always.

### Fixed
- **`konoma-orthogonal`: a dotted aside took a short way round that cut through the diagram
  instead of a longer one that crossed nothing.** The faces an aside leaves and enters were ranked
  by corners and length only, because every edge was routed in one pass and so no other line
  existed yet to be judged against. Perimeter-routed lines (asides and back edges) are now routed
  last, after the main flow, and an aside's sixteen candidate face pairs are ranked by how many
  main-flow lines each would cross — above corners and above length, since a crossing is worse than
  a longer route. Defaults (`"splines"`) are byte-identical as always.
- **`konoma-orthogonal`: a long cross-subgraph edge could still cut straight through an unrelated
  sibling node's box.** Local obstacle avoidance cleared a route away from whichever node it first
  found crossing it by sliding the route's entire shared coordinate to one new value — a single
  degree of freedom that cannot satisfy two obstacles sitting at different points along the same
  run when each demands a different clearance (one node only clears to its left, another further
  down only clears to the right of that), so the fix oscillated between the two colliding
  coordinates every retry and silently gave up still crossing the first node once its retry budget
  ran out. Local obstacle avoidance now detours only around each obstacle's own span and rejoins
  the original coordinate immediately past it, so unrelated obstacles along the same run get
  independent detours instead of fighting over one shared coordinate; obstacles whose spans connect
  into one region are still cleared together. A long-standing gap in a many-nodes-merge-onto-one-
  face fixture's own test (checking port placement but never whether any of the nine merges
  actually crossed a sibling) is also closed — most of those routes turn out to need more than the
  previously assumed two bends to stay clear, now verified rather than assumed.
- **Running `cargo test` no longer touches the developer's real clipboard, Trash, or
  `~/.cache/konoma`.** Copy/paste-jump tests wrote the real clipboard on every run (and on macOS
  one trash test really filed items into the Finder Trash); the clipboard, trash, and cache paths
  are now test-seamed so the real backends do not even compile into the test build.
- **`konoma-orthogonal`: an edge could pierce its own endpoint node, hiding its arrowhead under
  the node fill.** A collision-fallback edge still routed from layout waypoints captured before
  lane alignment moved the nodes (so its line ran into the moved node and the arrowhead drew
  underneath it), and a fresh branch/merge bridge could hold its leaving coordinate inside a
  nearby endpoint's box. Routes caught entering their own endpoint are now resynthesized from the
  current geometry, the collision cascade also rejects self-piercing shapes, and a strict
  zero-margin invariant ("no edge crosses its own endpoint node") now guards the whole corpus and
  the real sample diagram.
- **`konoma-orthogonal`: a multi-way merge's edges could enter from ambiguous or wrong faces, and
  the outermost port could sit flush on the node's own corner.** A merge whose source shared a row
  with an unrelated sibling node could never find a clear two-bend route into its target's flow
  axis face (the search was scoped to protect a busy branch source from a search that never
  applies to a merge), so it fell back to an inconsistent cross-axis exit built from stale,
  pre-layout waypoints — entering from an ambiguous direction and crossing unrelated lines on the
  way. Separately, a node's growth-to-fit-its-ports math assumed a symmetric port spread, so an
  asymmetric one (the common case once a straight-through edge claims the centre slot) undercounted
  the room needed and left the outermost port with no clearance from the corner. Every edge into a
  multi-way merge target now reaches that target's flow axis face through an extended column-gap
  search, with a local-nudge fallback for a merge whose row is genuinely blocked, and node growth
  now accounts for the widest port offset actually used rather than assuming symmetry. A related fan
  reordering rule (previously three-way fans and up only) now also applies to a plain two-way fan, so
  a two-child branch orders the same way a larger one does. New invariants ("a multi-way merge is
  never entered from its top/bottom face"; "sibling edges into the same merge target never cross")
  guard the whole corpus.
- **`konoma-orthogonal`: an edge could leave its own node from the wrong spot (a corner, not its
  assigned port), and a multi-way merge could split two same-side siblings across the centre
  line.** Local obstacle avoidance (dodging a foreign node in the way) slid a route's shared
  coordinate to clear it, including the pinned port itself at either end — visually, the line
  appeared detached from its own node. Separately, port eviction re-centred the one straight
  (bend-free) claim on a face by physically moving it to the claims list's own geometric middle
  index, which could drag a same-side sibling across the centre line along the way, folding a
  genuinely below-centre port above it. A pinned port and its immediate perpendicular-exit
  neighbour never move now — avoidance adds a short stub-then-bend detour past the obstacle
  instead; and the straight claim anchors at its own natural sorted position rather than being
  spliced into the array's centre, so a same-side sibling can never be dragged across the line. New
  invariants pin both fixes against the real sample diagram; a mutation of either check is caught.

## [0.28.3] - 2026-09-01

### Added
- **`[ui] mermaid_routing` — a flowchart's edges can now be routed orthogonally instead of with
  mermaid's own spline layout.** Default `"splines"` is the existing mermaid layout, unchanged.
  `"konoma-orthogonal"` is a new konoma-only router (flowchart only; every other diagram kind is
  unaffected): every edge bends only at 90°, with sharp corners and no radius, and always meets a
  node or subgraph border head-on instead of at an angle. Decision nodes (`{}`) draw as a
  chamfered rectangle (6px cut corners) rather than a diamond, so every edge lands on a flat face.
  Multiple edges on the same side of a node spread across 16px-spaced ports, widening the node on
  that axis if there isn't room. A straight-through edge between adjacent ranks aligns to a shared
  centerline for a true zero-bend lane. Where edges cross, the one passing over (a back-edge or
  detour) opens a 12px gap so the stacking order reads at a glance, and back-edges/detours route
  around the diagram's outer lane instead of cutting through it. Labels sit on a plate on the line
  itself, with the rank gap widening automatically when a label needs more room. Arrowheads are
  painted the edge's own post-`linkStyle`/`classDef` color. Named after ELK's
  `edgeRouting: ORTHOGONAL` and Graphviz's `splines=ortho`; the `konoma-` prefix marks it as a
  konoma-only value. `mermaid_curve` has no effect in this mode (there is no curve to pick). An
  unrecognized value falls back to `"splines"`.

## [0.28.2] - 2026-08-29

### Added
- **`[ui] mermaid_curve` — a flowchart's edges can now draw in any of mermaid's own 13 curve
  shapes, not just a straight/right-angle line.** mermaid's most-requested flowchart feature
  (mermaid-js#2817, 129 reactions; mermaid-js#2549, 75 reactions; both open 4+ years):
  `flowchart.curve`, now implemented in full. Default `"basis"` reproduces today's spline
  exactly, byte for byte (checked against every mermaid golden snapshot). New values: `"linear"`
  (straight segments through every waypoint); `"step"` / `"stepBefore"` / `"stepAfter"` (a right
  angle, differing in where the corner sits — midpoint / vertical-first / horizontal-first);
  `"natural"` / `"cardinal"` / `"catmullRom"` (smooth splines that pass through every waypoint,
  unlike `"basis"` — three different d3-shape interpolations); `"monotoneX"` / `"monotoneY"` (a
  smooth spline that never overshoots a waypoint, along the named axis); `"bumpX"` / `"bumpY"`
  (an S-curve between every pair of waypoints, offset on the named axis); and mermaid's own
  `"rounded"` (straight segments with every corner cut to a small rounded curve — not a d3-shape
  curve at all, ported from mermaid's own `generateRoundedPath`). The seven d3-shape curves are
  pinned against the actual npm `d3-shape` package (run through Node, not hand-derived); `rounded`
  is pinned against mermaid's own `edges.js` the same way. A `linkStyle <n> interpolate <curve>`
  in the diagram's own source — previously parsed and silently discarded — overrides the config
  default for that one edge, and `linkStyle default interpolate <curve>` overrides it for every
  edge with no index override, matching the existing `linkStyle` paint cascade. **A diagram's own
  `%%{init: {"flowchart": {"curve": "..."}}}%%` directive is now read too** — one value,
  `flowchart.curve`, permissively extracted (any quote style, whitespace, key order); every other
  key an init directive can carry (`theme`, `look`, …) is still completely ignored, unchanged from
  before. Priority order, weakest first: `[ui] mermaid_curve` < the diagram's own `%%{init}%%` <
  `linkStyle default interpolate` < a specific edge's own `linkStyle <n> interpolate`. Every curve
  but `"rounded"` still has its right-angle corners pre-rounded (`edges::fix_corners`) before
  drawing — `"linear"` and the three `"step"` variants included, matching every released mermaid
  version's own `edges.js` (`fixCorners` runs unconditionally there; the exemption for `"rounded"`
  only exists so it does not double-round the corners it already rounds itself at its own radius).
  An unrecognized value still falls back to `"basis"`, same as before. Only a flowchart's own edges
  read any of this — every other diagram kind (state, class, ER, sequence, C4, requirement, mindmap, git graph,
  architecture, block, and every chart) is unaffected. mermaid v11.10.0+'s `e1@{ curve: ... }`
  edge-metadata syntax is not parsed yet (only per-node `@{...}` metadata is), so it has no effect.

### Fixed
- **An inline mermaid diagram was always enlarged, drawing its text noticeably bigger than the
  surrounding body text — even a trivial diagram filled the screen.** `mermaid_cells` treated
  `[ui] mermaid_rows` (default 24) as a **fill target**: it scaled every diagram, regardless of its
  own natural size, to exactly that many rows (its own doc comment even called this out as
  intentional, contrasting it with `md_image_cells`'s "never upscale" raster images). A simple
  6-node flowchart whose natural size was ~11.5 rows of text got blown up to 24 — a 2x enlargement,
  making its glyphs draw at roughly 1.6x the terminal's own body-text size. Fixed by sizing a
  diagram to its **natural size** instead: the SVG's own intrinsic px dimensions (not the raster,
  which is scaled by the unrelated `[ui] svg_max_px`) are compared against `text_metrics::FONT_SIZE`
  to compute the cell box that makes the diagram's own text match the terminal's body text, and
  `mermaid_rows` is now an **upper limit**, not a target — a diagram is only shrunk (aspect
  preserved) when its natural size exceeds that cap or the available width; it is never enlarged.
  This also required storing the mermaid fence's intrinsic SVG size in `layout_px` instead of the
  raster's pixel dimensions (mirroring what math expressions already did), so the fix follows the
  same shape as the `[0.28.1]` inline-math-sizing fix below. `[ui] mermaid_rows`'s meaning changes
  accordingly (target → upper limit) — see `config.example.toml`/`.ja.toml` and the docs site.
- **Mermaid `classDef`/`class`/`:::`/`style`/`linkStyle` colour declarations were parsed and then
  never drawn — a regression against the crate v0.28.0 replaced.** Every flowchart parser kept
  `class_defs`/`link_styles` and every node/edge kept `classes`/`styles`, but nothing downstream
  ever read them; they existed only so a `classDef hot fill:#f9f` line could not become a phantom
  node. A flowchart that colour-coded its edges with `linkStyle` (a common pattern for large
  architecture diagrams, e.g. `linkStyle 0,1,2 stroke:#1f6feb` to mark one group of edges) drew
  every line in the theme's ordinary colour, silently dropping the diagram's legend. Fixed by
  adding a `render::style` cascade (`classDef default` → the classes an element carries, in
  applied order → its own `style`/`linkStyle` declarations, later overwriting earlier) and a new
  `PlacedNode::style`/`PlacedEdge::style` field the SVG emitter now honours; colours are validated
  with the same `svgtypes` check `UiConfig::math_color` uses, so an unparsable colour is dropped
  rather than silently drawn black. Fixed in the same pass, since the same "parsed but unread"
  shape existed there too: ER's `classDef` (previously not even *stored* — only `:::`'s class
  *names* were kept; `classDef`/standalone `class`/`style` statements were recognised and
  dropped), treemap's `classDef`/`:::`, and quadrant chart's `classDef`/`:::`/inline point styles
  (which use a different vocabulary — `radius`/`color`/`stroke-color` — from the boxy
  `fill`/`stroke` every other diagram kind's `classDef` uses). State diagrams, class diagrams,
  requirement diagrams and mindmaps carry class *names* the same way but never stored their
  `classDef` declarations at all (recognised-and-dropped, not "parsed but unread") — a materially
  larger fix (new parsing, not just wiring an existing model up to a consumer) left for a later
  pass and recorded in `docs/STATUS.md`. A review pass over the corpus golden and the SVG-level
  edge tests caught one more real bug in this same change before it shipped: an edge's `linkStyle`
  cascade was reusing the node cascade's automatic `classDef default` step, so an edge with no
  `class`/`linkStyle` of its own could still pick up a `classDef default` meant for boxes.
  `render::style::cascade_edge` no longer starts from `classDef default` — an edge only gets a
  named class through an explicit `class <edgeId> name`, matching mermaid's own rule that
  `default` applies to nodes, not edges.

## [0.28.1] - 2026-08-28

### Fixed
- **Inline LaTeX math drew smaller than the surrounding text, and different expressions drew at
  different sizes from each other.** `math_cells` always reserves exactly one terminal row for an
  inline expression and scales the whole SVG box into it — but RaTeX's own layout box carries
  generous ascent/descent padding (room for accents, deep subscripts, tall delimiters most
  expressions never use), so the row ended up mostly padding and the glyphs drew small. Worse, the
  amount of padding varies per expression, so equations in the same document drew at visibly
  different sizes relative to each other, not just relative to the text (measured on real renders:
  `x` at 96% of the surrounding text's size, `E = mc^2` at 68%, `\frac{a}{b}` at 58%). Every inline
  expression's SVG box is now normalized to `max(1.2em, ink height)` with the ink centered inside
  it, and its horizontal margin tightened to the ink's own width: an expression whose ink fits in
  one line (`x`, `E = mc^2`, `H_2O`, most single-line expressions) now draws at exactly the
  surrounding text's size, and every expression is scaled by the same rule instead of by whatever
  padding RaTeX happened to lay out around it. A taller expression (`\frac`, `\sum`, a matrix)
  still can't fit a fixed terminal row at full size — that's a real limit, not a bug — but its box
  is now tied to its own ink rather than to RaTeX's padding, so it draws as large as a one-row
  terminal cell allows. Display math (`$$…$$`/`\[…\]`) is untouched: unlike inline, its row count
  scales with its box height, so padding cancels out of its apparent glyph size and there was
  nothing to fix there.
- **Inline LaTeX math split the sentence around it onto its own line.** Every `$…$`/`\(…\)`
  expression was lifted onto a placeholder line of its own regardless of its size, so
  `"inline math $E = mc^2$ and $H_2O$ are..."` rendered as three separate lines with the
  surrounding prose cut apart mid-sentence — never how ordinary Markdown/browser rendering treats
  inline math. Inline math is now always drawn **in the running text**, at roughly text scale,
  with the reserved cell(s) wrapping to the next line along with the surrounding text when they
  would not fit the remaining width; an expression too wide for the line shrinks to fit instead of
  ever being lifted onto its own line. Display math (`$$…$$`/`\[…\]`) is unchanged: still centered
  on its own line. Also fixed as part of the same change: `\(…\)`/`\[…\]` (not just `$…$`) now
  keeps the space on either side of an inline expression instead of trimming it away, in every
  code path that lifts math (including the one spanning multiple Markdown events, e.g. `$a **b**
  c$`); and an inline expression sharing a line with a link, task checkbox, `:shortcode:` emoji, or
  autolinked bare URL now lands at its actual post-decoration column instead of the pre-decoration
  one, which used to leave the reserved cells (and the math drawn into them) visibly offset from
  where the surrounding text actually put them.
- **A `gitGraph`'s tags sat under the commits with everything else, and a tag hid the commit's
  id.** Every label in the diagram — a tag and an id alike — was drawn as bare words in one band
  below the dots, at whatever height the lane happened to sit, so the tags a reader is meant to
  pick a history out by were scattered among the ids and indistinguishable from them. Worse, a
  commit that had both showed only the tag: `merge renderer tag: "v0.27.0"` threw away whatever
  the author had called that merge. A tag is now drawn **above** its commit, as a ticket with a
  hole punched in it, in its branch's colour; several tags on one commit stack upward in the order
  they were written, nearest the commit first; and the id keeps its place below, so a commit that
  carries both shows both. The diagram grows upward to make room, so a tag on the topmost lane is
  not cut off. konoma's own `samples/mermaid.md` already said "Tags sit above the commit they
  mark"; now it is true.
- **A `gitGraph`'s branch lines were drawn through its words, and its labels were drawn through
  each other.** Four things a reader saw. In a `gitGraph TB:` the branch's own line ran down the
  middle of every commit id and every tag on it, striking the words out. Two commits whose ids were
  wider than the fixed gap between commits were drawn on top of one another — `Reverse` and
  `Highlight` came out as the single word `ReverseHighlight`. A tag wider than the fixed gap
  between branches was drawn across the neighbouring branch's row, so `cherry-pick:MERGE` on
  `release` came within 6px of `develop`'s line and 38 from its own and read as `develop`'s. And a
  merge line turned into its commit exactly where that commit's id is, so the line into `MERGE` ran
  straight down the middle of the word `MERGE`.
  The causes were two constants and one inference. The gap between two commits and the gap between
  two branches were fixed numbers, and a fixed number cannot know how wide a label is; a commit's
  id and tags were offset up and down the page, which in `TB:`/`BT:` is the *time* axis that the
  branch's own line runs along; and the SVG writer decided which lines were drawn on top of the
  boxes from the line's **series**, which says what colour it takes — so a branch line, which
  carries one because a branch *is* a colour, ended up in the group drawn after the labels.
  Both gaps are now measured from the labels themselves, the way konoma sizes every other diagram's
  columns, with the old constants kept as the closest two commits or two branches are ever drawn; a
  commit's id and tags are offset across the branches, which is the one direction its own line is
  not in; a line that changes branch crosses in the gap between two commits rather than over one;
  and whether a line goes over the boxes is now something the line says, so a chart's plotted line
  still sits over its bars where a tall bar would otherwise hide it. Nothing is shortened or
  clipped to fit — konoma does not do that anywhere — so a graph carrying wide ids or long tags is
  drawn wider than before.

## [0.28.0] - 2026-08-27

### Changed
- **Every mermaid diagram is now drawn by konoma itself**, and the renderer it used to call is no longer a
  dependency. All twenty-three kinds mermaid documents — flowcharts, state, class,
  entity-relationship, sequence, mindmap, journey, timeline, gantt, requirement, gitGraph, C4,
  ZenUML, block, kanban and architecture diagrams, and the pie, xy, quadrant, radar, treemap, packet
  and sankey charts — go through konoma's own parser, layout and SVG writer. They used to go through
  `mermaid-rs-renderer`, which measured text with a font database of its own — a different one from
  the database that later drew the picture, so boxes were sized for glyphs that were never used and
  came out visibly too wide. konoma now parses the diagram, lays it out, and writes the SVG, using
  the same font database it draws with, so a box is the size of the text inside it. A diagram konoma
  cannot draw degrades to the text diagram and says why, rather than being quietly redrawn as
  something else.
  Sequence diagrams changed the most: the previous renderer silently dropped every `-)` and `-x`
  message, ignored `create` and `destroy`, lost the titles of `box` groups, and refused `rect`
  blocks and multi-line labels outright, so a diagram could lose a step without saying so. All of
  those now draw, `actor` is drawn as a figure rather than a second box, and `->` and `-->` correctly
  draw no arrowhead.
  The charts had the most that was simply wrong: the previous renderer drew a treemap with no area
  proportionality at all — two leaves holding the same number came out as a thin band and a large
  box — showed only three of a radar's six axes, and gave every field of a packet diagram the same
  width, which is the one thing that diagram exists to show. Those now mean what they draw.
  Three things go away with the old renderer: 3.1 MB it wrote, undocumented, to `~/.cache/mmdr`
  (more than konoma's entire cache); a second scan of the system's fonts at startup, because it
  measured text with a font database separate from the one konoma draws with; and `venn-beta`
  drawing a confident three-box picture labelled "venn", "beta" and "sets" — a diagram konoma cannot
  draw now says so and shows the source instead of inventing one. Diagrams also render about 145×
  faster at the median and 218× faster at the worst case (0.09 ms / 0.74 ms / 3.04 ms for the
  median, 90th percentile and slowest of 161 diagrams, against 13.2 / 86.8 / 662 ms).
- **A few `erDiagram` sources that used to draw a picture now show their source instead.** A
  bracket alias belongs to a declaration — `CUSTOMER["The customer"]` — and mermaid's grammar does
  not allow one anywhere else. konoma used to accept it anyway and close the bracket on the last
  `]` on the line, so `p[Person] ||--o| a["Customer Account"] : has` became a single entity named
  `Person] ||--o| a["Customer Account"` with the relationship silently gone. Such a line is now
  refused and the fence keeps its source, which says something is wrong instead of inventing a
  diagram. Two forms are affected: an alias on a relationship or `subgraph` line, and two
  declarations written on one line (`A[one] B[two]`), which mermaid accepts and konoma does not.
  Write them on separate lines, or declare the alias once and use the short name after that.
  Being precise about the bracket also fixed three cases that were quietly wrong the other way: an
  entity whose quoted name contains `[` was dropped, a `:::class` after an alias was dropped, and a
  relationship whose right-hand entity carried an alias lost that entity entirely.

### Fixed
- **Fifteen ways a diagram could be drawn wrong, found by auditing the new renderer against each
  grammar rather than against past bugs.** The corpus went from 47 cases to 309 and every
  behaviour that only a snapshot was guarding now has a test that names it. The ones a reader
  would have noticed: a pie chart with a single slice drew no percentage at all, and one slice
  dwarfing the others lost its label too; a radar chart whose curve did not name every axis was
  drawn as a partial polygon, reading as zero on axes that were never measured; a treemap dropped
  any tile under half a pixel, so a small value beside a large one vanished from the map; two
  plots of different lengths in one xy chart resolved against two different x axes; data outside a
  declared range was drawn outside the frame, at a height with no tick to read it against; a
  narrow y axis labelled its ticks `0, 0, 0, 0.001`; architecture boxes with long labels
  overlapped each other and an edge ended inside a box; a nested architecture group's frame
  escaped its parent; a multi-line label in a class or kanban cell was drawn as one line and ran
  out of its box; a timeline's tie line ran down the next period's column; a requirement
  relationship drew its arrowhead at the source end; `direction` was parsed and discarded by two
  kinds; a `columns auto` block was laid out in a single column; and a block arrow pointed away
  from the direction it was written in.
- **Five `[external]` switches in the two shipped example configs were silently doing nothing.**
  The `[jj]` section header had been placed in the middle of `[external]`'s keys, so `pdf`, `video`,
  `remote_images`, `open_links` and `preview_commands` were parsed as part of `[jj]` — a table with
  no such fields, where they were dropped without a word. Anyone who copied
  `config.example.toml` to `~/.config/konoma/config.toml` and set one of them to `false` got no
  effect and no error. The file still parsed, so the test that checks the examples parse stayed
  green. `[jj]` now sits after the section it interrupted, in both the English and Japanese
  examples; the settings reference pages were already correct and are unchanged.

## [0.27.0] - 2026-08-26

### Fixed
- **One picture shown at two sizes in the same document pinned a CPU and left one of the two
  blank.** A Markdown table sizes an image to its own column, so a file drawn both as a block image
  and inside a table cell — or inside two tables with different column widths — is on screen at two
  cell sizes at once. konoma kept a single encoded picture per file, so the two placements fought
  over that one slot forever: each frame, each of them saw the other's size stored, asked for its
  own, and the answer overwrote the first. The result was a redraw loop that never stopped with
  nobody touching the keyboard (measured at 40 columns: 0.31s of CPU across 30 idle seconds), while
  the placement that kept losing never showed a picture at all. Encoded pictures are now kept per
  cell size, so every placement is drawn at the size it was laid out for and the encoding stops as
  soon as they all have one. Retention is capped, and a size the frame being drawn is using is never
  dropped — so a document that genuinely shows a picture at four sizes keeps four rather than
  thrashing, and resizing a pane reuses the slot the previous width had instead of accumulating one
  per width. On kitty-protocol terminals each size gets its own image id for the same reason
  (a transmit under a shared id deletes whatever that id was showing), while reopening a document
  still adds none. Partially scrolled pictures, which are encoded as a cropped band, had the same
  flaw and get the same fix — two placements of one picture cut by the top and bottom viewport edges
  no longer overwrite each other's band.
- **An image a Markdown preview draws was never re-read after the file behind it changed.** With
  `chart.png` on screen inside an open document, regenerating it — the everyday move when an agent
  is rebuilding diagrams next to konoma — changed nothing at all: not the picture, not even its
  size, and not until something unrelated happened to touch the `.md` itself. The filesystem
  refresh compared the event's paths only against the previewed file, so an event naming an image
  reached nothing, and the inline-image cache is keyed by **path** — a key that survives its own
  file being rewritten. A filesystem event now also counts as reaching the preview when it names an
  image the open document draws from, and drops exactly that picture's cache entry, so the new
  image is re-read, re-measured (a regenerated chart with different proportions gets a
  correctly-sized box) and redrawn. Pictures the event did not name keep their decoded rasters, so
  a document full of generated charts no longer blinks wholesale when one of them is rewritten.
  Covers a picture inside a table cell and one still below the fold, and a picture that was
  **deleted** collapses back to its `🖼 alt` label instead of showing a ghost. Remote images and
  mermaid/math diagrams are unaffected: those are already keyed by content, or live outside the
  watched tree entirely.
- **Reopening a document handed a kitty terminal a brand new copy of every picture in it.** The
  fixed image ids that keep an animated GIF from filling the terminal's image storage were parked
  on the decode cache, which is thrown away whenever the preview moves to a different file — so
  each visit transmitted the same pictures under fresh ids and the terminal's resident set grew as
  "pictures × times opened", never shrinking for the life of the session. Ids now belong to the
  picture rather than to the cache entry, so opening a document again (from another tab, or after a
  day of switching files) replaces the images the terminal already holds instead of adding to them.
  Affects kitty-protocol terminals only (Ghostty, kitty, WezTerm, Konsole); sixel, iTerm2 and
  halfblocks write pictures as cell content and never held anything to accumulate.
- **Text an author wrote outside the cells of an HTML `<table>` vanished from the screen.** A
  `<caption>`, a stray line sitting directly inside the `<table>` or a `<tr>`, prose between two
  cells — all of it was silently deleted, because a folded table carries its cells and nothing else.
  A `<table>` holding any non-whitespace character outside its `<td>`/`<th>` cells is now left as a
  plain HTML block instead of being folded into a grid, so every character the author wrote is
  still shown (tag-stripped, the way HTML that konoma does not model has always been drawn). This
  is the same choice konoma already made for content glued on after a `</table>` and for a
  `<details>` with content after its close: when the structured form cannot carry the text, the
  unstructured form that can carry it wins. Whitespace, markup, and commented-out text are not
  characters for this purpose, so an ordinary indented table — and one with a commented-out row —
  still draws as a real table.
- **A tab, an escape, or any other control character in a table cell knocked the grid a column out
  of line.** Cell widths were measured with a function that scores a control character as one
  column, while the terminal paints none of it at all, so every row holding one came out narrower
  than its own borders and the box stopped being a rectangle. Control characters in a cell are now
  turned into a space, on both the GFM `|` and the HTML `<table>` path — so a tab inside a cell
  reads as the space it was meant to be, and the grid lines up.
- **Text commented out with `<!-- … -->` inside an HTML `<table>` was drawn on screen.** Commenting
  a whole `<tr>` out is the ordinary way to disable a row, but the table parser added with HTML
  table support scanned tags without any comment rule at all, so a `<tr>`/`<td>` inside a comment
  opened a real row — and the folded cell then named a byte range that no longer contained the
  `<!--` that would have hidden it, so the author's removed text was rendered as an ordinary cell.
  The same source was correctly hidden whenever the table happened *not* to fold (anything glued
  after `</table>` keeps the block on the plain-HTML path, which has always dropped comments),
  which is what made the disclosure easy to miss. The table parser now skips comments through the
  one shared rule the two HTML text scanners already used, so `<tr>`, `<td>`, `<table>` and
  `</table>` written inside a comment are content, never structure — including comments spanning
  several lines, comments containing the table's own `</table>`, and comments that are never
  closed. A comment written inside a cell's own text is unchanged: it stays that cell's content and
  is dropped when the cell is rendered, exactly as before.
- **Markdown nested inside a plain `>` blockquote is now decorated the same way it is anywhere
  else.** A quote used to be a dead zone: a table in one collapsed to a single wrapped line of raw
  `|` and `-` characters, an HTML block inside one **disappeared from the screen entirely**, and a
  heading, thematic break, code fence, GitHub alert, or task checkbox nested in one kept its raw
  `#`, `---`, ```` ``` ````, `[!NOTE]`, or `[ ]` text instead of being drawn. All of them render
  properly now. GitHub alerts (`> [!NOTE]`) were already decorated and are unchanged.
- **A list item whose own content is nothing but an image (`- ![alt](x.png)`, the common "one
  image per bullet" idiom) rendered as bare alt text instead of a real image.** A list item's own
  *first* child paragraph took a special "continue on the marker's own row" code path that never
  checked for a standalone image at all — every *later* paragraph in the same item already did, so
  a two-paragraph item (`- a\n\n  ![img](x.png)`) drew the second paragraph as a real image while
  the same shape as an item's sole/first content stayed text-only. Now checked before that
  splice's decision is made, so a first-child-only image is drawn as a real image block, same as
  any other position.

### Added
- **Tables and block images can now be placed left, centered, or right in a Markdown preview.**
  Two new `[ui]` options: `md_table_align` (default `"left"`) and `md_image_align` (default
  `"center"`), each accepting `"left"` / `"center"` / `"right"`. Until now a table was nailed to
  the left edge and every block image was nailed to the center, with no way to say otherwise — a
  narrow two-column table in a wide pane looked stranded, and a document whose pictures should read
  as a left-hand column had no way to ask. `md_table_align` moves the whole grid, GFM pipe tables
  and HTML `<table>` alike, and any picture inside a cell travels with the box (so a right-aligned
  table still draws its images between its own borders); it deliberately does **not** change
  alignment *within* a cell, which a column's `:---:` and an HTML cell's `align=` keep deciding.
  `md_image_align` covers a standalone `![alt](url)`, a packed row of badges, and a Mermaid
  diagram — whose caption line and focus frame move with it, all three derived from one
  computation so they cannot drift apart by a column. An image inside a table cell (placed by its
  cell) and display math (centered by typesetting convention, not by image layout) are unaffected,
  as is anything at least as wide as the pane, which stays flush left whatever the setting says.
  **The defaults are exactly what konoma has always drawn**, so an existing config sees no change.
- **A table cell can now hold a real image, drawn in pixels, instead of a `🖼 alt` label.** Both
  kinds of table: the GFM pipe table (`| png | ![alt](a.png) |`) and the HTML `<table>` whose cell
  holds an `<img>` — the side-by-side screenshot grid a great many READMEs are built from, konoma's
  own included. The cell reserves a rectangle sized to its own column (the same fit a full-width
  image gets, measured against the column instead of the page), the row grows to whatever the
  tallest image in it needs, and the picture is drawn over that rectangle exactly the way a
  standalone image already was. Works inside a blockquote and inside `<details>`, with
  `align="center"` and friends (the rectangle is centered, not just the text), and remote images in
  a cell are now downloaded like any other — they never were before, so a README pointing at
  `raw.githubusercontent.com` could not have shown them at all. A cell holding an image *and* text
  stacks them, image first. Anything that cannot be drawn — a missing file, a fetch still in
  flight, a terminal with no image support — keeps the `🖼 alt` label exactly as before, and a
  badge written as a link wrapping an image (`[![alt](img)](href)`) stays an openable link rather
  than becoming a picture. Known limitation: the same image file shown at two *different* sizes on
  one screen (e.g. the same logo in two columns the width budget shaved differently) draws only one
  of them — the inline-image cache holds a single encoded size per file. See `docs/STATUS.md`.
- **An HTML `<table>` in a Markdown document is now drawn as a real table.** The side-by-side
  screenshot grid a great many READMEs write as `<table><tr><td>…` (konoma's own included) used to
  lose its structure completely -- the images rendered one after another and the captions followed
  as plain left-aligned lines. It now goes through the same box-drawing renderer a GFM `|` table
  does, including per-cell `align="left|center|right"`, `<th>` header cells (a leading run of
  all-`<th>` rows gets a header rule; a `<th>` anywhere else is styled on its own), `<thead>`/
  `<tbody>`/`<tfoot>` wrappers, and `<b>`/`<i>`/`<code>`/`<a href>`/`<img>` inside a cell.
  Works inside a blockquote and inside `<details>` too. Not modeled in this pass: `colspan`/
  `rowspan` (drawn as one plain cell), a nested `<table>` (flattened into its enclosing cell),
  `<br>` in a cell (a space, not a line break), an attribute written without
  quotes (`align=center`), and a `<table>` wrapped in a `<div>` (left as plain text, as before). Three shapes deliberately keep their old rendering rather than becoming a
  table, so that no text can go missing: a `<table>` interrupted by a blank line (not a single HTML
  block at all, per CommonMark), a `<table>` with further content glued onto the same block
  right after its `</table>`, and a `<table>` carrying text outside its cells — a `<caption>`, most
  of all.

### Changed
- Markdown preview rendering is now handled end to end by a single, built-in renderer, and the
  `tui-markdown` crate it used to sit on top of has been removed as a dependency entirely. This
  frees konoma from the upstream crate's own input-handling panics (previously caught and
  degraded to raw text rather than crashing konoma, but still a rendering loss) and from a few
  small mismatches between how it and konoma's own extraction logic read GFM syntax. No change in
  how any supported Markdown document is drawn.

## [0.26.5] - 2026-08-24

### Fixed
- **CJK class diagrams (`classDiagram`) in Mermaid previews could panic instead of rendering.**
  A relation or directive line with a non-ASCII (e.g. CJK) class name, appearing outside a
  `class Name { ... }` body, could crash the parser (`byte index N is not a char boundary`) --
  caught by an existing safety net so konoma itself never crashed, but the diagram degraded to
  raw source text. Bumped the bundled `mermaid-text` fork to 0.57.0, which upstream-fixed this
  for every diagram kind except `classDiagram`; patched that one remaining case the same way
  upstream fixed the others. Sequence/flowchart/gantt/timeline/journey diagrams were unaffected
  by this bug and are unchanged.

### Changed
- Refreshed dependencies (`base64`, `infer`, `resvg`, `toml`, and a general `cargo update`),
  including a fix for an unsound `lru` use-after-free advisory (RUSTSEC-2026-0253) pulled in
  transitively through the TUI framework. No user-visible behaviour change beyond the fix above.

## [0.26.4] - 2026-08-21

### Changed
- **Going up a directory (`h`) now puts the cursor on the directory you just left**, instead of the
  first row. Stepping into a folder, looking at something and coming back out used to lose your
  place in the listing every time. `[ui] tree_cursor = "top"` restores the previous behaviour.

## [0.26.3] - 2026-08-21

### Fixed
- **jj: one unreadable repository could silently downgrade every other one.** Whether this jj
  understands the diff template was probed once and remembered for the whole process, and the probe
  cannot tell "this jj is too old" apart from "this repository could not be read at all". Opening an
  unreadable repository first therefore decided the answer for every workspace opened afterwards --
  without launching jj again to check -- and pushed them onto the fallback reader, which is exactly
  the one that drops a rename whose filename contains `{`, `}` or `" => "`. The verdict is kept per
  workspace now, so a repository-specific failure stays with that repository.
- **The license notice shipped with the binaries was missing `ignore`.** The jj backend links it for
  its working-copy walk and it was never added to `THIRD-PARTY-LICENSES.md`, so v0.26.1 and v0.26.2
  both shipped without attributing it. Regenerated, and the release preflight now refuses to publish
  when a direct dependency has no entry at all.

## [0.26.2] - 2026-08-19

### Fixed
- **jj: a path beginning with `-` was read as a flag, not a path.** `jj file show` rejected it
  outright, and the failure was silent: an unchanged file showed a change marker, and a real diff
  rendered as though the whole file were new. Paths now go to jj as fileset literals, which also
  carry spaces and quotes safely.
- **jj: renamed files disappeared from a commit's diff, and their destination never got a marker.**
  `jj diff --summary` prints a rename compressed (`R {orig => renamed}`, with the common prefix and
  suffix hoisted out, and one side empty when a directory component is dropped). konoma cut the
  line at its first space, which produced a path that existed on neither side.
- **jj: every symlink in the repository showed as deleted.** jj tracks symlinks; konoma's walk
  skipped everything that was not a regular file, so a tracked link never entered the comparison
  and fell out the other end as a deletion. Retargeting a link is now noticed too — that changes
  the link's own timestamp, which is the one konoma reads.
- **jj: a tab inside a commit message broke the graph row it belonged to.** Every field after the
  description shifted by one: the author read as the date, the timestamp failed to parse and fell
  back to the sentinel meaning "root commit", and the working copy stopped being drawn as `@`.
- **jj: moving between repositories kept the previous one's backend until the scan finished.**
  Stepping from a git repository into a jj workspace and pressing `!` in that window launched
  lazygit against a repository lazygit cannot see.
- **jj: merging broke the whole view while the merge was in progress.** A merged working copy has
  two parents, and asking jj for `@-` then names both, which it refuses to resolve. konoma read
  that refusal as "no answer": every file on disk showed as newly added, every deletion became
  invisible, and the diff showed each file as though it were new. Reads now name the first
  parent's commit id, which the same query already had to hand.
- **jj: renames whose filename contains `{`, `}` or `" => "` were dropped or resolved to a path
  that does not exist.** `jj diff --summary` compresses a rename for a human reader, and the
  compression is ambiguous for those names; konoma asks jj for the source and target as separate
  fields now, and keeps the old reader only for a jj too old to answer that way.
- **jj: a symlink created since the last snapshot showed as modified rather than added**, and
  asking for a symlink's diff followed it through to its target, rendering the target's entire
  contents as new.
- **jj: `o` was refused on a machine with jj but no git.** Opening the hub asked whether git was
  installed and whether the git integration was switched on before asking which backend answers,
  so a jj workspace drew its chip and change markers in the tree and then answered "git is not
  installed". Both questions now apply only when git is the backend.

### Changed
- The `[external] vcs` doc comment in the source said `auto` prefers jj; it has kept git wherever
  git can answer since v0.26.1, as every other description of the setting already said.
- CI installs jj on the macOS job as well, so the jj tests stop skipping silently on the platform
  konoma is developed on.
- The crate's own description names jj, so the crates.io page says what the tree already does. It
  says "in preview" there too, for the same reason every other surface does.

## [0.26.1] - 2026-08-18

### Added
- **jj (Jujutsu) repositories now work — preview.** The surface is complete and was checked against
  jj's own output in every layout jj can produce, but it has not lived through long everyday use,
  `jj workspace` has no list of its own yet, and jj is pre-1.0 (breaking changes land monthly, so
  konoma probes the `jj` on the machine rather than pinning a version).

  **Nothing changes for a repository that already worked.** git keeps answering wherever it can, so
  a colocated repository looks exactly as it did; jj answers where there is no git repository to
  ask. A repository created with `jj git init --no-colocate`, and
  every `jj workspace`, has no `.git` — so konoma showed nothing at all for them: no change markers,
  no chip, `d` answering "no changes" and `o` answering "not a git repo". They now get the same
  views a git repository does: the tree's markers and ignore dimming, the full-screen diff, the
  changed-file list, follow mode, the change gutter, and the hub (`o`) with its log, graph,
  bookmarks and per-revision detail.

  What jj gets is jj's, not git's wearing jj's data. The chip names the working-copy commit the way
  jj does (`@ owyqxpku side B`) rather than claiming a branch, because jj tracks none and leaves git
  detached — "HEAD" would be a lie. A new file reads as added rather than modified, since jj has no
  untracked state. The graph uses jj's own range and symbols: `@` for the working copy, `○` for an
  ordinary commit, `◆` for immutable, `×` for a conflict, and only *this* workspace's checkout gets
  `@` — another workspace's is an ordinary commit carrying a `ws-second@` label. Rows are named by
  change ID, the name a commit keeps across rewrites. The pointer list is titled bookmarks and marks
  none of them current, because a bookmark does not follow the working copy the way a branch follows
  HEAD.

  **konoma only reads a jj repository.** Every call carries `--ignore-working-copy`, attached in one
  place and held there by a test: without it *any* jj command snapshots the working copy into a new
  commit, and konoma re-reads status on every file-watch event — which is how a read turns into a
  write loop. Keys that would write are hidden rather than offered, and explain themselves if
  pressed anyway.

  That flag answers from the last snapshot somebody else took, so `jj diff` alone goes stale. konoma
  closes the gap itself: it walks the tree anyway, so files newer than the snapshot are checked
  against the parent's content. A file written by an agent with no jj command in between — invisible
  to `jj diff --summary --ignore-working-copy` — still shows up, and follow mode still jumps to it.

- `R` in the hub asks jj for a snapshot — the one thing konoma writes to a jj repository, and only
  when asked. It exists for what konoma cannot see on its own: a file whose contents changed while
  its timestamp did not. `[ui] confirm_jj_sync` (default on) asks first. That nothing else writes is
  checked rather than stated: a test reads the backend's own source and fails if any jj call skips
  `--ignore-working-copy` outside the two places named for it.
- `a` in the graph widens it from jj's own range to every revision, and `[jj] tool` (default
  `lazyjj`) is what `!` launches in a jj repository.
- `[external] vcs` (`"auto"` | `"git"` | `"jj"`) decides which system answers. `auto` (default)
  keeps git wherever git can answer and lets jj fill the gap; `"git"` is always git; `"jj"` uses jj
  wherever a `.jj` exists, colocated or not. With no `jj` binary on the machine, konoma falls back
  to git.

### Changed
- The commit graph's node symbols are now chosen from a table keyed by what the node *means*, and
  the node cell is located by position rather than by matching on the character. Rendering is
  unchanged for git; the previous arrangement would have silently lost the branch legend's colours
  and the selected row's emphasis the moment a second system drew a node differently.

## [0.26.0] - 2026-08-17

### Fixed
- **A code block written inside a numbered or bulleted list could not be copied, and its lines ran
  together on screen.** Pressing `y c` anywhere in such a document answered "couldn't copy code
  block" and left the clipboard untouched — not just for that block, for every block in the file.
  The same documents drew the block's opening fence as literal ``` text, and glued all of its lines
  into one unreadable row.

  Both came from the same place. konoma reconstructed where each code block began and ended by
  reading back the styles of the rows a third-party renderer had already drawn, and that renderer
  glues rows together in two situations: it joins a list-nested block's body into a single row, and
  it attaches the first inline-code span of a following paragraph onto the closing fence's row. The
  second one cost the block its header, so the count of blocks on screen no longer matched the count
  in the file, and a guard that compares the two refused the whole document.

  konoma now derives Markdown structure once, from the document itself, and renders from that. A
  code block's text comes from the file, so copying is a slice of the source rather than a
  reconstruction that has to be sanity-checked, and the guard — along with the refusal message — is
  gone. Checkbox toggling changed the same way: it replaces one byte at a known offset, after
  confirming that byte still reads as expected on disk.

  Documents in Japanese hit this constantly, because a step-by-step list whose items are commands is
  exactly the shape that triggers it; English prose rarely writes a paragraph that starts with inline
  code right under a fence, which is why no crate README in a 2,082-file audit ever showed it.

- **A code block inside a block quote is now drawn and can be copied.** It was previously skipped by
  both the renderer and the copy path, so the feature simply did nothing there.

- **A diagram could sit at "loading" forever.** The key a rendered diagram is stored under was
  computed from the fence body with its trailing newline, while the placeholder asked for it without,
  so the two never met.

- **Several ways a document could quietly lose content**, each found by comparing every rendered row
  against the previous renderer across the whole corpus and 2,080 real crate documents: a centred
  banner showed only its first badge, and badges were also dropped when several shared a line, when a
  bare backslash line break separated them, when a comment trailed the row, when they followed a
  heading's text, and when a paragraph opened with them; a `<details>` opened without a blank line
  lost the first sentence of its folded body; display maths opened by `$$` on its own line, or
  containing an escaped character such as `\,`, vanished; and with `md_frontmatter = false` the `---`
  header disappeared instead of being shown as text.

- **`\(` followed by a Markdown link crashed the preview** — the shape a changelog uses to cite a
  pull request, `\([#519](https://…))`.

- **Toggling a checkbox could change a different line.** In a document that mixes a numbered list
  written with `[ ]` — which konoma leaves as literal text — with an ordinary checkbox further down,
  pressing `Space` on the checkbox rewrote the first numbered line instead, with nothing on screen to
  say so. Found before release; the number of checkboxes recorded and the number drawn are now
  compared across every test document, so the two cannot drift apart again.

- **A checkbox in a list whose items are separated by blank lines** was drawn as literal `[ ]` on a
  row of its own, could not be focused with `Tab`, and did nothing on `Space`. It now behaves like
  any other checkbox.

- **A checkbox inside a block quote** (`> - [ ] …`) was never recognised as one — drawn as text, and
  skipped by `Tab`. It is now focusable and toggleable. Headings inside a block quote are styled too,
  which they were not before.

### Changed
- **A section commented out with `<!-- … -->` is no longer shown.** The comment used to be treated as
  ending at the first blank line, so a long commented-out block — an internal checklist, a draft
  section — was printed in full from that blank line onward, even though no Markdown viewer shows it.

- **Markdown previews are drawn from the document's own structure rather than reconstructed from a
  rendered result.** Beyond the fixes above this is invisible, and it measures faster and lighter on
  large files, but it is a large change to the most-used path in konoma. If a document renders
  differently than you expect, that is worth reporting.

## [0.25.0] - 2026-08-13

### Added
- **Previews that scroll now show where you are and how much is left.** A scrollbar thumb rides the
  frame's right border — its length is the share of the document currently on screen, so a long file
  gets a short thumb and a short one gets a long thumb — and the top border carries a position
  marker: `All` when nothing is off-screen, `Top` and `Bot` at the two ends, and a percentage of the
  scrollable range in between (`先頭` / `末尾` / `全体` in Japanese).

  It covers all three scrolling previews: text, code and raw Markdown (`R`), the decorated Markdown
  view, and the full-screen git diff — the last two previously showed no position at all. Image, PDF,
  video-thumbnail, SVG and full-screen mermaid views are deliberately left alone: they don't scroll
  (zoom `x1.6` and PDF paging `2/3` already report position for them), and their cells carry kitty
  graphics placeholders that must not be drawn over.

  The thumb replaces part of the border rather than sitting next to it, so **no text column is
  given up** — the body wraps exactly where it did before. The marker is drawn as its own
  right-aligned title, so a long path can never push it off the border.

### Fixed
- **A file deleted inside a gitignored directory stayed in the tree as a ghost row, sized `0 B`.**
  Browsing a directory that a `.gitignore` covers — a build output directory, `node_modules`, or in
  the reported case an `out/` full of generated images — and deleting one of its files from outside
  konoma left the row on screen. Opening a preview and returning to the tree then replaced its size
  with a confident `0 B`, so the row didn't look stale, it looked like a real empty file. Nothing
  short of navigating out of the directory and back would clear it.

  Two things had to line up. First, the optimization that absorbs build churn — when every path in a
  filesystem burst is gitignored, skip rebuilding the tree — never looked at *what* the events were.
  It was written for writes to `target/`, where skipping only means a size column is briefly stale
  and the next event fixes it, but it swallowed creations, deletions and renames just the same, and
  those change which rows exist at all. The guard now skips a burst only when every event in it
  merely rewrote the contents of something that already existed; anything that adds, removes or
  renames an entry always refreshes, gitignored or not. Writes to ignored paths are still skipped,
  so the churn the optimization exists for is still absorbed.

  Second, returning from a preview to the tree dropped the cached detail columns without re-deriving
  the rows, which is worse than doing neither: it recomputed half of each row against the disk while
  the other half still came from a listing that could be minutes old. The listing itself is now
  re-derived at that same moment (measured at ~0.02 ms for a typical tree and ~5.3 ms with 10,000
  rows expanded, once per return to the tree), and any active `/` or `C` filter is preserved across
  it. Finally, a row whose metadata cannot be read now shows **blank** detail columns instead of
  inventing `size 0`, so no future gap can turn a stale row back into a confident lie.
- **A still image in a Markdown preview disappeared after about five minutes, if the same document
  also had an animated GIF in it.** An animated inline GIF re-encodes its picture on every frame,
  and each re-encode asked ratatui-image for a fresh kitty protocol — which picks its image id with
  `rand::random()`. To the terminal a new id is a new *image*, so nothing was ever replaced: konoma
  handed a kitty terminal a full, uncompressed copy of the frame, forever, at a measured ~66 MB per
  minute. Ghostty budgets 320 MB for image storage and, when it runs out, evicts images that have no
  placement on screen — which is exactly what a still that has scrolled out of view looks like.
  About five minutes in, that still was thrown away, and konoma had no reason to send it again, so
  it came back blank.

  Inline images are now drawn on a kitty terminal with konoma's own graphics path, the one the
  full-screen viewer already used. Each cached image keeps a **fixed** id per protocol slot and
  reuses it, so every later transmit *replaces* the picture in the terminal instead of adding one:
  a GIF can loop for hours and still cost the terminal a single image. The pixels also go out
  zlib-compressed (`o=z`), which for a diagram- or screenshot-like frame is around 90× less data
  per frame than before (2.0 MB → 22 KB at 86×22 cells).

  Nothing changes for sixel, iTerm2 or halfblocks terminals: those write the image as cell content,
  so the terminal keeps nothing between frames and there was never anything to accumulate.
- **The position indicator in the text/code preview title reached the end of a file without ever
  saying so.** The old `[N%]` was the window's start byte over the *whole file length*, so the final
  screenful — which is never above the window — could not be counted: scrolling to the very bottom
  of a file twice as tall as the viewport stopped at roughly `[50%]`, and the taller the terminal,
  the further short it fell. It also had no way to express "there is nothing to scroll" or "you are
  at the end". The percentage is now taken against the reachable scroll range, and the two ends and
  the fits-on-one-screen case have their own labels.
- **The text, code and raw-Markdown preview footer no longer hides most of its key hints behind
  `…`.** The `v`/`V` range-selection hint was wired to the explanatory sentence written for the `?`
  help screen — `v: select a character range   V: select whole lines (copy with y)` — so a single
  hint spent more than 60 columns and everything after it (`Y:@ref` for copying an `@path#L`
  reference, `F` to resume follow mode, `q`, `?`, `e`, `g/G`, `hl`, `0/$`, `[/]`, `p`, and the page
  keys) was pushed past the footer's trailing `…` and could not be read at all. It also printed the
  key twice, as `v/V:v: … V: …`. The footer now shows the short label `v/V:select` (`v/V:選択`), in
  keeping with its sibling hints, and the full explanation stays in the `?` help screen where there
  is room for it.

## [0.24.1] - 2026-08-12

### Fixed
- **A repository created with `git init --ref-format=reftable` (git 2.45+) is no longer treated as
  "not a git repository at all".** The branch chip, the status markers in the tree, the ignored
  (dimmed) entries, the Git hub (`o`) with its changed-file list, the changed-files filter (`C`),
  the worktree list (`w`), the `WT` chip inside a linked worktree, and every write (stage, unstage,
  discard, commit, branch and worktree operations) all work there now.

  konoma runs those over the `git` CLI, which handles reftable perfectly, but it asked *libgit2*
  where the repository was — and libgit2 rejects the `extensions.refstorage = reftable` key
  outright, so a failed lookup took the CLI-backed features down with it. Discovery now falls back
  to `git rev-parse` when, and only when, a `.git` marker says a repository really is there. An
  ordinary directory still answers "not a repository" from a pure filesystem check without
  launching anything, and the fallback's result is remembered per repository, so neither case pays
  a process per filesystem event.

  The branch name comes from `git` itself, never from `.git/HEAD` — a reftable repository keeps the
  backwards-compatibility placeholder `ref: refs/heads/.invalid` in that file, and a tool that reads
  it displays a branch that does not exist.

  The reads that go through libgit2's *object database* rather than a path — the diff views (`d`,
  `Enter` on a change), the log and the graph, the branch list, the commit detail heading, the
  worktree list's `d` diff and the follow-mode baseline — now fall back to the CLI as well, so a
  reftable repository gets the entire git suite rather than a set of empty views.

  Those fallbacks compute a diff by asking git *which* paths differ and then diffing the two sides'
  contents with the same line differ konoma already renders for the follow-mode baseline, rather
  than parsing git's own unified-diff output. The same lines come out marked added and removed; the
  hunk boundaries and the grouping of nearby changes are that differ's rather than libgit2's, and
  can differ slightly. Binary files are left out of the line diff entirely, as they are on the
  libgit2 path. Every object a diff needs — both sides of every file — is read by a single
  `git cat-file --batch`, so the number of processes a diff launches stays the same whether it
  touches one file or hundreds: a large commit does not get slower in proportion to its size.

  **A repository libgit2 can open is untouched by all of this** — not one extra child process runs
  there, which matters because the change gutter asks for a file's diff every time you open one.

## [0.24.0] - 2026-08-11

### Added
- **Video thumbnails for H.264 and HEVC now need nothing installed, in mp4/m4v/mov *and*
  mkv/webm.** konoma reads the container itself and decodes one keyframe, in pure Rust — so a screen
  recording, a `git`-tracked demo clip, anything a browser can play, **what an iPhone records by
  default** (HEVC, Main and Main 10), and the Matroska container most ripped or re-encoded files
  arrive in all show a thumbnail on a machine with no `ffmpeg` at all. The frame is chosen by the
  same rule `ffmpegthumbnailer` uses by default — the keyframe at the 10% mark, walking forward if it
  lands on a blank fade-in — so the frame you see stays comparable.
  **`ffmpegthumbnailer`/`ffmpeg` are now needed only for** VP9, AV1 and the older codecs (Xvid,
  MPEG-2, WMV, …), the `.avi` container, and the profiles the built-in decoders deliberately refuse
  (H.264 in 10-bit / 4:2:2 / 4:4:4 / monochrome; HEVC outside Main and Main 10 4:2:0 — 4:2:2, 4:4:4,
  12-bit, monochrome and the Range Extensions family).
  Those degrade to the usual hint when no tool is installed, exactly as before. Still thumbnails
  only — konoma does not play video in the terminal.

  Each codec is refused by reading **its own bitstream's** sequence parameter set rather than the
  container's summary of it, before any decoding happens, because the two need not agree — an `hvcC`
  record even carries the chroma format and bit depth it is being checked on, and nothing verifies
  those against the stream they describe. That guard, the decoders and everything downstream of them
  are shared by both containers, so "supported" means the same thing in each. What passes matched
  ffmpeg **byte for byte** on every fixture measured: `samples/sample.mp4`, `samples/sample-hevc.mp4`
  and `samples/sample.mkv` (115,200 Y/U/V samples each) and a 640x480 Main 10 clip compared at full
  16-bit precision (460,800 samples).

  Matroska has no sample table, so unlike mp4 there is no index saying which frames are keyframes:
  konoma seeks to the 10% mark and then reads packets forward, identifying keyframes from the
  bitstream itself. That search is bounded — 32 MiB and 2,000 packets per attempt — so a huge or
  cue-less file gives up and degrades to the external chain instead of reading on. A `.webm` is
  usually VP9 or AV1, and those are still refused by codec ID before anything is decoded.

### Removed
- **poppler is no longer part of the PDF fallback chain, so PDF now needs nothing installed on any
  platform.** `pdftocairo` and `pdftoppm` used to be tried whenever the built-in pure-Rust renderer
  declined a document. Across the 1,628 real PDFs on a development machine run through the same
  dispatch, the built-in renderer handled 1,604 (98.53%) with no crashes, 24 fell through — and
  poppler rescued **none** of those 24: 18 were genuinely blank (poppler produced a uniform image for
  them too) and 6 were not PDFs at all. Its only remaining effect was to make the answer to "why is
  this PDF blank?" be "install poppler", for zero recovered documents. The fallback is now macOS's
  bundled `qlmanage`/`sips`, which are already on the machine, and on every other platform there is
  no external PDF chain at all — no child process is even compiled in.

### Changed
- `[external] video` now gates **only** the fallback extractors, matching what `[external] pdf`
  means for PDF: the built-in decoders never launch a process, so with the flag off H.264 and HEVC
  thumbnails from mp4/m4v/mov and mkv/webm now appear where previously nothing did.
- **A PDF the built-in renderer cannot draw has no fallback past page 1.** `qlmanage`/`sips` can only
  produce the first page, which poppler was not limited to. In practice the built-in renderer draws
  every page of everything it can open, and Linux has behaved exactly this way all along, but where
  poppler would previously have rasterized page 2 of an unsupported document you now get
  `[can not preview]`.
- `[external] pdf` now means "may macOS's `qlmanage`/`sips` be launched for page 1". On other
  platforms it is effectively a no-op. PDF preview and page counting are unaffected by it either way,
  as before — both are pure Rust.
- The `[can not preview]` hint for a PDF no longer suggests installing poppler; it points at the
  terminal's graphics support, or an encrypted/corrupt document.
- **Documentation corrected on what a terminal needs.** Every entry point said images, PDF, SVG,
  Mermaid, math and video thumbnails *require* a kitty-graphics terminal. They do not: konoma's own
  compressed transfer is kitty-only, but iTerm2 and sixel terminals are drawn as real pixels through
  ratatui-image, and only the remaining ones fall back to half-blocks. Text previews always worked
  everywhere. The issue templates also claimed konoma is macOS-only and that Linux is out of scope,
  while CI runs a Linux job and every release ships a Linux binary. Drag & drop, `--help`/`--version`,
  `Space -> D`, `y c`, `Ctrl-t` and global `P` were documented nowhere.

## [0.23.9] - 2026-08-09

### Changed
- **A large diff no longer costs 743ms a keystroke.** Every frame highlighted every line of the diff
  and then threw away everything off screen — twelve times the drawing budget on a 6,500-line diff,
  and a newly created file is a diff where every line is added, which follow mode opens by itself.
  Only the visible rows are highlighted now: 4.5ms unified, 5.2ms side-by-side.
- **Listing a `.tar` or `.tar.gz` no longer reads the whole archive.** A plain `.tar` is seekable and
  was not being told so; a `.tar.gz` cannot seek and now stops after 64MiB and says the listing is
  truncated. A 3MB `.tar.gz` holding a gigabyte took 289ms, on every tab switch.

### Fixed
- **A blank PDF page is no longer shown as blank.** The native renderer returns a pixmap rather than a
  result, so a page it could not draw came back empty and the fallback to the external renderer —
  which draws those pages fine — was never reached.
- **`⎇` and `⌖` follow `ui.icons` like every other symbol**, and no longer sit flush against the branch
  dot in the graph legend. They come from a fallback font whose glyphs are wider than the cell, so
  they could overlap what was next to them.
- **Images are laid out with the terminal's real cell size** when it answers the capability query but
  not the size query. The fallback was 10x20, described by the library as arbitrary; against the font
  this is used with, every image, diagram and formula was about 6% off.
- **A file whose name is stored decomposed showed no git marker and could not be diffed** (macOS).
  `git status` recomposes names before reporting them while the tree reads them from the directory, so
  the two spellings never matched.
- **A remote image that failed to download is retried on an explicit reload.** Remembering the failure
  is deliberate — an agent writing files fires an event per write — but `r` is the user asking for it
  to be fetched again, and until now only restarting konoma would do that.
- **Full-screen images work in tmux when `$TMUX` is not set but `TERM` says tmux** — after an ssh, or
  under `sudo`. konoma and the image backend disagreed about how to detect tmux, so konoma wrote raw
  escapes that tmux then swallowed, while inline images kept working.
- **The changed-files view (`C`) survived neither a file operation nor a tab switch.** Creating,
  renaming, pasting, duplicating or deleting left the ordinary listing on screen under a header still
  claiming `± CHANGED (n)`, with the count taken from the wrong list; `/` behaved the same way. And
  switching away while a `git status` scan was still running snapshotted the unfiltered tree, so
  coming back showed an unmodified file under the CHANGED header and left the cursor on a different
  file than it had been on.

### Fixed
- **Two crashes.** A footnote whose continuation lines mixed ASCII-space indentation with a
  full-width space (U+3000) or a no-break space took the app down the moment the file was previewed:
  the common indent was measured in bytes on one line and applied to another, landing inside a
  multi-byte character. Indenting with a full-width space is ordinary in Japanese Markdown and
  footnotes are on by default. Separately, opening a table cell's full-text popup in a terminal 21
  columns wide or 7 rows tall aborted — including in release builds — because the popup sized itself
  with `clamp`, whose upper bound comes from the terminal and can fall below its fixed lower bound.
- **Toggling a tab-indented checkbox inside an alert or an open `<details>` edited the wrong
  character**, silently: `- [ ] task` became `- [ ] xask`, the checkbox stayed unchecked, and nothing
  was reported. The nested scan located the state character in display columns, which round a tab up
  to four, while the position it wrote to is a byte offset.
- **An empty `command` in a preview rule ran the file being previewed.** A typo, or an empty string
  meant to disable the rule, produced an argument vector consisting of the previewed file and nothing
  else — which is the program konoma launches. It now fails the rule instead, degrading to
  `[can not preview]`.
- **Opening a named pipe or a device froze konoma completely** — not just the drawing but the key
  loop, so `q` and Ctrl-C did nothing. Reading from a FIFO blocks until a writer appears, and only
  directories were being distinguished from files. `konoma /dev` did it too.
- **Passing a path that does not exist left the terminal in raw mode**, so in `sh`, in a script, or
  anywhere the shell does not reset the terminal at each prompt, the user had to run `reset`. The
  path is now checked before the terminal is taken over, and the error names the path instead of
  reporting a bare errno.
- **The changed-files view (`C`) could move the cursor onto a different file, silently drop itself,
  or show an ordinary listing under its own header.** Rebuilding the list resorts it, so the cursor
  has to carry the file's path across the rebuild — three places that rebuild the tree never learned
  to. It takes two filesystem events landing inside one status scan, which is what an agent writing
  files in a row produces. `.` during a scan concluded there were no changes and turned the filter
  off with a message saying so; `s` rebuilt without re-applying the filter; and `/` did not turn `C`
  off, though `C` turns `/` off.
- **Saving a bookmark could lose every other bookmark.** The file was truncated and then written, and
  an unreadable file reads back as no bookmarks at all, so one `m` after an interrupted write left a
  single entry where the whole set had been. It is now written through a temp file and renamed, the
  way sessions already were.
- **Helper processes stole keystrokes, left world-readable files, and could hang forever.** ffmpeg
  and the PDF renderers inherited the terminal's stdin, and ffmpeg reads commands from it. Their
  output went into the shared temp directory, which on Linux is world-readable, so a rendered PDF
  page or a video thumbnail could be read by anyone else on the machine. And none of them had a
  timeout: one that hung kept its worker thread and child process for the rest of the session, and
  every further preview added another.
- **The config and cache directories are resolved consistently.** Only the cache honoured
  `XDG_CACHE_HOME`, so a desktop that sets `XDG_CONFIG_HOME` found konoma alone still using
  `~/.config`. With `HOME` unset the bookmarks path fell back to a *relative* one, so konoma wrote
  its bookmarks and sessions into whatever directory it had been opened on. A config error also
  reported only its location; it now says what was wrong.
- **A remote image in Markdown stayed at "loading" forever** when there was no cache directory to
  download it to: the fetch returned before starting, so it never reached the failure path that
  degrades the placeholder.
- **On Linux: the clipboard now works under Wayland** — the backend was behind a feature that had
  never been enabled, so every copy failed in a session without XWayland. **A failed filesystem watch
  is now reported once** instead of silently stopping follow mode, the changed-files view and the git
  markers — and it is no longer retried ten times a second. **Opening a link no longer prints
  `xdg-open`'s warnings onto the screen** or leaves a zombie process behind.
- **`tab_width` is bounded.** It was used directly as an allocation size and a loop count, so a
  mistyped `tab_width = 1000000000` allocated about a gigabyte for a single tab character, and a
  value near the maximum aborted the process outright.

### Changed
- **An inline GIF no longer animates after you leave the preview.** The frame cache was only cleared
  when a *different* file was previewed, so returning to the tree left konoma waking every 10ms to
  redraw a tree where nothing was moving, holding the frames the whole time.
- **A document full of `$…$` no longer starts one thread per expression.** Six hundred of them took
  911ms to reach the first frame against a 60ms budget, and enough of them make thread creation fail,
  which panics. At most sixteen render at a time now; the rest follow as those land.

## [0.23.8] - 2026-08-08

### Added
- **A `STALE` chip while the listing is out of date.** When a rebuild of the tree fails, konoma keeps
  the last good listing, so nothing breaks on screen — but the tree goes on showing files that may
  already be gone. The message saying so disappeared on the next keypress, like every other message,
  while the outage did not. The chip sits in the context bar next to the follow and worktree chips
  and stays until a rebuild succeeds.

### Fixed
- **A failed refresh of the tree is now reported.** Two paths swallowed it outright — the refresh
  driven by the filesystem watcher, and the one at the end of a tab switch — so the same failure was
  announced or not depending on how you got there, and a stale listing looked exactly like a current
  one. Only the start of an outage is announced, so a watcher firing per burst cannot take over the
  message line.
- **A batch rename whose rollback also fails now says which files it left behind.** Files stranded
  under `.konoma-rename-tmp-N` or under a new name had to be cleaned up by hand, but the message
  showed only why the rename failed: the error's outer context describing the incomplete rollback was
  dropped while looking for the inner cause. The reason and the leftovers are now reported together,
  and which files were left is determined by looking at the disk rather than by inferring it.
- **The cursor could come to rest on a different file than the one it was on.** Both the `/` filter
  and the changed-files view (`C`) rebuild their list and re-sort it — by fuzzy score and by path
  respectively — but only clamped the cursor's index into range, and an index that stays in range
  simply means something else afterwards. A file appearing above the cursor was enough: the next
  `Enter`, `y`, `d` or `Space→d` then acted on a file you had not selected. `C` is the view for
  watching an agent work, and an agent writing a file is what triggers the re-sort. The cursor now
  carries the file's path across a rebuild and finds it again.
- **`.` while filtering showed an unfiltered list under a header that said otherwise**, and hidden
  files could not be found by the filter afterwards. The same gap existed in `C`.

### Changed
- **Pressing `/` on a very large tree no longer blocks.** The walk starts on the keypress and hands
  off whatever is left after 20ms, so a directory that finishes inside that budget behaves exactly as
  before — the pool is complete on the first frame — while a repository whose `target/` alone reaches
  the 50,000-entry cap now returns in 29ms instead of 101ms and fills in while you type. The rescan
  that happens on every filesystem event while a filter is open, which is every time an agent touches
  a file, no longer has a synchronous part at all.

## [0.23.6] - 2026-08-07

### Fixed
- **`y c` still refused to copy on documents whose code blocks were perfectly ordinary.** The
  refusal covers the whole file, so one disagreement anywhere silences every code block in it. The
  renderer does not parse the file — it parses the file after front matter is stripped, footnote
  definitions are rewritten and inline HTML is mapped onto Markdown — while the scanners parsed the
  file itself. A footnote definition spanning more than one line was the common trigger: only its
  first line moved into the footnote section, and the continuation was left behind indented, where
  it became a code block that exists nowhere in the file (and left the definition's link unclosed).
  Four crates in a populated registry are affected, including rand_chacha.
- **Pressing space on a checkbox could tick a different one, silently.** The toggle's guard compared
  counts and state characters, and preprocessing can add one checkbox to each side at once — a
  `<br>` conjuring one on screen, a stray footnote continuation exposing one in the source. Counts
  balanced, states matched, and the write went to the wrong line — one displayed as code — with no
  warning. Preprocessing now reports where each line came from and the toggle follows that trail to
  the byte it is about to change, refusing when the trail breaks. No document that could toggle a
  checkbox before has lost the ability.
- **An indented code block starting with a tag was not drawn as a code block**, so `    <code>foo</code>`
  lost its tags and its gutter, and could not be focused or copied at all. Whether a line is code is
  now decided from the whole document rather than from a fragment that has already had block images
  lifted out of it.
- **`<br>` broke out of whatever contained it.** An alert's frame ended mid-box with the fenced block
  below it leaking out as raw text, and a table row split in two with an empty cell. Across a
  populated registry this corrects 29 files, including feature tables in `image` and
  `portable-atomic` that had collapsed to a single row.

## [0.23.5] - 2026-08-06

### Fixed
- **Copying a code block with `y c` was refused for the whole document whenever a fence sat inside a
  list item** — the shape almost every contributing guide uses (`1. Fork it:` followed by an indented
  fenced block). It also hit any document made of indented paragraphs under a numbered marker, which
  is what the Apache license is: opening a vendored `LICENSE-APACHE.md` and trying to copy anything
  from it failed. Measured against the 2182 Markdown files in a populated `~/.cargo/registry`, 26 of
  them were affected, including the changelogs of crossterm, nix and itertools. The copy only runs
  when the blocks found in the source match the blocks drawn on screen, and the scanner measured
  indentation from the start of the line while Markdown measures it from the start of the enclosing
  block — a list marker shifts everything inside its item to the right. Code blocks are now located
  with the same parser the renderer uses, so the two cannot disagree about what a code block is.
- **A fenced code block whose closing line carried trailing text swallowed the rest of the
  document.** Markdown ends such a block where its list item or quote ends, but konoma had no notion
  of a container, so in nix's changelog everything after line 115 — 1316 lines — stopped being
  recognized: a table rendered as raw pipe characters and eight list items lost their bullets. Two
  other published changelogs have the same shape. Code blocks are now identified by the same parser
  the renderer uses, which knows both about containers and about indented blocks.
- **Markdown syntax written inside a code block was rewritten as if it were syntax.** Explaining a
  keycap by writing `` `<kbd>Ctrl</kbd>` `` produced a keycap indistinguishable from a real one;
  `` `[^1]` `` became a superscript; `` `<br>` `` inserted a line break that split the code span in
  two. The same held for indented code blocks, where an equation was even lifted out of the block and
  drawn as an image below it. Inline code and both kinds of code block are now left alone. (An
  indented block containing `<kbd>` or `<details>` still loses its formatting on screen; its contents
  are no longer altered.)
- **Staging, committing, checking out a branch or creating a worktree froze the whole interface
  until git finished.** A slow pre-commit hook, a lock held by another process, or a repository on a
  stalled network mount left konoma unresponsive for the duration — with a 30 second hook, no key did
  anything at all. Git writes now run on a worker: the tree stays scrollable, a spinner shows the
  write is in flight, and quitting mid-write asks first. They are not killed on a timeout, since
  interrupting a commit would leave `.git/index.lock` behind and a hook that lints a large repository
  is legitimately slow.
- **A file with no newlines could take konoma to gigabytes of memory and freeze the interface.**
  Minified JavaScript and one-line JSON logs were read a line at a time with no limit, so the entire
  line was materialized at once, inside the draw call. Opening a 22 MB one-line JSON reached 2.1 GB
  resident; it now stays under 30 MB. Each line is read up to 8 KiB — thousands of columns, far wider
  than any screen — and the rest is skipped. Searching a line stops at the same point.
- **Pressing `/` on a large tree stalled the interface.** Collecting the pool asked the filesystem
  about every entry twice; the directory listing already carries what was needed. On a repository
  whose `target/` alone reaches the 50,000-entry cap this drops from 329ms to 101ms, with no
  filesystem calls at all for ordinary entries. It is still above the 60ms the interface aims for,
  which cannot be reached while the walk happens on the drawing thread — that remains open rather
  than being papered over by lowering the cap.
- **Checkbox toggling was refused for documents using two spellings GFM allows**: a bullet followed
  by two to four spaces before the checkbox (`*   [ ] task`), and a checkbox with nothing after its
  closing bracket. Both appear in published crates.
- **A panic while highlighting a source file could take down the whole app.** Every other renderer
  — mermaid, LaTeX, PDF, SVG, GIF, archive, remote images — was already wrapped in a panic safety
  net, but syntect, the code path used by nearly every preview, had none. `highlight()` runs on the
  main thread inside the draw call and `highlight_line_by_ext()` runs once per diff line, so a
  pathological input that made syntect panic would abort konoma outright rather than degrade. A
  panic in the background warm-up had a quieter but equally stuck failure: the completion was never
  reported, so that file type's loading spinner turned forever. A caught panic now degrades to
  plain text — the file stays readable, it just loses its coloring — and only the offending line
  loses color, which is how a syntect error was already handled.
- **Three background workers could leave a spinner turning forever.** If the ignore-set scan, the
  git status scan, or a diagram re-rasterization panicked, no result came back and the "in
  progress" flag was never cleared: the busy indicator kept spinning, git status froze at whatever
  it last saw, and the affected diagram could never sharpen again. All three now always deliver a
  result, falling back to a safe empty/failed one, so the flag is always cleared.

## [0.23.4] - 2026-08-05

### Fixed
- **A closed `<details>` block containing a GitHub alert (`> [!NOTE]` etc.) leaked the alert's
  body — an information disclosure — regardless of whether the block was collapsed.** The renderer
  used to run `split_alerts` over the whole document *before* `split_details`, so a `> [!NOTE]`
  nested inside a `<details>` block was pulled out and drawn at the top level, outside the fold,
  before `<details>`'s own open/closed check ever got a say. **The reverse nesting — a `<details>`
  block inside an alert's body — was worse: it always leaked, `open` or not**, because an alert
  body's rendering pipeline had no `<details>` handling at all; the block fell through to the
  generic HTML-block-rescue fallback, which strips tags and shows whatever text remains
  unconditionally. Fixed by gating `split_alerts`'s header detection on a new `<details>`-block mask
  (so an alert nested inside one stays literal text until that block's own fold decides whether to
  show it), and by making both an alert's and a `<details>` block's body render through a shared,
  recursive pipeline that understands both constructs — so a `<details>` found inside an alert now
  folds too. A `<details>` reached only through nesting (inside an alert, inside another
  `<details>`, or any depth of alternating the two) is rendered using its own `open` attribute
  directly rather than a document-wide Tab-toggle ordinal slot, so it is not individually
  toggleable but — critically — can never drift that ordinal sequence out of step with what's drawn
  on screen (the exact failure mode a previous, unrelated fix for plain nested `<details>` blocks
  already had to guard against). The write-back scanners (`task_source_locs`/
  `code_block_source_locs`, used by checkbox toggling and `y c`) were updated to recognize the same
  nesting so a checkbox or code fence reachable this way can still be toggled/copied when visible,
  not just correctly hidden when it isn't.
- **A Markdown fence nested inside a longer fence of the same character** (e.g. a `` ```` `` fence
  wrapping a `` ``` `` fence — the standard way to show "how to write a fence" in a document about
  Markdown) **made the renderer (`decorate_code_blocks`), not just the write-back scanners fixed
  below, mistake the inner marker for the block's real close.** Everything after it — headings,
  links, tasks — silently rendered as a second, bogus, empty code block, so the rest of the document
  went dark with no crash to notice. Like the write-back scanners, the renderer used to scan the
  rendered **text** of each line for `` ``` ``; it now groups a code block's lines by tui-markdown's
  own per-line **style** (`is_code_block_line`) instead — the same signal tui-markdown itself uses
  to color a code block, which stays correct no matter what `` ``` ``-looking text ends up inside
  the block's body.
- **Six Markdown write-back/panic-retry scanners tracked "am I inside a code fence" with their own
  naive per-function toggle** (`starts_with("```") || starts_with("~~~")`, closing on the first
  line that merely started with 3 of the same character) instead of the file's one CommonMark-correct
  `parse_fence` (matching fence character, requiring the closing fence's length to be at least the
  opening fence's, and requiring 0-3 columns of indentation for a line to count as a fence at all —
  `parse_fence` itself was missing that indentation check and has been fixed too). For a fence
  nested inside a longer fence of the same type (` ```` ` around ` ``` `), or a fence-lookalike
  indented 4+ columns (which is CommonMark for an *indented code block*, not a fence), the old
  per-function count of code blocks/checkboxes could still happen to match what's drawn on screen
  — so `y c` (copy focused code block) was never refused — while the *content* it silently copied to
  the clipboard was wrong (missing text, extra leading indentation, or an empty string). Unified
  `code_block_source_locs`, `task_source_locs`, `process_inline_html`, `process_footnotes`,
  `split_details`, and `split_block_for_retry` (the panic-isolation retry splitter) onto
  `parse_fence`/`fence_mask`, so all six now agree on fence boundaries with each other and with
  CommonMark. `code_block_source_locs` also now strips the fence's own indentation from its
  content (0-3 columns), matching what's actually shown on screen.
- **`y c` (copy focused code block) and checkbox toggling refused to work on any Markdown document
  that contained a CommonMark indented (4+ column) code block**, even for a real fence right next
  to it — the write-back scanners (`code_block_source_locs`/`task_source_locs`) only recognized
  fenced (```` ``` ```` / `~~~`) code blocks, so an indented one it did not know about threw off the
  on-screen-vs-source count and the safety check cancelled every code-block copy or checkbox toggle
  in the whole file. Both scanners now also recognize top-level indented code blocks, matching
  pulldown-cmark's real behavior (verified empirically): they require a preceding blank line except
  after a non-paragraph block, glue blank-line-separated chunks into one block, and conservatively
  treat any content inside an active list as non-code (avoiding false positives on ordinary
  nested-list paragraphs) at the cost of not detecting the rare deeply-nested-in-a-list case (a
  known, documented gap, same class as the pre-existing plain-block-quote limitation).
- **The refusal message named "the file changed" as the cause** ("cannot copy code block (file
  changed)" / "file changed on disk — reloaded (toggle cancelled)"), which was almost always wrong:
  in practice this refusal has repeatedly turned out to be konoma's own scanner disagreeing with
  the renderer (indented code blocks, `*`/`+` bullet lists, content inside a GitHub alert or
  `<details>`, a document over the size cap), not a concurrent external edit. The messages no
  longer blame the file.
- **An indented code block right after a heading, with no blank line between them, was invisible to
  the write-back scanners** — CommonMark only gates a following indented code block behind a
  *paragraph*; a heading isn't one, so the renderer draws the block fine, but
  `code_block_source_locs`/`task_source_locs` conservatively still required a blank line. As with
  the other indented-code-block mismatches above, this refused `y c`/checkbox toggling for the
  *whole document*, not just the block after the heading — so an unrelated real fence later in the
  same file (e.g. an actual shell example right after a `## Usage` heading whose next line is an
  indented example) was collaterally refused too. The scanners now also recognize a thematic break
  (`---`/`***`/`___`) and a setext heading underline (`Title\n=====`) as non-paragraph content, the
  same way they already treat a heading — verified against the renderer for each construct.

## [0.23.3] - 2026-08-04

### Added
- **External command delegation (`[[preview.rules]] command = "..."`) is now implemented.** The
  config docs have documented this since the beginning (`{path}`/`{out}` templates, `render_as =
  "image"`, `detached = true`) but the renderer itself (`src/preview/command.rs`) was a stub —
  matching a rule with `command` set showed a raw `{:?}` dump of the resolved kind
  (`[command] mpv {path} :: /note.mp4 (render_as=None, detached=true)`) instead of running
  anything. Three modes, matching the documented contract: `detached = true` spawns the process
  without waiting (a video player, etc. — never blocks the TUI); `render_as = "image"` runs on the
  existing media worker thread and shows the produced artifact full-screen like any other image;
  anything else (unset, `"text"`, or an unrecognized value) runs on the same worker and shows the
  captured output through the ordinary windowed (less-style) text reader, with the title still
  naming the original file rather than the generated temp path. A missing/failing command
  (binary not found, non-zero exit, `{out}` never produced, an undecodable image) degrades safely
  to `[can not preview: <ext>]` with the failure reason attached — never a crash, never a raw Debug
  dump. `[external] preview_commands = false` continues to disable the whole delegation path.

### Fixed
- **Finishing a background delete/trash could silently wipe the selection you were still building
  in a *different* tab.** `apply_file_op` (the async file-operation completion handler) has two
  places that must only act on the tab that actually dispatched the operation, because the user
  can switch tabs while a delete is in flight: the tree-cursor reveal already carried a `res.root
  == self.tab.root` guard for exactly this reason, but the selection-clearing branch a few lines
  below it in the same function did not — so a delete finishing while a different tab was active
  cleared *that* tab's selection instead of leaving it alone. Added the same root guard to the
  selection-clearing branch. The originating tab's now-stale selection (paths that no longer
  exist) is left as-is when this guard skips it; it self-heals the moment that tab becomes active
  again, since every tab switch already prunes vanished paths from the selection
  (`refresh_fs_inner`'s `self.tab.selection.retain(...)`, run via `refresh_fs_after_tab_switch`).
- **Switching to a different repository's tab left the branch name and the `WT <origin>` chip
  showing the *previous* tab's repository**, even though the changed-file list updated correctly
  (a "list is right, branch is wrong" split). Root cause: `git_branch`/`worktree_origin` are only
  re-verified by `App::refresh_git_if_needed`, which used to be called solely from inside
  `tree::render` — but the Git full-screen views (changes hub, log, graph, branches, worktrees,
  commit detail) and Preview mode all bypass `tree::render` entirely, so re-verification never ran
  while any of those were on screen. The changed-file list itself is separate per-tab state
  (rebuilt by `open_git_view`), which is why it always looked right while the chrome around it
  didn't. Moved the re-verification call to the top of `ui::render`, once per frame, ahead of
  every view (still a cheap no-op when the root hasn't changed and nothing is dirty).
- **`[ui] show_hidden = true` had no effect at startup.** The config field parsed correctly and
  the reference docs described it as "show dotfiles at startup", but `App::new` never read it —
  the fresh tab's hidden-file flag was unconditionally initialized to `false`, only ever changing
  via the `.` keypress or session restore. Dotfiles now start visible when the config says so, a
  new tab (`t`/`Ctrl-t`) resets to the same config default instead of silently inheriting whatever
  the source tab's `.` toggle last left it at, and a restored tab's saved visibility still wins
  over the config default (unchanged).
- **Text/code preview: the first PageUp/HalfPageUp right after paging down was silently
  ignored — happens with the default keymap.** `Ctrl-f Ctrl-f Ctrl-f Ctrl-b` (vim scheme) or
  `f f f b` (less scheme) left the window exactly where it was on that first `Ctrl-b`/`b`;
  `Ctrl-d`/`Ctrl-u` and `PageDown`/`PageUp` had the same problem. Root cause: paging reused the
  single-step "always-visible caret" model (`preview_cursor_move`/`follow_cursor`), which moves
  the caret first and only scrolls the window once the caret would leave the screen. Paging down
  leaves the caret sitting exactly on the last visible row (the closest `follow_cursor` gets while
  keeping it on screen); the next page/half-page up then moves the caret back up by one page,
  landing it exactly on the window's top row — still "on screen" — so `follow_cursor` had nothing
  to do and the window never moved. Text/code paging now moves the window directly and carries the
  caret along, preserving its on-screen row; `j`/`k` (single-step) are unaffected.
- **Follow mode's session and "since follow-start" baseline could silently leak across repositories.**
  `follow_mode`/`follow_session`/`follow_baseline` are App-level (follow is a global mode, not
  per-tab), but they describe one specific repository — and the active root can change without ever
  calling `toggle_follow` (tab switch, `l`/`h`, worktree switch via `o`→`w`→`Enter`, paste-jump, a
  bookmark jump, ...). Two symptoms: (1) switching to a tab rooted in a *different* repo kept the old
  repo's file in the follow session, so `n`/`N`'s population and the title's `(i/n)` denominator
  mixed paths from two repositories; (2) switching this *same* tab's root to a linked worktree (which
  shares one object database with the repo the baseline was captured against) let `follow_baseline_diff`'s
  `blob_at` call *successfully* resolve against the wrong worktree's pinned HEAD, producing a diff
  that looked plausible but was wrong — worse than symptom 1, because it failed silently instead of
  visibly. Root cause: nothing recorded which root a captured session/baseline belonged to. Fixed by
  adding `follow_root` (the root pinned at capture time) and a cheap `follow_scope_valid` check
  (compares it against the tab's current root, no I/O); `follow_session_paths`/`follow_baseline_diff`
  degrade to empty/`None` the moment the scope goes stale, and only `follow_note_change` — the
  event-drain side, never the render path — recaptures a stale scope, the same recovery a fresh
  `F`-on gives.
- **A batch permanent-delete or send-to-trash that failed partway through said "Failed" as if
  *nothing* had happened, when in fact some of the targets were already gone — for permanent
  delete, unrecoverably.** `delete_permanently_with_progress` loops per path and bumps its progress
  counter on each success before returning early on the first failure, but `App::run_file_op`'s
  `DeletePermanent` arm never read that counter back on the error path, leaving the reported
  success count at 0 regardless of how far the batch actually got. Trash has the opposite problem —
  `trash::delete_all` is a single call with no partial-progress signal at all — so a failure there
  always looked like a flat "nothing succeeded" even when part of the batch had genuinely been
  trashed. Both now report what actually happened: `DeletePermanent` reads back the real count of
  targets removed before the failure; Trash observes the filesystem afterward (`fileops::
  trash_partial_outcome`) to see which targets are actually gone, since the library doesn't say. The
  flash now reads "<Moved to Trash|Deleted permanently> N / Failed: <reason>" whenever at least one
  target actually succeeded, and additionally names one target that's still present for Trash
  failures — giving the user something concrete instead of a bare "Failed". A failure where nothing
  succeeded at all still shows the plain "Failed: <reason>" with no misleading zero count.

## [0.23.2] - 2026-08-03

### Fixed
- **Inline math (`$…$`) inside a block structure tore that structure apart.** Worst case: a math
  expression inside a **closed** `<details>` block made its hidden body render anyway — the `▸`
  collapsed marker stopped hiding anything, which is an information disclosure. The same lifting
  spilled a GitHub alert's remaining lines out of its callout box as raw `>`-prefixed text, emptied
  the cell of a table row and dumped the rest of the table as raw `| a | b |` text, and split a
  plain blockquote's continuation into a separate unquoted paragraph. Root cause: math extraction
  ran over the whole document up front and lifted every `$…$` onto its own line, but an alert, a
  `<details>`/HTML block and a table are each recognized by their own parser only while their lines
  stay consecutive — lifting math out mid-block tore that continuity. Math inside one of those
  blocks is now left as literal `$…$` text: the structure survives and only that one expression
  stays unrendered instead of becoming an image (principle #3). Lists and headings are unaffected —
  splitting a line there does not change how they parse. Visible only in terminals with an image
  backend, where math renders as images at all.

## [0.23.1] - 2026-08-01

### Added
- **Create a linked worktree from the list**: `n` in the worktree list (`w` from the changes hub)
  opens a one-line input for a branch name. New-vs-existing is auto-detected
  (`git branch_tip`) — an existing branch is checked out without `-b`, a new name creates the
  branch (`-b`, from HEAD) — so there's no separate prompt for it. Placed next to the **main**
  worktree under the new `[git] worktree_dir` setting (default `"../"`; a branch name's `/` is
  replaced with `-` for the directory name, since a slash would otherwise make git create a nested
  directory). On success, closes the list and switches this tab's root — and `open_dir` — into the
  new worktree (same treatment as `worktree_goto`'s `Enter`). On failure, git's own `fatal: ...`
  message is flashed and the list stays open — the flash now leads with that line specifically
  (not the command that was run, and not `git`'s own progress chatter ahead of it on stderr), since
  the flash footer is a single line clipped at the terminal width and anything ahead of the reason
  just pushes it off-screen.

### Fixed
- **File-operation errors always showed Japanese, regardless of `ui.lang`**: `fileops` (which
  doesn't — and shouldn't — know the display language) reported conditions like "a file/directory
  with that name already exists" or "failed to move to Trash" as hardcoded Japanese strings that
  went straight into the flash message, so an English-configured UI would suddenly show Japanese
  text on the most common mistakes (creating a file with a name that already exists, a rename
  collision, a batch-rename collision, a Trash failure). These are now typed
  (`fileops::FileOpError`) and translated on the `App` side (`App::describe_error`, via
  `anyhow::Error::downcast_ref`) into whichever language the UI is currently showing.

## [0.23.0] - 2026-07-31

### Added
- **Linked-worktree list**: `w` in the changes hub opens a list of the repository's linked worktrees
  (`git worktree add`) — not to be confused with the rest of the app's "worktree" (always the
  uncommitted working tree). `Enter` switches this tab's root (and `open_dir`, so `@`-reference
  copies stay anchored to the new location) to the selected worktree; `Ctrl-t` opens it in a new
  tab, leaving the current tab untouched. A bare main worktree, a locked/prunable one, or the
  currently-active one all refuse to switch with an explanatory flash instead. `/` filters by
  branch name or path. `d` shows the selected worktree's diff since the base branch —
  **committed and uncommitted changes together** (equivalent to
  `git diff $(git merge-base <base> HEAD)`), so it still shows something even when an AI agent has
  been committing along the way inside that worktree (an uncommitted-only diff would otherwise go
  blank the moment it commits). The base is picked from `graph_base_branches` (reusing the graph's
  existing setting) plus the main worktree's branch, choosing whichever candidate's merge-base with
  the diffed worktree is newest — the branch it actually diverged from, not necessarily the first
  one listed — so a stale first-listed branch doesn't pull in an unrelated sibling branch's
  accumulated history; falls back further to an uncommitted-only diff when there's no resolvable
  base or nothing has piled up yet, with the title making clear which one is being shown. Opens as
  a detail overlay on top of the list
  (`q`/Esc returns to it); unlike switching, this also works on the currently-active worktree.
- **Linked-worktree indicator**: a persistent `WT <origin>` chip in the top context bar, shown
  whenever the current root is inside a linked worktree (`git worktree add`) — never for the main
  working tree. Without it there was nowhere on screen that said "you're in a worktree" or named
  the repository it belongs to: the tree/preview title shows only the root directory's own name,
  which for a linked worktree is an unrelated branch/feature name, not the project's. `<origin>` is
  the main repository's directory name (or, for a bare-repo layout, the bare repo's directory name
  with the trailing `.git` stripped), truncated to 20 columns. Computed alongside the branch name in
  the existing background status scan — never recomputed on every render.

### Fixed
- **External git operations were never picked up when the tree root was a linked worktree**
  (`git worktree add`), so `M`/`U` markers stayed stale forever. A linked worktree's own `HEAD` and
  `index` live under the main repository's `.git/worktrees/<name>/`, not under the worktree's own
  checkout at all, so no filesystem event under root — however deep — ever reached the recursive
  watch, and the watch-gap detector (`git_dir_watch`) additionally short-circuited to "already
  watched" because it compared against the checked-out tree instead of the actual git directory.
  konoma now derives the git directory directly (`git::git_dir`) and watches it non-recursively
  whenever it isn't already covered by root, which also naturally covers the pre-existing
  subdirectory-root case in one check instead of two.

## [0.22.2] - 2026-07-30

### Fixed
- **git integration now switches itself off when no `git` executable is present, instead of
  half-working.** Repository discovery goes through the bundled libgit2 and succeeded regardless, so
  the git views would open while every CLI-backed operation (status, staging, committing) silently
  produced nothing. konoma now probes for a usable `git` once, on first use, and — whatever
  `[external] git` says — degrades exactly as it does when built without the `git` feature: reads
  return empty/`None`, writes return an error. The Git view (`o`) now says git is not installed
  rather than claiming the directory is not a repository, which it may well be. The probe is lazy on
  purpose: on macOS without the Xcode Command Line Tools, invoking `/usr/bin/git` pops a system
  "install the developer tools" dialog, and merely opening a non-repository directory must not
  trigger that.

## [0.22.1] - 2026-07-29

### Changed
- **Copy / move / duplicate / delete now run on a background thread**, with a live progress
  readout (`N/M` targets, plus a running file count for large directories) in the top-right
  busy indicator. The `N/M` count advances per target for copy, move, duplicate and permanent
  delete; moving to the trash is a single batch call to the OS, so it reports only on
  completion. The indicator is shown for a file operation even when `ui.busy_indicator` is
  off — it is what you are waiting on, not background bookkeeping. Pasting or deleting a large
  directory no longer freezes keyboard input and rendering (design principle #4). Only one
  filesystem operation runs at a time; starting another while one is in flight is rejected with
  a flash rather than queued. While the operation runs, the filesystem-watcher events it
  generates are held back and applied as a single refresh once it finishes, so a large copy no
  longer starves the input loop either. Quitting while an operation is still running always asks
  for confirmation (even with `ui.confirm_quit = false`), since leaving interrupts it.

### Fixed
- **A large burst of filesystem changes — a build, an install, an AI agent generating thousands of
  files — could pin konoma at 100% CPU with a completely frozen UI for minutes.** The filesystem
  watcher de-duplicated a burst's changed paths with a linear scan (`Vec::contains`), which costs
  O(n) per path and O(n²) for the whole burst; a real-world burst of 72,000 created files (three
  `cp -R` of a 24,000-file tree) took over 3 minutes at 99% CPU with no keystroke processed. Bursts
  are now de-duplicated in constant time and capped at 1024 individually-tracked paths; a larger
  burst falls back to a single conservative full refresh instead of trying to track every path.

## [0.22.0] - 2026-07-28

### Changed
- **PDF pages now render natively in Rust — no poppler, no Quick Look, no external process at all
  for the common case.** `hayro` (pure Rust) is the new primary PDF renderer; `pdftocairo`/
  `pdftoppm`/`qlmanage`/`sips` are kept purely as a fallback for the rare cases `hayro` can't handle
  (an encrypted PDF, a corrupt file, or anything else it fails to parse/render). Because `hayro`
  renders **any** page directly (not just page 1 like `qlmanage`/`sips`), page navigation (`J`/`K`)
  is no longer gated on poppler being installed — only on the page count being known, which (as
  before) is parsed natively too (`hayro-syntax`, no `pdfinfo` process). `[external] pdf = false`
  now means "never launch the external fallback tools"; it no longer disables PDF preview outright,
  since the primary renderer was never external to begin with. PDF pages also pick up two behaviors
  already used for mermaid/LaTeX-math images: a **transparent background** (only the page's own
  painted content is opaque, so the terminal's background/theme shows through unpainted margins
  instead of forcing white), and a **CJK font rescue** for PDFs that reference a non-embedded CJK
  font by name (e.g. the predefined `HeiseiMin-W3`/Adobe-Japan1 font some tools emit) — a real
  system CJK font is substituted instead of the previous silent all-glyphs-missing blank page.
  Fetching `http(s)://` images referenced from Markdown (`[external] remote_images`) no longer
  spawns `curl`; it's done in-process with `ureq` (rustls + webpki-roots — pure Rust, no
  OpenSSL/native-tls, no system TLS dependency), with the same timeout/size-limit/redirect-following
  behavior. Detecting the OS's preferred language (`[ui] lang = "auto"`) no longer spawns `defaults`
  on macOS; `sys-locale` reads it via a direct CoreFoundation call instead (Linux/BSD locale-env-var
  detection is also handled by the same crate now).

### Added
- **Read a table cell that does not fit.** Wide cells are cut off with an ellipsis in the CSV/TSV
  grid, and there was no way to see the rest — `y c` would copy the value but you still could not
  read it. `Enter` on the cursor cell now opens it in a scrollable popup, wrapped, showing the raw
  value (newlines embedded in a CSV field stay newlines); `Enter`, `q` or `Esc` closes it. Archive
  listings share the table renderer, so a long path inside a `.zip` reads the same way.
- **The `/` tree filter matches fuzzily.** Typing `app` found `app_resolver.rs` before, but `aprs`
  found nothing: the match was a plain substring test and results came back in the tree's own order.
  Matching now goes through nucleo (the matcher Helix uses) and results are ranked best-first;
  space-separated words are AND-ed. Case is still always ignored, as it has always been in konoma.
  Set **`[ui] filter_mode = "substring"`** for the previous behaviour.
- **Archives (`.zip` / `.tar` / `.tar.gz` / `.tgz`) preview as a table of their entries** — Name /
  Size / Modified, in the archive's own order, through the exact same grid as CSV/TSV (`hjkl` cell
  navigation, `/` in-preview search, `y →` cell/row/column copy all come for free). Metadata only:
  entry contents are never extracted or decompressed (`ZipArchive::by_index_raw` and
  `tar::Archive::entries` never read content, only headers/central-directory metadata), and an
  in-archive entry name is never joined onto a filesystem path — this stays entirely outside the
  historical `tar` unpack-time symlink/path-traversal advisories (RUSTSEC-2018-0002 / 2021-0080 /
  2026-0067 / 2026-0068), which are all about `Archive::unpack`. Capped at 100k entries (mirrors
  the CSV row cap); corrupt/empty/wrong-format files degrade to `[can not preview: <ext>]` instead
  of panicking. New default rule: `*.{zip,tar,tgz}` / `*.tar.gz` → `builtin = "archive"`.
- **`[external]` — one on/off switch per external process konoma can launch**, all defaulting to
  `true` (no behavior change unless you opt in). `git` gates status colors/gutter/the Git
  views/stage-commit-checkout (`false` behaves exactly like a `--no-default-features` build: every
  read returns empty/`None`, every write returns an error — `o` flashes a message distinct from
  "not a repo"); `git_tool` gates the external tool launched with `!`; `pdf`/`video` gate PDF page
  rasterization and video thumbnail extraction; `remote_images` gates fetching `http(s)://` images
  referenced from Markdown (`curl` — the only outbound network call konoma makes); `open_links`
  gates opening URLs/files with the OS handler; `preview_commands` gates
  `[[preview.rules]] command = "..."` delegation (falls through to `[can not preview]` when off,
  builtin renderers unaffected). Disabled mechanisms degrade exactly like an absent optional tool
  already does — nothing crashes. Also fixes opening a Markdown link/URL on Linux: it unconditionally
  ran macOS's `open`, so links never opened there; now `open` on macOS, `xdg-open` elsewhere.

### Fixed
- **The `?` help overlay no longer advertises keys that do nothing.** Help renders as a centred popup
  that leaves the top and bottom chrome visible, and those still described the view *behind* it — the
  chip said `TREE` and the footer offered `l:enter`, `/:filter`, `Space:file ops`, `e:edit`, `o:git`,
  none of which are bound while help is open (it only takes `j`/`k`/`g`/`G`/`q`). The cause was that
  "which surface am I on" was derived in two places and only one of them knew about help; the chip and
  footer now come from the same answer and show the overlay's own keys.
- **`P` (jump to the path in the clipboard) while a tree selection is in progress no longer leaves the
  keyboard behind in the tree.** It was the one action that did not close the selection first, so the
  preview opened full-screen while keys kept going to the tree's selection map — `j` moved the hidden
  cursor instead of scrolling what you were looking at. Entering a full-screen preview now always ends
  an in-progress tree selection (discarding it, like `Esc`, rather than committing it).
- **The graph's branch panel can be rebound after all.** `config.example.toml` documented its five
  actions as configurable, but no `[keys.<surface>]` section resolved to that panel, so any binding
  written for it was silently ignored. The surface now has a name (`[keys.git_graph_picker]`), and the
  name table is exhaustive over the surfaces, so a new one cannot be added without deciding whether it
  is configurable.
- **Markdown rendering: code fences no longer break when their contents look like a table, an HTML
  tag, or a `> [!NOTE]` alert.** Three of the renderer's block-splitters (`split_tables`,
  `split_html_blocks`, `split_alerts`) had no idea they might be inside a fenced code block, unlike
  the fence-only mermaid splitter. A fence like:
  ````
  ```text
  | a | b |
  |---|---|
  | 1 | 2 |
  ```
  ````
  had its table-looking lines carved out and rendered as an actual table, splitting the fence in two
  (each half growing its own, broken code header) — and everything after the break could be swallowed
  into that broken code block instead of rendering normally. An HTML tag inside a fence (` ```html `)
  similarly triggered the HTML-block rescue, which also leaked the fence's own closing marker into the
  rescued text. A `> [!NOTE]` line inside a fence opened a (mostly empty) GitHub-alert callout box. All
  three now share one fence-tracking pass and leave fenced content alone, so it renders as plain code —
  and, since the on-screen code-block count now matches what the write-back scanner finds, `y` →
  `c` (copy code block) is no longer refused for documents containing this pattern.
- **Markdown checkbox toggling (and `y c` code-block copy) refused every checkbox in documents larger
  than the preview's display caps, including ones fully on screen.** The preview renderer only shows
  the first 5,000 lines / 1 MiB of a file (`preview::text::load`'s truncation), but the write-back
  scanners (`md_toggle_focused_task`, `focused_code_source`) re-scanned the **whole** file from disk.
  In a document with real checkboxes or fences both inside and beyond that cutoff, the scanner counted
  more items than the renderer drew, and the safety check that guards against writing to the wrong
  line then cancelled *every* toggle in the file ("file changed on disk — reloaded") — even the very
  first checkbox, which was fully visible. A 6,530-line real-world file showed 136 checkboxes on
  screen but the naive scanner found 185. Both scanners now mirror the exact prefix the renderer used
  (`preview::text::cap_lines`, factored out of `load()` so the limit is defined once) before counting;
  the checkbox-toggle write itself still targets the full on-disk file, so nothing beyond the visible
  prefix is ever touched or truncated. The same mismatch also existed for a pseudo-checkbox-looking
  line inside a document's YAML front matter (which the renderer strips before rendering but the old
  scanner still counted); the scanners now strip front matter the same way, with the removed line count
  folded back into the checkbox's real line offset for the write.
- Known, deliberately out-of-scope limitation (documented in code): a `<br>` inside inline HTML can
  force a line break that turns the text right after it into what looks like a new checkbox line; the
  write-back scanner does not special-case this, so it errs on the side of refusing rather than
  guessing wrong.

## [0.20.0] - 2026-07-25

### Added
- **Inline Markdown GIFs now animate.** Full-screen GIF preview has always cycled frames, but a GIF
  embedded in a Markdown document (`![...](x.gif)`) only ever showed its first frame. The inline
  decode path now expands all frames the same way the full-screen path does, budgeted smaller
  (32 MiB vs. the full-screen 128 MiB) since a single document can embed several GIFs at once. A
  static or single-frame GIF still decodes through the normal still-image path, unchanged.

### Fixed
- **Linux: reading a file is no longer mistaken for changing it.** The filesystem watcher never looked
  at the event *kind*, and notify's inotify backend subscribes to `IN_OPEN` — so on Linux merely
  opening or reading a file was reported to konoma as a change. Two things followed from that, both
  Linux-only (macOS's FSEvents does not report reads at all, which is why this went unnoticed):
  - **Follow mode (`F`) jumped to files that were only read.** Anything your agent merely grepped, or
    that a build opened, pulled the view away from what it was actually writing.
  - **konoma spun `git status` forever.** Its own status scan opens tracked files, those reads came
    back as "changes", and that refresh ran another scan — a self-feeding loop. Measured in a Linux
    container on an idle 40-file repository with no input at all: **~18.5 `git status` invocations per
    second, indefinitely** (416 + 416 calls in 24 s), holding CPU at ~5.6% and leaving the "git scan"
    busy indicator permanently lit. After the fix the same idle 24 s window runs **zero** further
    invocations and CPU sits at ~0.5%.

  Events are now filtered to actual content changes before anything else looks at them: every
  `Access(..)` kind is dropped except `Close(Write)` (inotify's `IN_CLOSE_WRITE`, which does mean a
  write happened). macOS behaviour is unchanged — FSEvents only produces kinds that still pass.

## [0.19.0] - 2026-07-25

### Changed
- **Filesystem-change refreshes are skipped when a change burst touches only gitignored paths.** Build
  churn — writes under `target/`, `node_modules/`, `dist/` and other ignored directories — no longer
  triggers a tree rebuild + git-status refresh. Real (non-ignored) file changes and `.gitignore` /
  `.git/info/exclude` changes still refresh as before. (It skips writes under ignored directories that
  exist in the ignore set; a newly-created glob-matched file at the root is not covered.)
- **`samples/` is no longer bundled in the published crate.** The binary never reads them — they are
  demo/tutorial material and test fixtures, and the docs point at the repository copy ("open
  `samples/tutorial.md` from the repository in konoma"). Bundling them made every `cargo install`
  download media it cannot use. The published crate drops from 2.2 MB to 0.7 MB. Nothing changes for
  a git checkout: the samples, the tutorial and the test fixtures are all still there.
- **New key visual.** `samples/sample.png` (the image the previews demo) and the README banner are now
  a daylight forest looking through the gap between two trees into open sky — the meaning of the name
  (木の間, "between the trees"). The site landing page uses a text-free variant, and social previews
  (Open Graph / Twitter cards) now have a dedicated image.
- **All screenshots and the tour GIF were re-shot.** They were captured in a window narrow enough that
  the terminal text stays legible at the width the images are actually displayed, and they no longer
  show the previous key visual. The tour GIF also lost the black border that the macOS window shadow
  left around one of its frames.
- **The README and the agent-watch guide now show follow mode as an animation.** The GIF is built
  around what makes follow mode different from a plain `git diff`: the file already carries one of
  your own uncommitted lines, and after `F` only the lines the agent adds are highlighted, until `f`
  switches to the full git diff and both show up.

### Fixed
- **Clipboard copy now works on Linux.** On X11/Wayland the clipboard contents are owned by the
  process holding the selection, so the previous implementation (set the text, then immediately drop
  the `Clipboard`) released the selection and the copied text was lost right away — copy appeared to
  succeed but nothing could be pasted. `set_clipboard` now holds the selection in a detached thread
  via arboard's `SetExtLinux::wait()` on Linux (macOS/Windows are unchanged; their system clipboards
  persist on their own). Verified in a Linux VM: after a copy, `xclip` reads the copied path and keeps
  reading it. Not unit-tested (requires an X11/Wayland display).
- **The `/` text filter is kept after a tab switch or filesystem change.** Switching away from and
  back to a tab (or any fs event) while a `/` filter was active re-read the tree unfiltered, so the
  title still showed the query (e.g. `/txt`) but the list showed every file. The filter is now
  re-applied after the tree rebuild — refreshing the pool from the current tree so it follows external
  add/remove — mirroring how the `C` changed-files filter is already re-applied.

## [0.18.8] - 2026-07-24

### Changed
- **Follow mode (`F`) now shows the diff *since follow-start*, not the full uncommitted diff.** Pressing
  `F` captures a baseline snapshot of the current working tree, so files that already had uncommitted
  changes appear "unchanged" at follow-start and only edits made *after* `F` are highlighted. The
  baseline is held in memory (bounded to the files dirty at follow-start; clean files use the pinned
  HEAD blob), never writes to your `.git`, and is discarded/recaptured on the next `F`. Design notes:
  `docs/FEATURE-FOLLOW-BASELINE-2026-07.md`.
- **Follow mode is now sticky.** Only `q` (leaving the follow diff), entering a text-input/confirm
  surface, or pressing `F` again stops following — scrolling, `n`/`N` (cycling changed files), and `f`
  (scope toggle) keep it on, so you can read and navigate the follow diff without losing the auto-jump.
  Previously any key other than `F` stopped following (Zed-style hands-off).

### Added
- In a follow-opened diff, **`f` toggles between the diff since follow-start (default) and the full git
  diff** for the same file (configurable via `[keys.preview_git_diff] toggle_follow_diff_scope`). The
  diff title shows the current scope (`· since follow start` / `· full diff`).
- `[ui] restore_single_tab` (default true): set false to not persist single-tab sessions (multi-tab
  sessions still restore).

### Security
- Bumped the transitive dependencies `crossbeam-epoch` (→ 0.9.20) and `plist` (→ 1.10.0, which pulls
  `quick-xml` → 0.41.0) to clear RUSTSEC-2026-0204 and RUSTSEC-2026-0194 / -0195. `cargo audit` now
  reports no vulnerabilities. `syntect` and konoma's own code are unchanged.

## [0.18.6] - 2026-07-23

### Fixed
- **Checkboxes inside a `> [!NOTE]` alert can be toggled, and no longer break the whole document.**
  The renderer strips the `>` and draws an alert's body as normal Markdown, so its task list appears as
  real checkboxes — but the scanner that writes a toggle back only matched lines beginning with
  `-`/`*`/`+` and never found them. The counts disagreed, so the safety check cancelled **every** toggle
  in the file with "file changed on disk — reloaded", including the plain checkboxes outside the alert.
  A task inside a **collapsed** `<details>` was the mirror image: not drawn, but counted. The scanner now
  follows the same block rules as the renderer (alert bodies with the `>` stripped; a `<details>` body
  only while it is open).

  This is the third time the same class of bug has surfaced (the first was `*` and `+` bullets in
  0.18.1), so the tests now pin the **class**: a 40-document corpus covering every construct the
  renderer treats specially asserts that the scanner finds exactly the checkboxes the renderer draws;
  a second pass toggles **every** checkbox in **every** corpus document through the real preview
  pipeline and asserts the write is byte-exact — one state character flips, the target is the Nth box
  in the source, no other box moves, and CRLF and a missing trailing newline survive; and end-to-end
  tests drive the real keys (Tab/Space) over documents mixing plain, alert and collapsed-`<details>`
  checkboxes. Reverting any of the three fixes (bullets, alerts, details) turns several of them red.
- **Copying a code block (`y c`) works in documents containing an alert or a collapsed `<details>`.**
  The copy resolves the source by ordinal with the same count guard as the checkbox toggle, and had the
  same defect: a fence inside a `> [!NOTE]` was drawn but never scanned, and a fence inside a collapsed
  `<details>` was scanned but never drawn — so **every** copy in such a document was refused with
  "code block copy unavailable". A fence inside an alert now also copies the code itself, without the
  `>` quote prefix that would have been pasted before. (A ```mermaid fence inside an alert is not
  turned into a diagram — the alert body goes through the plain text path — so it is treated as an
  ordinary code block, and the scanner agrees.)
- **Leaving a git repository for an ordinary directory now drops that repository's ignore set.** The
  "already computing" guard compared the pending workdir with the target workdir, and for a non-repo
  root **both are `None`**, so the guard always fired and the clearing branch was never reached — the
  previous repository's ignored paths stayed applied to an unrelated tree.

### Tests
- Pinned the extraction contracts that are indexed **by ordinal**, since a drift there is silent and
  total: the mermaid fence list (both the render pass and "open this diagram full screen" index into
  it), the math expression list (including the look-alikes that must *not* become pictures — currency,
  escaped dollars, code), and the alignment between link spans and their targets across inline,
  reference, autolink, table-cell, alert, anchor and CJK forms (a drift there would make every link in
  a document open the wrong place while looking correct).

- **Tab now scrolls the whole focused block into view.** Focus lands on a single line — a code block's
  header, a `<details>` summary — but what you want to read continues below it, so tabbing to a block
  near the bottom of the screen parked it against the edge with its contents cut off and you had to
  scroll by hand. Every multi-line item now reports its real extent and is brought fully into view
  (a block taller than the window is aligned to its top), the behaviour diagrams already had.

### Changed
- **Switching tabs in a git repository no longer waits for `git status`.** The whole-worktree scan is
  now run on a worker thread and applied when it arrives, instead of blocking the UI. Every tab switch
  used to force a fresh synchronous scan — it deliberately invalidated the per-workdir cache that makes
  `h`/`l` instant, because a backgrounded tab can miss file-system events and must be re-validated.
  That re-validation still happens; it just no longer holds up the keypress. Depending on which tab you
  land on, the scan ran either inside the key handler (freezing the keystroke itself) or during the
  tree draw. Measured on a real 4-tab session: switching to a tree tab in a git repo went from
  **~11.3ms to ~1.5ms**, and the cost no longer grows with the size of the repository — a scan costs
  ~5ms even on a six-file repo and hundreds of milliseconds on a large working tree.
  While a scan is in flight the previously known statuses stay on screen (no blinking markers) and the
  top-right busy indicator shows the git scan. Commands that *answer* from the status — `d` (open diff),
  `C` (changed-only filter), `n`/`N` (jump to change), and the branch label right after a checkout —
  still resolve synchronously, so they never report "no changes" merely because a scan is still running.
  Re-validation requests that arrive while a scan is running are coalesced into a single follow-up scan
  rather than starting one per file-system event.
- **Switching tabs no longer rebuilds the preview twice.** `load_active` reopens the file itself and then
  handed off to the generic filesystem-refresh path, whose `reload_preview()` repeated the same work — a
  table tab re-parsed the whole CSV on every switch, a text tab reopened its window reader. External
  edits still reload the preview exactly as before; only the redundant second pass on tab switch is gone.
- **Returning to an image / PDF / SVG / video tab no longer re-decodes it.** Every switch used to redo
  the work that produced the picture: an image decode, an SVG or mermaid rasterization, or a
  `pdftocairo` / `ffmpeg` run — the last two costing hundreds of milliseconds. The most recently left
  tab's decoded image is now kept in a single slot and reused when you switch back, keyed on path, size,
  modification time, PDF page and mermaid-fence index. A tool that rewrites a file while preserving both
  its mtime and its size (rare, but `cp -p` of an identically sized file would) can still show the
  previous picture until you reopen it. Images over 128 MiB are not kept, and closing a tab releases its
  cached image. The kitty image itself is still rebuilt and re-transmitted
  for the new display geometry (measured ~26-33 ms to build plus ~62 ms to encode a 417 KB transfer);
  reusing that as well would need the terminal-side image to be tracked across tabs and is not done.

## [0.18.1] - 2026-07-22

### Fixed
- **Checkboxes on `*` and `+` bullets can be toggled again.** GFM task lists accept any bullet
  (`-`, `*`, `+`) and konoma rendered all three as checkboxes, but the source scanner used to write
  the toggle back only recognized `-`, so the toggle's safety check mismatched and cancelled every
  toggle with "file changed on disk — reloaded". `*` and `+` task lists now toggle like `-` ones.
  (A known remaining edge case: a task placed *inside* a `> [!NOTE]` alert or a `<details>` block can
  still trip the same safe guard; the toggle is cancelled rather than writing to the wrong place.)

### Tests
- Expanded the test suite substantially (no runtime behavior change): coverage for the math/image
  inline-cell sizing, table paging, Markdown task-toggle guards, the file-info popup render, and the
  paste-jump parser edge cases + navigation; hot-path **speed** regression guards for Markdown
  decoration, CSV tables, windowed paging, the kitty transmit path, git diff/views, and tab switching;
  and a test-only counting allocator with **memory** guards (MdCache reuse, windowed previews not
  scaling with file size, per-tab struct size, table row cap).

## [0.18.0] - 2026-07-22

### Fixed
- **`h`/`l` navigation is no longer slow in large git repos.** Moving the root with `h`/`l` re-ran a
  full `git status` (a whole-worktree scan) every time — 0.3 s+ on a large repo, on every keypress.
  But `git status` is run from the repo's working directory, so its result is identical anywhere in
  the same repo; it is now cached per working directory and reused across `h`/`l` (the same treatment
  the heavy ignore-set already had). Status stays correct: a working-file change, a commit or
  checkout (the `.git` directory is now also watched when the tree root is a subdirectory, so
  external git operations are seen), switching tabs, or returning to the tree all re-verify it.

### Changed
- **Zooming and panning a full-screen image no longer hitches.** The resize + compression for the
  kitty transfer (~50 ms) now runs on a worker thread instead of the render thread, so rapid `+`/`-`
  and `hjkl` stay responsive — the current image keeps showing until the sharper one for the new
  zoom/pan arrives (latest-wins). The very first frame when a file opens still builds synchronously
  so the image appears at once. Idle CPU stays at zero.

## [0.17.0] - 2026-07-21

### Added
- **Search inside rendered Markdown.** `/` now works in a decorated Markdown preview instead of
  refusing with "code/text preview only". It searches the rendered lines — what you actually see —
  scrolls each hit into view with a few lines of context, highlights every match on screen
  (current one in orange, the rest in yellow), and `n` / `N` walk through them. You no longer have
  to switch to raw source (`R`) to find something.
- **Search inside CSV/TSV tables.** `/` searches the cells (case-insensitive) and moves the cell
  cursor to the first match; `n` / `N` step through the matches in reading order and wrap at the
  ends; matching cells are underlined so you can see the rest at a glance. Same keys as the
  code/text preview search.
- **`0` also clears the pinned base branch in the git graph** (alongside the existing `x`), and the
  graph's `s` / `x` / `0` / `b` keys now appear in the `?` help.

### Fixed
- **A table search's highlights no longer leak to another tab.** The set of matching cells was not
  carried in per-tab state, so switching from a table where a search was active to another table
  could highlight cells at the old match coordinates. It is now rebuilt from that tab's own search
  on switch.
- **`Esc` did nothing in a CSV/TSV table preview.** It now clears an active search, and otherwise
  returns to the tree — the same two-step behaviour as the text and image previews.
- **The git graph's keys could not be rebound.** All eight graph actions (`git_graph_set_base`,
  `git_graph_clear_base`, `git_graph_open_picker` and the five picker actions) were missing from the
  config parser, so `[keys.git_graph]` entries for them were rejected as unknown — contradicting the
  documented "every command is rebindable". A new test walks every default binding and asserts it
  round-trips through the config parser, so this class of gap cannot reappear silently.

### Changed
- **Full-screen images transfer far less data on kitty terminals.** konoma now transmits still
  images (PNG/JPG/SVG/PDF/video-thumbnail) with its own kitty-graphics path that **zlib-compresses
  the pixels** (`o=z`) instead of sending raw RGBA. konoma's own work to show an image was already
  ~37 ms; the multi-second wait was the terminal receiving several MB of escape data. Compression
  cuts that transfer 2× for photos and ~50× for the screenshots and diagrams typical of AI
  pair-programming — the whole point of the tool. Zoom/pan and the fit geometry are unchanged, and
  non-kitty terminals (sixel/iTerm2/halfblocks) are unaffected. See
  `docs/PERF-IMAGE-TRANSFER-2026-07.md` for the measurements.
- **Previews are no longer rebuilt on unrelated file changes.** A filesystem event used to re-read
  and re-render whatever was on screen no matter which file changed, so an agent writing to `src/`
  repeatedly re-rendered an unrelated Markdown document (or re-parsed a large CSV). The preview now
  reloads only when the previewed file itself changed, when the change cannot be attributed (a
  commit, a checkout, a `.git`-only event), or when a git diff is on screen — external edits to what
  you are looking at still appear immediately.
- **The published crate is much smaller** — 6.1 MiB / 127 files down to 2.7 MiB / 99 files. The
  documentation site (`site/`, published to GitHub Pages) and a 1.8 MB auto-generated 52k-line
  scrolling-performance sample are no longer packaged. Nothing that konoma reads at build or run
  time was removed.

## [0.16.0] - 2026-07-20

### Added
- **Heading outline / jump panel.** Press `o` in a Markdown preview to open an outline of the
  document's headings (indented by level); `j`/`k`/`g`/`G` move, `Enter` scrolls the preview to the
  selected heading, `o`/`q`/`Esc` close.
- **Bare URL & email autolinking in Markdown previews** (GFM autolink). A plain `https://…`,
  `www.…`, or `foo@bar.com` now becomes a focusable link (`Tab` to it, `Enter` opens it), like
  GitHub. Never applied inside code spans or code fences. Toggle with `[ui] md_autolink`.
- **GitHub-style alerts.** `> [!NOTE]` / `[!TIP]` / `[!IMPORTANT]` / `[!WARNING]` / `[!CAUTION]`
  (case-insensitive, plus common aliases, with an optional inline title) render as colored
  callout boxes with an icon and label instead of a plain blockquote. Toggle with `[ui] md_alerts`.
- **Emoji shortcodes.** `:rocket:`, `:sparkles:`, `:+1:`, … are converted to real Unicode emoji
  in Markdown previews, like GitHub. Shortcodes with no Unicode equivalent (GitHub-custom like
  `:shipit:`) and shortcodes inside code stay literal. Toggle with `[ui] md_emoji`.
- **In-page anchor jumps.** A Markdown link to a heading (`[x](#slug)`) now scrolls the preview to
  that heading instead of flashing "not supported" (GitHub-style slugs, with duplicate
  disambiguation). Works via `Tab` + `Enter` like any other link.
- **YAML front matter** is recognized (`---` … `---` at the very start) and shown as a compact dim
  metadata block instead of a rule + raw YAML. Toggle with `[ui] md_frontmatter`.
- **GFM footnotes.** `text[^1]` references render as superscript numbers and the `[^1]: …`
  definitions are collected into a numbered footnotes section at the end. Toggle with
  `[ui] md_footnotes`.
- **Inline HTML** that GitHub renders but the Markdown engine strips: `<del>`/`<s>`/`<strike>` as
  strikethrough, `<kbd>` as an inline-code keycap, `<sup>`/`<sub>` as Unicode, `<br>` as a hard line
  break. Toggle with `[ui] md_inline_html`.
- **Collapsible `<details>`.** `<details>`/`<summary>` blocks render as a collapsible section with
  a `▸`/`▾` disclosure marker; `Tab` focuses the summary and `Space`/`Enter` toggles it open/closed.
  By default the `open` attribute is honored like GitHub (`<details>` collapsed, `<details open>`
  expanded); force a start state with `[ui] md_details` (`"auto"` / `"open"` / `"closed"`).
- **LaTeX math rendering.** `$…$` / `\(…\)` (inline) and `$$…$$` / `\[…\]` (display) render as
  rasterized images via RaTeX (pure Rust, KaTeX quality — no browser/Node), rasterized in-process by
  the same resvg path as SVG/mermaid. A terminal cannot place an image mid-text, so inline math is
  lifted onto its own line; display math is centered. Currency (`$5 and $10`), code spans/fences, and
  escaped `\$` are never mistaken for math. Equations are painted in `[ui] math_color` (default a light
  gray) over a transparent background so they read on a dark terminal (RaTeX paints pure black); set a
  dark color on a light terminal. Toggle rendering with `[ui] math` (`"image"` / `"text"`); non-graphics
  terminals and render failures degrade to the raw LaTeX automatically.

### Changed
- **The bundled `samples/` are now English by default.** The walkthrough demos (`markdown.md`,
  `links.md`, `long-lines.txt`) are English; the Japanese versions live alongside them with a `.ja`
  suffix (`markdown.ja.md`, `links.ja.md`, `long-lines.ja.txt`), matching the existing
  `tutorial.md` / `tutorial.ja.md` convention. `japanese.txt` and the full-width cells in
  `sample.csv` stay as deliberate CJK-width demos.

## [0.15.1] - 2026-07-18

### Fixed
- **Mermaid previews survive tab switches.** Returning to a tab that was showing a `.mmd`
  image (or a full-screen fence diagram) re-rasterizes it instead of silently degrading to
  the Unicode text diagram / a false "cannot render" notice (the tab-restore path skipped
  mermaid kinds, and a stale media mtime blocked the reload fallback).
- **`Enter` on an inline diagram opens the right fence.** With an unsupported/broken fence
  earlier in the document (rendered as text), the focused diagram's ordinal drifted and
  `Enter` re-extracted a different fence's source — usually the broken one, showing a false
  error. Fence ordinals are now carried per placement in source order.
- **Diagram cache no longer grows unboundedly while an agent edits fences.** Fence rasters
  are keyed by content hash; entries whose fence no longer exists in the document are pruned
  on every re-decoration (previously they accumulated until you switched files).
- **Tab focus and in-place diagram zoom/pan are per-tab.** They no longer leak into another
  tab's document on switch (which could hijack `hjkl` for an invisible diagram), and are
  restored when you come back — same treatment as the full-screen image zoom.
- **`q` from a full-screen diagram returns instantly.** The inline-image cache is kept on
  same-file re-entry, so all fences no longer re-render (and the restored scroll/focus can
  no longer be clamped away by the transient loading layout).
- **A failed image encode no longer freezes that image and pins the busy spinner.** The
  encode worker now always reports back; a failure keeps the last good frame (or degrades
  to text if nothing was ever shown) instead of latching the in-flight flag forever and
  keeping the run loop polling at 16ms.
- **Scrolling a Markdown document with off-screen images no longer full-clears the terminal
  on every keypress.** The placeholder-orphan sweep now fires only when an actually drawn
  image moves, appears with prior residue, or leaves the screen.
- **Key-repeat `+` on a full-screen SVG/mermaid no longer spawns duplicate re-raster jobs**
  (one in flight at a time, converging to the latest zoom on arrival).
- **Diagrams larger than the 4096px raster cap are scaled down to fit** instead of being
  silently cropped at the right/bottom edge.
- **An empty ```` ```mermaid ```` fence no longer shows a stuck "loading" line** (it falls
  through to the text path like any other non-renderable fence).
- Zoomed inline diagrams scrolled off screen no longer consume `hjkl`/arrow keys (panning
  applies only while the diagram is visible; scroll back and panning resumes).
- Stale background render results (arriving after a file switch) are dropped instead of
  resurrecting cache entries and invalidating the current document's layout.
- The panic-message hook is now installed once with thread-local suppression, so concurrent
  diagram renders can no longer race the global hook swap and permanently silence panic
  messages.
- **A crashing background worker no longer freezes a preview on "Loading…" with the run loop
  polling at 16ms.** Media load, image decode, fence render, and remote fetch now run inside a
  panic-catching net (like the encode worker), so a pathological/corrupt file that makes
  resvg/`image` panic always reports back — the busy flag clears and the render degrades to
  text (idle CPU stays 0%).
- **git graph decoration (base pin, legend, visible branches, priority order) is now
  per-tab**, matching the graph rows themselves — switching between two tabs both in graph
  view no longer shows one tab's graph with the other tab's legend/`base:` title.
- **The remote inline-image disk cache is now bounded** (`~/.cache/konoma/remote-images`,
  256 newest files) instead of growing for the machine's lifetime.

### Changed
- The inline-diagram caption and focus frame are now localized (Japanese "Enter: 全画面" etc.).
- `?` help, `docs/KEYMAP.md`, and the configuration reference now document the inline-diagram
  keys (`Tab` focus, `Enter` full screen, `+`/`-`/`0` zoom, `hjkl` pan) and that the `mermaid`
  builtin renders as an image by default.
- `config.example.toml` now has English comments (the canonical, packaged copy). A
  Japanese-annotated copy is kept alongside it as `config.example.ja.toml`.

## [0.15.0] - 2026-07-17

### Added
- **Mermaid diagrams render as real images (`[ui] mermaid`, default `"image"`).** Diagrams are
  laid out and rasterized fully in-process (pure Rust — no browser, Node, or external tools),
  at mermaid.js quality including CJK labels. Standalone `.mmd`/`.mermaid` files open full
  screen with zoom/pan; ```mermaid fences inside Markdown render inline, join the `Tab` cycle,
  and `Enter` opens the focused diagram full screen (`q` returns to the exact spot in the
  document). Zooming re-rasterizes the diagram at the needed density on a worker thread, so it
  stays sharp instead of blowing up pixels — SVG file previews gain the same sharp zoom.
  Unsupported diagrams, render failures, and terminals without an image protocol degrade to the
  legacy Unicode text rendering automatically; `mermaid = "text"` keeps it everywhere.
  A focused inline diagram also zooms **in place**: `+`/`-` magnify within the reserved area
  (the document layout never shifts), `hjkl` pan while zoomed, `0` fits — with the same
  sharp re-rasterization, so zoomed diagrams stay crisp. The focused diagram is outlined with
  a cyan frame, the view auto-scrolls to show the whole diagram, and `[ui] mermaid_rows`
  (default 24) sets the target size of inline diagrams — including **scaling up** beyond the
  base raster (the density follows automatically, so bigger stays sharp). The initial view
  **fits the viewport**: in a window shorter than the target the diagram shrinks so the whole
  block is visible without scrolling, and inline diagrams always fill their reserved area
  centered (no off-center letterboxing). Diagrams use the
  mermaid.js **dark theme by default with a transparent background**, so they blend into the
  terminal instead of floating on a white card; `[ui] mermaid_theme` picks
  `dark`/`light`/`classic`/`forest`/`neutral`.

## [0.14.2] - 2026-07-16

### Fixed
- **Tab-session restore (`restore_tabs`) fidelity and robustness.** Restoring a saved session
  no longer:
  - focuses the wrong tab when an earlier tab's directory was deleted (the active index is now
    remapped across the dropped tabs, not just clamped);
  - reopens a tab that was showing a full-screen git diff as a plain content preview (the diff
    is persisted and reopened, falling back to a plain preview only when there is no diff);
  - loses the tree cursor on a hidden (dotfile) entry (hidden-file visibility is now persisted
    and applied before the tree is rebuilt);
  - computes `@`-references from the wrong base in the second and later restored tabs
    (each tab's start dir is persisted and restored);
  - leaves (and re-saves) a broken empty tree when a saved root exists but is unreadable
    (it rolls back to the launch directory);
  - risks losing not-yet-restored tabs if killed mid-restore (per-tab writes during restore are
    suppressed; one complete write happens at the end);
  - risks losing the entire saved session to a truncated file on a crash mid-write (the session
    file is now written atomically via a temp file + rename).

## [0.14.1] - 2026-07-15

### Changed
- **crates.io metadata repositioned for discovery.** Keywords are now
  `tui, file-manager, preview, ai, agent` (dropping the dead `kitty-graphics`
  tag and the library-oriented `ratatui`), the description leads with the
  AI pair-programming positioning and the headline features, and the crate
  is additionally listed under the `filesystem` category. The README tagline
  matches. No code changes.

## [0.14.0] - 2026-07-15

### Added
- **Page through files without leaving the preview (`Ctrl-n` / `Ctrl-p`).** While previewing,
  jump straight to the next / previous **file** in tree display order — directories are skipped,
  files inside expanded subfolders are included, the ends wrap around, and the tree cursor follows
  (so `q` drops you on the file you were looking at). Works across all preview kinds (text/code,
  Markdown, images, PDF, CSV/TSV tables — a PDF keeps `J`/`K` for its pages). Configurable as
  `preview_next_file` / `preview_prev_file`.
- **Reopen the previous tab set per project (`[ui] restore_tabs`, default on).** Launching konoma
  in a directory restores the tabs that were open when it last exited there — each tab's root,
  tree cursor, and full-screen preview (a tab left previewing a file reopens as that preview).
  Sessions are saved on every tab open/close/switch and on quit, one file per start directory
  under `~/.config/konoma/sessions/`. Deleted roots/files degrade safely to the nearest valid
  state; set `restore_tabs = false` to always start fresh (nothing is read or written).

## [0.13.0] - 2026-07-14

### Changed
- **Large performance batch — identical rendering, much less work per keypress**
  (all numbers measured on release builds):
  - **Rendered Markdown/Mermaid/code previews now draw only the visible slice.** The decorated-line
    cache precomputes link collapsing, Tab items, and the wrap layout (per-line reflow prefix sums)
    once per file/width; each frame then clones only the on-screen lines and restyles only the
    focused line, instead of deep-cloning and re-flowing the whole document on every keypress.
    Scrolling a 5,000-line Markdown document: ~4.6 ms → ~0.1 ms per frame (~45×). Focus following
    and editor line mapping now read the cached layout (O(1) instead of re-flowing).
  - **Tree rebuilds are ~5× faster on large directories** (10k files: ~34 ms → ~6 ms per rebuild,
    which runs on every file-system event). Sort keys are lowercased once per entry instead of on
    every comparison, expanded-directory lookup is a hash set, and per-entry `stat` is skipped
    unless the sort key needs it (symlinks still resolve like before).
  - **Tab switching no longer deep-clones the restored tab.** The snapshot is moved out of the slot
    (the active slot is never read while a tab is active), halving the copy cost of a switch.
  - **Animated GIFs are capped at ~128 MiB of resident frames.** A pathological GIF (e.g. 1080p ×
    hundreds of frames ≈ 500 MB+) is now downscaled in halving steps instead of ballooning memory;
    every frame is kept, so the animation stays complete. Typical GIFs are untouched.
  - **Windowed text previews cache more.** Plain-text windows are cached like highlighted ones
    (no per-frame file re-read), and the end-of-file scroll clamp is memoized (no per-frame EOF
    seek+scan).
  - **Tree detail columns (`ui.details`) cache their cells** per tree generation, so the per-row
    `stat` (and the `items` column's directory listing) no longer runs on every keypress.
  - **Fenced code blocks in Markdown cache their finished highlight** (bounded LRU), so follow-mode
    rebuilds and width changes re-highlight only fences that actually changed.
  - **Release builds use a single codegen unit** (with the existing fat LTO) for a small
    across-the-board speedup.

## [0.12.0] - 2026-07-13

### Added
- **Duplicate a file or folder in place (`Space→D`).** Duplicates the cursor entry (or the whole
  selection) next to itself with a collision-free name — `note.md` → `note copy.md`, then
  `note copy 2.md` — reusing the existing copy machinery, so folders are duplicated recursively and
  symlinks are copied as links. The new item is revealed and selected. Bound in the `Space` file
  leader as `file_duplicate`.

### Fixed
- **A stale git change marker after an external/agent commit now clears.** While you previewed a file,
  an AI agent committing in the background could leave the tree's change marker (`M`, …) stuck until
  you navigated across a directory (`h`/`l`). Two causes: (1) the watcher swallowed `.git/*.lock`-only
  events to break an old self-feedback loop where konoma's own `git status` created `.git/index.lock`
  — but since `--no-optional-locks` (0.9.0) konoma's git reads take no locks, so a `.git` lock event
  now only signals an *external* git op, and swallowing it hid the agent's commit (FSEvents can
  coalesce a commit down to lock-only churn); (2) returning to the tree did not re-check git status
  (it only refetched on a directory change). konoma now reacts to `.git` lock churn (safe — it stays
  lock-free, so no feedback loop) and re-verifies git status whenever the tree becomes visible again,
  so the marker is fresh both live and on return. Idle CPU is unchanged.
- **External/agent edits to a file shown outside the tree root are now detected.** The file watcher
  only watched `app.root` recursively, and the preview reload fires on any event under it — so a file
  displayed *outside* the root received no change events and its preview/diff went stale on an
  external (AI) edit, with no recovery. This hit a global-bookmark preview (a bookmarked file usually
  lives outside the current tree) and the repo-wide git view when the root is a repo subdirectory
  (diffing a changed file above the root). Your own `e` edit still showed up (it reloads on editor
  return), so the symptom was "my edits appear but the AI's don't". konoma now also watches the shown
  file's directory (non-recursive) whenever it lives outside the root, updating the watch as the shown
  file changes and dropping it on return to the tree. Idle CPU is unchanged (the watch is added only
  when it changes).
- **A preview reload is no longer skipped when the tree rebuild fails.** In `refresh_fs`, the preview
  (and git-view) reload used to sit behind the tree rebuild's `?`, so a transient directory-read
  failure — e.g. an expanded subdirectory briefly unreadable while an agent rewrites files — would
  drop the preview refresh for that event. The reloads now run regardless (they only need
  `preview_path` / git state, not a fresh tree); the tree error is still surfaced.

## [0.11.3] - 2026-07-10

### Added
- **Open the tree entry under the cursor in a new tab (`Ctrl-t`)**: in the tree, `Ctrl-t` opens the
  selected entry in a new foreground tab, leaving the current tab untouched — a file opens as a
  preview, a directory becomes the new tab's root. `Enter`/`l` still open in the current tab. This
  mirrors `Ctrl-t` in the Markdown preview ("open this in a new tab") and pairs with global `t` (new
  empty tab). Bound in `[keys.tree]` as `open_in_new_tab`.

## [0.11.2] - 2026-07-10

### Changed
- **`e` on a rendered-Markdown preview now opens at the Tab-focused item** (link, checkbox, or code
  block) when that focus is on screen, instead of the top of the view. So if you `Tab` to a checkbox
  and press `e`, the editor lands on that checkbox's line. If nothing is focused, or the focus has
  been scrolled out of view, it still opens at the top-of-view line as before.

## [0.11.1] - 2026-07-09

### Fixed
- **`e` on a scrolled rendered-Markdown preview now opens the editor at the spot you were reading**,
  at the top of the editor window — not buried at the top of the file. Two problems were fixed:
  - *Landing line.* Rendered Markdown reflows the source, so it is not a windowed preview and used to
    pass no line to the editor. It now starts from a proportional estimate of the source line at the
    top of the view, then refines it by content: it searches the source for the text on screen (a
    single decorated span carries no Markdown markers, so it is a verbatim substring of the source)
    and lands on the matching line closest to the estimate. On a heavily-wrapping document this is
    exact where the plain proportional estimate would undershoot by several lines. Rendering is
    untouched; if nothing matches it falls back to the estimate.
  - *Editor scroll.* The vim family now also gets `+normal! zt`, scrolling the target line to the top
    of the window so it matches konoma's top-of-view. vim otherwise leaves the window at the file top
    when the line fits on the first screen, burying the cursor mid-screen.

  Windowed previews (plain text, code, raw Markdown via `R`) still open at the exact caret line;
  Mermaid and images still open at the top.

## [0.11.0] - 2026-07-08

### Added
- **Open a Markdown link in a new tab (`Ctrl-t`)**: with a link focused (`Tab`), `Ctrl-t` opens its
  target in a new foreground tab, leaving the document you were reading intact in its own tab
  (`[`/`]` to switch back). `Enter` still opens in the current tab, and URLs still open in the
  default browser either way. `Ctrl-t` follows the TUI convention (fzf/Telescope) and konoma's
  `t`=new tab, and — unlike `Ctrl+Enter` — works reliably in every terminal and under tmux. Bound in
  `[keys.preview_text]` as `open_link_new_tab`.
- **Paste-to-jump (`P`)**: read a path or a GitHub link from the clipboard and jump straight to it —
  the tree deep-reveals it and a preview opens, so you no longer have to hand-navigate from a link
  someone shared. It understands local absolute/relative paths, GitHub `blob`/`raw` URLs, and
  `#L123` / `:123` line anchors (Code/Text and raw-Markdown previews scroll to the line). GitHub URLs
  resolve by finding the longest trailing path that exists in your checkout, so a differing
  repository name or a slashy branch name still opens the right file. When the target lies outside
  the current root, konoma switches root to the target's repository working tree. konoma's own
  `@path#L` reference copy pastes straight back in. Anything unparseable or missing degrades to a
  flash. Bound in `[keys.global]` as `paste_jump`.
- **Bookmark overwrite confirmation.** Registering a bookmark (`m`) onto a key that already points to
  a **different** path now opens a confirmation dialog (`y`/`Enter` = overwrite, `n`/`Esc` = cancel)
  showing the existing target and the new one, so a mistyped letter no longer silently clobbers a
  saved location. Re-registering the same path or an unused key never prompts. Controlled by the new
  `[ui] confirm_bookmark_overwrite` option (default `true`); set it to `false` to overwrite silently.
- **Editing from a preview opens at the on-screen line.** Pressing `e` in a windowed preview (plain
  text, code, or raw Markdown via `R`) now launches the external editor **at the caret line** instead
  of the top, so you land where you were reading. `[editor]` templates gain a `{line}` token (next to
  `{path}`); without it, common editors are handled automatically (vim family `+N`, VS Code
  `-g path:N`, Sublime/Helix `path:N`). Rendered Markdown/Mermaid reflow the source, so they still open
  at the top — press `R` first for an exact-line open.

### Changed
- **Markdown code-block copy moved into the `y` menu.** Focusing a code block (`Tab`) and pressing `y`
  no longer copies it immediately (which shadowed the normal path-copy `y`); instead the copy which-key
  menu now shows a `c:code block` entry alongside the path options, so `y c` copies the block and the
  path-copy commands stay reachable. The entry appears only while a code block is focused.

### Fixed
- **Switching to a tab now reloads it from disk.** The file watcher only watches the active tab's
  root, so a tab left in the background could show a stale tree (files created/deleted/renamed while
  away were missing), stale git status, and stale change gutters/diffs. Activating a tab now runs the
  same refresh used for filesystem events — rebuilding the tree, refreshing git status and the
  diff/gutter caches, and reloading the preview — so the tab reflects the current filesystem. The
  heavy ignore-set is not recomputed on switch (it is refreshed lazily per repository), and preview
  scroll/zoom/table-cursor positions are preserved.

## [0.10.0] - 2026-07-08

### Added
- Markdown preview: **code blocks are now `Tab`-focusable and copy with `y`**. `Tab`/`⇧Tab`
  cycles through links, checkboxes and fenced code blocks in document order; focusing a code
  block reverses its header line, and `y` (the same copy key used everywhere else) copies the
  block's **raw source** (unhighlighted, fence contents only) to the clipboard — no which-key
  menu, just one press. The footer shows `y copy code` while a block is focused. No mouse capture
  is used, so the terminal's own text selection keeps working.

## [0.9.1] - 2026-07-08

### Fixed
- With soft-wrap on, `Tab` focus in a Markdown preview did not scroll the view when
  the next link/checkbox was off-screen. The renderer clamps scrolling in visual
  (post-wrap) rows, but the focus-follow compared the item's logical line against
  that visual offset — once long wrapped paragraphs pushed the two apart, the check
  always thought the item was still visible. Focus-follow now converts the item's
  position with the exact same reflow the renderer uses.

## [0.9.0] - 2026-07-07

### Fixed
- The panic guard added in 0.8.0 was too blunt: one problematic construct (e.g. a
  loose list containing task items, which panics the underlying tui-markdown) made
  konoma render the **whole document section** as plain undecorated text. The guard
  now retries by bisecting the section at blank lines (never inside code fences), so
  in practice the entire document renders decorated and at worst only the single
  offending paragraph degrades.
- Running `git pull` (or any locking git command) in a repository konoma was watching
  could fail with `Unable to create .git/index.lock: File exists`. konoma refreshes
  its status on every file-system event, and plain `git status` takes the optional
  index lock to write back the refreshed stat cache — during a pull's burst of file
  events the two raced. All of konoma's background reads now pass
  `--no-optional-locks` (the git facility built for background tooling, git 2.15+),
  so they never take the index lock; a regression test pins that reads leave
  `.git/index` untouched.

### Changed
- `w` no longer closes the tab (it is unbound by default). Closing a tab had two
  keys, and for vim users `w` is word-motion muscle memory — an accidental press
  closed a tab. Closing is unified on `q` in the tree (the last tab quits, behind
  the usual confirmation); inside the tab list the close key is now `d`. Rebind
  with `[keys.global] w = "tab_close"` if you want the old behavior back.

### Added
- Tab list (`T`, from any screen): every tab on one popup — number, name and root
  path, the active tab marked. `1`-`9`/`Enter` switch, `w` closes the **selected**
  tab (the list stays open; the last tab refuses), `T`/`q`/`Esc` close the list.
- The tab bar now handles overflow: when tabs don't fit, it shows a window centered
  on the active tab with `‹n` / `n›` markers for the tabs hidden on each side — the
  active tab can no longer scroll out of sight.

### Fixed
- The tab bar no longer runs under the top-right context/status area on the shared
  top row (its layout budget now excludes that width).
- Keymap validation: a built-in per-screen specialization of a global key (like `w`
  in the tab list) is no longer flagged/stripped; a user override of such a key now
  falls back to the built-in specialization instead of the global action.

## [0.8.0] - 2026-07-07

### Fixed
- With soft-wrap on (`ui.wrap = true`), a Markdown code-block line longer than the
  screen broke the block's left `▎` gutter and background band: wrapping was left to
  the terminal paragraph, so continuation rows started bare. Code-block lines are now
  pre-wrapped by the renderer itself (CJK-aware, syntax colors preserved across the
  split), so every visual row carries the gutter and the full-width band. `ui.wrap =
  false` keeps long lines intact for horizontal scrolling, as before.

### Added
- A background-activity indicator (`ui.busy_indicator`, default on): while something
  runs off the UI thread — the git-ignored scan, media decoding, syntax-highlight
  warm-up, inline-image fetches — the top-right shows a small spinner with the job
  name (`⠋ git scan`, plus `+n` when several run at once) and disappears when done.
  The indicator is derived from the jobs' own state (nothing to leak or get stuck)
  and only schedules animation frames while active, so an idle konoma still costs
  zero redraws and 0.0% CPU.

### Added
- Documentation site at <https://lesim-co-ltd.github.io/konoma/> (English and Japanese):
  getting started, scenario guides (AI-agent workflow, previews, git, files), and full
  configuration/keymap references. Built with Astro Starlight from `site/`, deployed by
  the `Docs` workflow.
- A hands-on tutorial designed to be read inside konoma — `samples/tutorial.md` /
  `samples/tutorial.ja.md` — with links you can follow and checkboxes you can toggle.
- `CONFIGURATION.md` — a full configuration reference (every `[ui]` option, colors,
  preview rules, editor/git integration, and the complete keybinding model), linked
  from the README.

### Fixed
- A Markdown preview could crash the app on inputs that panic the underlying
  tui-markdown renderer (e.g. a loose list followed by a task-list item, still present
  in tui-markdown 0.3.8). konoma now catches the panic and degrades that text segment
  to plain lines instead — no input can crash the preview (design principle #3).

## [0.7.0] - 2026-07-07

### Added
- Bookmarks can be set from a preview: `m` while previewing a file (text/Markdown, image,
  CSV table) bookmarks **the previewed file** (not the tree cursor, which can lag behind
  after bookmark jumps or follow mode), and `'` opens the bookmark list on top of the
  preview. Same letters, same list, same jumps as in the tree.

### Fixed
- Global (uppercase) bookmarks now display their absolute location (`~`-shortened, e.g.
  `~/.vimrc`) in the list and in the registration notice. They were shown relative to the
  current directory (`../../.vimrc`), which is unreadable for targets outside the tree.
  Storage was always absolute — this is a display fix; local bookmarks keep the contextual
  relative form.

## [0.6.0] - 2026-07-06

### Fixed
- Task checkboxes no longer render as Unicode `☐`/`☑` (added in 0.5.1). Those code points are
  East-Asian-Neutral (1 terminal cell) but CJK fallback fonts draw them double width, so the
  glyph clipped into the next cell and the new focus highlight covered only its left half.
  Checkboxes now follow the tree-icon policy: a Nerd Font checkbox icon when `ui.icons` is
  on, plain `[ ]` / `[x]` otherwise. The marker span also includes the space that follows it,
  so the focus highlight covers glyph + space — fonts that draw Nerd Font glyphs double width
  (HackGen NF and friends serve icons from the primary font at full width) get the whole
  glyph inside the highlighted area instead of a half-covered one.

### Added
- Markdown task-list checkboxes are now interactive: `Tab`/`Shift-Tab` walks links **and**
  checkboxes in one document-order cycle, and `Space` (or `Enter`) toggles the focused
  checkbox by writing the single state character back to the source file. The write is
  verified first — the file is re-scanned and the toggle is cancelled (with a notice and a
  reload) if the file changed on disk in the meantime, so it cannot clobber a concurrent
  external edit (e.g. an AI agent editing the same file). Code fences, HTML blocks and
  tables are excluded exactly like the renderer excludes them. Toggling never happens in
  raw-source (`R`) view.
- `ui.md_task_states` — configurable task states cycled by `Space`, in order (default
  `[" ", "x"]`). E.g. `[" ", "/", "x"]` adds an Obsidian-style "in progress" state:
  custom states render in bracket form (`[/]`) and are recognized as toggleable markers.
  Invalid configs (multi-char entries, fewer than two states) fall back to the default.
- The bookmark list now opens on the first `'` press (which-key style; the old invisible
  "waiting for a letter" state is gone, `''` is no longer needed). Inside the list a plain
  letter jumps straight to that bookmark (a-z local / A-Z global; dir → new root, file →
  preview; unknown letters flash and keep the list open). Edit/delete moved to `Ctrl-e` /
  `Ctrl-d` so every letter stays available as a bookmark name; `'`, `q` or `Esc` closes.
  (Letters taken by list/global keys — `j`/`k`/`q`, tab keys, `F`, `Q` — are reachable via
  `j`/`k` + `Enter`.) `m` (set bookmark) is unchanged.

## [0.5.1] - 2026-07-06

### Fixed
- Links inside Markdown tables now render as links. konoma draws GFM tables with its own
  box-drawing renderer (tui-markdown collapses them), and that renderer treated cell text
  as plain strings — so `[label](url)` showed as raw Markdown. Cells are now parsed for
  inline links: the label renders in link style (blue underline), Tab focuses it and
  Enter opens the target just like paragraph links, and column alignment stays exact
  (widths are measured on the displayed label, CJK included; labels stay atomic when a
  cell wraps). A CommonMark title (`[t](./x.md "Title")`) and `<...>`-wrapped
  destinations are reduced to the plain target so Enter opens the right file.
  Images (`![alt](url)`) and unmatched brackets are left as text.
- Markdown rendering audit fixes (a GFM sweep of the whole preview):
  - An escaped pipe (`\|`) inside a table cell no longer splits the cell (GFM treats it
    as a literal `|`; previously it grew a ghost column).
  - `**bold**`, `*italic*`, `` `code` `` and `~~strike~~` inside table cells now render
    styled instead of showing their raw markers (flat, GFM-flanking-aware — `2 * 3 * 4`
    stays literal).
  - Table alignment colons (`:---`, `:---:`, `---:`) are respected: cells pad
    left/center/right per column instead of always left.
  - HTML blocks such as `<details>` no longer disappear silently: their tag-stripped
    text is shown (entities decoded; `<!-- comments -->` stay hidden). Autolinks like
    `<https://…>` are unaffected.
  - A thematic break (`---`) renders as a full-width rule instead of literal dashes.
  - Task-list checkboxes render as `☐` / `☑` instead of raw `[ ]` / `[x]`.
  - Table-cell links get the same link icon as paragraph links when `ui.icons` is on
    (the icon is included in the column-width math, so alignment stays exact).

### Changed
- `samples/m3-demo.md` is renamed to `samples/markdown.md` (the old name referred to an
  internal milestone). The links demo (`samples/links.md`) gains a table-links section,
  and the Markdown demo gains sections for table alignment/inline styles/escaped pipes,
  horizontal rules, task lists, and HTML blocks — so every fix above can be seen in the
  samples.

## [0.5.0] - 2026-07-06

### Added
- **Agent Watch** — a set of features for konoma's core use case, sitting next to an AI
  coding agent (Claude Code) and reviewing what it does:
  - **Follow mode (`F`)**: while on, konoma automatically shows any file that changes
    on disk — watch the agent work in real time. By default the changed file opens as
    its **full-screen git diff** (`ui.follow_view = "diff"`): hunk-level before/after,
    the way dedicated agent-watching tools (hunk, livediff, diffpane) present edits;
    untracked files show as an all-added diff, and the diff refreshes in place while
    the same file keeps changing. Set `ui.follow_view = "file"` to open the normal
    content preview instead, **scrolled to the first changed hunk** (caret on the
    changed line, git gutter lighting up the edits) — files with no diff and media
    fall back to this view automatically. View switches between files are rate-limited
    (about one per second, latest change wins), so a burst of multi-file edits doesn't
    thrash the screen. Pressing any other key stops following (you took the keyboard
    back, Zed-style); one `F` re-enables it. Shown as a green `FOLLOW` chip.
    Repository internals (`.git`), gitignored and hidden files are not followed.
  - **Changed-files view (`C`)**: toggles the tree into a flat list of the files with
    uncommitted git changes (relative paths, status markers, live-updated) — review an
    agent's work top to bottom without hunting through the tree. `n` / `N` jump to the
    next/previous changed file from the normal tree too, expanding collapsed
    directories as needed and wrapping around.
  - **`n` / `N` inside the diff view**: switch straight to the next/previous changed
    file's diff without leaving the view (wraps; the title shows your position as
    `(2/5)`), so reviewing a multi-file change is one keystroke per file — the
    hunk/lazygit-style review loop. The tree cursor follows, and `q` still returns to
    wherever the diff was opened from (tree or git hub). **The navigation scope depends
    on how the diff was opened**: a follow-opened diff cycles only the files changed
    during the current follow session ("what the agent just did" — pre-existing
    uncommitted changes don't get in the way; the session resets each time `F` is
    turned on), while a diff opened from the tree (`d`) or the git hub cycles the full
    uncommitted change set.
  - **`@path` references for the conversation**: `y` → `@` copies an `@relative/path`
    reference (Claude Code's file-context syntax) for the selected entry, and `Y` in a
    text preview copies `@path#L12` / `@path#L12-34` for the caret line or the
    `v`/`V` selection — paste it into the agent chat to point at an exact spot.
  - All keys are rebindable (`toggle_follow`, `toggle_changed_filter`,
    `jump_next_change`, `jump_prev_change`, `copy_at_ref`,
    `preview_copy_selection_ref`).

## [0.4.2] - 2026-07-03

### Added
- Markdown/Mermaid raw-source toggle (`R`). Markdown and Mermaid previews are reflowed
  when rendered, so their on-screen lines don't map to the file and range selection was
  disabled for them. Pressing `R` now switches a Markdown/Mermaid preview to its raw
  source — shown windowed and syntax-highlighted like a code file, with the title marked
  `· raw source` — where the 2D caret selection/copy works against the real file text
  (`v`/`V` → `y`). Press `R` again to return to the decorated render. The mode is kept
  per tab.

## [0.4.1] - 2026-07-03

### Fixed
- Much broader syntax highlighting for the files you inspect from the CLI. Previously
  only a fixed list of extensions was colored; anything else (including many languages
  and every extensionless config file) was shown as plain text, because the syntax was
  resolved solely from the file extension — which is empty for a leading-dot name like
  `.bashrc`. The syntax is now resolved by extension, then by **file name**, then by
  first line, so dotfiles and named files are colored too: `.bashrc`, `.zshrc`,
  `.gitconfig`, `Makefile`, `Dockerfile`, `.env`, `.gitignore`, `Cargo.lock`, `go.mod`,
  logs, diffs/patches, and every language two-face knows (Ruby, Java, Kotlin, Swift,
  PHP, Lua, SQL, HTML/CSS, …). A small alias map also covers close relatives that lack a
  dedicated grammar — `.dockerignore`/`.npmignore` (→ Git Ignore) and `.jsonc`/`.json5`
  (→ JSON). Genuinely plain text (a `.txt`/`README` with no matching syntax) still
  renders without coloring.

## [0.4.0] - 2026-07-03

### Added
- CSV/TSV table preview: `.csv` / `.tsv` files render as an aligned grid with a fixed
  header row, rainbow (per-column) colors, and a movable cell cursor — the way csvlens
  and Rainbow CSV present tabular data. Parsing goes through the `csv` crate, so quoted
  commas, embedded newlines, ragged (variable-column) rows, and full-width (CJK) cells
  are handled correctly; a file that fails to parse degrades to a raw-text preview.
  Navigate cells with `h`/`j`/`k`/`l` (`g`/`G` = first/last row, `0`/`$` = first/last
  column), and copy with `y` → `c` (cell) / `r` (row) / `C` (column) / `f` (full path).
- `[ui] csv_rainbow` config option (default `true`) to toggle the rainbow column colors.
- Range selection + copy in code/text previews with a vim-style 2D caret: a block caret
  moves by line (`j`/`k`, the window following at the edges) and by column (`h`/`l`,
  `0`/`$` for line start/end, the view following horizontally when not wrapping). `v`
  starts a **charwise** selection (an exact character range across lines) and `V` a
  **linewise** selection (whole logical lines); the caret extends the range and `y`
  copies it to the clipboard — the real file text, not the wrapped display, ideal for
  pasting a precise snippet elsewhere. `Esc`/`v`/`V`/`q` cancel. Applies to windowed
  code/text previews (Markdown/Mermaid are reflowed and excluded).

### Changed
- At the tree top level, `q` now closes the current tab when more than one tab is open,
  and only quits the app once the last tab remains (with the usual quit confirmation).
  `Q` still quits the whole app from anywhere. The tree footer reflects this — it shows
  `q: close tab` plus `Q: quit` while multiple tabs are open, and `q: quit` otherwise.

## [0.3.0]

### Added
- Editor-style git change gutter in code/text previews (Zed/VS Code style): a
  one-cell marker to the left of the line-number column shows added, modified,
  and deleted lines at a glance. Distinct from the full-screen `d` diff view.
  Green `▌` marks added lines, amber `▌` modified lines, and a red `▔` sits on
  the top edge of the line just below a removed block, so a deletion reads as
  "removed between these rows" without disturbing line spacing. A deletion that
  is contiguous with an add/modify folds into the modified marker (matching Zed).
- `[ui] git_gutter` config option (default `true`) to toggle the gutter. Files
  with no changes and non-repositories keep their previous layout unchanged.

## [0.2.0]

### Added
- Inline image preview inside Markdown: block-level images (Markdown `![](…)` and
  HTML `<img>`) render in the flow of the document via kitty graphics, decoded off
  the UI thread. A dim `🖼 alt` placeholder reserves the space until the image is ready.
- Remote images: `http(s)://` images are downloaded with the system `curl` into an
  on-disk cache (`~/.cache/konoma/remote-images`) and then rendered like local files —
  the kind of screenshots and badges READMEs show on GitHub. SVG badges/logos are
  rasterized with resvg. A `loading…` line shows while fetching; unreachable hosts,
  non-image responses, and missing files degrade to a text placeholder (principle #3).
- Partially-scrolled inline images are drawn clipped to the viewport (their visible
  band is cropped and encoded) instead of being hidden, so large/stacked images stay
  visible while scrolling.
- `samples/images.md` demonstrating local, HTML, remote, and fallback cases.

### Changed
- Inline-image encoding (resize + protocol) runs on a dedicated worker thread, so the
  UI never blocks while an image is prepared or re-clipped during scrolling.

## [0.1.1]

### Added
- Prebuilt binaries for macOS (Apple Silicon / Intel) and Linux (`x86_64`) attached
  to each GitHub Release, with `cargo binstall konoma` support.
- CI verifies builds on Linux and Windows in addition to macOS.

### Notes
- Windows is intentionally not built: konoma uses Unix-only standard-library APIs,
  and Windows terminals lack the kitty graphics protocol the previews rely on.
- Linux support is experimental — it builds in CI, but its runtime (previews,
  clipboard, trash) is not yet verified.

## [0.1.0]

Initial release.

### Added
- Tree view and full-screen preview with mode transitions (Tree ⇄ Preview), and a
  safe `[can not preview]` fallback for unsupported formats.
- Config-driven preview delegation (built-in renderers or external commands).
- Full-screen image preview via the kitty graphics protocol with zoom/pan, GIF
  animation, and SVG rendering.
- Markdown / Mermaid rendering and syntax-highlighted code preview.
- Video thumbnails (representative frame; no in-terminal playback) and multi-page
  PDF preview (one page at a time; `J`/`K` to navigate).
- In-app git suite: status, diff, log, a custom commit-graph renderer, branches,
  and commits.
- File manager: create / rename / delete (trash by default) / copy / move, plus
  search, bookmarks, and sorting, with confirmation dialogs for destructive actions.
- Tabs, path copy, a fully configurable keymap with conflict detection, and an
  optional quit-confirmation dialog.

[Unreleased]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.32.1...HEAD
[0.32.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.32.0...v0.32.1
[0.32.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.31.2...v0.32.0
[0.31.2]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.31.1...v0.31.2
[0.31.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.31.0...v0.31.1
[0.31.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.30.0...v0.31.0
[0.30.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.29.0...v0.30.0
[0.29.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.28.6...v0.29.0
[0.28.6]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.28.5...v0.28.6
[0.28.5]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.28.4...v0.28.5
[0.28.4]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.28.3...v0.28.4
[0.28.3]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.28.2...v0.28.3
[0.28.2]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.28.1...v0.28.2
[0.28.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.28.0...v0.28.1
[0.28.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.27.0...v0.28.0
[0.27.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.26.5...v0.27.0
[0.26.5]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.26.4...v0.26.5
[0.26.4]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.26.3...v0.26.4
[0.26.3]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.26.2...v0.26.3
[0.26.2]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.26.1...v0.26.2
[0.26.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.26.0...v0.26.1
[0.26.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.25.0...v0.26.0
[0.25.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.24.1...v0.25.0
[0.24.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.24.0...v0.24.1
[0.24.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.23.9...v0.24.0
[0.23.9]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.23.8...v0.23.9
[0.23.8]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.23.6...v0.23.8
[0.23.6]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.23.5...v0.23.6
[0.23.5]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.23.4...v0.23.5
[0.23.4]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.23.3...v0.23.4
[0.23.3]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.23.2...v0.23.3
[0.23.2]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.23.1...v0.23.2
[0.23.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.23.0...v0.23.1
[0.23.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.22.2...v0.23.0
[0.22.2]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.22.1...v0.22.2
[0.22.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.22.0...v0.22.1
[0.22.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.18.8...v0.19.0
[0.18.8]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.18.6...v0.18.8
[0.18.6]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.18.1...v0.18.6
[0.18.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.15.1...v0.16.0
[0.15.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.15.0...v0.15.1
[0.15.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.14.2...v0.15.0
[0.14.2]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.14.1...v0.14.2
[0.14.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.14.0...v0.14.1
[0.14.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.11.3...v0.12.0
[0.11.3]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.11.2...v0.11.3
[0.11.2]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.11.1...v0.11.2
[0.11.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.11.0...v0.11.1
[0.11.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.9.1...v0.10.0
[0.9.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.4.2...v0.5.0
[0.4.2]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/LESIM-Co-Ltd/konoma/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/LESIM-Co-Ltd/konoma/releases/tag/v0.1.0
