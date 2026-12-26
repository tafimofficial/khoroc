use egui::{pos2, vec2, Color32, CornerRadius, Painter, Pos2, Rect, Stroke};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimpleIcon {
    Food,
    Grocery,
    Transport,
    Bills,
    Shopping,
    Health,
    Tea,
    Other,
}

fn arc(painter: &Painter, c: Pos2, r: f32, s_ang: f32, e_ang: f32, st: Stroke) {
    let segs = 10;
    let pts: Vec<Pos2> = (0..=segs)
        .map(|i| {
            let a = s_ang + (e_ang - s_ang) * (i as f32 / segs as f32);
            pos2(c.x + a.cos() * r, c.y + a.sin() * r)
        })
        .collect();
    painter.add(egui::Shape::line(pts, st));
}

pub fn draw_cat_icon(painter: &Painter, icon: SimpleIcon, c: Pos2, sz: f32, col: Color32) {
    let r = sz * 0.42;
    let s = Stroke::new(1.7_f32, col);
    match icon {
        SimpleIcon::Food => {
            let fx = c.x - r * 0.4;
            painter.line_segment([pos2(fx, c.y - r * 0.8), pos2(fx, c.y + r * 0.8)], s);
            painter.line_segment([pos2(fx - r * 0.25, c.y - r * 0.8), pos2(fx - r * 0.25, c.y - r * 0.15)], s);
            painter.line_segment([pos2(fx + r * 0.25, c.y - r * 0.8), pos2(fx + r * 0.25, c.y - r * 0.15)], s);
            let kx = c.x + r * 0.42;
            painter.line_segment([pos2(kx, c.y - r * 0.8), pos2(kx, c.y + r * 0.8)], s);
        }
        SimpleIcon::Grocery => {
            let pts = vec![
                pos2(c.x - r * 0.85, c.y - r * 0.12),
                pos2(c.x + r * 0.85, c.y - r * 0.12),
                pos2(c.x + r * 0.62, c.y + r * 0.72),
                pos2(c.x - r * 0.62, c.y + r * 0.72),
            ];
            painter.add(egui::Shape::closed_line(pts, s));
            painter.line_segment([pos2(c.x - r * 0.45, c.y - r * 0.12), pos2(c.x - r * 0.15, c.y - r * 0.75)], s);
            painter.line_segment([pos2(c.x + r * 0.45, c.y - r * 0.12), pos2(c.x + r * 0.15, c.y - r * 0.75)], s);
        }
        SimpleIcon::Transport => {
            painter.rect_stroke(Rect::from_center_size(pos2(c.x, c.y + r * 0.14), vec2(r * 1.65, r * 0.65)), CornerRadius::same(3), s, egui::StrokeKind::Inside);
            painter.circle_filled(pos2(c.x - r * 0.45, c.y + r * 0.58), r * 0.19, col);
            painter.circle_filled(pos2(c.x + r * 0.45, c.y + r * 0.58), r * 0.19, col);
        }
        SimpleIcon::Bills => {
            let pts = vec![
                pos2(c.x + r * 0.15, c.y - r * 0.85),
                pos2(c.x - r * 0.5, c.y + r * 0.05),
                pos2(c.x + r * 0.05, c.y + r * 0.05),
                pos2(c.x - r * 0.2, c.y + r * 0.85),
                pos2(c.x + r * 0.52, c.y - r * 0.12),
            ];
            painter.add(egui::Shape::line(pts, s));
        }
        SimpleIcon::Shopping => {
            let bag = Rect::from_center_size(pos2(c.x, c.y + r * 0.18), vec2(r * 1.4, r * 1.18));
            painter.rect_stroke(bag, CornerRadius::same(3), s, egui::StrokeKind::Inside);
            arc(painter, pos2(c.x, c.y - r * 0.4), r * 0.34, PI, 0.0, s);
        }
        SimpleIcon::Health => {
            let t = r * 0.52;
            painter.rect_filled(Rect::from_center_size(c, vec2(t, r * 1.5)), CornerRadius::same(2), col);
            painter.rect_filled(Rect::from_center_size(c, vec2(r * 1.5, t)), CornerRadius::same(2), col);
        }
        SimpleIcon::Tea => {
            let cup = Rect::from_center_size(pos2(c.x - r * 0.1, c.y + r * 0.22), vec2(r * 1.1, r * 0.98));
            painter.rect_stroke(cup, CornerRadius { nw: 2, ne: 2, sw: 4, se: 4 }, s, egui::StrokeKind::Inside);
            arc(painter, pos2(cup.right(), cup.center().y - r * 0.05), r * 0.24, -PI * 0.5, PI * 0.5, s);
        }
        SimpleIcon::Other => {
            painter.circle_filled(pos2(c.x - r * 0.48, c.y), r * 0.17, col);
            painter.circle_filled(c, r * 0.17, col);
            painter.circle_filled(pos2(c.x + r * 0.48, c.y), r * 0.17, col);
        }
    }
}

pub fn draw_plus(painter: &Painter, c: Pos2, sz: f32, col: Color32, w: f32) {
    let r = sz * 0.36;
    let s = Stroke::new(w, col);
    painter.line_segment([pos2(c.x - r, c.y), pos2(c.x + r, c.y)], s);
    painter.line_segment([pos2(c.x, c.y - r), pos2(c.x, c.y + r)], s);
}

pub fn draw_close(painter: &Painter, c: Pos2, sz: f32, col: Color32) {
    let r = sz * 0.32;
    let s = Stroke::new(1.9_f32, col);
    painter.line_segment([pos2(c.x - r, c.y - r), pos2(c.x + r, c.y + r)], s);
    painter.line_segment([pos2(c.x + r, c.y - r), pos2(c.x - r, c.y + r)], s);
}

pub fn draw_chevron(painter: &Painter, c: Pos2, sz: f32, col: Color32, dir: i32) {
    let r = sz * 0.28;
    let s = Stroke::new(2.0_f32, col);
    let pts = if dir < 0 {
        vec![pos2(c.x + r * 0.45, c.y - r), pos2(c.x - r * 0.45, c.y), pos2(c.x + r * 0.45, c.y + r)]
    } else {
        vec![pos2(c.x - r * 0.45, c.y - r), pos2(c.x + r * 0.45, c.y), pos2(c.x - r * 0.45, c.y + r)]
    };
    painter.add(egui::Shape::line(pts, s));
}

pub fn draw_backspace(painter: &Painter, c: Pos2, sz: f32, col: Color32) {
    let r = sz * 0.42;
    let s = Stroke::new(1.8_f32, col);
    let pts = vec![
        pos2(c.x - r * 0.85, c.y),
        pos2(c.x - r * 0.3, c.y - r * 0.52),
        pos2(c.x + r * 0.82, c.y - r * 0.52),
        pos2(c.x + r * 0.82, c.y + r * 0.52),
        pos2(c.x - r * 0.3, c.y + r * 0.52),
    ];
    painter.add(egui::Shape::closed_line(pts, s));
    painter.line_segment([pos2(c.x + r * 0.05, c.y - r * 0.2), pos2(c.x + r * 0.42, c.y + r * 0.2)], s);
    painter.line_segment([pos2(c.x + r * 0.42, c.y - r * 0.2), pos2(c.x + r * 0.05, c.y + r * 0.2)], s);
}

pub fn draw_calendar(painter: &Painter, c: Pos2, sz: f32, col: Color32) {
    let r = sz * 0.4;
    let s = Stroke::new(1.7_f32, col);
    let box_r = Rect::from_center_size(pos2(c.x, c.y + r * 0.08), vec2(r * 1.62, r * 1.44));
    painter.rect_stroke(box_r, CornerRadius::same(3), s, egui::StrokeKind::Inside);
    painter.line_segment([pos2(box_r.left(), box_r.top() + r * 0.48), pos2(box_r.right(), box_r.top() + r * 0.48)], s);
}

pub fn draw_moon_sun(painter: &Painter, c: Pos2, sz: f32, col: Color32, is_dark: bool) {
    let r = sz * 0.38;
    let s = Stroke::new(1.7_f32, col);
    if is_dark {
        painter.circle_stroke(c, r * 0.45, s);
        for i in 0..8 {
            let a = i as f32 * PI * 0.25;
            painter.line_segment([pos2(c.x + a.cos() * r * 0.72, c.y + a.sin() * r * 0.72), pos2(c.x + a.cos() * r * 1.0, c.y + a.sin() * r * 1.0)], s);
        }
    } else {
        arc(painter, c, r * 0.75, -PI * 0.32, PI * 1.25, Stroke::new(1.9_f32, col));
    }
}

pub fn draw_tab_today(painter: &Painter, c: Pos2, sz: f32, col: Color32) {
    let r = sz * 0.4;
    let s = Stroke::new(1.85_f32, col);
    painter.rect_stroke(Rect::from_center_size(c, vec2(r * 1.65, r * 1.55)), CornerRadius::same(4), s, egui::StrokeKind::Inside);
    painter.circle_filled(c, r * 0.24, col);
}

pub fn draw_tab_report(painter: &Painter, c: Pos2, sz: f32, col: Color32) {
    let r = sz * 0.4;
    let bw = r * 0.36;
    let bot = c.y + r * 0.8;
    for (dx, h) in [(-0.6, 0.8), (0.0, 1.45), (0.6, 1.1)] {
        painter.rect_filled(Rect::from_min_max(pos2(c.x + r * dx - bw * 0.5, bot - r * h), pos2(c.x + r * dx + bw * 0.5, bot)), CornerRadius::same(2), col);
    }
}

pub fn draw_tab_settings(painter: &Painter, c: Pos2, sz: f32, col: Color32) {
    let r = sz * 0.38;
    let s = Stroke::new(1.8_f32, col);
    painter.circle_stroke(c, r * 0.52, s);
    for i in 0..6 {
        let a = i as f32 * PI / 3.0;
        painter.line_segment([pos2(c.x + a.cos() * r * 0.65, c.y + a.sin() * r * 0.65), pos2(c.x + a.cos() * r * 0.98, c.y + a.sin() * r * 0.98)], s);
    }
}
