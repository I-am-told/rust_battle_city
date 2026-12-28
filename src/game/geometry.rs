//! Геометрия и измерения (задания ракеты), 1–4 класс:
//! - углы: прямой, острый, тупой;
//! - линии: отрезок, луч, прямая, кривая, ломаная (замкнутая и
//!   незамкнутая), замкнутые линии;
//! - параллельные и перпендикулярные прямые;
//! - фигуры: трапеция, сколько сторон / вершин / прямых углов;
//! - миллиметр, сантиметр, метр: линейка, что длиннее, сколько в чём.
//!
//! Верный ответ нигде не записан руками «первым в списке» на веру: он
//! вычисляется по самой картинке (градусы угла, точки фигуры, длины в
//! миллиметрах), а тест проверяет, что подходит ровно один вариант.

use macroquad::prelude::*;
use crate::ui_text::{draw_text_nice as draw_text, measure_text_nice as measure_text};

/// Ломаные фигуры (точки — в долях размера, центр в 0, y вниз).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Poly {
    Triangle,
    RightTriangle,
    Rect,
    Trapezoid,
    RightTrapezoid,
    /// Четырёхугольник без параллельных сторон и прямых углов.
    Quad,
    Pentagon,
    Hexagon,
}

impl Poly {
    pub fn points(self) -> Vec<Vec2> {
        let regular = |n: usize| (0..n).map(|k| Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::TAU / n as f32) * 0.45).collect();
        match self {
            Poly::Triangle => vec![vec2(0.0, -0.4), vec2(0.45, 0.35), vec2(-0.45, 0.35)],
            Poly::RightTriangle => vec![vec2(-0.4, -0.4), vec2(0.45, 0.35), vec2(-0.4, 0.35)],
            Poly::Rect => vec![vec2(-0.45, -0.28), vec2(0.45, -0.28), vec2(0.45, 0.28), vec2(-0.45, 0.28)],
            Poly::Trapezoid => vec![vec2(-0.15, -0.3), vec2(0.3, -0.3), vec2(0.48, 0.3), vec2(-0.48, 0.3)],
            Poly::RightTrapezoid => vec![vec2(-0.42, -0.3), vec2(0.12, -0.3), vec2(0.45, 0.3), vec2(-0.42, 0.3)],
            Poly::Quad => vec![vec2(0.2, -0.42), vec2(0.45, 0.08), vec2(0.27, 0.42), vec2(-0.45, 0.29)],
            Poly::Pentagon => regular(5),
            Poly::Hexagon => regular(6),
        }
    }

    /// Углы при вершинах, в градусах.
    pub fn angles(self) -> Vec<f32> {
        let p = self.points();
        let n = p.len();
        (0..n).map(|i| (p[(i + n - 1) % n] - p[i]).angle_between(p[(i + 1) % n] - p[i]).abs().to_degrees()).collect()
    }

    pub fn right_angles(self) -> u32 {
        self.angles().iter().filter(|a| (*a - 90.0).abs() < 1.0).count() as u32
    }

    /// Сколько пар параллельных сторон.
    pub fn parallel_pairs(self) -> u32 {
        let p = self.points();
        let n = p.len();
        let side = |i: usize| p[(i + 1) % n] - p[i];
        let mut k = 0;
        for i in 0..n {
            for j in i + 1..n {
                if side(i).perp_dot(side(j)).abs() < 1e-4 {
                    k += 1;
                }
            }
        }
        k
    }
}

/// Картинка в пузыре.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    /// Угол: градусы между лучами и поворот картинки (градусы).
    Angle(u16, i16),
    Segment,
    Ray,
    Line,
    Curve,
    ClosedCurve,
    Broken,
    ClosedBroken,
    /// Две прямые под таким углом (0 — параллельные).
    Lines(u16),
    Poly(Poly),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    Mm,
    Cm,
    M,
}

impl Unit {
    pub fn mm(self) -> u32 {
        match self {
            Unit::Mm => 1,
            Unit::Cm => 10,
            Unit::M => 1000,
        }
    }
    fn short(self) -> &'static str {
        match self {
            Unit::Mm => "мм",
            Unit::Cm => "см",
            Unit::M => "м",
        }
    }
    /// «Сколько сантиметров» — родительный множественного.
    fn many(self) -> &'static str {
        match self {
            Unit::Mm => "миллиметров",
            Unit::Cm => "сантиметров",
            Unit::M => "метров",
        }
    }
    /// «в 1 сантиметре» — предложный.
    fn in_one(self) -> &'static str {
        match self {
            Unit::Mm => "миллиметре",
            Unit::Cm => "сантиметре",
            Unit::M => "метре",
        }
    }
}

/// Ответ в пузыре.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ans {
    Shape(Shape),
    Num(u32),
    Len(u32, Unit),
}

/// Что спрашиваем про картинки.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Want {
    Right,
    Acute,
    Obtuse,
    Segment,
    Ray,
    Line,
    Curve,
    Broken,
    ClosedBroken,
    OpenBroken,
    Closed,
    Parallel,
    Perp,
    Trapezoid,
    Vertices(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Measure {
    Sides,
    Vertices,
    RightAngles,
}

pub enum Task {
    /// Вопрос, что ищем, 4 картинки, пояснение после ответа.
    Pick(&'static str, Want, [Shape; 4], &'static str),
    /// «Сколько сторон?» у фигуры.
    Count(Measure, Poly),
    /// Карандаш на линейке длиной столько сантиметров.
    Ruler(u32),
    /// «Сколько сантиметров в 1 метре?» (в 1 `from` сколько `to`).
    Convert(Unit, Unit),
    /// «Что длиннее всего?» (true) / «короче всего?».
    Longest(bool, [(u32, Unit); 4]),
}

use Shape::*;

const RIGHT: &str = "Прямой угол — как уголок у листа бумаги";
const ACUTE: &str = "Острый угол меньше прямого";
const OBTUSE: &str = "Тупой угол больше прямого";
const CLOSED: &str = "Замкнутая: конец сходится с началом";
const TRAP: &str = "У трапеции две стороны параллельны, а две — нет";

pub const TASKS: [Task; 48] = [
    Task::Pick("Где прямой угол?", Want::Right, [Angle(90, 0), Angle(45, 0), Angle(130, 0), Angle(65, 0)], RIGHT),
    Task::Pick("Где прямой угол?", Want::Right, [Angle(90, 35), Angle(70, 35), Angle(110, 35), Angle(30, 35)], RIGHT),
    Task::Pick("Где острый угол?", Want::Acute, [Angle(40, 0), Angle(90, 0), Angle(120, 0), Angle(160, 0)], ACUTE),
    Task::Pick("Где острый угол?", Want::Acute, [Angle(75, -25), Angle(90, -25), Angle(105, -25), Angle(145, -25)], ACUTE),
    Task::Pick("Где тупой угол?", Want::Obtuse, [Angle(130, 0), Angle(90, 0), Angle(50, 0), Angle(20, 0)], OBTUSE),
    Task::Pick("Где тупой угол?", Want::Obtuse, [Angle(110, 20), Angle(90, 20), Angle(70, 20), Angle(35, 20)], OBTUSE),
    Task::Pick("Где отрезок?", Want::Segment, [Segment, Ray, Line, Curve], "У отрезка два конца — две точки"),
    Task::Pick("Где луч?", Want::Ray, [Ray, Segment, Line, Broken], "У луча есть начало, а конца нет"),
    Task::Pick("Где прямая?", Want::Line, [Line, Ray, Segment, Curve], "Прямая не кончается ни с одной стороны"),
    Task::Pick("Где кривая линия?", Want::Curve, [Curve, Line, Broken, Segment], "Кривая гнётся плавно, без углов"),
    Task::Pick("Где ломаная линия?", Want::Broken, [Broken, Line, Curve, Segment], "Ломаная — из отрезков, с углами"),
    Task::Pick("Где замкнутая ломаная?", Want::ClosedBroken, [ClosedBroken, Broken, ClosedCurve, Segment], CLOSED),
    Task::Pick("Где незамкнутая ломаная?", Want::OpenBroken, [Broken, ClosedBroken, Curve, Line], "У незамкнутой ломаной два свободных конца"),
    Task::Pick("Какая линия замкнутая?", Want::Closed, [ClosedCurve, Curve, Broken, Ray], CLOSED),
    Task::Pick("Где параллельные прямые?", Want::Parallel, [Lines(0), Lines(90), Lines(40), Lines(65)], "Параллельные прямые никогда не пересекутся"),
    Task::Pick("Где перпендикулярные прямые?", Want::Perp, [Lines(90), Lines(0), Lines(45), Lines(25)], "Перпендикулярные пересекаются под прямым углом"),
    Task::Pick("Где трапеция?", Want::Trapezoid, [Poly(Poly::Trapezoid), Poly(Poly::Triangle), Poly(Poly::Quad), Poly(Poly::Pentagon)], TRAP),
    Task::Pick("Где трапеция?", Want::Trapezoid, [Poly(Poly::RightTrapezoid), Poly(Poly::Quad), Poly(Poly::Hexagon), Poly(Poly::RightTriangle)], TRAP),
    Task::Pick("У какой фигуры 5 вершин?", Want::Vertices(5), [Poly(Poly::Pentagon), Poly(Poly::Triangle), Poly(Poly::Quad), Poly(Poly::Hexagon)], "У пятиугольника 5 вершин"),
    Task::Pick("У какой фигуры 6 вершин?", Want::Vertices(6), [Poly(Poly::Hexagon), Poly(Poly::Pentagon), Poly(Poly::Rect), Poly(Poly::Triangle)], "У шестиугольника 6 вершин"),
    Task::Pick("У какой фигуры 3 вершины?", Want::Vertices(3), [Poly(Poly::RightTriangle), Poly(Poly::Rect), Poly(Poly::Pentagon), Poly(Poly::Quad)], "У треугольника 3 вершины"),
    Task::Count(Measure::Sides, Poly::Triangle),
    Task::Count(Measure::Sides, Poly::Trapezoid),
    Task::Count(Measure::Sides, Poly::Pentagon),
    Task::Count(Measure::Sides, Poly::Hexagon),
    Task::Count(Measure::Vertices, Poly::RightTriangle),
    Task::Count(Measure::Vertices, Poly::Quad),
    Task::Count(Measure::Vertices, Poly::Pentagon),
    Task::Count(Measure::Vertices, Poly::Hexagon),
    Task::Count(Measure::RightAngles, Poly::Rect),
    Task::Count(Measure::RightAngles, Poly::RightTriangle),
    Task::Count(Measure::RightAngles, Poly::RightTrapezoid),
    Task::Count(Measure::RightAngles, Poly::Trapezoid),
    Task::Count(Measure::RightAngles, Poly::Quad),
    Task::Ruler(3),
    Task::Ruler(4),
    Task::Ruler(5),
    Task::Ruler(6),
    Task::Ruler(7),
    Task::Ruler(8),
    Task::Ruler(9),
    Task::Convert(Unit::Cm, Unit::Mm),
    Task::Convert(Unit::M, Unit::Cm),
    Task::Convert(Unit::M, Unit::Mm),
    Task::Longest(true, [(1, Unit::M), (90, Unit::Cm), (9, Unit::Cm), (9, Unit::Mm)]),
    Task::Longest(true, [(1, Unit::Cm), (9, Unit::Mm), (5, Unit::Mm), (1, Unit::Mm)]),
    Task::Longest(false, [(1, Unit::Mm), (1, Unit::Cm), (1, Unit::M), (2, Unit::Cm)]),
    Task::Longest(false, [(50, Unit::Cm), (1, Unit::M), (2, Unit::M), (60, Unit::Cm)]),
];

/// Подходит ли картинка под вопрос.
pub fn shape_fits(want: Want, s: Shape) -> bool {
    match (want, s) {
        (Want::Right, Angle(d, _)) => d == 90,
        (Want::Acute, Angle(d, _)) => d < 90,
        (Want::Obtuse, Angle(d, _)) => d > 90 && d < 180,
        (Want::Segment, s) => s == Segment,
        (Want::Ray, s) => s == Ray,
        (Want::Line, s) => s == Line,
        (Want::Curve, s) => matches!(s, Curve | ClosedCurve),
        // Многоугольник — тоже замкнутая ломаная.
        (Want::Broken, s) => matches!(s, Broken | ClosedBroken | Poly(_)),
        (Want::ClosedBroken, s) => matches!(s, ClosedBroken | Poly(_)),
        (Want::OpenBroken, s) => s == Broken,
        (Want::Closed, s) => matches!(s, ClosedCurve | ClosedBroken | Poly(_)),
        (Want::Parallel, Lines(d)) => d == 0,
        (Want::Perp, Lines(d)) => d == 90,
        (Want::Trapezoid, Poly(p)) => p.points().len() == 4 && p.parallel_pairs() == 1,
        (Want::Vertices(n), Poly(p)) => p.points().len() == n,
        _ => false,
    }
}

fn measure(m: Measure, p: Poly) -> u32 {
    match m {
        Measure::Sides | Measure::Vertices => p.points().len() as u32,
        Measure::RightAngles => p.right_angles(),
    }
}

/// Верный ответ (по смыслу, не по месту в списке).
pub fn fits(i: usize, a: Ans) -> bool {
    match (&TASKS[i], a) {
        (Task::Pick(_, want, ..), Ans::Shape(s)) => shape_fits(*want, s),
        (Task::Count(m, p), Ans::Num(n)) => n == measure(*m, *p),
        (Task::Ruler(n), Ans::Len(v, u)) => v * u.mm() == n * 10 && u == Unit::Cm,
        (Task::Convert(from, to), Ans::Num(n)) => n * to.mm() == from.mm(),
        (Task::Longest(longest, list), Ans::Len(v, u)) => {
            let mm: Vec<u32> = list.iter().map(|(v, u)| v * u.mm()).collect();
            let best = if *longest { *mm.iter().max().unwrap() } else { *mm.iter().min().unwrap() };
            v * u.mm() == best
        }
        _ => false,
    }
}

/// Число и три соседних (не меньше нуля).
fn near(n: u32) -> Vec<u32> {
    let mut v = vec![n];
    for d in [1i32, -1, 2, -2, 3] {
        let x = n as i32 + d;
        if x >= 0 && v.len() < 4 {
            v.push(x as u32);
        }
    }
    v
}

/// 4 ответа задания `i` (вид, верный ли), не перемешаны.
pub fn answers(i: usize) -> Vec<(Ans, bool)> {
    let list: Vec<Ans> = match &TASKS[i] {
        Task::Pick(_, _, shapes, _) => shapes.iter().map(|s| Ans::Shape(*s)).collect(),
        Task::Count(m, p) => near(measure(*m, *p)).into_iter().map(Ans::Num).collect(),
        Task::Ruler(n) => vec![Ans::Len(*n, Unit::Cm), Ans::Len(n + 1, Unit::Cm), Ans::Len(n - 1, Unit::Cm), Ans::Len(*n, Unit::Mm)],
        Task::Convert(..) => [1, 10, 100, 1000].into_iter().map(Ans::Num).collect(),
        Task::Longest(_, list) => list.iter().map(|(v, u)| Ans::Len(*v, *u)).collect(),
    };
    list.into_iter().map(|a| (a, fits(i, a))).collect()
}

const INK: Color = Color::new(1.0, 0.92, 0.35, 1.0);
const INK2: Color = Color::new(0.45, 0.85, 1.0, 1.0);
const GREEN_INK: Color = Color::new(0.35, 0.95, 0.45, 1.0);

fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

/// Стрелка на конце `b` (линия идёт от `a`) — «дальше бесконечно».
fn arrow(a: Vec2, b: Vec2, s: f32, w: f32, col: Color) {
    let d = (b - a).normalize_or_zero() * s * 0.1;
    let n = d.perp() * 0.6;
    draw_line(b.x, b.y, b.x - d.x + n.x, b.y - d.y + n.y, w, col);
    draw_line(b.x, b.y, b.x - d.x - n.x, b.y - d.y - n.y, w, col);
}

fn dot(p: Vec2, s: f32, col: Color) {
    draw_circle(p.x, p.y, s * 0.04, col);
}

fn polyline(pts: &[Vec2], closed: bool, w: f32, col: Color) {
    for k in 1..pts.len() {
        draw_line(pts[k - 1].x, pts[k - 1].y, pts[k].x, pts[k].y, w, col);
    }
    if closed {
        let (a, b) = (pts[pts.len() - 1], pts[0]);
        draw_line(a.x, a.y, b.x, b.y, w, col);
    }
}

/// Нарисовать картинку: центр `c`, размер `s` (квадрат).
pub fn draw_shape(sh: Shape, c: Vec2, s: f32, col: Color) {
    let w = (s * 0.045).max(2.0);
    let at = |x: f32, y: f32| c + vec2(x, y) * s;
    match sh {
        Angle(deg, rot) => {
            // Лучи от вершины; картинка по центру; дужка у вершины.
            let a1 = -(rot as f32).to_radians();
            let a2 = a1 - (deg as f32).to_radians();
            let (d1, d2) = (Vec2::from_angle(a1), Vec2::from_angle(a2));
            // Длина лучей — чтобы картинка заняла 0.8 размера.
            let unit = [Vec2::ZERO, d1, d2];
            let lo = unit.iter().fold(Vec2::splat(9.0), |m, p| m.min(*p));
            let hi = unit.iter().fold(Vec2::splat(-9.0), |m, p| m.max(*p));
            let len = 0.8 / (hi - lo).max_element();
            let (lo, hi) = (lo * len, hi * len);
            let v = c - (lo + hi) / 2.0 * s;
            for d in [d1, d2] {
                let e = v + d * len * s;
                draw_line(v.x, v.y, e.x, e.y, w, col);
            }
            let r = s * 0.15;
            let steps = 12;
            for k in 0..steps {
                let t0 = a1 + (a2 - a1) * k as f32 / steps as f32;
                let t1 = a1 + (a2 - a1) * (k + 1) as f32 / steps as f32;
                let (p0, p1) = (v + Vec2::from_angle(t0) * r, v + Vec2::from_angle(t1) * r);
                draw_line(p0.x, p0.y, p1.x, p1.y, w * 0.6, INK2);
            }
            dot(v, s, col);
        }
        Segment => {
            let (a, b) = (at(-0.38, 0.12), at(0.38, -0.12));
            draw_line(a.x, a.y, b.x, b.y, w, col);
            dot(a, s, col);
            dot(b, s, col);
        }
        Ray => {
            let (a, b) = (at(-0.38, 0.12), at(0.44, -0.14));
            draw_line(a.x, a.y, b.x, b.y, w, col);
            dot(a, s, col);
            arrow(a, b, s, w, col);
        }
        Line => {
            let (a, b) = (at(-0.46, 0.15), at(0.46, -0.15));
            draw_line(a.x, a.y, b.x, b.y, w, col);
            arrow(a, b, s, w, col);
            arrow(b, a, s, w, col);
        }
        Curve => {
            let pts: Vec<Vec2> = (0..=30).map(|k| {
                let x = -0.42 + 0.84 * k as f32 / 30.0;
                at(x, -0.18 * (x * 7.0).sin())
            }).collect();
            polyline(&pts, false, w, col);
        }
        ClosedCurve => {
            let pts: Vec<Vec2> = (0..40).map(|k| {
                let a = k as f32 / 40.0 * std::f32::consts::TAU;
                let r = 0.36 + 0.06 * (a * 3.0).sin();
                at(a.cos() * r * 1.1, a.sin() * r * 0.85)
            }).collect();
            polyline(&pts, true, w, col);
        }
        Broken => {
            let pts = [at(-0.42, 0.25), at(-0.2, -0.25), at(0.0, 0.15), at(0.22, -0.3), at(0.42, 0.1)];
            polyline(&pts, false, w, col);
            for p in pts {
                dot(p, s, col);
            }
        }
        ClosedBroken => {
            let pts = [at(-0.4, 0.05), at(-0.15, -0.35), at(0.05, -0.08), at(0.38, -0.3), at(0.3, 0.32), at(-0.2, 0.3)];
            polyline(&pts, true, w, col);
            for p in pts {
                dot(p, s, col);
            }
        }
        Lines(deg) => {
            // Первая прямая наклонная, вторая — под углом `deg` к ней (0 —
            // рядом, не пересекаются).
            let a1 = (-15.0f32).to_radians();
            let d1 = Vec2::from_angle(a1) * 0.46;
            if deg == 0 {
                let off = d1.perp().normalize() * 0.16;
                for (o, cl) in [(off, col), (-off, INK2)] {
                    let (a, b) = (at(-d1.x + o.x, -d1.y + o.y), at(d1.x + o.x, d1.y + o.y));
                    draw_line(a.x, a.y, b.x, b.y, w, cl);
                }
            } else {
                let d2 = Vec2::from_angle(a1 - (deg as f32).to_radians()) * 0.46;
                for (d, cl) in [(d1, col), (d2, INK2)] {
                    let (a, b) = (at(-d.x, -d.y), at(d.x, d.y));
                    draw_line(a.x, a.y, b.x, b.y, w, cl);
                }
            }
        }
        Poly(p) => {
            let pts: Vec<Vec2> = p.points().iter().map(|q| c + *q * s).collect();
            polyline(&pts, true, w, col);
            for q in &pts {
                dot(*q, s, col);
            }
        }
    }
}

fn len_text(v: u32, u: Unit) -> String {
    format!("{v} {}", u.short())
}

/// Текст по центру `c`, ужатый до ширины `max_w`.
fn text_fit(text: &str, c: Vec2, max_w: f32, fs: f32, col: Color) {
    let w = measure_text(text, None, fs as u16, 1.0).width.max(1.0);
    let fs = (fs * max_w / w).min(fs);
    let d = measure_text(text, None, fs as u16, 1.0);
    draw_text(text, c.x - d.width / 2.0, c.y + d.height / 2.0, fs, col);
}

pub fn is_picture(a: Ans) -> bool {
    matches!(a, Ans::Shape(_))
}

/// Содержимое пузыря-ответа.
pub fn draw_ans(a: Ans, c: Vec2, r: f32, alpha: f32) {
    match a {
        Ans::Shape(s) => draw_shape(s, c, r * 1.3, with_alpha(INK, alpha)),
        Ans::Num(n) => text_fit(&n.to_string(), c, r * 1.6, 64.0, Color::new(1.0, 1.0, 1.0, alpha)),
        Ans::Len(v, u) => text_fit(&len_text(v, u), c, r * 1.7, 56.0, Color::new(1.0, 1.0, 1.0, alpha)),
    }
}

/// Линейка 0…10 см: левый край `x0`, верх `y`, сантиметр — `cm` точек.
fn ruler(x0: f32, y: f32, cm: f32) {
    let h = cm * 1.1;
    draw_rectangle(x0 - cm * 0.4, y, cm * 10.8, h, Color::new(0.95, 0.85, 0.55, 1.0));
    let dark = Color::new(0.2, 0.15, 0.1, 1.0);
    for k in 0..=100 {
        let x = x0 + k as f32 * cm / 10.0;
        let l = if k % 10 == 0 { 0.5 } else if k % 5 == 0 { 0.32 } else { 0.2 };
        draw_line(x, y, x, y + h * l, 1.5, dark);
        if k % 10 == 0 {
            let t = (k / 10).to_string();
            let d = measure_text(&t, None, 22, 1.0);
            draw_text(&t, x - d.width / 2.0, y + h * 0.92, 22.0, dark);
        }
    }
}

/// Карандаш длиной `len` точек, от `x0`, по центру высоты `y`.
fn pencil(x0: f32, y: f32, len: f32, h: f32) {
    let tip = h * 1.2;
    draw_rectangle(x0, y - h / 2.0, len - tip, h, Color::new(0.2, 0.55, 0.95, 1.0));
    draw_rectangle(x0, y - h / 2.0, h * 0.5, h, Color::new(1.0, 0.6, 0.7, 1.0));
    let b = x0 + len - tip;
    draw_triangle(vec2(b, y - h / 2.0), vec2(b, y + h / 2.0), vec2(x0 + len, y), Color::new(0.95, 0.8, 0.6, 1.0));
    draw_triangle(vec2(x0 + len - tip * 0.3, y - h * 0.15), vec2(x0 + len - tip * 0.3, y + h * 0.15), vec2(x0 + len, y), Color::new(0.15, 0.15, 0.15, 1.0));
}

/// Квадратик прямого угла у вершины `i` фигуры (после ответа).
fn right_marks(p: Poly, c: Vec2, s: f32) {
    let pts = p.points();
    let n = pts.len();
    for (i, a) in p.angles().iter().enumerate() {
        if (a - 90.0).abs() < 1.0 {
            let v = c + pts[i] * s;
            let d1 = (pts[(i + n - 1) % n] - pts[i]).normalize() * s * 0.08;
            let d2 = (pts[(i + 1) % n] - pts[i]).normalize() * s * 0.08;
            let (a, b, q) = (v + d1, v + d1 + d2, v + d2);
            draw_line(a.x, a.y, b.x, b.y, 3.0, INK2);
            draw_line(b.x, b.y, q.x, q.y, 3.0, INK2);
        }
    }
}

/// Поле задания: вопрос сверху (`title`), картинка, после ответа —
/// верный ответ и пояснение зелёным.
pub fn draw_task(i: usize, solved: bool, field: Vec2, ts: f32, title: &dyn Fn(&str)) {
    let mid = field.x / 2.0;
    let answer_at = vec2(mid + ts * 4.5, ts * 4.6);
    let qmark = |c: Vec2| text_fit("?", c, ts * 4.0, 120.0, WHITE);
    match &TASKS[i] {
        Task::Pick(q, want, shapes, explain) => {
            title(q);
            if solved {
                let right = shapes.iter().find(|s| shape_fits(*want, **s)).copied().unwrap_or(shapes[0]);
                draw_shape(right, vec2(mid - ts * 7.0, ts * 4.6), ts * 5.0, GREEN_INK);
                let lines = wrap(explain, 26);
                for (k, l) in lines.iter().enumerate() {
                    let y = ts * 4.6 + (k as f32 - (lines.len() as f32 - 1.0) / 2.0) * ts * 1.6;
                    text_fit(l, vec2(mid + ts * 3.0, y), ts * 14.0, 44.0, GREEN);
                }
            }
        }
        Task::Count(m, p) => {
            title(match m {
                Measure::Sides => "Сколько сторон у фигуры?",
                Measure::Vertices => "Сколько вершин у фигуры?",
                Measure::RightAngles => "Сколько прямых углов у фигуры?",
            });
            let c = vec2(mid - ts * 3.0, ts * 4.6);
            draw_shape(Poly(*p), c, ts * 5.4, if solved { GREEN_INK } else { INK });
            if solved && *m == Measure::RightAngles {
                right_marks(*p, c, ts * 5.4);
            }
            if solved {
                text_fit(&measure(*m, *p).to_string(), answer_at, ts * 4.0, 120.0, GREEN);
            } else {
                qmark(answer_at);
            }
        }
        Task::Ruler(n) => {
            title("Какой длины карандаш?");
            let cm = ts * 1.6;
            let x0 = mid - cm * 5.0;
            pencil(x0, ts * 3.6, *n as f32 * cm, ts * 0.8);
            ruler(x0, ts * 4.4, cm);
            let at = vec2(mid, ts * 7.6);
            if solved {
                text_fit(&len_text(*n, Unit::Cm), at, ts * 8.0, 72.0, GREEN);
            } else {
                text_fit("?", at, ts * 4.0, 72.0, WHITE);
            }
        }
        Task::Convert(from, to) => {
            title(&format!("Сколько {} в 1 {}?", to.many(), from.in_one()));
            let n = from.mm() / to.mm();
            let line = if solved { format!("1 {} = {n} {}", from.short(), to.short()) } else { format!("1 {} = ? {}", from.short(), to.short()) };
            text_fit(&line, vec2(mid, ts * 4.6), field.x * 0.8, 96.0, if solved { GREEN } else { WHITE });
        }
        Task::Longest(longest, list) => {
            title(if *longest { "Что длиннее всего?" } else { "Что короче всего?" });
            if solved {
                let right = list.iter().find(|(v, u)| fits(i, Ans::Len(*v, *u))).copied().unwrap_or(list[0]);
                text_fit(&len_text(right.0, right.1), vec2(mid, ts * 3.8), ts * 10.0, 80.0, GREEN);
                text_fit("1 м = 100 см,  1 см = 10 мм", vec2(mid, ts * 6.0), field.x * 0.85, 48.0, GREEN);
            } else {
                text_fit("1 м = 100 см,  1 см = 10 мм", vec2(mid, ts * 5.0), field.x * 0.85, 40.0, Color::new(0.7, 0.75, 0.95, 1.0));
            }
        }
    }
}

/// Разбить текст на строки не длиннее `max` букв (по словам).
fn wrap(text: &str, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for w in text.split_whitespace() {
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + w.chars().count() <= max => {
                l.push(' ');
                l.push_str(w);
            }
            _ => lines.push(w.to_string()),
        }
    }
    lines
}

/// «Проведи танком»: вопрос, точки (в клетках поля), замкнуть ли (в конце
/// — обратно в A), что получилось.
pub struct Drawing {
    pub title: &'static str,
    pub points: &'static [(f32, f32)],
    pub closed: bool,
    pub done: &'static str,
}

const fn dr(title: &'static str, points: &'static [(f32, f32)], closed: bool, done: &'static str) -> Drawing {
    Drawing { title, points, closed, done }
}

/// Танк едет по клеткам (вверх-вниз, влево-вправо), а линия рисуется
/// прямо от точки к точке — доехал до точки, отрезок готов.
pub const DRAWINGS: [Drawing; 12] = [
    dr("Проведи отрезок AB", &[(5.0, 9.0), (21.0, 17.0)], false, "Отрезок AB: у него два конца"),
    dr("Проведи отрезок AB", &[(6.0, 20.0), (20.0, 7.0)], false, "Отрезок AB: у него два конца"),
    dr("Проведи ломаную ABCD", &[(4.0, 18.0), (9.0, 8.0), (15.0, 18.0), (21.0, 8.0)], false, "Ломаная из трёх отрезков"),
    dr("Проведи ломаную ABCDE", &[(4.0, 9.0), (8.0, 19.0), (13.0, 9.0), (18.0, 19.0), (22.0, 9.0)], false, "Ломаная из четырёх отрезков"),
    dr("Нарисуй треугольник ABC", &[(13.0, 6.0), (21.0, 20.0), (5.0, 20.0)], true, "Треугольник: 3 стороны, 3 вершины"),
    dr("Нарисуй квадрат ABCD", &[(7.0, 7.0), (19.0, 7.0), (19.0, 19.0), (7.0, 19.0)], true, "Квадрат: 4 равные стороны, 4 прямых угла"),
    dr("Нарисуй прямоугольник ABCD", &[(4.0, 9.0), (22.0, 9.0), (22.0, 18.0), (4.0, 18.0)], true, "Прямоугольник: 4 прямых угла"),
    dr("Нарисуй прямой угол ABC", &[(6.0, 6.0), (6.0, 20.0), (20.0, 20.0)], false, "Прямой угол ABC, вершина — B"),
    dr("Нарисуй острый угол ABC", &[(20.0, 6.0), (5.0, 19.0), (21.0, 19.0)], false, "Острый угол ABC: меньше прямого"),
    dr("Нарисуй тупой угол ABC", &[(4.0, 8.0), (13.0, 18.0), (22.0, 18.0)], false, "Тупой угол ABC: больше прямого"),
    dr("Нарисуй трапецию ABCD", &[(9.0, 8.0), (17.0, 8.0), (22.0, 19.0), (4.0, 19.0)], true, "Трапеция: AB и DC параллельны"),
    dr("Замкни ломаную ABCDE", &[(13.0, 6.0), (21.0, 12.0), (18.0, 21.0), (8.0, 21.0), (5.0, 12.0)], true, "Замкнутая ломаная: пришли туда, откуда начали"),
];

const LETTERS: [&str; 6] = ["A", "B", "C", "D", "E", "F"];

impl Drawing {
    /// По порядку, куда доехать (у замкнутой — в конце снова A), в пикселях.
    pub fn route(&self, ts: f32) -> Vec<Vec2> {
        let mut v: Vec<Vec2> = self.points.iter().map(|(x, y)| vec2(*x, *y) * ts).collect();
        if self.closed {
            v.push(v[0]);
        }
        v
    }
}

/// Поле «Проведи танком»: вопрос, точки с буквами, след танка, готовые
/// отрезки; следующая точка мигает. `done` — сколько точек маршрута
/// пройдено, `finished` — всё готово (зелёным и что получилось).
pub fn draw_drawing(i: usize, done: usize, trail: &[Vec2], finished: bool, field: Vec2, ts: f32, t: f32) {
    let d = &DRAWINGS[i];
    let route = d.route(ts);
    text_fit(d.title, vec2(field.x / 2.0, ts * 1.0), field.x * 0.92, 48.0, WHITE);
    // След танка — тонкий и бледный.
    for w in trail.windows(2) {
        draw_line(w[0].x, w[0].y, w[1].x, w[1].y, ts * 0.12, Color::new(0.6, 0.7, 1.0, 0.25));
    }
    let col = if finished { GREEN_INK } else { INK };
    for k in 1..done.min(route.len()) {
        let (a, b) = (route[k - 1], route[k]);
        draw_line(a.x, a.y, b.x, b.y, ts * 0.3, col);
    }
    for (k, p) in d.points.iter().enumerate() {
        let c = vec2(p.0, p.1) * ts;
        let reached = k < done;
        let next = !finished && (k == done || (done == route.len() - 1 && d.closed && k == 0));
        if next {
            let pulse = 0.5 + 0.5 * (t * 6.0).sin();
            draw_circle(c.x, c.y, ts * (0.9 + 0.4 * pulse), Color::new(1.0, 1.0, 0.5, 0.35));
        }
        draw_circle(c.x, c.y, ts * 0.45, if reached { col } else { WHITE });
        // Буква — снаружи фигуры (от центра точек).
        let mid = d.points.iter().fold(Vec2::ZERO, |m, q| m + vec2(q.0, q.1)) / d.points.len() as f32 * ts;
        let out = (c - mid).normalize_or(vec2(0.0, -1.0));
        text_fit(LETTERS[k], c + out * ts * 1.3, ts * 2.0, 44.0, WHITE);
    }
    if finished {
        text_fit(d.done, vec2(field.x / 2.0, ts * 3.0), field.x * 0.92, 44.0, GREEN);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_one_right_answer() {
        for (i, task) in TASKS.iter().enumerate() {
            let a = answers(i);
            assert_eq!(a.len(), 4, "задание {i}");
            assert_eq!(a.iter().filter(|x| x.1).count(), 1, "задание {i}: {a:?}");
            for x in 0..4 {
                for y in x + 1..4 {
                    assert_ne!(a[x].0, a[y].0, "задание {i}: одинаковые ответы");
                }
            }
            // В списке «Найди» верный записан первым — для читателя кода.
            if let Task::Pick(..) = task {
                assert!(a[0].1, "задание {i}: верный должен быть первым");
            }
        }
    }

    #[test]
    fn drawings_fit_and_are_right() {
        for (i, d) in DRAWINGS.iter().enumerate() {
            assert!(d.points.len() >= 2 && d.points.len() <= LETTERS.len(), "рисунок {i}");
            // Ниже заголовка, внутри поля 26×26 (танк доезжает центром).
            for (x, y) in d.points {
                assert!((2.0..=24.0).contains(x) && (5.0..=24.0).contains(y), "рисунок {i}: точка {x},{y}");
            }
            for (k, a) in d.points.iter().enumerate() {
                for b in &d.points[k + 1..] {
                    assert!(vec2(a.0 - b.0, a.1 - b.1).length() >= 5.0, "рисунок {i}: точки слишком близко");
                }
            }
        }
        let angle = |i: usize| {
            let p: Vec<Vec2> = DRAWINGS[i].points.iter().map(|(x, y)| vec2(*x, *y)).collect();
            (p[0] - p[1]).angle_between(p[2] - p[1]).abs().to_degrees()
        };
        assert!((angle(7) - 90.0).abs() < 0.01);
        assert!(angle(8) < 75.0);
        assert!(angle(9) > 105.0 && angle(9) < 180.0);
        // Квадрат — равные стороны и прямые углы; трапеция — ровно одна пара
        // параллельных сторон.
        let sides = |i: usize| {
            let p = DRAWINGS[i].points;
            (0..p.len()).map(|k| vec2(p[(k + 1) % p.len()].0 - p[k].0, p[(k + 1) % p.len()].1 - p[k].1)).collect::<Vec<_>>()
        };
        let sq = sides(5);
        assert!(sq.iter().all(|s| (s.length() - sq[0].length()).abs() < 0.01));
        assert!((0..4).all(|k| sq[k].dot(sq[(k + 1) % 4]).abs() < 0.01));
        let rect = sides(6);
        assert!((0..4).all(|k| rect[k].dot(rect[(k + 1) % 4]).abs() < 0.01));
        let tr = sides(10);
        let par = (0..4).flat_map(|a| (a + 1..4).map(move |b| (a, b))).filter(|(a, b)| tr[*a].perp_dot(tr[*b]).abs() < 0.01).count();
        assert_eq!(par, 1);
    }

    #[test]
    fn figures_are_what_they_claim() {
        // Ручные ожидания — сверка с вычислением по точкам.
        let expect = [
            (Poly::Triangle, 3, 0, 0),
            (Poly::RightTriangle, 3, 1, 0),
            (Poly::Rect, 4, 4, 2),
            (Poly::Trapezoid, 4, 0, 1),
            (Poly::RightTrapezoid, 4, 2, 1),
            (Poly::Quad, 4, 0, 0),
            (Poly::Pentagon, 5, 0, 0),
            (Poly::Hexagon, 6, 0, 3),
        ];
        for (p, n, right, par) in expect {
            assert_eq!(p.points().len(), n, "{p:?}");
            assert_eq!(p.right_angles(), right, "{p:?}");
            assert_eq!(p.parallel_pairs(), par, "{p:?}");
            // Неспорные углы: «почти прямых» (на глаз не отличить) нет.
            for a in p.angles() {
                assert!((a - 90.0).abs() < 1.0 || (a - 90.0).abs() > 12.0, "{p:?}: угол {a}");
            }
            // Непараллельные стороны трапеции и «просто четырёхугольника» —
            // заметно непараллельны.
            let pts = p.points();
            let k = pts.len();
            for i in 0..k {
                for j in i + 1..k {
                    let (a, b) = (pts[(i + 1) % k] - pts[i], pts[(j + 1) % k] - pts[j]);
                    let ang = a.angle_between(b).abs().to_degrees();
                    let ang = ang.min(180.0 - ang);
                    assert!(ang < 0.01 || ang > 8.0, "{p:?}: стороны {i},{j} почти параллельны ({ang})");
                }
            }
        }
        // Углы в заданиях — не «почти прямые».
        for t in &TASKS {
            if let Task::Pick(_, _, shapes, _) = t {
                for s in shapes {
                    if let Angle(d, _) | Lines(d) = s {
                        assert!(*d == 90 || *d == 0 || (*d as i32 - 90).abs() >= 15, "{s:?}");
                    }
                }
            }
        }
    }
}
