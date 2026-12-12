//! The theme catalog: color palettes the reader can pick from.
//!
//! Two families live here:
//! - **System** — egui's own light and dark palettes with MarkFast's
//!   contrast overrides, following the operating system.
//! - **Folio & Rag** — ported from the Obsidian theme of the same name
//!   (github.com/MisterG3079/Folio-Rag-Obsidian-Theme): Warm Espresso in
//!   dark with four ink accents, Warm Cotton and Sunlit Vellum in light.
//!   Folio themes read the prose in serif (PT Serif, bundled).
//!
//! Values are the theme's own; alpha blends were folded to solid colors
//! where egui wants a fill.

use egui::{Color32, Context, FontFamily, FontId, Stroke, TextStyle, Theme, ThemePreference};

/// Follow the operating system's light or dark mode.
pub const SYSTEM: &str = "system";

/// One theme's colors.
#[derive(Clone, Copy)]
pub struct Palette {
    /// The document surface: the preview, the editor, the central panel.
    pub document: Option<Color32>,
    /// The top bar. `None` keeps egui's panel fill.
    pub bar: Option<Color32>,
    /// Fenced code blocks, the editor's text box.
    pub code_block: Option<Color32>,
    /// Inline code pills.
    pub code_pill: Option<Color32>,
    /// Hovers, stripes, the error strip.
    pub faint: Option<Color32>,
    /// Widget and code-block borders.
    pub border: Option<Color32>,
    /// Body text.
    pub text: Color32,
    /// Headings and strong text.
    pub strong: Color32,
    /// De-emphasized text.
    pub weak: Color32,
    /// Links and accents.
    pub accent: Color32,
    /// Errors.
    pub error: Color32,
    /// Buttons at rest.
    pub button: Option<Color32>,
    /// Buttons under the pointer.
    pub button_hover: Option<Color32>,
    /// Text selection, with alpha.
    pub selection: Color32,
}

/// One entry of the catalog.
pub struct ThemeDef {
    pub id: &'static str,
    pub label: &'static str,
    pub dark: bool,
    /// Prose reads in serif; otherwise the interface face carries it.
    pub serif: bool,
    pub palette: Palette,
}

/// The catalog, in picker order.
pub fn all() -> &'static [ThemeDef] {
    &CATALOG
}

/// The label a theme shows in the picker.
pub fn label_of(id: &str) -> &str {
    if id == SYSTEM {
        return "System — follows the OS";
    }
    CATALOG
        .iter()
        .find(|def| def.id == id)
        .map_or("System — follows the OS", |def| def.label)
}

/// Applies the selected theme to the context: egui's mode preference, then
/// the palette on top of the matching style. Runs before the first frame and
/// again whenever the picker changes.
pub fn apply(ctx: &Context, id: &str) {
    if id == SYSTEM {
        ctx.set_theme(ThemePreference::System);
        apply_palette(ctx, Theme::Dark, &SYSTEM_DARK, false);
        apply_palette(ctx, Theme::Light, &SYSTEM_LIGHT, false);
        return;
    }
    let Some(def) = CATALOG.iter().find(|def| def.id == id) else {
        ctx.set_theme(ThemePreference::System);
        apply_palette(ctx, Theme::Dark, &SYSTEM_DARK, false);
        apply_palette(ctx, Theme::Light, &SYSTEM_LIGHT, false);
        return;
    };
    let mode = if def.dark { Theme::Dark } else { Theme::Light };
    ctx.set_theme(if def.dark {
        ThemePreference::Dark
    } else {
        ThemePreference::Light
    });
    apply_palette(ctx, mode, &def.palette, def.serif);
}

fn apply_palette(ctx: &Context, theme: Theme, palette: &Palette, serif: bool) {
    let mut style = (*ctx.style_of(theme)).clone();

    // The reading sizes (see theme.rs); serif themes read the prose in PT
    // Serif and keep code in the monospace face.
    let prose = if serif {
        FontFamily::Name(SERIF_FAMILY.into())
    } else {
        FontFamily::Proportional
    };
    let mut text_styles = style.text_styles.clone();
    text_styles.insert(TextStyle::Body, FontId::new(16.5, prose.clone()));
    text_styles.insert(TextStyle::Heading, FontId::new(30.0, prose.clone()));
    text_styles.insert(TextStyle::Monospace, FontId::monospace(15.0));
    text_styles.insert(TextStyle::Small, FontId::new(12.5, prose));
    style.text_styles = text_styles;

    let visuals = &mut style.visuals;
    if let Some(color) = palette.document {
        visuals.panel_fill = color;
        visuals.window_fill = color;
    }
    if let Some(color) = palette.faint {
        visuals.faint_bg_color = color;
    }
    if let Some(color) = palette.code_block {
        visuals.extreme_bg_color = color;
        visuals.text_edit_bg_color = Some(color);
    }
    if let Some(color) = palette.code_pill {
        visuals.code_bg_color = color;
    }
    visuals.hyperlink_color = palette.accent;
    visuals.weak_text_color = Some(palette.weak);
    visuals.error_fg_color = palette.error;
    visuals.selection.bg_fill = palette.selection;
    visuals.selection.stroke = Stroke::new(1.0, palette.accent.gamma_multiply(0.6));

    // egui derives the text colors from the widgets' strokes: the body text
    // from `noninteractive`, headings and strong text from `active`.
    visuals.widgets.noninteractive.fg_stroke.color = palette.text;
    visuals.widgets.active.fg_stroke.color = palette.strong;
    visuals.widgets.hovered.fg_stroke.color = palette.strong;
    if let Some(color) = palette.border {
        visuals.widgets.noninteractive.bg_stroke.color = color;
        visuals.widgets.inactive.bg_stroke.color = color;
    }
    if let Some(color) = palette.button {
        visuals.widgets.inactive.bg_fill = color;
        visuals.widgets.inactive.fg_stroke.color = palette.text;
    }
    if let Some(color) = palette.button_hover {
        visuals.widgets.hovered.bg_fill = color;
        visuals.widgets.active.bg_fill = color;
    }

    ctx.set_style_of(theme, style);
}

/// The top bar's fill for the selected theme, when the theme gives the bar
/// its own tone; `None` keeps egui's panel fill.
pub fn bar_fill(id: &str) -> Option<Color32> {
    let def = CATALOG.iter().find(|def| def.id == id)?;
    def.palette.bar
}

/// The family fastframe-fonts registers PT Serif's regular weight under.
pub const SERIF_FAMILY: &str = "serif";

/// The family carrying PT Serif's bold, which strong prose switches to.
pub const SERIF_BOLD_FAMILY: &str = "serif-bold";

// -- System -----------------------------------------------------------------

static SYSTEM_DARK: Palette = Palette {
    document: None,
    bar: None,
    code_block: None,
    code_pill: Some(Color32::from_rgb(0x2E, 0x35, 0x42)),
    faint: None,
    border: None,
    text: Color32::from_rgb(0xE3, 0xE7, 0xED),
    strong: Color32::from_rgb(0xF6, 0xF8, 0xFA),
    weak: Color32::from_rgb(0xA9, 0xB3, 0xBF),
    accent: Color32::from_rgb(0x7A, 0xB7, 0xFF),
    error: Color32::from_rgb(0xE0, 0x6C, 0x6C),
    button: None,
    button_hover: None,
    selection: Color32::from_rgba_premultiplied(29, 43, 60, 60),
};

static SYSTEM_LIGHT: Palette = Palette {
    document: None,
    bar: None,
    code_block: None,
    code_pill: Some(Color32::from_rgb(0xEC, 0xEF, 0xF3)),
    faint: None,
    border: None,
    text: Color32::from_rgb(0x24, 0x29, 0x33),
    strong: Color32::from_rgb(0x0B, 0x0D, 0x12),
    weak: Color32::from_rgb(0x59, 0x62, 0x6D),
    accent: Color32::from_rgb(0x09, 0x69, 0xDA),
    error: Color32::from_rgb(0xB3, 0x3A, 0x3A),
    button: None,
    button_hover: None,
    selection: Color32::from_rgba_premultiplied(2, 19, 38, 45),
};

// -- Folio & Rag · Warm Espresso (dark) --------------------------------------

static FOLIO_ESPRESSO: Palette = Palette {
    document: Some(Color32::from_rgb(0x1E, 0x1B, 0x17)),
    bar: Some(Color32::from_rgb(0x17, 0x14, 0x11)),
    code_block: Some(Color32::from_rgb(0x26, 0x22, 0x1D)),
    code_pill: Some(Color32::from_rgb(0x26, 0x22, 0x1D)),
    faint: Some(Color32::from_rgb(0x29, 0x27, 0x23)),
    border: Some(Color32::from_rgb(0x30, 0x2A, 0x23)),
    text: Color32::from_rgb(0xEB, 0xE2, 0xD3),
    strong: Color32::from_rgb(0xF5, 0xED, 0xDF),
    weak: Color32::from_rgb(0xA8, 0x9D, 0x8E),
    accent: Color32::from_rgb(0xD9, 0x7B, 0x59),
    error: Color32::from_rgb(0xE0, 0x6C, 0x6C),
    button: Some(Color32::from_rgb(0x29, 0x24, 0x1E)),
    button_hover: Some(Color32::from_rgb(0x34, 0x2E, 0x26)),
    selection: Color32::from_rgba_premultiplied(52, 29, 21, 61),
};

// -- Folio & Rag · Warm Cotton (light) ---------------------------------------

static FOLIO_COTTON: Palette = Palette {
    document: Some(Color32::from_rgb(0xFA, 0xF6, 0xEE)),
    bar: Some(Color32::from_rgb(0xF3, 0xED, 0xE1)),
    code_block: Some(Color32::from_rgb(0xF1, 0xE9, 0xDA)),
    code_pill: Some(Color32::from_rgb(0xF1, 0xE9, 0xDA)),
    faint: Some(Color32::from_rgb(0xF3, 0xEF, 0xE7)),
    border: Some(Color32::from_rgb(0xE2, 0xD9, 0xC8)),
    text: Color32::from_rgb(0x2C, 0x25, 0x1D),
    strong: Color32::from_rgb(0x1C, 0x17, 0x10),
    weak: Color32::from_rgb(0x66, 0x5B, 0x4E),
    accent: Color32::from_rgb(0xB8, 0x5A, 0x3A),
    error: Color32::from_rgb(0xB3, 0x3A, 0x3A),
    button: Some(Color32::from_rgb(0xEF, 0xE8, 0xDA)),
    button_hover: Some(Color32::from_rgb(0xE5, 0xDC, 0xCB)),
    selection: Color32::from_rgba_premultiplied(33, 16, 10, 46),
};

// -- Folio & Rag · Sunlit Vellum (light) -------------------------------------

static FOLIO_VELLUM: Palette = Palette {
    document: Some(Color32::from_rgb(0xF5, 0xED, 0xE0)),
    bar: Some(Color32::from_rgb(0xEC, 0xE1, 0xD0)),
    code_block: Some(Color32::from_rgb(0xE8, 0xDE, 0xC9)),
    code_pill: Some(Color32::from_rgb(0xE8, 0xDE, 0xC9)),
    faint: Some(Color32::from_rgb(0xEE, 0xE5, 0xD6)),
    border: Some(Color32::from_rgb(0xD9, 0xCB, 0xB5)),
    text: Color32::from_rgb(0x2C, 0x25, 0x1D),
    strong: Color32::from_rgb(0x1C, 0x17, 0x10),
    weak: Color32::from_rgb(0x66, 0x5B, 0x4E),
    accent: Color32::from_rgb(0xB8, 0x5A, 0x3A),
    error: Color32::from_rgb(0xB3, 0x3A, 0x3A),
    button: Some(Color32::from_rgb(0xEA, 0xE1, 0xD1)),
    button_hover: Some(Color32::from_rgb(0xE1, 0xD4, 0xBF)),
    selection: Color32::from_rgba_premultiplied(33, 16, 10, 46),
};

static CATALOG: [ThemeDef; 6] = [
    ThemeDef {
        id: "folio-dark-terracotta",
        label: "Warm Espresso · Terracotta — Folio & Rag",
        dark: true,
        serif: true,
        palette: Palette {
            accent: Color32::from_rgb(0xD9, 0x7B, 0x59),
            ..FOLIO_ESPRESSO
        },
    },
    ThemeDef {
        id: "folio-dark-sage",
        label: "Warm Espresso · Sage — Folio & Rag",
        dark: true,
        serif: true,
        palette: Palette {
            accent: Color32::from_rgb(0x7C, 0xA3, 0x87),
            ..FOLIO_ESPRESSO
        },
    },
    ThemeDef {
        id: "folio-dark-ochre",
        label: "Warm Espresso · Ochre — Folio & Rag",
        dark: true,
        serif: true,
        palette: Palette {
            accent: Color32::from_rgb(0xD4, 0xA1, 0x4A),
            ..FOLIO_ESPRESSO
        },
    },
    ThemeDef {
        id: "folio-dark-slate",
        label: "Warm Espresso · Slate — Folio & Rag",
        dark: true,
        serif: true,
        palette: Palette {
            accent: Color32::from_rgb(0x73, 0x99, 0xBA),
            ..FOLIO_ESPRESSO
        },
    },
    ThemeDef {
        id: "folio-light-cotton",
        label: "Warm Cotton — Folio & Rag",
        dark: false,
        serif: true,
        palette: FOLIO_COTTON,
    },
    ThemeDef {
        id: "folio-light-vellum",
        label: "Sunlit Vellum — Folio & Rag",
        dark: false,
        serif: true,
        palette: FOLIO_VELLUM,
    },
];
