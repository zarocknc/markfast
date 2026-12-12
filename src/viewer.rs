//! The preview: the Markdown, rendered as it will read.

use egui_commonmark::CommonMarkViewer;

use crate::app::App;

/// Draws the open document, indented from the window's edges.
pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let App {
        cache, document, ..
    } = app;
    let Some(document) = document else {
        return;
    };

    // One salt per document, so a new file starts scrolled to the top and a
    // re-read keeps the place.
    egui::ScrollArea::vertical()
        .id_salt(("preview", &document.path))
        .auto_shrink(false)
        .show(ui, |ui| {
            let margin = (ui.available_width() * 0.08).clamp(16.0, 72.0) as i8;
            egui::Frame::default()
                .inner_margin(egui::Margin::symmetric(margin, 16))
                .show(ui, |ui| {
                    CommonMarkViewer::new()
                        .max_image_width(Some(ui.available_width() as usize))
                        .show(ui, cache, &document.text);
                });
        });
}
