use std::f32::consts::{FRAC_PI_2, TAU};

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{
    Color32, CornerRadius, CursorIcon, Painter, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2,
};

use crate::anim;
use crate::theme::{self, AlbumPalette};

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
    Heart,
    HeartFilled,
    Playlist,
    Search,
    User,
    Artist,
    MusicNote,
    Refresh,
    Back,
    Forward,
    Close,
    Plus,
    Minus,
    PlayNext,
    SignOut,
    SignIn,
    Expand,
    Verified,
    ChevronDown,
    ChevronUp,
    Check,
    Download,
    Settings,
    Folder,
    Trash,
    ExternalLink,
    PanelClose,
    PanelOpen,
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
            painter.circle_stroke(c, s * 0.36, stroke);
            let needle = vec![
                pos2(c.x + s * 0.17, c.y - s * 0.17),
                pos2(c.x + s * 0.05, c.y + s * 0.05),
                pos2(c.x - s * 0.17, c.y + s * 0.17),
                pos2(c.x - s * 0.05, c.y - s * 0.05),
            ];
            painter.add(Shape::convex_polygon(needle, color, Stroke::NONE));
        }
        Icon::Heart | Icon::HeartFilled => {
            let filled = matches!(icon, Icon::HeartFilled);
            paint_heart(painter, c, s * 0.42, filled, color, stroke);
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
        Icon::Minus => {
            let d = s * 0.28;
            painter.line_segment([pos2(c.x - d, c.y), pos2(c.x + d, c.y)], stroke);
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
        Icon::Verified => {
            // Crisp badge seal circle + inner checkmark
            painter.circle_filled(c, s * 0.42, color);
            let check_color = theme::contrast_foreground(color);
            let check_stroke = Stroke::new((s * 0.13).clamp(1.4, 2.2), check_color);
            painter.add(Shape::line(
                vec![
                    pos2(c.x - s * 0.19, c.y + s * 0.01),
                    pos2(c.x - s * 0.04, c.y + s * 0.16),
                    pos2(c.x + s * 0.21, c.y - s * 0.14),
                ],
                check_stroke,
            ));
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

/// Interactive circular vector icon button with smooth hover fill/color lerp,
/// restrained tactile press scale (`0.94` pressed -> `1.0` rest), and tooltip.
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
        let hover_bg = ui.visuals().widgets.hovered.bg_fill;
        let bg = if hover_t > 0.005 {
            if base_bg == Color32::TRANSPARENT {
                theme::with_alpha(hover_bg, (hover_t * 215.0).round() as u8)
            } else {
                theme::lerp_rgba(base_bg, hover_bg, hover_t)
            }
        } else {
            base_bg
        };

        if bg != Color32::TRANSPARENT {
            let bg_rect = Rect::from_center_size(rect.center(), rect.size() * press_scale);
            let radius = bg_rect.height() * 0.5;
            if active_bg.is_some() {
                let top = theme::lerp_rgba(bg, Color32::from_white_alpha(bg.a()), 0.06);
                let bottom = theme::lerp_rgba(bg, Color32::from_black_alpha(bg.a()), 0.16);
                let border = Color32::from_white_alpha(
                    (22.0 + hover_t * 24.0).clamp(0.0, 255.0).round() as u8,
                );
                theme::paint_soft_shadow(
                    ui.painter(),
                    bg_rect,
                    radius,
                    2.6 + hover_t * 1.2,
                    if enabled { 0.85 } else { 0.4 },
                );
                theme::paint_rounded_gradient_rect(
                    ui.painter(),
                    bg_rect,
                    radius,
                    top,
                    top,
                    bottom,
                    Stroke::new(1.0_f32, border),
                );
                theme::paint_top_specular_rim(
                    ui.painter(),
                    bg_rect,
                    radius,
                    Color32::from_white_alpha((34.0 + hover_t * 26.0).round() as u8),
                );
            } else {
                ui.painter().rect_filled(
                    bg_rect,
                    CornerRadius::same(radius.round() as u8),
                    bg,
                );
            }
        }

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

/// Interactive tactile 3D machined squircle keycap button (used for transport controls,
/// sidebar collapse/expand, dock utilities, and fullscreen volume steps).
#[allow(clippy::too_many_arguments)]
pub fn keycap_icon_button(
    ui: &mut Ui,
    palette: &AlbumPalette,
    icon: Icon,
    button_size: f32,
    icon_size: f32,
    active: bool,
    tooltip: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(button_size), Sense::click());
    let enabled = ui.is_enabled();
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };

    if ui.is_rect_visible(rect) {
        let hovered = enabled && response.hovered();
        let pressed = enabled && response.is_pointer_button_down_on();
        let hover_t = anim::hover_t(ui.ctx(), response.id.with("kc_h"), hovered);
        let active_t = anim::active_t(ui.ctx(), response.id.with("kc_a"), active);
        let press_t = if pressed { 1.0 } else { 0.0 };
        let radius = (button_size * 0.27).clamp(6.0, 10.0);

        if enabled {
            theme::paint_machined_keycap(
                ui.painter(),
                rect,
                radius,
                palette,
                hover_t,
                active_t,
                press_t,
            );
        } else {
            let cr = CornerRadius::same(radius.round().clamp(0.0, 255.0) as u8);
            ui.painter().rect(
                rect,
                cr,
                theme::with_alpha(palette.bg_surface, 150),
                Stroke::new(1.0_f32, theme::with_alpha(palette.border_subtle, 170)),
                StrokeKind::Inside,
            );
        }

        let base_fg = theme::lerp_rgba(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, hover_t);
        let fg = if !enabled {
            theme::with_alpha(theme::TEXT_MUTED, 150)
        } else {
            theme::lerp_rgba(base_fg, palette.primary_hover, active_t)
        };
        let icon_center = rect.center() + vec2(0.0, press_t * 1.4);
        let icon_rect = Rect::from_center_size(icon_center, Vec2::splat(icon_size));
        paint_icon(ui.painter(), icon_rect, icon, fg);
    }

    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Circular machined rotary Play/Pause dial recessed in a dark hardware well with brushed
/// light-metallic dial face, specular rim, and subtle dynamic accent halo.
pub fn play_circle_button(
    ui: &mut Ui,
    palette: &AlbumPalette,
    playing: bool,
    buffering: bool,
    diameter: f32,
) -> Response {
    let well_size = diameter + 8.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(well_size), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let c = rect.center();
        let hovered = response.hovered();
        let pressed = response.is_pointer_button_down_on();
        let hover_t = anim::hover_t_with_duration(ui.ctx(), response.id.with("pb_h"), hovered, 0.13);
        let press_scale = anim::press_scale(ui.ctx(), response.id.with("pb_p"), pressed);

        // Recessed dark rotary well
        let well_r = well_size * 0.5;
        painter.circle_filled(c, well_r, theme::blend_rgb(theme::ETCHED_DARK, palette.bg_canvas, 0.55));
        painter.circle_stroke(c, well_r, Stroke::new(1.0_f32, theme::ETCHED_DARK));
        painter.circle_stroke(
            c,
            well_r - 0.8,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 16)),
        );

        let r = diameter * 0.5 * (1.0 + hover_t * 0.04) * press_scale;

        // Grounded soft drop shadow beneath the primary button
        painter.circle_filled(
            rect.center() + vec2(0.0, 4.5 + hover_t * 1.5),
            r + 2.5,
            Color32::from_black_alpha(44),
        );
        painter.circle_filled(
            rect.center() + vec2(0.0, 2.0),
            r + 0.5,
            Color32::from_black_alpha(78),
        );

        // Subtle dynamic accent halo when hovered or playing
        let halo_a = ((if playing { 36.0 } else { 14.0 }) + hover_t * 54.0).round() as u8;
        painter.circle_filled(c, r + 2.5 + hover_t * 2.5, palette.primary_alpha(halo_a));

        // Grounded shadow beneath dial
        painter.circle_filled(c + vec2(0.0, 2.0), r, Color32::from_black_alpha(165));

        // Brushed light-metallic rotary dial body (top bright -> bottom silver)
        let dial_rect = Rect::from_center_size(c, Vec2::splat(r * 2.0));
        let top_col = theme::blend_rgb(theme::ACTION_BRIGHT, Color32::WHITE, hover_t * 0.5);
        let bot_col = theme::blend_rgb(theme::TEXT_SECONDARY, theme::ACTION_BRIGHT, 0.28 + hover_t * 0.2);
        theme::paint_rounded_gradient_rect(
            painter,
            dial_rect,
            r,
            top_col,
            top_col,
            bot_col,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 210)),
        );

        // Subtle inner machined bevel ring
        painter.circle_stroke(
            c,
            (r - 2.0).max(2.0),
            Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 90)),
        );

        if buffering {
            let t = if anim::animations_enabled(ui.ctx()) && anim::is_window_focused(ui.ctx()) {
                anim::anim_time(ui.ctx()) as f32
            } else {
                0.0
            };
            let ring_r = r + 3.0;
            let mut arc = Vec::with_capacity(14);
            for i in 0..=12 {
                let a = t * 5.0 + (i as f32 / 12.0) * 1.9;
                arc.push(pos2(c.x + a.cos() * ring_r, c.y + a.sin() * ring_r));
            }
            painter.add(Shape::line(arc, Stroke::new(2.0_f32, palette.primary_hover)));
        }

        let icon = if playing { Icon::Pause } else { Icon::Play };
        let offset_x = if playing { 0.0 } else { diameter * 0.045 };
        let icon_rect = Rect::from_center_size(
            pos2(c.x + offset_x, c.y),
            Vec2::splat(diameter * 0.46 * press_scale),
        );
        paint_icon(painter, icon_rect, icon, theme::INK_DARK);
    }

    response.on_hover_text(if playing { "Pause (Space)" } else { "Play (Space)" })
}

/// Tasteful obsidian studio placeholder artwork for tracks/playlists without a loaded thumbnail.
pub fn paint_art_placeholder(
    painter: &Painter,
    rect: Rect,
    corner_radius: CornerRadius,
    seed: &str,
) {
    let hash = seed
        .bytes()
        .fold(2166136261u32, |acc, b| acc.wrapping_mul(16777619) ^ b as u32);
    let accent_tones = [
        Color32::from_rgb(0x2A, 0x1A, 0x24),
        Color32::from_rgb(0x1B, 0x22, 0x34),
        Color32::from_rgb(0x24, 0x1E, 0x32),
        Color32::from_rgb(0x19, 0x29, 0x2A),
        Color32::from_rgb(0x2D, 0x21, 0x1D),
    ];
    let bg = accent_tones[(hash as usize) % accent_tones.len()];

    painter.rect(
        rect,
        corner_radius,
        bg,
        Stroke::new(1.0_f32, theme::BORDER_SUBTLE),
        StrokeKind::Inside,
    );

    let icon_size = (rect.width().min(rect.height()) * 0.36).clamp(14.0, 44.0);
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(icon_size));
    paint_icon(painter, icon_rect, Icon::MusicNote, theme::TEXT_MUTED);
}

/// Circular artist avatar placeholder with dynamic palette tint.
pub fn paint_artist_placeholder(
    painter: &Painter,
    rect: Rect,
    palette: &AlbumPalette,
    seed: &str,
) {
    let hash = seed
        .bytes()
        .fold(2166136261u32, |acc, b| acc.wrapping_mul(16777619) ^ b as u32);
    let bg = if hash % 2 == 0 {
        theme::blend_rgb(palette.bg_surface, palette.primary, 0.20)
    } else {
        theme::blend_rgb(palette.bg_surface, palette.secondary, 0.20)
    };
    let r = rect.width().min(rect.height()) * 0.5;
    painter.circle(
        rect.center(),
        r,
        bg,
        Stroke::new(1.0_f32, palette.border_strong),
    );
    let icon_size = (r * 0.82).clamp(14.0, 44.0);
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(icon_size));
    paint_icon(painter, icon_rect, Icon::Artist, theme::TEXT_SECONDARY);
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
