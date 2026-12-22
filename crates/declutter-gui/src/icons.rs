//! Crisp vector icons painted with `egui::Painter` so every icon renders razor-sharp at any DPI
//! with zero missing-glyph boxes.

use eframe::egui::{pos2, vec2, Color32, CornerRadius, Painter, Rect, Stroke, StrokeKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Brand,
    Home,
    Sort,
    Copy,
    Image,
    Storage,
    Folder,
    Settings,
    Search,
    Pin,
    Check,
    Trash,
    Undo,
    Export,
    Refresh,
    Warning,
    Open,
    Plus,
    Close,
    Sparkle,
    Shield,
    Info,
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let w = (s * 0.1).max(1.3);
    let stroke = Stroke::new(w, color);

    match icon {
        Icon::Brand => {
            // Rounded blue badge drawn by caller; draw crisp sparkle broom bars inside.
            let r = s * 0.28;
            painter.line_segment([pos2(c.x - r, c.y - r * 0.55), pos2(c.x + r, c.y - r * 0.55)], Stroke::new(w * 1.15, color));
            painter.line_segment([pos2(c.x - r, c.y), pos2(c.x + r * 0.45, c.y)], Stroke::new(w * 1.15, color));
            painter.line_segment([pos2(c.x - r, c.y + r * 0.55), pos2(c.x - r * 0.05, c.y + r * 0.55)], Stroke::new(w * 1.15, color));
            painter.circle_filled(pos2(c.x + r * 0.7, c.y + r * 0.52), w * 1.0, color);
        }
        Icon::Home => {
            let roof = vec![
                pos2(c.x - s * 0.34, c.y - s * 0.02),
                pos2(c.x, c.y - s * 0.34),
                pos2(c.x + s * 0.34, c.y - s * 0.02),
            ];
            painter.add(eframe::egui::Shape::line(roof, stroke));
            let body = Rect::from_min_max(
                pos2(c.x - s * 0.24, c.y - s * 0.04),
                pos2(c.x + s * 0.24, c.y + s * 0.32),
            );
            painter.rect_stroke(body, CornerRadius::same(1), stroke, StrokeKind::Middle);
            painter.line_segment(
                [pos2(c.x, c.y + s * 0.14), pos2(c.x, c.y + s * 0.32)],
                stroke,
            );
        }
        Icon::Sort => {
            let x1 = c.x - s * 0.18;
            let x2 = c.x + s * 0.18;
            painter.line_segment([pos2(x1, c.y - s * 0.28), pos2(x1, c.y + s * 0.28)], stroke);
            painter.add(eframe::egui::Shape::line(
                vec![pos2(x1 - s * 0.14, c.y - s * 0.12), pos2(x1, c.y - s * 0.28), pos2(x1 + s * 0.14, c.y - s * 0.12)],
                stroke,
            ));
            painter.line_segment([pos2(x2, c.y - s * 0.28), pos2(x2, c.y + s * 0.28)], stroke);
            painter.add(eframe::egui::Shape::line(
                vec![pos2(x2 - s * 0.14, c.y + s * 0.12), pos2(x2, c.y + s * 0.28), pos2(x2 + s * 0.14, c.y + s * 0.12)],
                stroke,
            ));
        }
        Icon::Copy => {
            let back = Rect::from_min_size(pos2(c.x - s * 0.28, c.y - s * 0.30), vec2(s * 0.42, s * 0.46));
            let front = Rect::from_min_size(pos2(c.x - s * 0.12, c.y - s * 0.14), vec2(s * 0.42, s * 0.46));
            painter.rect_stroke(front, CornerRadius::same(2), stroke, StrokeKind::Middle);
            painter.line_segment([back.left_top(), back.right_top()], stroke);
            painter.line_segment([back.left_top(), back.left_bottom()], stroke);
            painter.line_segment([back.left_bottom(), pos2(front.left(), back.bottom())], stroke);
            painter.line_segment([back.right_top(), pos2(back.right(), front.top())], stroke);
        }
        Icon::Image => {
            let frame = Rect::from_center_size(c, vec2(s * 0.68, s * 0.56));
            painter.rect_stroke(frame, CornerRadius::same(2), stroke, StrokeKind::Middle);
            painter.circle_filled(pos2(frame.left() + frame.width() * 0.28, frame.top() + frame.height() * 0.32), s * 0.06, color);
            let mtn = vec![
                pos2(frame.left() + 2.0, frame.bottom() - 2.0),
                pos2(frame.left() + frame.width() * 0.38, frame.center().y + s * 0.02),
                pos2(frame.left() + frame.width() * 0.60, frame.bottom() - frame.height() * 0.22),
                pos2(frame.left() + frame.width() * 0.78, frame.center().y - s * 0.02),
                pos2(frame.right() - 2.0, frame.bottom() - 2.0),
            ];
            painter.add(eframe::egui::Shape::line(mtn, stroke));
        }
        Icon::Storage => {
            for dy in [-0.20_f32, 0.02, 0.24] {
                let r = Rect::from_center_size(pos2(c.x, c.y + s * dy), vec2(s * 0.64, s * 0.16));
                painter.rect_stroke(r, CornerRadius::same(2), stroke, StrokeKind::Middle);
                painter.circle_filled(pos2(r.right() - s * 0.1, r.center().y), s * 0.03, color);
            }
        }
        Icon::Folder => {
            let pts = vec![
                pos2(c.x - s * 0.34, c.y - s * 0.24),
                pos2(c.x - s * 0.08, c.y - s * 0.24),
                pos2(c.x + s * 0.02, c.y - s * 0.13),
                pos2(c.x + s * 0.34, c.y - s * 0.13),
                pos2(c.x + s * 0.34, c.y + s * 0.26),
                pos2(c.x - s * 0.34, c.y + s * 0.26),
                pos2(c.x - s * 0.34, c.y - s * 0.24),
            ];
            painter.add(eframe::egui::Shape::line(pts, stroke));
        }
        Icon::Settings => {
            painter.circle_stroke(c, s * 0.16, stroke);
            painter.circle_stroke(c, s * 0.29, stroke);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                let dir = vec2(a.cos(), a.sin());
                painter.line_segment([c + dir * (s * 0.28), c + dir * (s * 0.36)], Stroke::new(w * 1.3, color));
            }
        }
        Icon::Search => {
            let cc = pos2(c.x - s * 0.07, c.y - s * 0.07);
            painter.circle_stroke(cc, s * 0.23, stroke);
            painter.line_segment([cc + vec2(s * 0.16, s * 0.16), pos2(c.x + s * 0.32, c.y + s * 0.32)], Stroke::new(w * 1.2, color));
        }
        Icon::Pin => {
            painter.line_segment([pos2(c.x - s * 0.20, c.y - s * 0.26), pos2(c.x + s * 0.20, c.y - s * 0.26)], stroke);
            painter.line_segment([pos2(c.x - s * 0.14, c.y - s * 0.26), pos2(c.x - s * 0.22, c.y + s * 0.04)], stroke);
            painter.line_segment([pos2(c.x + s * 0.14, c.y - s * 0.26), pos2(c.x + s * 0.22, c.y + s * 0.04)], stroke);
            painter.line_segment([pos2(c.x - s * 0.26, c.y + s * 0.04), pos2(c.x + s * 0.26, c.y + s * 0.04)], stroke);
            painter.line_segment([pos2(c.x, c.y + s * 0.04), pos2(c.x, c.y + s * 0.34)], stroke);
        }
        Icon::Check => {
            painter.add(eframe::egui::Shape::line(
                vec![
                    pos2(c.x - s * 0.26, c.y + s * 0.02),
                    pos2(c.x - s * 0.06, c.y + s * 0.22),
                    pos2(c.x + s * 0.28, c.y - s * 0.20),
                ],
                Stroke::new(w * 1.25, color),
            ));
        }
        Icon::Trash => {
            painter.line_segment([pos2(c.x - s * 0.28, c.y - s * 0.20), pos2(c.x + s * 0.28, c.y - s * 0.20)], stroke);
            painter.line_segment([pos2(c.x - s * 0.12, c.y - s * 0.29), pos2(c.x + s * 0.12, c.y - s * 0.29)], stroke);
            let body = Rect::from_min_max(pos2(c.x - s * 0.20, c.y - s * 0.18), pos2(c.x + s * 0.20, c.y + s * 0.30));
            painter.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Middle);
            painter.line_segment([pos2(c.x - s * 0.06, c.y - s * 0.06), pos2(c.x - s * 0.06, c.y + s * 0.18)], stroke);
            painter.line_segment([pos2(c.x + s * 0.06, c.y - s * 0.06), pos2(c.x + s * 0.06, c.y + s * 0.18)], stroke);
        }
        Icon::Undo => {
            let pts = vec![
                pos2(c.x - s * 0.26, c.y - s * 0.06),
                pos2(c.x + s * 0.08, c.y - s * 0.06),
                pos2(c.x + s * 0.24, c.y + s * 0.04),
                pos2(c.x + s * 0.24, c.y + s * 0.18),
                pos2(c.x + s * 0.08, c.y + s * 0.26),
                pos2(c.x - s * 0.14, c.y + s * 0.26),
            ];
            painter.add(eframe::egui::Shape::line(pts, stroke));
            painter.add(eframe::egui::Shape::line(
                vec![
                    pos2(c.x - s * 0.10, c.y - s * 0.22),
                    pos2(c.x - s * 0.28, c.y - s * 0.06),
                    pos2(c.x - s * 0.10, c.y + s * 0.10),
                ],
                stroke,
            ));
        }
        Icon::Export => {
            let box_pts = vec![
                pos2(c.x - s * 0.28, c.y + s * 0.02),
                pos2(c.x - s * 0.28, c.y + s * 0.28),
                pos2(c.x + s * 0.28, c.y + s * 0.28),
                pos2(c.x + s * 0.28, c.y + s * 0.02),
            ];
            painter.add(eframe::egui::Shape::line(box_pts, stroke));
            painter.line_segment([pos2(c.x, c.y + s * 0.10), pos2(c.x, c.y - s * 0.28)], stroke);
            painter.add(eframe::egui::Shape::line(
                vec![pos2(c.x - s * 0.15, c.y - s * 0.14), pos2(c.x, c.y - s * 0.28), pos2(c.x + s * 0.15, c.y - s * 0.14)],
                stroke,
            ));
        }
        Icon::Refresh => {
            painter.circle_stroke(c, s * 0.24, stroke);
            painter.add(eframe::egui::Shape::line(
                vec![
                    pos2(c.x + s * 0.10, c.y - s * 0.28),
                    pos2(c.x + s * 0.26, c.y - s * 0.16),
                    pos2(c.x + s * 0.12, c.y - s * 0.06),
                ],
                stroke,
            ));
        }
        Icon::Warning => {
            let tri = vec![
                pos2(c.x, c.y - s * 0.30),
                pos2(c.x + s * 0.32, c.y + s * 0.28),
                pos2(c.x - s * 0.32, c.y + s * 0.28),
                pos2(c.x, c.y - s * 0.30),
            ];
            painter.add(eframe::egui::Shape::line(tri, stroke));
            painter.line_segment([pos2(c.x, c.y - s * 0.08), pos2(c.x, c.y + s * 0.12)], stroke);
            painter.circle_filled(pos2(c.x, c.y + s * 0.21), w * 0.75, color);
        }
        Icon::Open => {
            let b = vec![
                pos2(c.x + s * 0.02, c.y - s * 0.26),
                pos2(c.x - s * 0.26, c.y - s * 0.26),
                pos2(c.x - s * 0.26, c.y + s * 0.26),
                pos2(c.x + s * 0.26, c.y + s * 0.26),
                pos2(c.x + s * 0.26, c.y - s * 0.02),
            ];
            painter.add(eframe::egui::Shape::line(b, stroke));
            painter.line_segment([pos2(c.x - s * 0.02, c.y + s * 0.02), pos2(c.x + s * 0.28, c.y - s * 0.28)], stroke);
            painter.add(eframe::egui::Shape::line(
                vec![pos2(c.x + s * 0.08, c.y - s * 0.28), pos2(c.x + s * 0.28, c.y - s * 0.28), pos2(c.x + s * 0.28, c.y - s * 0.08)],
                stroke,
            ));
        }
        Icon::Plus => {
            painter.line_segment([pos2(c.x - s * 0.26, c.y), pos2(c.x + s * 0.26, c.y)], stroke);
            painter.line_segment([pos2(c.x, c.y - s * 0.26), pos2(c.x, c.y + s * 0.26)], stroke);
        }
        Icon::Close => {
            painter.line_segment([pos2(c.x - s * 0.22, c.y - s * 0.22), pos2(c.x + s * 0.22, c.y + s * 0.22)], stroke);
            painter.line_segment([pos2(c.x + s * 0.22, c.y - s * 0.22), pos2(c.x - s * 0.22, c.y + s * 0.22)], stroke);
        }
        Icon::Sparkle => {
            let pts = vec![
                pos2(c.x, c.y - s * 0.34),
                pos2(c.x + s * 0.10, c.y - s * 0.10),
                pos2(c.x + s * 0.34, c.y),
                pos2(c.x + s * 0.10, c.y + s * 0.10),
                pos2(c.x, c.y + s * 0.34),
                pos2(c.x - s * 0.10, c.y + s * 0.10),
                pos2(c.x - s * 0.34, c.y),
                pos2(c.x - s * 0.10, c.y - s * 0.10),
                pos2(c.x, c.y - s * 0.34),
            ];
            painter.add(eframe::egui::Shape::line(pts, stroke));
        }
        Icon::Shield => {
            let pts = vec![
                pos2(c.x, c.y - s * 0.32),
                pos2(c.x + s * 0.28, c.y - s * 0.20),
                pos2(c.x + s * 0.26, c.y + s * 0.08),
                pos2(c.x, c.y + s * 0.34),
                pos2(c.x - s * 0.26, c.y + s * 0.08),
                pos2(c.x - s * 0.28, c.y - s * 0.20),
                pos2(c.x, c.y - s * 0.32),
            ];
            painter.add(eframe::egui::Shape::line(pts, stroke));
            painter.add(eframe::egui::Shape::line(
                vec![pos2(c.x - s * 0.12, c.y + s * 0.02), pos2(c.x - s * 0.02, c.y + s * 0.12), pos2(c.x + s * 0.15, c.y - s * 0.08)],
                stroke,
            ));
        }
        Icon::Info => {
            painter.circle_stroke(c, s * 0.30, stroke);
            painter.circle_filled(pos2(c.x, c.y - s * 0.14), w * 0.75, color);
            painter.line_segment([pos2(c.x, c.y - s * 0.02), pos2(c.x, c.y + s * 0.18)], stroke);
        }
    }
}
