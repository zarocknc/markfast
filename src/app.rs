//! The application state, its window, and what one frame draws.
//!
//! The frame pattern is the framework's: draw first, collecting what the user
//! asked for as [`Action`]s, then apply the actions. Nothing mutates the app
//! from inside a borrowed view.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::TextBuffer;
use egui_commonmark::CommonMarkCache;

use crate::settings::Settings;
use crate::{editor, theme, viewer};

/// How long between settings writes, so a window drag does not queue one
/// every frame. The last write happens on exit.
const SAVE_EVERY: Duration = Duration::from_secs(2);

/// The app: one open document, its preview state, and what it remembers.
pub struct App {
    /// The app's folders, when the machine has a home directory.
    pub dirs: Option<fastframe_dirs::Dirs>,
    /// What to remember between runs.
    pub settings: Settings,
    /// Durable writes, queued off the UI thread.
    files: fastframe_file::Writer,
    /// The open Markdown file, if any.
    pub document: Option<Document>,
    /// What the window shows: the rendered document or its source.
    pub mode: Mode,
    /// The editor's layout cache.
    pub editor: editor::Editor,
    /// The editor should take focus on the next frame, after switching to it.
    focus_editor: bool,
    /// The preview's render cache: images and syntax-highlight state.
    pub cache: CommonMarkCache,
    /// An error to show until dismissed, such as a file that would not open.
    pub error: Option<String>,
    /// The title the window already carries, so the command goes out on
    /// change only.
    sent_title: Option<String>,
    /// The launch's file, opened on the first frame.
    launch_file: Option<PathBuf>,
    /// Settings changed since they were last written.
    settings_dirty: bool,
    /// When settings were last written.
    last_settings_save: Option<Instant>,
}

/// One open Markdown file.
pub struct Document {
    pub path: PathBuf,
    pub text: String,
    /// Edits not written to disk yet.
    pub dirty: bool,
}

/// What the window shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mode {
    /// The rendered document. The default: a viewer opens reading.
    #[default]
    Preview,
    /// The source, styled as it will read.
    Edit,
}

/// What one frame asks the app to do.
#[derive(Debug)]
pub enum Action {
    OpenDialog,
    OpenPath(PathBuf),
    Reload,
    DismissError,
    ToggleMode,
    Save,
}

impl App {
    pub fn new(
        dirs: Option<fastframe_dirs::Dirs>,
        settings: Settings,
        launch_file: Option<PathBuf>,
    ) -> Self {
        Self {
            dirs,
            settings,
            files: fastframe_file::Writer::new(),
            document: None,
            mode: Mode::default(),
            editor: editor::Editor::new(),
            focus_editor: false,
            cache: CommonMarkCache::default(),
            error: None,
            sent_title: None,
            launch_file,
            settings_dirty: false,
            last_settings_save: None,
        }
    }

    /// Per-window setup, before the first frame.
    pub fn attach(&mut self, ctx: &egui::Context) {
        theme::install(ctx);
        crate::themes::apply(ctx, &self.settings.theme);
    }

    /// Opens the file the launch carried, if there was one.
    pub fn open_launch_file(&mut self) {
        if let Some(path) = self.launch_file.take() {
            self.open_path(&path);
        }
    }

    /// Reads a file from disk and shows it. Markdown files are small enough
    /// that reading them synchronously stays instant; anything slower moves
    /// off the UI thread.
    pub fn open_path(&mut self, path: &Path) {
        match load_document(path) {
            Ok(document) => {
                // A fresh cache: the old document's images must not leak in.
                self.cache = CommonMarkCache::default();
                self.error = None;
                self.document = Some(document);
                if let Some(dir) = path.parent() {
                    self.settings.last_open_dir = Some(dir.to_path_buf());
                }
                self.mark_settings_dirty();
                log::info!("opened {}", path.display());
            }
            Err(error) => {
                self.error = Some(format!("Could not open {}: {error}", path.display()));
            }
        }
    }

    /// Re-reads the open file from disk.
    fn reload(&mut self) {
        let Some(path) = self.document.as_ref().map(|doc| doc.path.clone()) else {
            return;
        };
        self.open_path(&path);
    }

    /// The native open dialog. It blocks the UI thread while it shows, which
    /// a modal dialog may; the file is read when it returns.
    fn open_dialog(&mut self, frame: &mut eframe::Frame) {
        let mut dialog = rfd::FileDialog::new()
            .set_title("Open a Markdown file")
            .add_filter("Markdown", &["md", "markdown", "mdown", "mkdn", "txt"]);
        if let Some(dir) = self.settings.last_open_dir.clone() {
            dialog = dialog.set_directory(dir);
        }
        if let Some(window) = frame.winit_window() {
            dialog = dialog.set_parent(window.as_ref());
        }
        if let Some(path) = dialog.pick_file() {
            self.open_path(&path);
        }
    }

    /// Reads and draws one frame: the input, the panels, then the actions.
    pub fn frame(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let mut actions = self.handle_input(ui.ctx());
        self.draw(ui, &mut actions);
        for action in actions {
            self.perform(action, frame);
        }
    }

    /// The keyboard and the files dropped onto the window.
    fn handle_input(&mut self, ctx: &egui::Context) -> Vec<Action> {
        let mut actions = Vec::new();
        ctx.input_mut(|input| {
            if input.consume_key(egui::Modifiers::COMMAND, egui::Key::O) {
                actions.push(Action::OpenDialog);
            }
            if input.consume_key(egui::Modifiers::COMMAND, egui::Key::S) {
                actions.push(Action::Save);
            }
            if input.consume_key(egui::Modifiers::COMMAND, egui::Key::E) {
                actions.push(Action::ToggleMode);
            }
            if input.consume_key(egui::Modifiers::COMMAND, egui::Key::R) {
                actions.push(Action::Reload);
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                actions.push(Action::DismissError);
            }
        });

        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        if let Some(path) = dropped.iter().map(|file| file.path().to_path_buf()).next() {
            actions.push(Action::OpenPath(path));
        }
        actions
    }

    /// Draws the whole window: the top bar and the document, collecting what
    /// the user asked for along the way.
    fn draw(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        let dirty = self
            .document
            .as_ref()
            .is_some_and(|document| document.dirty);
        let mut topbar = egui::Panel::top("topbar");
        if let Some(fill) = crate::themes::bar_fill(&self.settings.theme) {
            topbar = topbar.frame(egui::Frame::side_top_panel(ui.style()).fill(fill));
        }
        topbar.show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Open…").clicked() {
                    actions.push(Action::OpenDialog);
                }
                if ui
                    .add_enabled(self.document.is_some(), egui::Button::new("Reload"))
                    .clicked()
                {
                    actions.push(Action::Reload);
                }
                ui.separator();
                match self.document.as_ref() {
                    Some(document) => {
                        let name = file_name(&document.path);
                        let marked = if dirty {
                            egui::RichText::new(format!("{name} •"))
                        } else {
                            egui::RichText::new(name)
                        };
                        let label = ui.label(marked.strong());
                        label.on_hover_text(document.path.display().to_string());
                    }
                    None => {
                        ui.weak("No file open");
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let is_edit = self.mode == Mode::Edit;
                    if ui.selectable_label(is_edit, "Edit").clicked() && !is_edit {
                        actions.push(Action::ToggleMode);
                    }
                    if ui.selectable_label(!is_edit, "Preview").clicked() && is_edit {
                        actions.push(Action::ToggleMode);
                    }
                    ui.separator();
                    if ui
                        .add_enabled(dirty, egui::Button::new("Save"))
                        .on_disabled_hover_text("No changes to save")
                        .clicked()
                    {
                        actions.push(Action::Save);
                    }
                    ui.separator();

                    // The theme picker: applies at once, remembers itself.
                    let mut theme = self.settings.theme.clone();
                    egui::ComboBox::from_id_salt("theme-picker")
                        .selected_text(crate::themes::label_of(&theme))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut theme,
                                crate::themes::SYSTEM.to_owned(),
                                "System — follows the OS",
                            );
                            for def in crate::themes::all() {
                                ui.selectable_value(&mut theme, def.id.to_owned(), def.label);
                            }
                        });
                    if theme != self.settings.theme {
                        self.settings.theme = theme;
                        crate::themes::apply(ui.ctx(), &self.settings.theme);
                        self.mark_settings_dirty();
                    }
                });
            });
            ui.add_space(6.0);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(error) = self.error.clone() {
                self.show_error(ui, &error, actions);
            }
            if self.document.is_none() {
                self.show_empty_state(ui, actions);
            } else if self.mode == Mode::Edit {
                self.show_editor(ui);
            } else {
                viewer::show(self, ui);
            }
        });

        self.update_title(ui.ctx());
    }

    /// The document's source, styled live. The markers stay in the text;
    /// egui draws them through the layouter.
    fn show_editor(&mut self, ui: &mut egui::Ui) {
        let App {
            document,
            editor,
            focus_editor,
            ..
        } = self;
        let Some(document) = document else {
            return;
        };

        egui::ScrollArea::vertical()
            .id_salt(("editor", &document.path))
            .auto_shrink(false)
            .show(ui, |ui| {
                egui::Frame::default()
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        let mut layouter =
                            |ui: &egui::Ui, buf: &dyn TextBuffer, wrap_width: f32| {
                                editor.galley_for(ui, buf.as_str(), wrap_width)
                            };
                        let response = egui::TextEdit::multiline(&mut document.text)
                            .id_salt(("editor-text", &document.path))
                            .desired_width(ui.available_width())
                            .desired_rows(24)
                            .layouter(&mut layouter)
                            .show(ui);
                        if response.response.changed() {
                            document.dirty = true;
                        }
                        if *focus_editor {
                            response.response.request_focus();
                        }
                    });
            });
        *focus_editor = false;
    }

    /// Queues the open document's text to disk and clears the marker. The
    /// write goes through the file writer, off the UI thread.
    fn save(&mut self) {
        let Some(document) = self.document.as_ref() else {
            return;
        };
        if !document.dirty {
            return;
        }
        let path = document.path.clone();
        let text = document.text.clone();
        self.files
            .write(&path, text, fastframe_file::Access::Default);
        if let Some(document) = self.document.as_mut() {
            document.dirty = false;
        }
        log::info!("saved {}", path.display());
    }

    /// A red strip at the top of the document, until dismissed.
    fn show_error(&mut self, ui: &mut egui::Ui, error: &str, actions: &mut Vec<Action>) {
        egui::Frame::default()
            .fill(ui.visuals().faint_bg_color)
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(ui.visuals().error_fg_color, "!");
                    ui.label(error);
                    if ui.small_button("Dismiss").clicked() {
                        actions.push(Action::DismissError);
                    }
                });
            });
        ui.add_space(6.0);
    }

    /// What a window with nothing open says.
    fn show_empty_state(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                ui.heading("MarkFast");
                ui.add_space(4.0);
                ui.label("A fast, native Markdown viewer.");
                ui.add_space(16.0);
                if ui
                    .button(egui::RichText::new("Open a Markdown file…").size(16.0))
                    .clicked()
                {
                    actions.push(Action::OpenDialog);
                }
                ui.add_space(8.0);
                ui.weak("or drop a .md file here — Ctrl+O opens the dialog");
            });
        });
    }

    /// The window title follows the document, with a marker for unsaved
    /// edits.
    fn update_title(&mut self, ctx: &egui::Context) {
        let dirty = self
            .document
            .as_ref()
            .is_some_and(|document| document.dirty);
        let title = match &self.document {
            Some(document) => format!(
                "{}{} — MarkFast",
                file_name(&document.path),
                if dirty { " •" } else { "" }
            ),
            None => "MarkFast".to_owned(),
        };
        if self.sent_title.as_deref() != Some(title.as_str()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.sent_title = Some(title);
        }
    }

    fn perform(&mut self, action: Action, frame: &mut eframe::Frame) {
        match action {
            Action::OpenDialog => self.open_dialog(frame),
            Action::OpenPath(path) => self.open_path(&path),
            Action::Reload => self.reload(),
            Action::DismissError => self.error = None,
            Action::ToggleMode => {
                self.mode = match self.mode {
                    Mode::Preview => Mode::Edit,
                    Mode::Edit => Mode::Preview,
                };
                self.focus_editor = self.mode == Mode::Edit;
            }
            Action::Save => self.save(),
        }
    }

    /// Runs even when the window is hidden or minimized: remembers the
    /// window's place, and writes the settings when they changed.
    pub fn background_frame(&mut self, ctx: &egui::Context) {
        let mut geometry = self.settings.window.geometry();
        if geometry.remember(ctx) {
            self.settings.window.size = geometry.size;
            self.settings.window.position = geometry.position;
            self.settings.window.maximized = geometry.maximized;
            self.mark_settings_dirty();
        }
        self.save_settings_if_due();
    }

    /// Runs when a window closes or the app exits: write what must survive,
    /// and wait for the file writer's queue.
    pub fn save_and_flush(&mut self) {
        self.write_settings_now();
        self.files.flush(fastframe_file::FLUSH_TIMEOUT);
    }

    fn mark_settings_dirty(&mut self) {
        self.settings_dirty = true;
    }

    fn save_settings_if_due(&mut self) {
        if !self.settings_dirty {
            return;
        }
        let due = self
            .last_settings_save
            .is_none_or(|saved| saved.elapsed() > SAVE_EVERY);
        if due {
            self.write_settings_now();
        }
    }

    fn write_settings_now(&mut self) {
        let Some(path) = self.settings_path() else {
            return;
        };
        if let Some(text) = self.settings.encode() {
            self.files
                .write(&path, text, fastframe_file::Access::Default);
            self.settings_dirty = false;
            self.last_settings_save = Some(Instant::now());
        }
    }

    fn settings_path(&self) -> Option<PathBuf> {
        self.dirs
            .as_ref()
            .map(|dirs| dirs.config.join("settings.json"))
    }
}

/// The shell's window: the [`eframe::App`] around the app.
pub struct Window {
    app: fastframe_shell::Held<App>,
}

impl Window {
    pub fn new(app: fastframe_shell::Held<App>) -> Self {
        Self { app }
    }
}

impl eframe::App for Window {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let app = &mut *self.app;
        app.background_frame(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let app = &mut *self.app;
        app.frame(ui, frame);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let app = &mut *self.app;
        app.save_and_flush();
    }
}

impl fastframe_shell::Resident for App {
    fn closed(&self) -> fastframe_shell::Closed {
        // A document viewer ends with its window.
        fastframe_shell::Closed::Quit
    }

    fn window_gone(&mut self) {}

    fn headless_frame(&mut self, _ctx: &egui::Context) -> fastframe_shell::Headless {
        fastframe_shell::Headless::Quit
    }

    fn shutdown(&mut self) {}
}

/// Reads a Markdown file, tolerant of encodings and byte order marks.
fn load_document(path: &Path) -> std::io::Result<Document> {
    let bytes = std::fs::read(path)?;
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    if text.starts_with('\u{FEFF}') {
        text.remove(0);
    }
    Ok(Document {
        path: path.to_path_buf(),
        text,
        dirty: false,
    })
}

/// The file's name, or its whole path when it has none.
fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}
