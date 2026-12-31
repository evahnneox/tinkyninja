//! La cinta del ninja, que hace de cinta de grabación: placa con el estado y, a su derecha,
//! lo que contiene la macro o el ritmo del autoclicker.

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind};
use std::sync::Arc;
use std::time::Duration;

use super::format_duration;
use super::theme::{self, M, S};
use crate::application::core::{Activity, Core, Section, Status};
use crate::domain::macros::{EventKind, Macro};

const HEIGHT: f32 = 88.0;
const HALF: f32 = 26.0;
const SLOTS: usize = 120;
/// Tiempo que abarca la cinta al dibujar el ritmo del autoclicker.
const RHYTHM_MS: f32 = 2000.0;

const MOVE: u8 = 1;
const CLICK: u8 = 2;
const KEY: u8 = 4;
const UP: u8 = 8;
const DOWN: u8 = 16;

/// Resume la macro en `SLOTS` tramos: cada uno guarda qué tipos de evento contiene.
fn summarize(m: &Macro) -> [u8; SLOTS] {
    let mut slots = [0; SLOTS];
    for e in &m.events {
        let i = (e.t_ms as u128 * SLOTS as u128 / (m.duration_ms as u128 + 1)) as usize;
        slots[i.min(SLOTS - 1)] |= match e.kind {
            EventKind::MouseMove { .. } => MOVE,
            EventKind::MouseDown { .. } => CLICK,
            EventKind::KeyDown { .. } => KEY,
            EventKind::MouseWheel { delta, .. } if delta > 0 => UP,
            EventKind::MouseWheel { .. } => DOWN,
            EventKind::MouseUp { .. } | EventKind::KeyUp { .. } => 0,
        };
    }
    slots
}

/// Evita recorrer una macro grande en cada fotograma.
#[derive(Default)]
pub struct Cache(Option<(Arc<Macro>, [u8; SLOTS])>);

impl Cache {
    fn slots(&mut self, m: &Arc<Macro>) -> &[u8; SLOTS] {
        if !self.0.as_ref().is_some_and(|(cached, _)| Arc::ptr_eq(cached, m)) {
            self.0 = Some((m.clone(), summarize(m)));
        }
        &self.0.as_ref().unwrap().1
    }
}

pub fn show(ctx: &egui::Context, core: &Core, status: &Status, cache: &mut Cache) {
    let panel = egui::TopBottomPanel::top("band").exact_height(HEIGHT).show_separator_line(false);
    panel.frame(egui::Frame::new().fill(ctx.style().visuals.panel_fill)).show(ctx, |ui| {
        let r = ui.max_rect();
        let cy = r.center().y;
        let color = if status.activity == Activity::Idle { theme::RED_IDLE } else { theme::RED };
        let knot = r.right() - 48.0;
        let p = ui.painter();

        // Las dos puntas y el nudo, como en el logo.
        for end in [pos2(r.right() + S, cy - 30.0), pos2(r.right() - 14.0, cy + 30.0)] {
            p.line_segment([pos2(knot, cy), end], Stroke::new(M, color));
            p.circle_filled(end, M / 2.0, color);
        }
        p.rect_filled(Rect::from_min_max(pos2(r.left(), cy - HALF), pos2(knot, cy + HALF)), 0, color);
        p.circle_filled(pos2(knot, cy), 14.0, color);
        p.circle_stroke(pos2(knot, cy), 14.0, Stroke::new(2.0_f32, color.lerp_to_gamma(theme::NAVY, 0.4)));

        let plate = Rect::from_min_size(pos2(r.left() + M, cy - 34.0), vec2(136.0, 68.0));
        p.rect(plate, theme::RADIUS, theme::STEEL, Stroke::new(3.0_f32, theme::STEEL_EDGE), StrokeKind::Inside);
        let (state, value) = readout(core, status);
        p.text(plate.min + vec2(12.0, 10.0), Align2::LEFT_TOP, state, FontId::proportional(13.0), theme::NAVY);
        // Los números largos se encogen en vez de salirse de la placa.
        let size = if value.chars().count() > 9 { 16.0 } else { 25.0 };
        p.text(plate.left_bottom() + vec2(12.0, -8.0), Align2::LEFT_BOTTOM, value, FontId::proportional(size), theme::NAVY);

        let track = Rect::from_min_max(pos2(plate.right() + M, cy - HALF + S), pos2(knot - L_KNOT, cy + HALF - S));
        let clicker = status.activity == Activity::Clicking
            || (status.activity == Activity::Idle && core.section == Section::Clicker);
        let help = if status.activity == Activity::Recording {
            seconds(p, track, status.elapsed);
            "Una marca por cada segundo grabado"
        } else if clicker {
            rhythm(p, track, core.settings.clicker.interval());
            "Los clics que hará en 2 segundos"
        } else if let Some(m) = &core.current {
            events(p, track, cache.slots(m));
            if status.activity != Activity::Idle {
                let x = track.left() + track.width() * (status.position_ms as f32 / m.duration_ms.max(1) as f32).min(1.0);
                p.rect_filled(Rect::from_center_size(pos2(x, cy), vec2(4.0, HALF * 2.0)), 0, theme::STEEL);
            }
            "Lo que contiene la macro, de principio a fin.\n\
             Marca alta: clic. Marca baja: tecla.\n\
             Media marca hacia arriba o abajo: rueda. Línea central: movimiento."
        } else {
            return;
        };
        ui.interact(track, ui.id().with("track"), Sense::hover()).on_hover_text(help);
    });
}

/// Hueco entre las marcas y el nudo.
const L_KNOT: f32 = theme::L;

fn readout(core: &Core, status: &Status) -> (&'static str, String) {
    let time = format_duration(status.elapsed);
    match status.activity {
        Activity::Recording => ("Grabando", time),
        Activity::Playing => ("Reproduciendo", time),
        Activity::Paused => ("En pausa", time),
        Activity::Clicking => ("Haciendo clic", status.clicks.to_string()),
        Activity::Idle if core.section == Section::Clicker => ("Clics hechos", status.clicks.to_string()),
        Activity::Idle => {
            let ms = core.current.as_ref().map_or(0, |m| m.duration_ms);
            ("En espera", format_duration(Duration::from_millis(ms)))
        }
    }
}

fn mark(p: &egui::Painter, x: f32, top: f32, bottom: f32) {
    p.rect_filled(Rect::from_min_max(pos2(x, top), pos2(x + 2.0, bottom)), 0, Color32::WHITE);
}

fn events(p: &egui::Painter, t: Rect, slots: &[u8; SLOTS]) {
    let step = t.width() / SLOTS as f32;
    let cy = t.center().y;
    for (i, s) in slots.iter().enumerate() {
        let x = t.left() + i as f32 * step;
        if s & MOVE != 0 {
            p.rect_filled(Rect::from_min_max(pos2(x, cy - 1.0), pos2(x + step, cy + 1.0)), 0, Color32::WHITE);
        }
        for (flag, top, bottom) in
            [(CLICK, t.top(), t.bottom()), (KEY, t.bottom() - 9.0, t.bottom()), (UP, cy - 11.0, cy), (DOWN, cy, cy + 11.0)]
        {
            if s & flag != 0 {
                mark(p, x, top, bottom);
            }
        }
    }
}

/// Al llenarse la cinta, empieza otra vez por la izquierda.
fn seconds(p: &egui::Painter, t: Rect, elapsed: Duration) {
    let fit = (t.width() / 6.0).max(1.0) as u64;
    let secs = elapsed.as_secs();
    let first = secs - secs % fit;
    for s in first..=secs {
        let top = if s % 10 == 0 { t.top() } else { t.center().y };
        mark(p, t.left() + (s - first) as f32 * 6.0, top, t.bottom());
    }
}

fn rhythm(p: &egui::Painter, t: Rect, interval: Duration) {
    let step = t.width() * (interval.as_millis() as f32).max(1.0) / RHYTHM_MS;
    if step < 4.0 {
        p.rect_filled(t, 0, Color32::WHITE); // tan seguidos que las marcas se tocan
        return;
    }
    let mut x = t.left();
    while x < t.right() {
        mark(p, x, t.top(), t.bottom());
        x += step;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::macros::Event;

    #[test]
    fn summary_keeps_order_and_wheel_direction() {
        let wheel = |t_ms, delta| Event { t_ms, kind: EventKind::MouseWheel { delta, x: 0, y: 0 } };
        let s = summarize(&Macro::new("m", vec![wheel(0, 120), wheel(1000, -120)]));
        assert_eq!((s[0], s[SLOTS - 1]), (UP, DOWN));
        assert_eq!(summarize(&Macro::new("m", vec![wheel(0, 120)]))[0], UP, "macro de duración cero");
        assert_eq!(summarize(&Macro::new("m", vec![])), [0; SLOTS]);
    }
}
