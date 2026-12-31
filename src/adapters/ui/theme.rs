//! Sistema de diseño: colores del logo, una familia tipográfica, un radio y una escala de espaciado.

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle};
use std::sync::Arc;

pub const RADIUS: u8 = 4;
/// Escala de espaciado: 4, 8, 16 y 24.
pub const XS: f32 = 4.0;
pub const S: f32 = 8.0;
pub const M: f32 = 16.0;
pub const L: f32 = 24.0;

/// Tela del ninja.
pub const NAVY: Color32 = Color32::from_rgb(0x23, 0x28, 0x39);
/// Placa de la cinta.
pub const STEEL: Color32 = Color32::from_rgb(0xCF, 0xD6, 0xE0);
pub const STEEL_EDGE: Color32 = Color32::from_rgb(0x7A, 0x83, 0x9E);
/// Único acento: la cinta. Encendida mientras la app graba o controla el ratón.
pub const RED: Color32 = Color32::from_rgb(0xD9, 0x2F, 0x2F);
pub const RED_IDLE: Color32 = Color32::from_rgb(0x9C, 0x2B, 0x35);

struct Palette {
    bg: Color32,
    field: Color32,
    hover: Color32,
    line: Color32,
    text: Color32,
    selected: Color32,
}

const DARK: Palette = Palette {
    bg: NAVY,
    field: Color32::from_rgb(0x32, 0x39, 0x52),
    hover: Color32::from_rgb(0x3E, 0x46, 0x64),
    line: Color32::from_rgb(0x43, 0x4B, 0x69),
    text: Color32::from_rgb(0xEE, 0xF1, 0xF6),
    selected: Color32::from_rgb(0x5A, 0x64, 0x86),
};

const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(0xE6, 0xEA, 0xF0),
    field: Color32::WHITE,
    hover: Color32::from_rgb(0xF3, 0xF6, 0xFB),
    line: Color32::from_rgb(0xB4, 0xBC, 0xCB),
    text: NAVY,
    selected: Color32::from_rgb(0xB9, 0xC5, 0xDA),
};

/// Texto secundario, con contraste suficiente en los dos temas.
pub fn muted(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(0xA8, 0xB0, 0xC6)
    } else {
        Color32::from_rgb(0x55, 0x5D, 0x75)
    }
}

/// Fuente y medidas; se llama una vez al arrancar.
pub fn install(ctx: &egui::Context) {
    // Bahnschrift viene con Windows 10 y 11; si faltara, queda la fuente de egui.
    let windir = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
    if let Ok(bytes) = std::fs::read(std::path::Path::new(&windir).join("Fonts").join("bahnschrift.ttf")) {
        // La fuente deja más aire abajo que arriba; así queda centrada en los botones.
        let tweak = egui::FontTweak { y_offset_factor: 0.1, ..Default::default() };
        let font = egui::FontData::from_owned(bytes).tweak(tweak);
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("bahnschrift".into(), Arc::new(font));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "bahnschrift".into());
        ctx.set_fonts(fonts);
    }
    ctx.all_styles_mut(|s| {
        s.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
        s.text_styles.insert(TextStyle::Heading, FontId::proportional(19.0));
        s.spacing.item_spacing = egui::vec2(S, S);
        s.spacing.button_padding = egui::vec2(S, XS);
        s.spacing.interact_size.y = L;
        s.spacing.slider_width = 160.0;
        s.interaction.selectable_labels = false;
    });
    for (theme, p) in [(egui::Theme::Dark, DARK), (egui::Theme::Light, LIGHT)] {
        ctx.set_visuals_of(theme, visuals(theme.default_visuals(), &p));
    }
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
}

fn visuals(mut v: egui::Visuals, p: &Palette) -> egui::Visuals {
    v.panel_fill = p.bg;
    v.window_fill = p.field;
    v.window_stroke = Stroke::new(1.0_f32, p.line);
    v.extreme_bg_color = p.field;
    v.selection.bg_fill = p.selected;
    v.selection.stroke = Stroke::new(1.0_f32, p.text);
    v.slider_trailing_fill = true;
    let radius = CornerRadius::same(RADIUS);
    v.window_corner_radius = radius;
    v.menu_corner_radius = radius;
    let w = &mut v.widgets;
    for (s, fill, border) in [
        (&mut w.noninteractive, p.bg, p.line),
        (&mut w.inactive, p.field, Color32::TRANSPARENT),
        (&mut w.hovered, p.hover, p.line),
        // egui usa este estado también para el foco del teclado: el borde tiene que verse.
        (&mut w.active, p.hover, p.text),
        (&mut w.open, p.hover, p.line),
    ] {
        s.bg_fill = fill;
        s.weak_bg_fill = fill;
        s.bg_stroke = Stroke::new(1.0_f32, border);
        s.fg_stroke = Stroke::new(1.0_f32, p.text);
        s.corner_radius = radius;
        s.expansion = 0.0;
    }
    // El carril del deslizador necesita distinguirse del fondo.
    w.inactive.bg_fill = p.line;
    v
}
