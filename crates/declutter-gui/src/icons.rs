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
    Download,
    Desktop,
    Refresh,
    Warning,
    Open,
    Plus,
    Close,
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
            // Exact geometric Sorted Folder mark matching assets/logo-mark.svg.
            // Caller fills the outer rounded cobalt tile; here we paint the sky tab, white face, and 3 bars.
            let tab_color = Color32::from_rgb(182, 222, 254); // #B6DEFE
            let face_color = Color32::WHITE;
            let bar_color = color; // cobalt tile hue for carved bars
            let left = rect.left() + s * 0.04;
            let right = rect.right() - s * 0.04;
            let top = rect.top() + s * 0.06;
            let bottom = rect.bottom() - s * 0.06;
            let w_f = right - left;
            let h_f = bottom - top;

            // Back tab (left shoulder + horizontal back lip)
            let tab_left = Rect::from_min_max(pos2(left, top), pos2(left + w_f * 0.44, top + h_f * 0.36));
            let tab_full = Rect::from_min_max(pos2(left, top + h_f * 0.14), pos2(right, top + h_f * 0.36));
            let tr = ((s * 0.10).round().clamp(1.0, 6.0)) as u8;
            painter.rect_filled(tab_left, CornerRadius::same(tr), tab_color);
            painter.rect_filled(tab_full, CornerRadius::same(tr), tab_color);

            // Front white folder face
            let face = Rect::from_min_max(pos2(left, top + h_f * 0.22), pos2(right, bottom));
            let fr = ((s * 0.12).round().clamp(1.0, 6.0)) as u8;
            painter.rect_filled(face, CornerRadius::same(fr), face_color);

            // Three descending sorted bars optically centered in the face
            let bx = left + w_f * 0.17;
            let bh = (h_f * 0.11).max(1.5);
            let br = ((bh * 0.5).round().clamp(1.0, 4.0)) as u8;
            let gap = h_f * 0.165;
            let y0 = face.center().y - gap - bh * 0.5;
            for (i, frac) in [0.66_f32, 0.48, 0.30].iter().enumerate() {
                let by = y0 + gap * (i as f32);
                let bar = Rect::from_min_size(pos2(bx, by), vec2(w_f * frac, bh));
                painter.rect_filled(bar, CornerRadius::same(br), bar_color);
            }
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
        Icon::Desktop => {
            let monitor = Rect::from_center_size(c - vec2(0.0, s * 0.1), vec2(s * 0.8, s * 0.54));
            painter.rect_stroke(monitor, 2.0, stroke, StrokeKind::Middle);
            painter.line_segment([monitor.center_bottom(), c + vec2(0.0, s * 0.35)], stroke);
            painter.hline(c.x - s * 0.2..=c.x + s * 0.2, c.y + s * 0.35, stroke);
        }
        Icon::Export | Icon::Download => {
            let box_pts = vec![
                pos2(c.x - s * 0.28, c.y + s * 0.02),
                pos2(c.x - s * 0.28, c.y + s * 0.28),
                pos2(c.x + s * 0.28, c.y + s * 0.28),
                pos2(c.x + s * 0.28, c.y + s * 0.02),
            ];
            painter.add(eframe::egui::Shape::line(box_pts, stroke));
            let (tip, wing) = if icon == Icon::Download { (0.10, -0.04) } else { (-0.28, -0.14) };
            painter.line_segment([pos2(c.x, c.y + s * 0.10), pos2(c.x, c.y - s * 0.28)], stroke);
            painter.add(eframe::egui::Shape::line(
                vec![pos2(c.x - s * 0.15, c.y + s * wing), pos2(c.x, c.y + s * tip), pos2(c.x + s * 0.15, c.y + s * wing)],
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
