//! Fonts, emoji and the style base, installed once per window.
//!
//! The framework supplies the pieces: [`fastframe_fonts`] bundles Inter with
//! fallbacks for the system's scripts, [`fastframe_text`] knows the
//! platform's text rendering settings, and [`fastframe_emoji`] paints colour
//! emoji. Themes live in [`crate::themes`].

use egui::{Context, FontData, FontFamily};

/// Installs everything the UI relies on, before the first frame. The theme's
/// palette is applied on top by [`crate::themes::apply`].
pub fn install(ctx: &Context) {
    install_fonts(ctx);
    // The preview can show images named in the document.
    egui_extras::install_image_loaders(ctx);
    ctx.add_plugin(fastframe_emoji::EmojiPlugin::default());
    ctx.set_theme(egui::ThemePreference::System);
}

/// Inter and its script fallbacks, with the platform's text rendering —
/// plus the serif face the Folio themes read prose in (PT Serif, bundled
/// under its SIL OFL license).
fn install_fonts(ctx: &Context) {
    let rendering = fastframe_text::detect();
    let mut fonts = fastframe_fonts::FontSetup::default().definitions();
    rendering.apply_to(&mut fonts);
    register_serif(&mut fonts);
    ctx.set_fonts(fonts);
}

/// Registers the two serif families the themes name: the prose face and its
/// bold, which strong spans switch to.
fn register_serif(fonts: &mut egui::FontDefinitions) {
    fonts.font_data.insert(
        "pt-serif-regular".into(),
        std::sync::Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/PTSerif-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "pt-serif-bold".into(),
        std::sync::Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/PTSerif-Bold.ttf"
        ))),
    );
    fonts.families.insert(
        FontFamily::Name(crate::themes::SERIF_FAMILY.into()),
        vec!["pt-serif-regular".into()],
    );
    fonts.families.insert(
        FontFamily::Name(crate::themes::SERIF_BOLD_FAMILY.into()),
        vec!["pt-serif-bold".into()],
    );
}
