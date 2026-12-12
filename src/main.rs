#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! MarkFast — a fast, native Markdown viewer and editor.
//!
//! Built on [FastFrame](https://fastframe.dev) ("egui on rails"): the shell
//! and window lifecycle, fonts and text rendering, emoji, folders, durable
//! file writes and logging are the framework's. The Markdown preview is
//! [`egui_commonmark`].

mod app;
mod editor;
mod settings;
mod theme;
mod themes;
mod viewer;

use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    run()
}

/// Starts the app: opens the launch's file if there is one, remembers the
/// window's last place, and hands the app to the shell.
fn run() -> eframe::Result<()> {
    // A file to open: a double-click on a .md file, `markfast notes.md`, ...
    let open_path = std::env::args_os().nth(1).map(PathBuf::from);

    let dirs = discover_dirs();

    if let Some(dirs) = &dirs {
        let _ = fastframe_log::Logging::new("markfast", env!("CARGO_PKG_VERSION"))
            .filter("warn,markfast=info")
            .file(dirs.state.join("markfast.log"))
            .panic_log(dirs.state.join("panic.log"))
            .init();
    }

    // Emoji, before the window: installing is cheap (the fonts are found on
    // the first warm-up), so startup stays fast. The warm-up thread finds and
    // opens them off the UI thread.
    fastframe_emoji::EmojiSetup::default()
        .system(true)
        .install();
    std::thread::spawn(fastframe_emoji::warm_up);

    let settings = settings::Settings::load(
        dirs.as_ref()
            .map(|dirs| dirs.config.join("settings.json"))
            .as_deref(),
    );
    let app = app::App::new(dirs, settings, open_path);

    let waker = fastframe_shell::Waker::default();
    fastframe_shell::Shell::new(app, &waker).run(|lease| {
        let mut options = Some(native_options(
            lease.peek(|app| app.settings.window.geometry()),
        ));
        let mut creator: Option<eframe::AppCreator> = Some(Box::new(move |cc| {
            let mut app = lease.take(&cc.egui_ctx);
            app.attach(&cc.egui_ctx);
            app.open_launch_file();
            Ok(Box::new(app::Window::new(app)))
        }));
        fastframe_graphics::Graphics::new("MarkFast")
            .run_native(
                || options.take().expect("one try opens the window"),
                || creator.take().expect("one try opens the window"),
            )
            .inspect_err(|error| log::error!("Native window failed: {error}"))
    })
}

/// The app's folders, created when missing. `None` without a home folder; the
/// app then runs without settings or logs.
fn discover_dirs() -> Option<fastframe_dirs::Dirs> {
    let dirs = fastframe_dirs::App::new("markfast", "dev", "markfast", "MarkFast").installed()?;
    let _ = std::fs::create_dir_all(&dirs.config);
    let _ = std::fs::create_dir_all(&dirs.state);
    Some(dirs)
}

/// The window: its remembered size and position, or a sane default.
fn native_options(geometry: fastframe_shell::window::Geometry) -> eframe::NativeOptions {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("MarkFast")
        .with_inner_size([860.0, 940.0])
        .with_min_inner_size([360.0, 240.0]);
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let viewport = geometry.apply(viewport);
    eframe::NativeOptions {
        viewport,
        ..Default::default()
    }
}

/// The app icon, from the same .ico the executable embeds.
fn window_icon() -> Option<egui::IconData> {
    let image = image::load_from_memory(include_bytes!("../assets/markfast.ico")).ok()?;
    let rgba = image.to_rgba8();
    Some(egui::IconData {
        width: rgba.width(),
        height: rgba.height(),
        rgba: rgba.into_raw(),
    })
}
