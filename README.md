# MarkFast

A fast, native Markdown viewer and editor for Windows, macOS and Linux —
built with **Rust** on [FastFrame](https://fastframe.dev) ("egui on rails").

Opens instantly in **Preview** mode. Switch to **Edit** mode (Ctrl+E) and the
source styles itself live: `# Title` renders title-sized, `**bold**` renders
bold, code fences render in monospace blocks — the markers stay in the text,
so it is always a plain `.md` file on disk.

## Building

Rust 1.98+ (the `rust-toolchain.toml` pins it; rustup installs it on the
first build):

```sh
cargo build --release
```

The binary lands in `target/release/markfast` (`markfast.exe` on Windows).

## Installing (Windows, per user, no admin)

```sh
powershell -File scripts\install.ps1
```

Copies the exe to `%LOCALAPPDATA%\Programs\MarkFast`, registers
`MarkFast.Markdown` for `.md` and `.markdown` (default opener + "Open with"
menu entry, HKCU only), embeds the app icon (`assets/markfast.ico`, built by
`scripts/make-icon.ps1`), and notifies Explorer. The first double-click may
show Windows' "How do you want to open this file?" once — pick MarkFast and
Windows remembers. Undo with `scripts\uninstall.ps1`.

## Opening a file

- `markfast path\to\notes.md` from a terminal, or double-click via a file
  association.
- `Ctrl+O` — the native open dialog.
- Drag a `.md` file onto the window.

## Keys

| Key        | Action                              |
| ---------- | ----------------------------------- |
| `Ctrl+O`   | Open a file                         |
| `Ctrl+E`   | Toggle Preview / Edit               |
| `Ctrl+S`   | Save (writes through the atomic file writer) |
| `Ctrl+R`   | Re-read the file from disk          |
| `Esc`      | Dismiss the error strip             |

## How it is put together

```
src/
  main.rs      entry: CLI arg, dirs, logging, emoji, the shell + window
  app.rs       App state, one frame's draw (actions applied after drawing),
               the eframe window adapter, the shell Resident
  viewer.rs    preview: egui_commonmark in a ScrollArea
  editor.rs    editor: a Markdown scanner feeding a TextEdit::layouter,
               cached per (text, wrap width)
  theme.rs     fonts (fastframe-fonts Inter), text rendering (fastframe-text),
               emoji plugin, image loaders, system theme
  settings.rs  settings.json: window geometry + last open folder
```

FastFrame crates used: `fastframe-shell` (app lifecycle, window geometry),
`fastframe-graphics` (opens the window; explains a missing OpenGL instead of
dying), `fastframe-fonts` + `fastframe-text` (bundled Inter, platform text
rendering), `fastframe-emoji`, `fastframe-dirs`, `fastframe-file` (atomic,
off-thread writes), `fastframe-log`. The Markdown preview is
[`egui_commonmark`](https://github.com/lampsitter/egui_commonmark) 0.25
(tracks egui 0.36 — bump them together).

Settings live in `%APPDATA%\markfast\MarkFast\config\settings.json`; logs in
`%LOCALAPPDATA%\markfast\MarkFast\data\`.

## Iteration notes

1. **MVP — preview only**: open, render, drag & drop, geometry restore.
2. **Editor mode**: `TextEdit::layouter` + an incremental Markdown
   scanner → `LayoutJob` (headings scale, bold/italic/code/strike/links
   styled, markers dimmed). Save via the file writer, dirty marker in the
   title.
3. **Installed + file association**: icon embedded via `build.rs`, per-user
   install + `.md`/`.markdown` association (`scripts/install.ps1`).
4. **Reading design**: larger reading sizes (body 16.5 / heading 30), and a
   high-contrast palette for both themes — body text near full white in dark
   mode instead of egui's dim gray.
5. **Typographic fixes** (`third_party/`, wired via `[patch.crates-io]`):
   - `egui_commonmark_backend`: `**bold**` and headings now switch to
     Inter's semibold instance at the resolved size (upstream `strong()`
     only recolors in egui 0.36), inline code spans carry their own
     advance width (hair spaces + background expansion), so the pill's
     background never crowds the surrounding text, fenced code blocks keep
     the theme's own surface instead of the syntax theme's, and the code
     TextEdit reserves its rows in the monospace face — one-line blocks hug
     their text instead of leaving a gap below it.
   - `epaint`: italic glyphs shear at ~10° like drawn italics (upstream:
     25%), and text backgrounds tessellate as rounded rectangles, so inline
     code reads as a soft pill instead of a square.
   - `egui`: `RichText::expand_bg` setter (kept private upstream).
   All three are one-file patches over the exact crates.io versions; re-copy
   the crates and re-apply when bumping egui.
6. **Themes** ([src/themes.rs](src/themes.rs)): a picker in the top bar with
   persisted choice. **System** follows the OS with MarkFast's contrast
   palette. **Folio & Rag** (ported from the Obsidian theme,
   github.com/MisterG3079/Folio-Rag-Obsidian-Theme): Warm Espresso in dark
   with four ink accents (Terracotta, Sage, Ochre, Slate), Warm Cotton and
   Sunlit Vellum in light. Folio themes read prose in PT Serif (bundled,
   SIL OFL) — bold spans switch to its bold face, code stays monospace, and
   fenced blocks take the theme's own surface (`third_party` patch: the
   syntax theme no longer overrides `extreme_bg_color`).
7. Ideas for later: single-instance file forwarding
   (`fastframe-instance`, verbs `open <path>` / `show`), custom palettes
   (`fastframe-theme`), recent files, word wrap width preference, export to
   HTML/PDF.
