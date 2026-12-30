use std::f32::consts::{FRAC_PI_2, TAU};

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{
    Color32, CornerRadius, CursorIcon, Painter, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2,
};

use crate::anim;
use crate::theme;

/// Crisp DPI-independent vector icons painted directly with `egui::Painter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    Next,
    Prev,
    Shuffle,
    Repeat,
    RepeatOne,
    ThumbsUp,
    ThumbsUpFilled,
    ThumbsDown,
    ThumbsDownFilled,
    Microphone,
    Queue,
    VolumeHigh,
    VolumeLow,
    VolumeMute,
    AudioOutput,
    Home,
    HeartFilled,
    Playlist,
    Cassette,
    Search,
    User,
    Artist,
    MusicNote,
    Refresh,
    Back,
    Forward,
    Close,
    Plus,
    PlayNext,
    SignOut,
    SignIn,
    Expand,
    ChevronDown,
    ChevronUp,
    ChevronRight,
    Check,
    Download,
    Settings,
    Folder,
    Trash,
    ExternalLink,
    PanelClose,
    PanelOpen,
    Compass,
    Roller,
    Bolt,
    Keyboard,
    Info,
}

/// Paint a crisp vector icon inside `rect` using `color`.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let stroke_w = (s * 0.105).clamp(1.3, 2.3);
    let stroke = Stroke::new(stroke_w, color);

    match icon {
        Icon::Play => {
            let pts = vec![
                pos2(c.x - s * 0.24, c.y - s * 0.34),
                pos2(c.x + s * 0.36, c.y),
                pos2(c.x - s * 0.24, c.y + s * 0.34),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Pause => {
            let bar_w = s * 0.20;
            let bar_h = s * 0.64;
            let gap = s * 0.14;
            let cr = CornerRadius::same((bar_w * 0.35).round().max(1.0) as u8);
            let left = Rect::from_center_size(
                pos2(c.x - gap * 0.5 - bar_w * 0.5, c.y),
                vec2(bar_w, bar_h),
            );
            let right = Rect::from_center_size(
                pos2(c.x + gap * 0.5 + bar_w * 0.5, c.y),
                vec2(bar_w, bar_h),
            );
            painter.rect_filled(left, cr, color);
            painter.rect_filled(right, cr, color);
        }
        Icon::Next => {
            let pts = vec![
                pos2(c.x - s * 0.32, c.y - s * 0.30),
                pos2(c.x + s * 0.14, c.y),
                pos2(c.x - s * 0.32, c.y + s * 0.30),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
            let bar = Rect::from_center_size(pos2(c.x + s * 0.26, c.y), vec2(s * 0.13, s * 0.58));
            painter.rect_filled(bar, CornerRadius::same(1), color);
        }
        Icon::Prev => {
            let bar = Rect::from_center_size(pos2(c.x - s * 0.26, c.y), vec2(s * 0.13, s * 0.58));
            painter.rect_filled(bar, CornerRadius::same(1), color);
            let pts = vec![
                pos2(c.x + s * 0.32, c.y - s * 0.30),
                pos2(c.x - s * 0.14, c.y),
                pos2(c.x + s * 0.32, c.y + s * 0.30),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Shuffle => {
            let x0 = c.x - s * 0.36;
            let x1 = c.x - s * 0.08;
            let x2 = c.x + s * 0.10;
            let x3 = c.x + s * 0.34;
            let yt = c.y - s * 0.22;
            let yb = c.y + s * 0.22;
            painter.add(Shape::line(
                vec![pos2(x0, yt), pos2(x1, yt), pos2(x2, yb), pos2(x3, yb)],
                stroke,
            ));
            painter.add(Shape::line(
                vec![pos2(x0, yb), pos2(x1, yb), pos2(x2, yt), pos2(x3, yt)],
                stroke,
            ));
            let ah = s * 0.12;
            painter.line_segment([pos2(x3 - ah, yt - ah * 0.8), pos2(x3, yt)], stroke);
            painter.line_segment([pos2(x3 - ah, yt + ah * 0.8), pos2(x3, yt)], stroke);
            painter.line_segment([pos2(x3 - ah, yb - ah * 0.8), pos2(x3, yb)], stroke);
            painter.line_segment([pos2(x3 - ah, yb + ah * 0.8), pos2(x3, yb)], stroke);
        }
        Icon::Repeat | Icon::RepeatOne => {
            let x0 = c.x - s * 0.34;
            let x1 = c.x + s * 0.34;
            let yt = c.y - s * 0.22;
            let yb = c.y + s * 0.22;
            painter.add(Shape::line(
                vec![pos2(x0, c.y - s * 0.04), pos2(x0, yt), pos2(x1, yt)],
                stroke,
            ));
            painter.add(Shape::line(
                vec![pos2(x1, c.y + s * 0.04), pos2(x1, yb), pos2(x0, yb)],
                stroke,
            ));
            let ah = s * 0.12;
            painter.line_segment([pos2(x1 - ah, yt - ah * 0.8), pos2(x1, yt)], stroke);
            painter.line_segment([pos2(x1 - ah, yt + ah * 0.8), pos2(x1, yt)], stroke);
            painter.line_segment([pos2(x0 + ah, yb - ah * 0.8), pos2(x0, yb)], stroke);
            painter.line_segment([pos2(x0 + ah, yb + ah * 0.8), pos2(x0, yb)], stroke);

            if matches!(icon, Icon::RepeatOne) {
                painter.circle_filled(pos2(c.x, c.y), s * 0.13, color);
            }
        }
        Icon::ThumbsUp | Icon::ThumbsUpFilled => {
            let filled = matches!(icon, Icon::ThumbsUpFilled);
            paint_thumb(painter, c, s, false, filled, color, stroke);
        }
        Icon::ThumbsDown | Icon::ThumbsDownFilled => {
            let filled = matches!(icon, Icon::ThumbsDownFilled);
            paint_thumb(painter, c, s, true, filled, color, stroke);
        }
        Icon::Microphone => {
            let cap = Rect::from_center_size(
                pos2(c.x, c.y - s * 0.12),
                vec2(s * 0.28, s * 0.44),
            );
            let cr = CornerRadius::same((s * 0.14).round().max(2.0) as u8);
            painter.rect_stroke(cap, cr, stroke, StrokeKind::Middle);
            let mut arc = Vec::with_capacity(13);
            let r = s * 0.25;
            for i in 0..=12 {
                let a = (i as f32 / 12.0) * std::f32::consts::PI;
                arc.push(pos2(c.x + a.cos() * r, c.y - s * 0.02 + a.sin() * r));
            }
            painter.add(Shape::line(arc, stroke));
            painter.line_segment(
                [pos2(c.x, c.y + s * 0.23), pos2(c.x, c.y + s * 0.38)],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(c.x - s * 0.18, c.y + s * 0.38),
                    pos2(c.x + s * 0.18, c.y + s * 0.38),
                ],
                stroke,
            );
        }
        Icon::Queue => {
            let x0 = c.x - s * 0.34;
            let x1 = c.x + s * 0.34;
            painter.line_segment([pos2(x0, c.y - s * 0.24), pos2(x1, c.y - s * 0.24)], stroke);
            painter.line_segment([pos2(x0, c.y), pos2(x1, c.y)], stroke);
            painter.line_segment(
                [pos2(x0, c.y + s * 0.24), pos2(c.x + s * 0.04, c.y + s * 0.24)],
                stroke,
            );
            let tri = vec![
                pos2(c.x + s * 0.14, c.y + s * 0.12),
                pos2(c.x + s * 0.36, c.y + s * 0.24),
                pos2(c.x + s * 0.14, c.y + s * 0.36),
            ];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        Icon::VolumeHigh | Icon::VolumeLow | Icon::VolumeMute => {
            let pts = vec![
                pos2(c.x - s * 0.34, c.y - s * 0.12),
                pos2(c.x - s * 0.16, c.y - s * 0.12),
                pos2(c.x + s * 0.04, c.y - s * 0.30),
                pos2(c.x + s * 0.04, c.y + s * 0.30),
                pos2(c.x - s * 0.16, c.y + s * 0.12),
                pos2(c.x - s * 0.34, c.y + s * 0.12),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));

            match icon {
                Icon::VolumeMute => {
                    let x0 = c.x + s * 0.14;
                    let x1 = c.x + s * 0.36;
                    let y0 = c.y - s * 0.12;
                    let y1 = c.y + s * 0.12;
                    painter.line_segment([pos2(x0, y0), pos2(x1, y1)], stroke);
                    painter.line_segment([pos2(x1, y0), pos2(x0, y1)], stroke);
                }
                Icon::VolumeLow => {
                    paint_sound_wave(painter, pos2(c.x + s * 0.06, c.y), s * 0.17, stroke);
                }
                Icon::VolumeHigh => {
                    paint_sound_wave(painter, pos2(c.x + s * 0.06, c.y), s * 0.16, stroke);
                    paint_sound_wave(painter, pos2(c.x + s * 0.06, c.y), s * 0.29, stroke);
                }
                _ => {}
            }
        }
        Icon::Home => {
            let at = |x: f32, y: f32| c + vec2(x, y) * s;
            painter.add(Shape::line(vec![at(-0.42, 0.0), at(0.0, -0.38), at(0.42, 0.0)], stroke));
            painter.add(Shape::line(vec![at(-0.29, -0.08), at(-0.29, 0.36), at(0.29, 0.36), at(0.29, -0.08)], stroke));
            painter.rect_filled(Rect::from_min_max(at(-0.09, 0.09), at(0.09, 0.36)), CornerRadius::ZERO, color);
        }
        Icon::HeartFilled => {
            paint_heart(painter, c, s * 0.42, true, color, stroke);
        }
        Icon::Playlist => {
            let x0 = c.x - s * 0.34;
            let x1 = c.x + s * 0.12;
            painter.line_segment([pos2(x0, c.y - s * 0.24), pos2(x1, c.y - s * 0.24)], stroke);
            painter.line_segment([pos2(x0, c.y - s * 0.02), pos2(x1, c.y - s * 0.02)], stroke);
            painter.line_segment(
                [pos2(x0, c.y + s * 0.20), pos2(c.x - s * 0.02, c.y + s * 0.20)],
                stroke,
            );
            let nx = c.x + s * 0.26;
            painter.line_segment([pos2(nx, c.y - s * 0.22), pos2(nx, c.y + s * 0.20)], stroke);
            painter.line_segment(
                [pos2(nx, c.y - s * 0.22), pos2(nx + s * 0.13, c.y - s * 0.15)],
                stroke,
            );
            painter.circle_filled(pos2(nx - s * 0.07, c.y + s * 0.22), s * 0.10, color);
        }
        Icon::Cassette => {
            let body = Rect::from_center_size(c, vec2(s * 0.92, s * 0.62));
            painter.rect_stroke(body, CornerRadius::same((s * 0.11) as u8), stroke, StrokeKind::Inside);
            for x in [-0.20, 0.20] {
                painter.circle_filled(pos2(c.x + s * x, c.y - s * 0.03), s * 0.092, color);
            }
            painter.line_segment([pos2(c.x - s * 0.17, c.y + s * 0.20), pos2(c.x + s * 0.17, c.y + s * 0.20)], stroke);
        }
        Icon::Search => {
            let lens = pos2(c.x - s * 0.06, c.y - s * 0.06);
            let r = s * 0.25;
            painter.circle_stroke(lens, r, stroke);
            let dir = vec2(0.707, 0.707);
            painter.line_segment([lens + dir * r, lens + dir * (r + s * 0.24)], stroke);
        }
        Icon::User => {
            painter.circle_stroke(pos2(c.x, c.y - s * 0.16), s * 0.15, stroke);
            let mut shoulders = Vec::with_capacity(11);
            for i in 0..=10 {
                let t = i as f32 / 10.0;
                let a = std::f32::consts::PI * (1.0 + t);
                shoulders.push(pos2(
                    c.x + a.cos() * s * 0.30,
                    c.y + s * 0.34 + a.sin() * s * 0.22,
                ));
            }
            painter.add(Shape::line(shoulders, stroke));
        }
        Icon::Artist => {
            // Silhouette + small studio music note accent
            painter.circle_stroke(pos2(c.x - s * 0.08, c.y - s * 0.16), s * 0.14, stroke);
            let mut shoulders = Vec::with_capacity(11);
            for i in 0..=10 {
                let t = i as f32 / 10.0;
                let a = std::f32::consts::PI * (1.0 + t);
                shoulders.push(pos2(
                    c.x - s * 0.08 + a.cos() * s * 0.26,
                    c.y + s * 0.34 + a.sin() * s * 0.20,
                ));
            }
            painter.add(Shape::line(shoulders, stroke));
            let nx = c.x + s * 0.28;
            painter.line_segment([pos2(nx, c.y - s * 0.24), pos2(nx, c.y + s * 0.06)], stroke);
            painter.line_segment(
                [pos2(nx, c.y - s * 0.24), pos2(nx + s * 0.12, c.y - s * 0.18)],
                stroke,
            );
            painter.circle_filled(pos2(nx - s * 0.06, c.y + s * 0.08), s * 0.08, color);
        }
        Icon::MusicNote => {
            let x1 = c.x - s * 0.10;
            let x2 = c.x + s * 0.24;
            let yt1 = c.y - s * 0.24;
            let yt2 = c.y - s * 0.32;
            let yb1 = c.y + s * 0.22;
            let yb2 = c.y + s * 0.14;
            painter.line_segment(
                [pos2(x1, yt1), pos2(x2, yt2)],
                Stroke::new(stroke_w * 1.4, color),
            );
            painter.line_segment([pos2(x1, yt1), pos2(x1, yb1)], stroke);
            painter.line_segment([pos2(x2, yt2), pos2(x2, yb2)], stroke);
            painter.circle_filled(pos2(x1 - s * 0.07, yb1), s * 0.10, color);
            painter.circle_filled(pos2(x2 - s * 0.07, yb2), s * 0.10, color);
        }
        Icon::Refresh => {
            // Standard clean clockwise refresh icon: 270° arc ending at top-right (-45°)
            // with crisp horizontal/vertical 90° arrowhead barbs at the tip.
            let r = s * 0.30;
            let start_a = std::f32::consts::FRAC_PI_4; // 45° (bottom-right)
            let sweep = std::f32::consts::PI * 1.5; // 270° clockwise to -45° (top-right)
            let mut pts = Vec::with_capacity(25);
            for i in 0..=24 {
                let a = start_a + (i as f32 / 24.0) * sweep;
                pts.push(pos2(c.x + a.cos() * r, c.y + a.sin() * r));
            }
            painter.add(Shape::line(pts, stroke));

            let end_a = start_a + sweep; // -45° (top-right)
            let tip = pos2(c.x + end_a.cos() * r, c.y + end_a.sin() * r);
            let arm = s * 0.20;
            painter.add(Shape::line(
                vec![
                    pos2(tip.x - arm, tip.y),
                    tip,
                    pos2(tip.x, tip.y - arm),
                ],
                stroke,
            ));
        }
        Icon::Back => {
            let xl = c.x - s * 0.24;
            let xr = c.x + s * 0.24;
            painter.line_segment([pos2(xl, c.y), pos2(xr, c.y)], stroke);
            painter.line_segment([pos2(xl, c.y), pos2(xl + s * 0.22, c.y - s * 0.22)], stroke);
            painter.line_segment([pos2(xl, c.y), pos2(xl + s * 0.22, c.y + s * 0.22)], stroke);
        }
        Icon::Forward => {
            let xl = c.x - s * 0.24;
            let xr = c.x + s * 0.24;
            painter.line_segment([pos2(xl, c.y), pos2(xr, c.y)], stroke);
            painter.line_segment([pos2(xr, c.y), pos2(xr - s * 0.22, c.y - s * 0.22)], stroke);
            painter.line_segment([pos2(xr, c.y), pos2(xr - s * 0.22, c.y + s * 0.22)], stroke);
        }
        Icon::Close => {
            let d = s * 0.24;
            painter.line_segment([pos2(c.x - d, c.y - d), pos2(c.x + d, c.y + d)], stroke);
            painter.line_segment([pos2(c.x + d, c.y - d), pos2(c.x - d, c.y + d)], stroke);
        }
        Icon::Plus => {
            let d = s * 0.28;
            painter.line_segment([pos2(c.x - d, c.y), pos2(c.x + d, c.y)], stroke);
            painter.line_segment([pos2(c.x, c.y - d), pos2(c.x, c.y + d)], stroke);
        }
        Icon::PlayNext => {
            let tri = vec![
                pos2(c.x - s * 0.34, c.y - s * 0.26),
                pos2(c.x - s * 0.04, c.y - s * 0.08),
                pos2(c.x - s * 0.34, c.y + s * 0.10),
            ];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
            painter.line_segment(
                [pos2(c.x + s * 0.04, c.y - s * 0.14), pos2(c.x + s * 0.34, c.y - s * 0.14)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x + s * 0.04, c.y + s * 0.06), pos2(c.x + s * 0.34, c.y + s * 0.06)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x - s * 0.28, c.y + s * 0.26), pos2(c.x + s * 0.34, c.y + s * 0.26)],
                stroke,
            );
        }
        Icon::SignOut => {
            let door = Rect::from_min_max(
                pos2(c.x - s * 0.34, c.y - s * 0.30),
                pos2(c.x + s * 0.04, c.y + s * 0.30),
            );
            painter.add(Shape::line(
                vec![
                    door.right_top(),
                    door.left_top(),
                    door.left_bottom(),
                    door.right_bottom(),
                ],
                stroke,
            ));
            painter.line_segment([pos2(c.x - s * 0.08, c.y), pos2(c.x + s * 0.34, c.y)], stroke);
            painter.line_segment(
                [pos2(c.x + s * 0.18, c.y - s * 0.16), pos2(c.x + s * 0.34, c.y)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x + s * 0.18, c.y + s * 0.16), pos2(c.x + s * 0.34, c.y)],
                stroke,
            );
        }
        Icon::SignIn => {
            let door = Rect::from_min_max(
                pos2(c.x - s * 0.04, c.y - s * 0.30),
                pos2(c.x + s * 0.34, c.y + s * 0.30),
            );
            painter.add(Shape::line(
                vec![
                    door.left_top(),
                    door.right_top(),
                    door.right_bottom(),
                    door.left_bottom(),
                ],
                stroke,
            ));
            painter.line_segment([pos2(c.x - s * 0.34, c.y), pos2(c.x + s * 0.12, c.y)], stroke);
            painter.line_segment(
                [pos2(c.x - s * 0.04, c.y - s * 0.16), pos2(c.x + s * 0.12, c.y)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x - s * 0.04, c.y + s * 0.16), pos2(c.x + s * 0.12, c.y)],
                stroke,
            );
        }
        Icon::Expand => {
            let d = s * 0.30;
            let arm = s * 0.18;
            painter.add(Shape::line(
                vec![
                    pos2(c.x + d - arm, c.y - d),
                    pos2(c.x + d, c.y - d),
                    pos2(c.x + d, c.y - d + arm),
                ],
                stroke,
            ));
            painter.add(Shape::line(
                vec![
                    pos2(c.x - d + arm, c.y + d),
                    pos2(c.x - d, c.y + d),
                    pos2(c.x - d, c.y + d - arm),
                ],
                stroke,
            ));
        }
        Icon::ChevronRight => {
            let (dx, dy) = (s * 0.14, s * 0.27);
            painter.add(Shape::line(vec![pos2(c.x - dx, c.y - dy), pos2(c.x + dx, c.y), pos2(c.x - dx, c.y + dy)], Stroke::new(stroke_w * 1.35, color)));
        }
        Icon::ChevronDown => {
            let dx = s * 0.25;
            let dy = s * 0.14;
            painter.add(Shape::line(
                vec![
                    pos2(c.x - dx, c.y - dy),
                    pos2(c.x, c.y + dy),
                    pos2(c.x + dx, c.y - dy),
                ],
                stroke,
            ));
        }
        Icon::ChevronUp => {
            let dx = s * 0.25;
            let dy = s * 0.14;
            painter.add(Shape::line(
                vec![
                    pos2(c.x - dx, c.y + dy),
                    pos2(c.x, c.y - dy),
                    pos2(c.x + dx, c.y + dy),
                ],
                stroke,
            ));
        }
        Icon::Check => {
            painter.add(Shape::line(
                vec![
                    pos2(c.x - s * 0.28, c.y + s * 0.02),
                    pos2(c.x - s * 0.06, c.y + s * 0.24),
                    pos2(c.x + s * 0.30, c.y - s * 0.22),
                ],
                stroke,
            ));
        }
        Icon::Download => {
            // Crisp downward arrow + tray bar
            painter.line_segment([pos2(c.x, c.y - s * 0.34), pos2(c.x, c.y + s * 0.12)], stroke);
            painter.line_segment(
                [pos2(c.x - s * 0.20, c.y - s * 0.04), pos2(c.x, c.y + s * 0.14)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x + s * 0.20, c.y - s * 0.04), pos2(c.x, c.y + s * 0.14)],
                stroke,
            );
            painter.add(Shape::line(
                vec![
                    pos2(c.x - s * 0.32, c.y + s * 0.20),
                    pos2(c.x - s * 0.32, c.y + s * 0.34),
                    pos2(c.x + s * 0.32, c.y + s * 0.34),
                    pos2(c.x + s * 0.32, c.y + s * 0.20),
                ],
                stroke,
            ));
        }
        Icon::Settings => {
            // Crisp 8-tooth precision studio gear icon
            let ring_r = s * 0.23;
            let tooth_in = s * 0.28;
            let tooth_out = s * 0.40;
            let tooth_stroke = Stroke::new((s * 0.135).clamp(1.5, 2.6), color);
            painter.circle_stroke(c, ring_r, stroke);
            for i in 0..8 {
                let a = (i as f32 / 8.0) * TAU;
                let dir = vec2(a.cos(), a.sin());
                painter.line_segment([c + dir * tooth_in, c + dir * tooth_out], tooth_stroke);
            }
            painter.circle_filled(c, s * 0.08, color);
        }
        Icon::Folder => {
            // Clean minimal folder silhouette
            let pts = vec![
                pos2(c.x - s * 0.36, c.y - s * 0.26),
                pos2(c.x - s * 0.06, c.y - s * 0.26),
                pos2(c.x + s * 0.02, c.y - s * 0.14),
                pos2(c.x + s * 0.36, c.y - s * 0.14),
                pos2(c.x + s * 0.36, c.y + s * 0.28),
                pos2(c.x - s * 0.36, c.y + s * 0.28),
            ];
            painter.add(Shape::closed_line(pts, stroke));
        }
        Icon::Trash => {
            // Crisp minimal trash can icon
            painter.line_segment(
                [pos2(c.x - s * 0.34, c.y - s * 0.20), pos2(c.x + s * 0.34, c.y - s * 0.20)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x - s * 0.12, c.y - s * 0.32), pos2(c.x + s * 0.12, c.y - s * 0.32)],
                stroke,
            );
            let body = vec![
                pos2(c.x - s * 0.24, c.y - s * 0.18),
                pos2(c.x - s * 0.20, c.y + s * 0.32),
                pos2(c.x + s * 0.20, c.y + s * 0.32),
                pos2(c.x + s * 0.24, c.y - s * 0.18),
            ];
            painter.add(Shape::line(body, stroke));
            painter.line_segment(
                [pos2(c.x - s * 0.08, c.y - s * 0.06), pos2(c.x - s * 0.07, c.y + s * 0.20)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x + s * 0.08, c.y - s * 0.06), pos2(c.x + s * 0.07, c.y + s * 0.20)],
                stroke,
            );
        }
        Icon::AudioOutput => {
            // Sleek headphones glyph denoting audio output device switcher
            let r = s * 0.34;
            let arc_center = pos2(c.x, c.y + s * 0.04);
            let steps = 14;
            let mut pts = Vec::with_capacity(steps + 1);
            for i in 0..=steps {
                let a = std::f32::consts::PI + (i as f32 / steps as f32) * std::f32::consts::PI;
                pts.push(pos2(arc_center.x + a.cos() * r, arc_center.y + a.sin() * r));
            }
            painter.add(Shape::line(pts, stroke));
            let cup_w = s * 0.16;
            let cup_h = s * 0.28;
            let cr = CornerRadius::same((cup_w * 0.45).round().max(1.0) as u8);
            let left_cup = Rect::from_center_size(
                pos2(arc_center.x - r + cup_w * 0.18, c.y + s * 0.18),
                vec2(cup_w, cup_h),
            );
            let right_cup = Rect::from_center_size(
                pos2(arc_center.x + r - cup_w * 0.18, c.y + s * 0.18),
                vec2(cup_w, cup_h),
            );
            painter.rect_filled(left_cup, cr, color);
            painter.rect_filled(right_cup, cr, color);
        }
        Icon::ExternalLink => {
            // Box + diagonal outbound arrow
            let box_pts = vec![
                pos2(c.x - s * 0.02, c.y - s * 0.28),
                pos2(c.x - s * 0.30, c.y - s * 0.28),
                pos2(c.x - s * 0.30, c.y + s * 0.30),
                pos2(c.x + s * 0.28, c.y + s * 0.30),
                pos2(c.x + s * 0.28, c.y + s * 0.02),
            ];
            painter.add(Shape::line(box_pts, stroke));
            painter.line_segment(
                [pos2(c.x - s * 0.04, c.y + s * 0.04), pos2(c.x + s * 0.30, c.y - s * 0.30)],
                stroke,
            );
            painter.add(Shape::line(
                vec![
                    pos2(c.x + s * 0.08, c.y - s * 0.30),
                    pos2(c.x + s * 0.30, c.y - s * 0.30),
                    pos2(c.x + s * 0.30, c.y - s * 0.08),
                ],
                stroke,
            ));
        }
        Icon::Compass => {
            painter.circle_stroke(c, s * 0.38, stroke);
            let tip = vec2(s * 0.17, -s * 0.17);
            let side = vec2(s * 0.065, s * 0.065);
            painter.add(Shape::convex_polygon(vec![c + tip, c + side, c - tip, c - side], color, Stroke::NONE));
        }
        Icon::Roller => {
            // Paint roller
            let head = Rect::from_min_max(c + vec2(-0.36, -0.36) * s, c + vec2(0.24, -0.10) * s);
            painter.rect_filled(head, CornerRadius::same((s * 0.07) as u8), color);
            painter.add(Shape::line(
                vec![c + vec2(0.24, -0.23) * s, c + vec2(0.37, -0.23) * s, c + vec2(0.37, 0.04) * s, c + vec2(0.0, 0.04) * s, c + vec2(0.0, 0.14) * s],
                stroke,
            ));
            painter.rect_filled(Rect::from_min_max(c + vec2(-0.075, 0.12) * s, c + vec2(0.075, 0.40) * s), CornerRadius::same(1), color);
        }
        Icon::Bolt => {
            painter.add(Shape::convex_polygon(vec![c + vec2(0.10, -0.42) * s, c + vec2(-0.26, 0.07) * s, c + vec2(0.04, 0.07) * s], color, Stroke::NONE));
            painter.add(Shape::convex_polygon(vec![c + vec2(-0.10, 0.42) * s, c + vec2(0.26, -0.07) * s, c + vec2(-0.04, -0.07) * s], color, Stroke::NONE));
        }
        Icon::Keyboard => {
            painter.rect_stroke(Rect::from_center_size(c, vec2(s * 0.84, s * 0.56)), CornerRadius::same((s * 0.1) as u8), stroke, StrokeKind::Middle);
            for x in [-0.22, 0.0, 0.22] {
                painter.circle_filled(c + vec2(x, -0.10) * s, s * 0.055, color);
            }
            painter.line_segment([c + vec2(-0.18, 0.12) * s, c + vec2(0.18, 0.12) * s], stroke);
        }
        Icon::Info => {
            painter.circle_stroke(c, s * 0.38, stroke);
            painter.circle_filled(c + vec2(0.0, -0.17) * s, s * 0.06, color);
            painter.line_segment([c + vec2(0.0, -0.03) * s, c + vec2(0.0, 0.20) * s], stroke);
        }
        Icon::PanelClose | Icon::PanelOpen => {
            let box_rect = Rect::from_center_size(c, vec2(s * 0.72, s * 0.62));
            painter.rect_stroke(box_rect, CornerRadius::same(2), stroke, StrokeKind::Middle);
            let split_x = box_rect.min.x + box_rect.width() * 0.34;
            painter.line_segment(
                [pos2(split_x, box_rect.min.y), pos2(split_x, box_rect.max.y)],
                stroke,
            );
            let ax = box_rect.min.x + box_rect.width() * 0.68;
            let aw = s * 0.11;
            if matches!(icon, Icon::PanelClose) {
                painter.line_segment([pos2(ax + aw * 0.4, c.y - aw), pos2(ax - aw * 0.6, c.y)], stroke);
                painter.line_segment([pos2(ax - aw * 0.6, c.y), pos2(ax + aw * 0.4, c.y + aw)], stroke);
            } else {
                painter.line_segment([pos2(ax - aw * 0.4, c.y - aw), pos2(ax + aw * 0.6, c.y)], stroke);
                painter.line_segment([pos2(ax + aw * 0.6, c.y), pos2(ax - aw * 0.4, c.y + aw)], stroke);
            }
        }
    }
}

/// Paints 3 sleek vertical studio equalizer bars inside `rect` using `color`.
/// Delegates to the unified organic wave math in `crate::anim`.
#[allow(dead_code)]
pub fn paint_equalizer_bars(
    painter: &Painter,
    rect: Rect,
    color: Color32,
    playing: bool,
    time_secs: f64,
) {
    let heights = anim::eq_bar_heights(time_secs, if playing { 1.0 } else { 0.0 });
    anim::paint_eq_bars_with_heights(painter, rect, color, heights);
}

fn paint_sound_wave(painter: &Painter, origin: Pos2, r: f32, stroke: Stroke) {
    let mut pts = Vec::with_capacity(9);
    for i in 0..=8 {
        let t = -0.68 + (i as f32 / 8.0) * 1.36;
        pts.push(pos2(origin.x + t.cos() * r, origin.y + t.sin() * r));
    }
    painter.add(Shape::line(pts, stroke));
}

fn paint_thumb(
    painter: &Painter,
    c: Pos2,
    s: f32,
    down: bool,
    filled: bool,
    color: Color32,
    stroke: Stroke,
) {
    let flip = if down { -1.0 } else { 1.0 };
    let p = |dx: f32, dy: f32| pos2(c.x + dx * s, c.y + dy * s * flip);

    let cuff = Rect::from_two_pos(p(-0.36, -0.06), p(-0.20, 0.32));
    if filled {
        painter.rect_filled(cuff, CornerRadius::same(1), color);
    } else {
        painter.rect_stroke(cuff, CornerRadius::same(1), stroke, StrokeKind::Middle);
    }

    let outline = vec![
        p(-0.16, -0.04),
        p(-0.02, -0.34),
        p(0.08, -0.32),
        p(0.06, -0.08),
        p(0.32, -0.08),
        p(0.35, 0.02),
        p(0.27, 0.32),
        p(-0.16, 0.32),
    ];

    if filled {
        let thumb_poly = vec![
            p(-0.16, -0.04),
            p(-0.02, -0.34),
            p(0.08, -0.32),
            p(0.06, -0.04),
        ];
        let palm_poly = vec![
            p(-0.16, -0.06),
            p(0.32, -0.06),
            p(0.35, 0.03),
            p(0.27, 0.32),
            p(-0.16, 0.32),
        ];
        painter.add(Shape::convex_polygon(thumb_poly, color, Stroke::NONE));
        painter.add(Shape::convex_polygon(palm_poly, color, Stroke::NONE));
    } else {
        painter.add(Shape::closed_line(outline, stroke));
    }
}

#[inline]
fn eval_cubic_bezier(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let u2 = u * u;
    let t2 = t * t;
    let a = u2 * u;
    let b = 3.0 * u2 * t;
    let c = 3.0 * u * t2;
    let d = t2 * t;
    (
        a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0,
        a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1,
    )
}

/// Generates a smooth, balanced, symmetrical C1-continuous heart perimeter (Lucide-inspired
/// proportions centered optically at `c`, radius `r` = half-width).
fn heart_outline_points(c: Pos2, r: f32) -> Vec<Pos2> {
    // 24x24 canonical heart space centered at (12.0, 11.8), half-width = 10.0.
    const SEG_STEPS: usize = 10;
    let mut right_half: Vec<(f32, f32)> = Vec::with_capacity(SEG_STEPS * 3 + 1);

    // 1. Top cleft (12.0, 5.4) -> top apex of right lobe (16.5, 3.0)
    for i in 0..SEG_STEPS {
        let t = i as f32 / SEG_STEPS as f32;
        right_half.push(eval_cubic_bezier(
            (12.0, 5.4),
            (13.3, 3.6),
            (14.9, 3.0),
            (16.5, 3.0),
            t,
        ));
    }

    // 2. Smooth circular lobe arc from (16.5, 3.0) to right equator (22.0, 8.5), center (16.5, 8.5), R=5.5
    for i in 0..SEG_STEPS {
        let t = i as f32 / SEG_STEPS as f32;
        let angle = -FRAC_PI_2 + t * FRAC_PI_2;
        right_half.push((16.5 + angle.cos() * 5.5, 8.5 + angle.sin() * 5.5));
    }

    // 3. Right cheek & smooth taper from (22.0, 8.5) down to rounded bottom tip (12.0, 20.6)
    for i in 0..=SEG_STEPS {
        let t = i as f32 / SEG_STEPS as f32;
        right_half.push(eval_cubic_bezier(
            (22.0, 8.5),
            (22.0, 12.4),
            (18.2, 16.0),
            (12.0, 20.6),
            t,
        ));
    }

    let scale = r / 10.0;
    let map = |(x, y): (f32, f32)| pos2(c.x + (x - 12.0) * scale, c.y + (y - 11.8) * scale);

    let mut pts = Vec::with_capacity(right_half.len() * 2 - 2);
    for &p in &right_half {
        pts.push(map(p));
    }
    // Mirror strictly across x = 12.0 in reverse (skipping duplicate tip and cleft)
    for &(x, y) in right_half.iter().rev().skip(1).take(right_half.len() - 2) {
        pts.push(map((24.0 - x, y)));
    }
    pts
}

fn paint_heart(
    painter: &Painter,
    c: Pos2,
    r: f32,
    filled: bool,
    color: Color32,
    stroke: Stroke,
) {
    let pts = heart_outline_points(c, r);
    if pts.len() < 3 {
        return;
    }

    if filled {
        // The heart contour is strictly star-shaped with respect to its interior center
        // (12.0, 11.2 in canonical 24x24 space), so a single triangle fan renders the concave
        // top cleft with zero triangulation artifacts; a 0.9px perimeter stroke adds smooth AA.
        let hub = pos2(c.x, c.y - r * 0.06);
        let mut mesh = Mesh::default();
        mesh.vertices.push(Vertex {
            pos: hub,
            uv: WHITE_UV,
            color,
        });
        for &p in &pts {
            mesh.vertices.push(Vertex {
                pos: p,
                uv: WHITE_UV,
                color,
            });
        }
        let n = pts.len() as u32;
        for i in 0..n {
            let cur = i + 1;
            let next = if i + 1 == n { 1 } else { i + 2 };
            mesh.indices.extend_from_slice(&[0, cur, next]);
        }
        painter.add(Shape::mesh(mesh));
        painter.add(Shape::closed_line(pts, Stroke::new(0.9_f32, color)));
    } else {
        painter.add(Shape::closed_line(pts, stroke));
    }
}

/// A small flat icon for actions inside rows. It gets a patch under the pointer instead of a key
/// edge, so long lists stay quiet.
#[allow(clippy::too_many_arguments)]
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    button_size: f32,
    icon_size: f32,
    color: Color32,
    hover_color: Color32,
    active_bg: Option<Color32>,
    tooltip: &str,
) -> Response {
    icon_button_with_pulse(
        ui,
        icon,
        button_size,
        icon_size,
        color,
        hover_color,
        active_bg,
        tooltip,
        None,
    )
}

/// Interactive Like icon button that adds a crisp one-shot pulse + subtle accent ring
/// whenever `pulse_video_id` is toggled to Liked.
#[allow(clippy::too_many_arguments)]
pub fn like_icon_button(
    ui: &mut Ui,
    icon: Icon,
    button_size: f32,
    icon_size: f32,
    color: Color32,
    hover_color: Color32,
    active_bg: Option<Color32>,
    tooltip: &str,
    pulse_video_id: &str,
) -> Response {
    icon_button_with_pulse(
        ui,
        icon,
        button_size,
        icon_size,
        color,
        hover_color,
        active_bg,
        tooltip,
        Some(pulse_video_id),
    )
}

#[allow(clippy::too_many_arguments)]
fn icon_button_with_pulse(
    ui: &mut Ui,
    icon: Icon,
    button_size: f32,
    icon_size: f32,
    color: Color32,
    hover_color: Color32,
    active_bg: Option<Color32>,
    tooltip: &str,
    pulse_video_id: Option<&str>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(button_size), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, tooltip));
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };

    if ui.is_rect_visible(rect) {
        let hovered = enabled && response.hovered();
        let pressed = enabled && response.is_pointer_button_down_on();
        let hover_t = anim::hover_t(ui.ctx(), response.id.with("ib_h"), hovered);
        let press_scale = anim::press_scale(ui.ctx(), response.id.with("ib_p"), pressed);

        let base_bg = active_bg.unwrap_or(Color32::TRANSPARENT);
        let bg = theme::lerp_rgba(base_bg, theme::with_alpha(theme::TEXT_PRIMARY, base_bg.a().max(30)), hover_t * if base_bg.a() == 255 { 0.14 } else { 1.0 });
        if bg.a() > 0 {
            let bg_rect = Rect::from_center_size(rect.center(), rect.size() * press_scale);
            ui.painter().rect_filled(bg_rect, CornerRadius::same((button_size * 0.28).round() as u8), bg);
        }
        crate::kit::focus_ring(ui, &response, rect, button_size * 0.28);

        // Optional crisp one-shot Like pulse (scale pop + subtle fading concentric ring)
        let mut pulse_scale = 1.0_f32;
        if let Some(vid) = pulse_video_id {
            if let Some(pulse_t) = anim::sample_like_pulse(ui.ctx(), vid) {
                let (s, ring_mult, ring_alpha) = anim::like_pulse_curve(pulse_t);
                pulse_scale = s;
                let ring_a = (ring_alpha * 115.0).round() as u8;
                if ring_a > 1 {
                    ui.painter().circle_stroke(
                        rect.center(),
                        (button_size * 0.42) * ring_mult,
                        Stroke::new(1.3_f32, theme::with_alpha(hover_color, ring_a)),
                    );
                }
            }
        }

        let scale = (1.0 + hover_t * 0.05) * press_scale * pulse_scale;
        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(icon_size * scale));
        let fg = if !enabled {
            theme::with_alpha(color, 155)
        } else if hover_t > 0.005 {
            theme::lerp_rgba(color, hover_color, hover_t)
        } else {
            color
        };
        paint_icon(ui.painter(), icon_rect, icon, fg);
    }

    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

fn seed_hash(seed: &str) -> u32 {
    seed.bytes().fold(2166136261u32, |acc, b| acc.wrapping_mul(16777619) ^ b as u32)
}

/// Colour for something without a picture. The same name always gets the same one.
pub fn seed_color(seed: &str) -> Color32 {
    theme::tone((seed_hash(seed) % 24) as f32 * 15.0, 0.42, 0.10)
}

/// Plain card sleeve for songs and playlists without a cover: the colour comes from the title.
pub fn paint_art_placeholder(painter: &Painter, rect: Rect, corner_radius: CornerRadius, seed: &str) {
    let card = seed_color(seed);
    painter.rect_filled(rect, corner_radius, card);
    let side = rect.width().min(rect.height());
    painter.circle_filled(rect.center(), side * 0.30, theme::blend_rgb(card, Color32::BLACK, 0.34));
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat((side * 0.34).clamp(12.0, 60.0)));
    paint_icon(painter, icon_rect, Icon::MusicNote, theme::with_alpha(theme::TEXT_PRIMARY, 200));
}

/// Round placeholder for artists without a photo.
pub fn paint_artist_placeholder(painter: &Painter, rect: Rect, seed: &str) {
    let r = rect.width().min(rect.height()) * 0.5;
    painter.circle_filled(rect.center(), r, seed_color(seed));
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat((r * 0.82).clamp(12.0, 60.0)));
    paint_icon(painter, icon_rect, Icon::Artist, theme::with_alpha(theme::TEXT_PRIMARY, 200));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heart_outline_is_symmetric_centered_and_star_shaped() {
        let c = pos2(100.0, 200.0);
        let r = 20.0;
        let pts = heart_outline_points(c, r);
        assert!(pts.len() >= 56);

        // Index 0 is top cleft; midpoint index is bottom tip; remaining points mirror left/right.
        let n = pts.len();
        assert!((pts[0].x - c.x).abs() < 1e-4);
        assert!((pts[n / 2].x - c.x).abs() < 1e-4);
        for i in 1..(n / 2) {
            let right = pts[i];
            let left = pts[n - i];
            assert!(
                ((right.x - c.x) + (left.x - c.x)).abs() < 1e-3,
                "asymmetric x at {i}: right={right:?}, left={left:?}"
            );
            assert!(
                (right.y - left.y).abs() < 1e-3,
                "asymmetric y at {i}: right={right:?}, left={left:?}"
            );
        }

        // Strict clockwise winding around interior hub so triangle-fan fill never self-intersects.
        let hub = pos2(c.x, c.y - r * 0.06);
        for i in 0..n {
            let a = pts[i] - hub;
            let b = pts[(i + 1) % n] - hub;
            let cross = a.x * b.y - a.y * b.x;
            assert!(
                cross > 0.0,
                "non-monotonic fan edge at {i}: cross={cross}, p0={:?}, p1={:?}",
                pts[i],
                pts[(i + 1) % n]
            );
        }
    }
}
