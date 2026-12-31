//! Дорожные знаки: рисунки (ответы в вопросах полицейского, а дальше — и в
//! городке) и форма знака, чтобы в одном вопросе не было двух похожих
//! (синий круг рядом с синим кругом малыш легко спутает).

use super::*;

/// Форма и цвет знака — «на что похож издали».
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    /// Синий квадрат.
    BlueSquare,
    /// Синий круг.
    BlueCircle,
    /// Красный круг (запрещающий).
    RedCircle,
    /// Треугольник с красной каймой (вершиной вверх).
    Triangle,
    /// Треугольник вершиной вниз.
    Down,
    /// Восьмиугольник «Стоп».
    Octagon,
    /// Жёлтый ромб.
    Diamond,
}

impl Pic {
    /// Это дорожный знак?
    pub fn is_sign(self) -> bool {
        self.shape().is_some()
    }

    /// Форма знака (не знак — `None`).
    pub fn shape(self) -> Option<Shape> {
        Some(match self {
            Pic::SignCrossing | Pic::SignHospital | Pic::SignUnderpass | Pic::SignBus => Shape::BlueSquare,
            Pic::SignBike | Pic::SignWalk => Shape::BlueCircle,
            Pic::SignNoEntry | Pic::SignNoTraffic => Shape::RedCircle,
            Pic::SignChildren | Pic::SignRail => Shape::Triangle,
            Pic::SignYield => Shape::Down,
            Pic::SignStop => Shape::Octagon,
            Pic::SignMain => Shape::Diamond,
            _ => return None,
        })
    }
}

const BLUE: Color = Color::new(0.15, 0.35, 0.85, 1.0);
const RED: Color = Color::new(0.9, 0.12, 0.1, 1.0);
const INK: Color = Color::new(0.08, 0.08, 0.1, 1.0);

/// Человечек-палочка: `p` — середина, `k` — рост, `step` — шагает.
fn person(p: Vec2, k: f32, col: Color, step: bool) {
    let w = k * 0.13;
    draw_circle(p.x, p.y - k * 0.38, k * 0.12, col);
    draw_line(p.x, p.y - k * 0.25, p.x, p.y + k * 0.1, w, col);
    let sp = if step { k * 0.18 } else { k * 0.08 };
    draw_line(p.x, p.y + k * 0.1, p.x - sp, p.y + k * 0.48, w, col);
    draw_line(p.x, p.y + k * 0.1, p.x + sp, p.y + k * 0.48, w, col);
    draw_line(p.x, p.y - k * 0.18, p.x - sp, p.y + k * 0.08, w * 0.9, col);
    draw_line(p.x, p.y - k * 0.18, p.x + sp, p.y + k * 0.08, w * 0.9, col);
}

/// Треугольник с красной каймой и белой серединой (`down` — вершиной
/// вниз). Вернуть центр белой части.
fn triangle(m: Vec2, s: f32, down: bool) -> Vec2 {
    let k = if down { -1.0 } else { 1.0 };
    let tip = m + vec2(0.0, -s * 0.25 * k);
    let (l, r) = (m + vec2(-s * 0.26, s * 0.2 * k), m + vec2(s * 0.26, s * 0.2 * k));
    draw_triangle(tip, l, r, RED);
    let o = (tip + l + r) / 3.0;
    let f = 0.68;
    draw_triangle(o + (tip - o) * f, o + (l - o) * f, o + (r - o) * f, WHITE);
    o
}

/// Синий квадрат знака.
fn square(m: Vec2, s: f32) {
    draw_rectangle(m.x - s * 0.21, m.y - s * 0.21, s * 0.42, s * 0.42, BLUE);
}

/// Знак в городке: `foot` — низ столбика (пиксели), `s` — размер.
pub fn draw_road_sign(kind: Pic, foot: Vec2, s: f32) {
    // Тень от столбика.
    draw_circle(foot.x + s * 0.03, foot.y, s * 0.05, Color::new(0.0, 0.0, 0.0, 0.2));
    sign(foot - vec2(0.0, s * 0.35), s, kind);
}

/// Знак на столбике (центр `c`, размер `s`).
pub(super) fn sign(c: Vec2, s: f32, kind: Pic) {
    draw_line(c.x, c.y + s * 0.05, c.x, c.y + s * 0.35, s * 0.03, Color::new(0.6, 0.6, 0.65, 1.0));
    // Середина таблички.
    let m = c + vec2(0.0, -s * 0.1);
    match kind {
        Pic::SignCrossing => {
            square(m, s);
            draw_triangle(m + vec2(-s * 0.18, s * 0.17), m + vec2(s * 0.18, s * 0.17), m + vec2(0.0, -s * 0.18), WHITE);
            person(m + vec2(0.0, s * 0.0), s * 0.2, INK, true);
            for k in 0..3 {
                draw_rectangle(m.x - s * 0.1 + k as f32 * s * 0.07, m.y + s * 0.13, s * 0.04, s * 0.02, INK);
            }
        }
        Pic::SignStop => {
            draw_poly(m.x, m.y, 8, s * 0.22, 22.5, RED);
            let d = measure_text_nice("STOP", None, (s * 0.13) as u16, 1.0);
            draw_text_nice("STOP", m.x - d.width / 2.0, m.y + s * 0.04, s * 0.13, WHITE);
        }
        Pic::SignHospital => {
            square(m, s);
            draw_rectangle(m.x - s * 0.14, m.y - s * 0.14, s * 0.28, s * 0.28, WHITE);
            draw_rectangle(m.x - s * 0.03, m.y - s * 0.1, s * 0.06, s * 0.2, RED);
            draw_rectangle(m.x - s * 0.1, m.y - s * 0.03, s * 0.2, s * 0.06, RED);
        }
        Pic::SignNoEntry => {
            draw_circle(m.x, m.y, s * 0.22, RED);
            draw_rectangle(m.x - s * 0.15, m.y - s * 0.03, s * 0.3, s * 0.06, WHITE);
        }
        Pic::SignNoTraffic => {
            draw_circle(m.x, m.y, s * 0.22, RED);
            draw_circle(m.x, m.y, s * 0.165, WHITE);
        }
        Pic::SignChildren => {
            let o = triangle(m, s, false);
            person(o + vec2(-s * 0.045, s * 0.01), s * 0.16, INK, true);
            person(o + vec2(s * 0.06, s * 0.035), s * 0.11, INK, true);
        }
        Pic::SignRail => {
            let o = triangle(m, s, false);
            // Паровозик: котёл, будка, труба, колёса.
            draw_rectangle(o.x - s * 0.09, o.y - s * 0.0, s * 0.11, s * 0.05, INK);
            draw_rectangle(o.x + s * 0.02, o.y - s * 0.05, s * 0.06, s * 0.1, INK);
            draw_rectangle(o.x - s * 0.07, o.y - s * 0.04, s * 0.025, s * 0.04, INK);
            for x in [-0.06f32, 0.0, 0.05] {
                draw_circle(o.x + x * s, o.y + s * 0.06, s * 0.018, INK);
            }
        }
        Pic::SignYield => {
            triangle(m, s, true);
        }
        Pic::SignMain => {
            draw_poly(m.x, m.y, 4, s * 0.25, 0.0, Color::new(0.3, 0.3, 0.3, 1.0));
            draw_poly(m.x, m.y, 4, s * 0.235, 0.0, WHITE);
            draw_poly(m.x, m.y, 4, s * 0.16, 0.0, Color::new(1.0, 0.8, 0.1, 1.0));
        }
        Pic::SignBike => {
            draw_circle(m.x, m.y, s * 0.22, BLUE);
            let (a, b) = (m + vec2(-s * 0.09, s * 0.05), m + vec2(s * 0.09, s * 0.05));
            for w in [a, b] {
                draw_circle_lines(w.x, w.y, s * 0.055, s * 0.018, WHITE);
            }
            let seat = m + vec2(-s * 0.03, -s * 0.06);
            let bar = m + vec2(s * 0.06, -s * 0.07);
            let mid = m + vec2(0.0, s * 0.05);
            for (p, q) in [(a, seat), (seat, mid), (mid, a), (mid, bar), (bar, b), (seat, bar)] {
                draw_line(p.x, p.y, q.x, q.y, s * 0.018, WHITE);
            }
        }
        Pic::SignWalk => {
            draw_circle(m.x, m.y, s * 0.22, BLUE);
            person(m + vec2(0.0, -s * 0.01), s * 0.27, WHITE, true);
        }
        Pic::SignUnderpass => {
            square(m, s);
            draw_rectangle(m.x - s * 0.16, m.y - s * 0.16, s * 0.32, s * 0.32, WHITE);
            // Ступеньки вниз и человечек на них.
            let mut p = m + vec2(-s * 0.14, -s * 0.03);
            for _ in 0..3 {
                let q = p + vec2(s * 0.09, 0.0);
                let r = q + vec2(0.0, s * 0.055);
                draw_line(p.x, p.y, q.x, q.y, s * 0.022, INK);
                draw_line(q.x, q.y, r.x, r.y, s * 0.022, INK);
                p = r;
            }
            person(m + vec2(-s * 0.005, -s * 0.06), s * 0.16, INK, true);
        }
        Pic::SignBus => {
            square(m, s);
            draw_rectangle(m.x - s * 0.15, m.y - s * 0.09, s * 0.3, s * 0.15, WHITE);
            for k in 0..3 {
                draw_rectangle(m.x - s * 0.12 + k as f32 * s * 0.085, m.y - s * 0.065, s * 0.06, s * 0.05, BLUE);
            }
            for x in [-0.08f32, 0.08] {
                draw_circle(m.x + x * s, m.y + s * 0.07, s * 0.03, WHITE);
            }
        }
        _ => {}
    }
}
