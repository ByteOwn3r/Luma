//! Icons drawn with the painter (Lucide style): no fonts or images.

use eframe::egui::{pos2, Color32, Painter, Pos2, Rect, Shape, Stroke};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Files,
    Search,
    NewNote,
    Plus,
    Close,
    ChevronRight,
    ChevronDown,
    ChevronsUpDown,
    Book,
    Pencil,
    PanelLeft,
    Sync,
    Zap,
    Settings,
    FolderPlus,
    Trash,
    Brush,
    Safe,
    Flag,
    Shapes,
    Open,
    Pin,
}

type P = (f32, f32);

/// Rounds the corners of a polygon with a small curved bevel.
fn round(pts: &[P], r: f32) -> Vec<P> {
    let n = pts.len();
    let mut out = Vec::with_capacity(n * 3);
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let cur = pts[i];
        let next = pts[(i + 1) % n];
        let toward = |a: P, b: P| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = (dx * dx + dy * dy).sqrt().max(0.001);
            let k = (r / len).min(0.5);
            (a.0 + dx * k, a.1 + dy * k)
        };
        let a = toward(cur, prev);
        let b = toward(cur, next);
        out.push(a);
        out.push((
            0.25 * a.0 + 0.5 * cur.0 + 0.25 * b.0,
            0.25 * a.1 + 0.5 * cur.1 + 0.25 * b.1,
        ));
        out.push(b);
    }
    out
}

fn arc(cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> Vec<P> {
    let steps = 14;
    (0..=steps)
        .map(|i| {
            let t = (a0 + (a1 - a0) * i as f32 / steps as f32).to_radians();
            (cx + r * t.cos(), cy + r * t.sin())
        })
        .collect()
}

fn arrow_head(end_deg: f32, cx: f32, cy: f32, r: f32) -> Vec<P> {
    let t = end_deg.to_radians();
    let tip = (cx + r * t.cos(), cy + r * t.sin());
    let tan = (-t.sin(), t.cos());
    let nor = (t.cos(), t.sin());
    vec![
        (tip.0 - 3.4 * tan.0 + 2.6 * nor.0, tip.1 - 3.4 * tan.1 + 2.6 * nor.1),
        tip,
        (tip.0 - 3.4 * tan.0 - 2.6 * nor.0, tip.1 - 3.4 * tan.1 - 2.6 * nor.1),
    ]
}

pub fn paint(p: &Painter, rect: Rect, icon: Icon, color: Color32) {
    paint_rot(p, rect, icon, color, 0.0);
}

pub fn paint_rot(p: &Painter, rect: Rect, icon: Icon, color: Color32, rot: f32) {
    let s = rect.width().min(rect.height()) / 24.0;
    let c = rect.center();
    let (sin, cos) = rot.sin_cos();
    let pt = |q: P| -> Pos2 {
        let (dx, dy) = ((q.0 - 12.0) * s, (q.1 - 12.0) * s);
        pos2(c.x + dx * cos - dy * sin, c.y + dx * sin + dy * cos)
    };
    let st = Stroke::new((1.9 * s).max(1.25), color);
    let line = |pts: &[P]| {
        p.add(Shape::line(pts.iter().map(|&q| pt(q)).collect(), st));
    };
    let poly = |pts: &[P], r: f32| {
        p.add(Shape::closed_line(
            round(pts, r).into_iter().map(pt).collect(),
            st,
        ));
    };

    match icon {
        Icon::Files => poly(
            &[(3.0, 6.0), (9.0, 6.0), (11.0, 8.5), (21.0, 8.5), (21.0, 19.0), (3.0, 19.0)],
            1.6,
        ),
        Icon::Search => {
            p.circle_stroke(pt((11.0, 11.0)), 7.0 * s, st);
            line(&[(16.2, 16.2), (21.0, 21.0)]);
        }
        Icon::NewNote => {
            line(&[
                (12.0, 3.5),
                (5.5, 3.5),
                (3.5, 5.5),
                (3.5, 18.5),
                (5.5, 20.5),
                (18.5, 20.5),
                (20.5, 18.5),
                (20.5, 12.0),
            ]);
            poly(
                &[(9.0, 15.0), (9.6, 11.8), (18.0, 3.4), (21.0, 6.4), (12.6, 14.8)],
                0.7,
            );
        }
        Icon::Plus => {
            line(&[(12.0, 5.0), (12.0, 19.0)]);
            line(&[(5.0, 12.0), (19.0, 12.0)]);
        }
        Icon::Close => {
            line(&[(6.5, 6.5), (17.5, 17.5)]);
            line(&[(17.5, 6.5), (6.5, 17.5)]);
        }
        Icon::ChevronRight => line(&[(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)]),
        Icon::ChevronDown => line(&[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)]),
        Icon::ChevronsUpDown => {
            line(&[(8.0, 9.0), (12.0, 5.0), (16.0, 9.0)]);
            line(&[(8.0, 15.0), (12.0, 19.0), (16.0, 15.0)]);
        }
        Icon::Book => {
            poly(
                &[(2.5, 5.0), (9.0, 5.0), (12.0, 7.5), (12.0, 20.0), (9.0, 18.0), (2.5, 18.0)],
                1.0,
            );
            poly(
                &[(21.5, 5.0), (15.0, 5.0), (12.0, 7.5), (12.0, 20.0), (15.0, 18.0), (21.5, 18.0)],
                1.0,
            );
        }
        Icon::Pencil => {
            poly(
                &[(3.0, 21.0), (4.3, 15.4), (15.6, 4.1), (19.9, 8.4), (8.6, 19.7)],
                0.9,
            );
            line(&[(13.0, 6.8), (17.2, 11.0)]);
        }
        Icon::PanelLeft => {
            poly(&[(3.0, 5.0), (21.0, 5.0), (21.0, 19.0), (3.0, 19.0)], 2.0);
            line(&[(9.0, 5.0), (9.0, 19.0)]);
        }
        Icon::Sync => {
            line(&arc(12.0, 12.0, 8.0, 195.0, 335.0));
            line(&arrow_head(335.0, 12.0, 12.0, 8.0));
            line(&arc(12.0, 12.0, 8.0, 15.0, 155.0));
            line(&arrow_head(155.0, 12.0, 12.0, 8.0));
        }
        Icon::FolderPlus => {
            poly(&[(3.0, 6.0), (9.0, 6.0), (11.0, 8.5), (21.0, 8.5), (21.0, 19.0), (3.0, 19.0)], 1.6);
            line(&[(12.0, 11.0), (12.0, 16.5)]);
            line(&[(9.2, 13.8), (14.8, 13.8)]);
        }
        Icon::Trash => {
            line(&[(4.0, 7.0), (20.0, 7.0)]);
            line(&[(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)]);
            line(&[(6.0, 7.0), (7.0, 20.0), (17.0, 20.0), (18.0, 7.0)]);
            line(&[(10.0, 11.0), (10.0, 16.0)]);
            line(&[(14.0, 11.0), (14.0, 16.0)]);
        }
        Icon::Brush => {
            poly(&[(9.0, 12.0), (18.0, 3.0), (21.0, 6.0), (12.0, 15.0)], 1.0);
            poly(&[(9.0, 13.0), (11.0, 15.0), (10.0, 19.0), (3.0, 21.0), (5.0, 18.0), (6.0, 14.0)], 2.0);
        }
        Icon::Safe => {
            poly(&[(3.0, 4.0), (21.0, 4.0), (21.0, 18.0), (3.0, 18.0)], 2.0);
            p.circle_stroke(pt((12.0, 11.0)), 3.5 * s, st);
            line(&[(12.0, 7.5), (12.0, 9.0)]);
            line(&[(6.0, 18.0), (6.0, 21.0)]);
            line(&[(18.0, 18.0), (18.0, 21.0)]);
        }
        Icon::Flag => {
            line(&[(5.0, 21.0), (5.0, 4.0)]);
            line(&[(5.0, 4.0), (10.0, 3.0), (14.0, 6.0), (19.0, 5.0), (19.0, 14.0), (14.0, 15.0), (10.0, 12.0), (5.0, 13.0)]);
        }
        Icon::Shapes => {
            poly(&[(12.0, 3.0), (17.0, 11.0), (7.0, 11.0)], 0.8);
            poly(&[(3.0, 14.0), (10.0, 14.0), (10.0, 21.0), (3.0, 21.0)], 1.0);
            p.circle_stroke(pt((17.5, 17.5)), 3.5 * s, st);
        }
        Icon::Pin => {
            poly(&[(8.0, 3.0), (16.0, 3.0), (15.0, 10.0), (19.0, 15.0), (5.0, 15.0), (9.0, 10.0)], 1.0);
            line(&[(12.0, 15.0), (12.0, 22.0)]);
        }
        Icon::Open => {
            poly(&[(6.0, 3.0), (14.0, 3.0), (19.0, 8.0), (19.0, 21.0), (6.0, 21.0)], 1.0);
            line(&[(14.0, 3.0), (14.0, 8.0), (19.0, 8.0)]);
        }
        Icon::Settings => {
            p.circle_stroke(pt((12.0, 12.0)), 3.0 * s, st);
            p.circle_stroke(pt((12.0, 12.0)), 7.0 * s, st);
            for k in 0..8 {
                let a = (k as f32 * 45.0).to_radians();
                line(&[(12.0 + 7.0 * a.cos(), 12.0 + 7.0 * a.sin()), (12.0 + 10.0 * a.cos(), 12.0 + 10.0 * a.sin())]);
            }
        }
        Icon::Zap => poly(
            &[(13.0, 2.5), (4.5, 13.5), (11.5, 13.5), (10.5, 21.5), (19.5, 10.5), (12.5, 10.5)],
            0.8,
        ),
    }
}
