use std::f32::consts::{PI, TAU};

use egui::{Color32, Painter, Pos2, Shape, Stroke, pos2, vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Key,
    Shield,
    Lock,
    Unlock,
    Eye,
    EyeOff,
    Copy,
    Trash,
    Journal,
    Sliders,
    Check,
    Cross,
    Alert,
    Clock,
    Operator,
    Refresh,
    Minus,
    Plus,
}

fn arc(c: Pos2, r: f32, a0: f32, a1: f32) -> Vec<Pos2> {
    let n = ((a1 - a0).abs() * r / 2.0).ceil().max(6.0) as usize;
    (0..=n).map(|i| a0 + (a1 - a0) * i as f32 / n as f32).map(|a| c + vec2(a.cos(), a.sin()) * r).collect()
}

/// Line icons drawn as vector strokes on a 16-unit grid scaled to `size`.
pub fn paint(p: &Painter, icon: Icon, center: Pos2, size: f32, color: Color32) {
    let u = size / 16.0;
    let at = |x: f32, y: f32| center + vec2((x - 8.0) * u, (y - 8.0) * u);
    let st = Stroke::new((1.4 * u).max(1.1), color);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(pts.iter().map(|&(x, y)| at(x, y)).collect(), st));
    };
    let ring = |x: f32, y: f32, r: f32| {
        p.circle_stroke(at(x, y), r * u, st);
    };
    let dot = |x: f32, y: f32, r: f32| {
        p.circle_filled(at(x, y), r * u, color);
    };
    match icon {
        Icon::Key => {
            ring(5.0, 8.0, 3.2);
            line(&[(8.2, 8.0), (15.0, 8.0)]);
            line(&[(12.5, 8.0), (12.5, 10.8)]);
            line(&[(14.6, 8.0), (14.6, 10.0)]);
        }
        Icon::Shield => {
            line(&[(8.0, 1.5), (13.5, 3.5), (13.5, 8.0), (12.2, 11.4), (8.0, 14.5), (3.8, 11.4), (2.5, 8.0), (2.5, 3.5), (8.0, 1.5)]);
            line(&[(5.6, 8.0), (7.4, 9.8), (10.6, 6.2)]);
        }
        Icon::Lock | Icon::Unlock => {
            p.rect_stroke(egui::Rect::from_min_max(at(3.0, 7.0), at(13.0, 14.5)), 1.5 * u, st, egui::StrokeKind::Middle);
            let shift = if icon == Icon::Unlock { -3.2 } else { 0.0 };
            let c = at(8.0 + shift, 5.0);
            let mut pts = arc(c, 3.0 * u, PI, TAU);
            pts.insert(0, at(5.0 + shift, 7.0));
            pts.push(at(11.0 + shift, if icon == Icon::Unlock { 5.6 } else { 7.0 }));
            p.add(Shape::line(pts, st));
            dot(8.0, 10.6, 1.1);
        }
        Icon::Eye | Icon::EyeOff => {
            let a = 0.205 * PI;
            let top = arc(at(8.0, 12.2), 7.0 * u, -PI + a, -a);
            let bottom = arc(at(8.0, 3.8), 7.0 * u, a, PI - a);
            p.add(Shape::line(top, st));
            p.add(Shape::line(bottom, st));
            ring(8.0, 8.0, 2.2);
            if icon == Icon::EyeOff {
                line(&[(2.5, 13.5), (13.5, 2.5)]);
            }
        }
        Icon::Copy => {
            let r = egui::Rect::from_min_max(at(5.5, 5.5), at(14.0, 14.0));
            p.rect_stroke(r, 1.5 * u, st, egui::StrokeKind::Middle);
            line(&[(10.5, 3.2), (10.5, 2.0), (2.0, 2.0), (2.0, 10.5), (3.3, 10.5)]);
        }
        Icon::Trash => {
            line(&[(2.0, 4.0), (14.0, 4.0)]);
            line(&[(6.0, 4.0), (6.0, 2.0), (10.0, 2.0), (10.0, 4.0)]);
            line(&[(3.5, 4.0), (4.5, 14.5), (11.5, 14.5), (12.5, 4.0)]);
            line(&[(6.7, 7.0), (6.9, 11.8)]);
            line(&[(9.3, 7.0), (9.1, 11.8)]);
        }
        Icon::Journal => {
            for y in [4.0, 8.0, 12.0] {
                dot(3.0, y, 1.0);
                line(&[(6.0, y), (14.0, y)]);
            }
        }
        Icon::Sliders => {
            for (y, x) in [(4.0, 10.5), (8.0, 5.5), (12.0, 9.0)] {
                line(&[(2.0, y), (14.0, y)]);
                p.circle_filled(at(x, y), 2.0 * u, color);
            }
        }
        Icon::Check => line(&[(3.0, 8.5), (6.5, 12.0), (13.0, 4.5)]),
        Icon::Cross => {
            line(&[(4.0, 4.0), (12.0, 12.0)]);
            line(&[(12.0, 4.0), (4.0, 12.0)]);
        }
        Icon::Alert => {
            line(&[(8.0, 1.8), (15.0, 14.0), (1.0, 14.0), (8.0, 1.8)]);
            line(&[(8.0, 6.0), (8.0, 10.0)]);
            dot(8.0, 12.0, 0.9);
        }
        Icon::Clock => {
            ring(8.0, 8.0, 6.3);
            line(&[(8.0, 4.0), (8.0, 8.0), (11.0, 9.6)]);
        }
        Icon::Operator => {
            ring(8.0, 5.2, 3.0);
            p.add(Shape::line(arc(at(8.0, 15.5), 6.0 * u, -PI * 0.95, -PI * 0.05), st));
        }
        Icon::Refresh => {
            p.add(Shape::line(arc(at(8.0, 8.0), 5.5 * u, -PI * 0.3, PI * 1.45), st));
            line(&[(13.4, 1.8), (12.8, 5.0), (9.6, 4.6)]);
        }
        Icon::Minus => line(&[(3.5, 8.0), (12.5, 8.0)]),
        Icon::Plus => {
            line(&[(3.5, 8.0), (12.5, 8.0)]);
            line(&[(8.0, 3.5), (8.0, 12.5)]);
        }
    }
}

/// The application seal: a cipher-rotor ring around a keyhole.
pub fn emblem(p: &Painter, center: Pos2, radius: f32, accent: Color32, fill: Color32) {
    p.circle_filled(center, radius, fill);
    p.circle_stroke(center, radius * 0.9, Stroke::new(radius * 0.07, accent));
    p.circle_stroke(center, radius * 0.67, Stroke::new(radius * 0.035, accent));
    for i in 0..24 {
        let a = i as f32 / 24.0 * TAU;
        let (ro, ri) = (radius * 0.82, radius * if i % 2 == 1 { 0.75 } else { 0.72 });
        let d = vec2(a.cos(), a.sin());
        p.line_segment([center + d * ro, center + d * ri], Stroke::new(radius * 0.035, accent));
    }
    let k = radius * 0.17;
    let ky = center.y - radius * 0.12;
    p.circle_filled(pos2(center.x, ky), k, accent);
    p.add(Shape::convex_polygon(
        vec![
            pos2(center.x - k * 0.55, ky),
            pos2(center.x + k * 0.55, ky),
            pos2(center.x + k, center.y + radius * 0.34),
            pos2(center.x - k, center.y + radius * 0.34),
        ],
        accent,
        Stroke::NONE,
    ));
}
