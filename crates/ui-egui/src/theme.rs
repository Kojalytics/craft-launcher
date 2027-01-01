//! Colours, type and shapes of the Koja look: white or near-black pages, soft round surfaces, one
//! violet, and Archivo from small print to the big letters on the tiles. Widgets read
//! [`Tokens::get`]; nothing hard-codes a colour.

use std::sync::Arc;

use egui::epaint::text::VariationCoords;
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, FontTweak, Stroke, TextStyle, Visuals};
use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeChoice {
    /// Follow the system's light or dark setting.
    #[default]
    System,
    Dark,
    Light,
}

impl ThemeChoice {
    pub const ALL: [Self; 3] = [Self::System, Self::Dark, Self::Light];

    /// The English key translated at draw time into the current UI language
    /// (the shell sets it per frame via `i18n::set_current`). Same-crate lookup,
    /// pure and wasm-safe; no new dependency. Call sites stay unchanged.
    pub fn label(self) -> &'static str {
        match self {
            Self::System => crate::i18n::t("Match system"),
            Self::Dark => crate::i18n::t("Dark"),
            Self::Light => crate::i18n::t("Light"),
        }
    }
}

/// Colour tokens for one appearance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub dark: bool,
    /// Page and card surface.
    pub bg: Color32,
    /// Fields, quiet buttons, wells and hovers.
    pub sunken: Color32,
    /// A hovered [`Self::sunken`] surface.
    pub sunken_hover: Color32,
    /// Body text.
    pub ink: Color32,
    /// Headings.
    pub ink_strong: Color32,
    /// Secondary text.
    pub muted: Color32,
    /// Small print.
    pub faint: Color32,
    /// Hairlines.
    pub line: Color32,
    /// Stronger rules and outlines.
    pub line_strong: Color32,
    /// The violet, for surfaces; white text on it reads well.
    pub accent: Color32,
    /// The violet, for text and icons on the page.
    pub accent_ink: Color32,
    /// Primary buttons and chosen cells.
    pub invert_bg: Color32,
    pub invert_fg: Color32,
    /// The bar at the foot of the start page: dark in both appearances.
    pub bar: Color32,
    pub bar_ink: Color32,
    pub bar_muted: Color32,
    /// The track of a progress bar on [`Self::bar`].
    pub bar_line: Color32,
    /// The violet on [`Self::bar`].
    pub bar_accent: Color32,
    pub good: Color32,
    pub warn: Color32,
    pub bad: Color32,
}

const fn hex(rgb: u32) -> Color32 {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

impl Tokens {
    pub const DARK: Self = Self {
        dark: true,
        bg: hex(0x0f0f14),
        sunken: hex(0x1f1f28),
        sunken_hover: hex(0x2a2a36),
        ink: hex(0xf1f1f6),
        ink_strong: hex(0xffffff),
        muted: hex(0xb0b0bf),
        faint: hex(0x8f8fa0),
        line: hex(0x26262f),
        line_strong: hex(0x3d3d4a),
        accent: hex(0x625ff5),
        accent_ink: hex(0xa5a6ff),
        invert_bg: hex(0xffffff),
        invert_fg: hex(0x0e0e12),
        bar: hex(0x1f1f28),
        bar_ink: hex(0xffffff),
        bar_muted: hex(0xb9b9c6),
        bar_line: hex(0x3a3a47),
        bar_accent: hex(0x8b8cff),
        good: hex(0x4cc88a),
        warn: hex(0xffc14d),
        bad: hex(0xff7078),
    };

    pub const LIGHT: Self = Self {
        dark: false,
        bg: hex(0xffffff),
        sunken: hex(0xf2f2f5),
        sunken_hover: hex(0xe7e7ed),
        ink: hex(0x0e0e12),
        ink_strong: hex(0x0e0e12),
        muted: hex(0x5c5c67),
        faint: hex(0x71717c),
        line: hex(0xe7e7ed),
        line_strong: hex(0xcfcfd9),
        accent: hex(0x625ff5),
        accent_ink: hex(0x4f46e5),
        invert_bg: hex(0x0e0e12),
        invert_fg: hex(0xffffff),
        bar: hex(0x0e0e12),
        bar_ink: hex(0xffffff),
        bar_muted: hex(0xb9b9c6),
        bar_line: hex(0x34343f),
        bar_accent: hex(0x8b8cff),
        good: hex(0x0b7a47),
        warn: hex(0x9a5b00),
        bad: hex(0xc4202f),
    };

    pub fn get(ctx: &egui::Context) -> Self {
        if ctx.theme() == egui::Theme::Dark { Self::DARK } else { Self::LIGHT }
    }

    pub fn hairline(&self) -> Stroke {
        Stroke::new(1.0, self.line)
    }
}

/// Mixes `c` into the background at `alpha` (0â€“1): tinted washes.
pub fn tint(c: Color32, alpha: f32) -> Color32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// The shadow under menus, dialogs and toasts.
pub fn shadow(t: &Tokens) -> egui::epaint::Shadow {
    egui::epaint::Shadow { offset: [0, 14], blur: 40, spread: 0, color: Color32::from_black_alpha(if t.dark { 150 } else { 44 }) }
}

/// The colours of an app's tile, top to bottom: light, its colour, deep.
pub fn tile_colors(app: &artcraft_launcher_core::CraftApp) -> [Color32; 3] {
    [rgb(app.light), rgb(app.color), rgb(app.deep)]
}

/// Where [`tile_colors`]' middle colour sits on the way down.
pub const TILE_MIDDLE: f32 = 0.42;

/// White at `alpha` (0–1): text, marks and glass on an app's tile.
pub fn on_tile(alpha: f32) -> Color32 {
    Color32::from_white_alpha((alpha.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Black at `alpha` (0–1) on an app's tile: the track of its progress bar.
pub fn tile_shade(alpha: f32) -> Color32 {
    Color32::from_black_alpha((alpha.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// The glow under a tile in its own colour; `lift` runs from 0 (none) to 1.
pub fn tile_glow(app: &artcraft_launcher_core::CraftApp, lift: f32) -> egui::epaint::Shadow {
    egui::epaint::Shadow { offset: [0, 14], blur: 34, spread: 0, color: tint(rgb(app.deep), 0.42 * lift) }
}

/// The close button of a custom title bar under the pointer: the red Windows uses.
pub fn window_close() -> Color32 {
    hex(0xc42b1c)
}

/// How round things are: controls, cards, dialogs, tiles.
pub const R_CONTROL: CornerRadius = CornerRadius::same(11);
pub const R_CARD: CornerRadius = CornerRadius::same(16);
pub const R_DIALOG: CornerRadius = CornerRadius::same(22);
pub const R_TILE: CornerRadius = CornerRadius::same(24);
/// A pill's radius: more than half its height.
pub const R_PILL: CornerRadius = CornerRadius::same(200);

/// The dim over the page behind a drawer; `amount` runs from 0 (none) to 1.
pub fn scrim(t: &Tokens, amount: f32) -> Color32 {
    let alpha = if t.dark { 170.0 } else { 105.0 } * amount.clamp(0.0, 1.0);
    Color32::from_black_alpha(alpha.round() as u8)
}

/// Behind an enlarged picture: near-black in both appearances, as pictures are judged on black.
pub fn backdrop() -> Color32 {
    Color32::from_black_alpha(232)
}

/// A frame standing in for a picture, over [`backdrop`].
pub fn backdrop_panel() -> Color32 {
    Color32::from_white_alpha(14)
}

/// Ink on [`backdrop`], at `alpha` out of 255.
pub fn backdrop_ink(alpha: u8) -> Color32 {
    Color32::from_white_alpha(alpha)
}

pub(crate) fn visuals(t: &Tokens) -> Visuals {
    let mut v = if t.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = t.bg;
    // The pictures are in the program and there within a frame or two: no spinner flashes up.
    v.image_loading_spinners = false;
    v.window_fill = t.bg;
    v.extreme_bg_color = t.sunken;
    v.text_edit_bg_color = Some(t.sunken);
    v.faint_bg_color = t.sunken;
    v.code_bg_color = t.sunken;
    v.window_stroke = Stroke::new(1.0, t.line);
    v.window_corner_radius = R_CARD;
    v.menu_corner_radius = CornerRadius::same(14);
    v.window_shadow = shadow(t);
    v.popup_shadow = shadow(t);
    v.override_text_color = Some(t.ink);
    v.hyperlink_color = t.accent_ink;
    v.text_cursor.stroke = Stroke::new(2.0, t.accent_ink);
    v.selection.bg_fill = t.accent;
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.warn_fg_color = t.warn;
    v.error_fg_color = t.bad;
    let none = Color32::TRANSPARENT;
    for (w, fill, stroke, fg) in [
        (&mut v.widgets.noninteractive, t.bg, t.line, t.muted),
        (&mut v.widgets.inactive, t.sunken, none, t.ink),
        (&mut v.widgets.hovered, t.sunken_hover, none, t.ink_strong),
        (&mut v.widgets.active, t.sunken_hover, none, t.ink_strong),
        (&mut v.widgets.open, t.sunken_hover, none, t.ink_strong),
    ] {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::new(1.0, stroke);
        w.corner_radius = CornerRadius::same(9);
        w.fg_stroke = Stroke::new(1.0, fg);
        w.expansion = 0.0;
    }
    v
}

/// Applies both appearances (egui switches between them with the theme preference).
pub fn apply(ctx: &egui::Context, choice: ThemeChoice) {
    ctx.set_visuals_of(egui::Theme::Dark, visuals(&Tokens::DARK));
    ctx.set_visuals_of(egui::Theme::Light, visuals(&Tokens::LIGHT));
    ctx.set_theme(match choice {
        ThemeChoice::System => egui::ThemePreference::System,
        ThemeChoice::Dark => egui::ThemePreference::Dark,
        ThemeChoice::Light => egui::ThemePreference::Light,
    });
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        // Between a checkbox (or radio button) and its label.
        style.spacing.icon_spacing = 10.0;
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = CONTROL_H;
        style.spacing.menu_margin = egui::Margin::same(8);
        style.spacing.window_margin = egui::Margin::same(8);
        style.text_styles = [
            (TextStyle::Heading, FontId::new(24.0, display())),
            (TextStyle::Body, FontId::new(14.5, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(14.0, medium())),
            (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
        ]
        .into();
    });
}

/// A slim scroll bar that stays on screen where there is more below the fold (egui's own floating
/// one is invisible until the pointer is over it).
pub fn scroll_bar() -> egui::style::ScrollStyle {
    egui::style::ScrollStyle {
        foreground_color: true,
        dormant_background_opacity: 0.0,
        dormant_handle_opacity: 0.3,
        active_handle_opacity: 0.45,
        floating_allocated_width: 0.0,
        content_margin: egui::Margin::ZERO,
        ..egui::style::ScrollStyle::thin()
    }
}

/// Height of buttons, inputs and filter cells.
pub const CONTROL_H: f32 = 36.0;

/// Small print: footers, captions, column heads.
pub const SMALL: f32 = 13.0;

/// Archivo 560: buttons, labels, short descriptions.
pub fn medium() -> FontFamily {
    FontFamily::Name("medium".into())
}

/// Archivo 680: names and section headings.
pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

/// Archivo 760 at 114 % width: page and dialog headings, the names on the tiles.
pub fn display() -> FontFamily {
    FontFamily::Name("display".into())
}

/// Archivo 840 at 118 % width: the big letters on the tiles.
pub fn letter() -> FontFamily {
    FontFamily::Name("letter".into())
}

/// A font registered under `name`: its file, its variation coordinates and its family.
type Face<'a> = (&'a str, &'static [u8], &'a [([u8; 4], f32)], FontFamily);

/// Registers Archivo at the weights and widths above, with Inter behind it for the scripts Archivo
/// lacks (Cyrillic, Greek) and Geist Mono for code in release notes.
/// `cjk`: the CJK language to draw, whose system font is added behind everything else, or `None`
/// for a language that needs no CJK font.
pub fn install_fonts(ctx: &egui::Context, cjk: Option<Lang>) {
    const INTER: &[u8] = include_bytes!("../../../assets/fonts/Inter-Variable.ttf");
    const ARCHIVO: &[u8] = include_bytes!("../../../assets/fonts/Archivo-Variable.ttf");
    const GEIST_MONO: &[u8] = include_bytes!("../../../assets/fonts/GeistMono-Variable.ttf");
    let mut fonts = FontDefinitions::default();
    // egui's own fonts stay behind ours, for symbols and emoji ours don't have.
    let fallback: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    // Inter's weights first: the Archivo faces fall back to the one nearest their own.
    let inter: [(&str, f32); 3] = [("Inter", 430.0), ("Inter-Medium", 540.0), ("Inter-Bold", 700.0)];
    for (name, weight) in inter {
        fonts.font_data.insert(name.to_owned(), face(INTER, &[(*b"wght", weight), (*b"opsz", 14.0)]));
    }
    let faces: [(Face<'_>, &str); 6] = [
        (("Archivo", ARCHIVO, &[(*b"wght", 450.0), (*b"wdth", 100.0)], FontFamily::Proportional), "Inter"),
        (("Archivo-Medium", ARCHIVO, &[(*b"wght", 560.0), (*b"wdth", 100.0)], medium()), "Inter-Medium"),
        (("Archivo-SemiBold", ARCHIVO, &[(*b"wght", 680.0), (*b"wdth", 100.0)], semibold()), "Inter-Bold"),
        (("Archivo-Display", ARCHIVO, &[(*b"wght", 760.0), (*b"wdth", 114.0)], display()), "Inter-Bold"),
        (("Archivo-Letter", ARCHIVO, &[(*b"wght", 840.0), (*b"wdth", 118.0)], letter()), "Inter-Bold"),
        (("GeistMono", GEIST_MONO, &[(*b"wght", 400.0)], FontFamily::Monospace), "Inter"),
    ];
    for ((name, bytes, coords, family), behind) in faces {
        fonts.font_data.insert(name.to_owned(), face(bytes, coords));
        let mut stack = vec![name.to_owned(), behind.to_owned()];
        stack.extend(fallback.iter().cloned());
        fonts.families.insert(family, stack);
    }
    // The CJK face, behind everything else, from the system: only when asked for, as the font is
    // large.
    if let Some(lang) = cjk
        && let Some(font) = cjk_font(lang)
    {
        fonts.font_data.insert("CJK".to_owned(), font);
        for stack in fonts.families.values_mut() {
            stack.push("CJK".to_owned());
        }
    }
    ctx.set_fonts(fonts);
}

/// A variable font at fixed coordinates.
fn face(bytes: &'static [u8], coords: &[([u8; 4], f32)]) -> Arc<FontData> {
    // No subpixel binning: these fonts carry no hinting instructions, so a glyph drawn at a
    // fractional x smears each stem across two pixels, leaving small text blurry at 100 %.
    let tweak = FontTweak { coords: VariationCoords::new(coords.iter().copied()), subpixel_binning: Some(false), ..Default::default() };
    Arc::new(FontData::from_static(bytes).tweak(tweak))
}

/// The system's font for a CJK language, read once per language (tens of MB). Desktop only: the
/// web build has none, so CJK text can't be drawn there.
pub fn cjk_font(lang: Lang) -> Option<Arc<FontData>> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        CJK_FONTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).entry(lang.code()).or_insert_with(|| load_cjk(lang)).clone()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = lang;
        None
    }
}

/// Loads the system font for the CJK language `lang`: the face for its script, or `None` where the
/// system has none. Nothing falls back to another script's face — a face for a different script
/// leaves its characters as tofu — so a language without its font stays in English, like any other.
#[cfg(not(target_arch = "wasm32"))]
fn load_cjk(lang: Lang) -> Option<Arc<FontData>> {
    crate::cjk_font::load(lang.script()?).map(Arc::new)
}

/// The system fonts looked for so far, by language code.
#[cfg(not(target_arch = "wasm32"))]
static CJK_FONTS: std::sync::Mutex<std::collections::BTreeMap<&'static str, Option<Arc<FontData>>>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

/// Has the system font for `lang` already been loaded? Never loads it.
pub fn cjk_font_loaded(lang: Lang) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        CJK_FONTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(lang.code()).is_some_and(Option::is_some)
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = lang;
        false
    }
}

/// Can the CJK language `lang` be drawn? Loads the system font on the first call ([`cjk_font`]).
pub fn cjk_font_available(lang: Lang) -> bool {
    cjk_font(lang).is_some()
}
