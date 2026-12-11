//! Draws the game's options menu with the extended resolution list, and the game
//! screen layout for the selected entry.

use crate::patcher::{self, Res, BAR_H, SIDE_PANEL_W, TOP_ROWS};
use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, StrokeKind};

const WOOD: Color32 = Color32::from_rgb(0x8a, 0x5a, 0x2b);
const WOOD_DARK: Color32 = Color32::from_rgb(0x4a, 0x2c, 0x12);
const PARCH: Color32 = Color32::from_rgb(0xe9, 0xd6, 0xa8);
const PARCH_DARK: Color32 = Color32::from_rgb(0xc9, 0xad, 0x74);
const INK: Color32 = Color32::from_rgb(0x3b, 0x24, 0x10);
const GOLD: Color32 = Color32::from_rgb(0xf2, 0xc1, 0x4e);
const SEA: Color32 = Color32::from_rgb(0x2f, 0x5d, 0x73);

/// Text with its baseline at `pos` (like the original tool's drawing).
fn text(p: &Painter, pos: Pos2, s: &str, size: f32, col: Color32, align: Align2) {
    p.text(pos + vec2(0.0, size * 0.2), align, s, FontId::proportional(size), col);
}

pub fn draw(p: &Painter, area: Rect, entries: &[Res], current: usize) {
    let o = area.min.to_vec2();
    let size = area.size();
    p.rect_filled(area, 0.0, WOOD_DARK);
    let rows = entries.len();
    let current = current.min(rows.saturating_sub(1));
    let labels = patcher::menu_labels(entries);
    let m = Rect::from_min_size(pos2(20.0, 20.0) + o, vec2(size.x - 40.0, 130.0 + rows as f32 * 26.0));
    p.rect_filled(m, 0.0, WOOD);
    let inner = m.shrink(8.0);
    p.rect_filled(inner, 0.0, PARCH);
    p.rect_stroke(inner, 0.0, Stroke::new(2.0, WOOD_DARK), StrokeKind::Inside);
    text(p, pos2(m.center().x, m.min.y + 44.0), "Opciones", 24.0, INK, Align2::CENTER_BOTTOM);
    // the row as the game draws it: [-]  label  [+]
    let row = Rect::from_min_size(m.min + vec2(24.0, 62.0), vec2(m.width() - 48.0, 32.0));
    text(p, row.min + vec2(0.0, 22.0), "Resolución", 16.0, INK, Align2::LEFT_BOTTOM);
    let cx = row.min.x + 110.0;
    let cy = row.min.y + 16.0;
    p.circle_filled(pos2(cx, cy), 10.0, if current > 0 { GOLD } else { PARCH_DARK });
    p.line_segment([pos2(cx - 5.0, cy), pos2(cx + 5.0, cy)], Stroke::new(2.0, INK));
    let mid = (cx + 14.0 + row.max.x - 12.0) / 2.0;
    text(p, pos2(mid, row.min.y + 22.0), &labels[current], 16.0, INK, Align2::CENTER_BOTTOM);
    let px = row.max.x - 12.0;
    p.circle_filled(pos2(px, cy), 10.0, if current + 1 < rows { GOLD } else { PARCH_DARK });
    p.line_segment([pos2(px - 5.0, cy), pos2(px + 5.0, cy)], Stroke::new(2.0, INK));
    p.line_segment([pos2(px, cy - 5.0), pos2(px, cy + 5.0)], Stroke::new(2.0, INK));
    // every entry the buttons step through
    for (i, l) in labels.iter().enumerate() {
        let r = Rect::from_min_size(m.min + vec2(24.0, 104.0 + i as f32 * 26.0), vec2(m.width() - 48.0, 22.0));
        p.rect_filled(r, 0.0, if i == current { GOLD } else if i > 0 { PARCH_DARK } else { PARCH });
        text(p, r.min + vec2(10.0, 17.0), l, 14.0, INK, Align2::LEFT_BOTTOM);
        if i > 0 {
            text(p, pos2(r.max.x - 8.0, r.min.y + 17.0), "NUEVA", 11.0, WOOD_DARK, Align2::RIGHT_BOTTOM);
        }
    }
    // the game screen at the selected size
    let e = entries[current];
    let top = m.max.y + 24.0;
    text(p, pos2(20.0 + o.x, top), &format!("Partida a {} x {}", e.w, e.h), 15.0, PARCH, Align2::LEFT_BOTTOM);
    let avail = vec2(size.x - 40.0, area.max.y - top - 40.0);
    if avail.y < 40.0 {
        return;
    }
    let sc = (avail.x / e.w as f32).min(avail.y / e.h as f32);
    let screen = Rect::from_min_size(pos2(20.0 + o.x, top + 12.0), vec2(e.w as f32, e.h as f32) * sc);
    p.rect_filled(screen, 0.0, SEA);
    if e.w == 800 {
        text(p, screen.min + vec2(8.0, 20.0), "diseño original de 800 x 600", 12.0, PARCH, Align2::LEFT_BOTTOM);
        return;
    }
    let bw = (e.w - SIDE_PANEL_W) as f32;
    let (spw, bh, tr) = (SIDE_PANEL_W as f32, BAR_H as f32, TOP_ROWS as f32);
    p.rect_filled(Rect::from_min_size(screen.min, vec2(bw, bh) * sc), 0.0, Color32::from_rgb(0xc9, 0x8f, 0x4c));
    p.rect_filled(Rect::from_min_size(screen.min + vec2(bw, 0.0) * sc, vec2(spw, tr) * sc), 0.0, Color32::from_rgb(0x6b, 0x44, 0x23));
    p.rect_filled(
        Rect::from_min_size(screen.min + vec2(bw, tr) * sc, vec2(spw, e.h as f32 - tr) * sc),
        0.0,
        Color32::from_rgb(0xb9, 0x82, 0x4a),
    );
    p.rect_stroke(screen, 0.0, Stroke::new(2.0, GOLD), StrokeKind::Inside);
    text(
        p,
        pos2(20.0 + o.x, screen.max.y + 16.0),
        &format!(
            "barra {} px · panel {} x {} px (se ajustan solos en el juego)",
            e.w - SIDE_PANEL_W,
            SIDE_PANEL_W,
            e.h - TOP_ROWS
        ),
        12.0,
        PARCH_DARK,
        Align2::LEFT_BOTTOM,
    );
}
