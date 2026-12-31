use eframe::egui::{self, pos2, vec2, Color32, FontId, Rect, Sense, Shape, Stroke, StrokeKind, TextWrapMode};

use super::theme::{self, S, XS};

#[derive(Clone, Copy)]
pub enum Icon {
    Record,
    Stop,
    Play,
    Pause,
}

fn paint_icon(p: &egui::Painter, icon: Icon, r: Rect, color: Color32) {
    match icon {
        Icon::Record => {
            p.circle_filled(r.center(), r.width() / 2.0, color);
        }
        Icon::Stop => {
            p.rect_filled(r.shrink(1.0), 1, color);
        }
        Icon::Play => {
            let pts = vec![pos2(r.left() + 2.0, r.top()), pos2(r.right(), r.center().y), pos2(r.left() + 2.0, r.bottom())];
            p.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Pause => {
            let bar = vec2(r.width() * 0.3, r.height());
            p.rect_filled(Rect::from_min_size(r.min + vec2(1.0, 0.0), bar), 1, color);
            p.rect_filled(Rect::from_min_size(pos2(r.right() - 1.0 - bar.x, r.top()), bar), 1, color);
        }
    }
}

pub struct Key<'a> {
    pub icon: Icon,
    pub label: &'a str,
    pub hotkey: String,
    pub enabled: bool,
    /// La acción que toca ahora: va en rojo.
    pub primary: bool,
}

/// Fila de teclas de pletina, del mismo ancho. Devuelve cuál se pulsó.
pub fn deck<const N: usize>(ui: &mut egui::Ui, keys: [Key; N]) -> Option<usize> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = XS;
        let w = (ui.available_width() - XS * (N - 1) as f32) / N as f32;
        for (i, key) in keys.into_iter().enumerate() {
            ui.add_enabled_ui(key.enabled, |ui| {
                if deck_key(ui, w, &key).clicked() {
                    clicked = Some(i);
                }
            });
        }
    });
    clicked
}

fn deck_key(ui: &mut egui::Ui, w: f32, key: &Key) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 72.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, key.enabled, key.label));
    let v = *ui.style().interact(&resp);
    let primary = key.primary && key.enabled;
    let (fill, fg, dim) = if primary {
        (theme::RED, Color32::WHITE, Color32::WHITE)
    } else {
        (v.weak_bg_fill, v.fg_stroke.color, theme::muted(ui))
    };
    ui.painter().rect(rect, v.corner_radius, fill, v.bg_stroke, StrokeKind::Inside);
    let icon = Rect::from_center_size(pos2(rect.center().x, rect.top() + 19.0), vec2(14.0, 14.0));
    paint_icon(ui.painter(), key.icon, icon, fg);
    for (text, size, y, color) in [(key.label, 14.0, 33.0, fg), (key.hotkey.as_str(), 12.0, 51.0, dim)] {
        let text = egui::WidgetText::from(text);
        let g = text.into_galley(ui, Some(TextWrapMode::Truncate), w - S, FontId::proportional(size));
        let pos = pos2(rect.center().x - g.size().x / 2.0, rect.top() + y);
        ui.painter().galley_with_override_text_color(pos, g, color);
    }
    resp
}

/// Opción con su nombre en una columna fija a la izquierda.
pub fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal_top(|ui| {
        let size = vec2(76.0, ui.spacing().interact_size.y);
        let color = theme::muted(ui);
        ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_size(size);
            ui.colored_label(color, label);
        });
        ui.horizontal_wrapped(add);
    });
}
