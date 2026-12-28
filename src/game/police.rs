//! Профессия «Полицейский» (бонус «Полиция», лёгкий режим): танк ребёнка
//! становится полицейской машиной. В городке убегает воришка (бегает по
//! клеткам, как мышка в салках, но медленнее машины). Догнать и коснуться
//! или выстрелить сеткой — поймал. Потом вопрос полицейского (читает
//! родитель), верно — награда и домой.
//!
//! Сама поездка — в rocket.rs.

use std::collections::VecDeque;
use macroquad::prelude::*;
use crate::entities::direction::Direction;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::doctor::{caption, draw_kid};
use super::fire::{self, Icon};
use super::runner_show::Mover;

/// Картинки-ответы полицейского.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pic {
    Light(u8),
    Zebra,
    Cars,
    Running,
    Seatbelt,
    Officer,
    StopHand,
    Candy,
    CarSit,
    Follow,
    Clown,
    Cook,
    SignCrossing,
    SignStop,
    SignHospital,
    SignNoEntry,
    Playground,
    RoadPlay,
    Rails,
    Parking,
    Reflector,
    HoldHand,
    Badge,
    Fire(Icon),
}

/// Цвета огней: красный, зелёный, синий, фиолетовый, жёлтый.
const LIGHTS: [(f32, f32, f32, &str); 5] = [(0.95, 0.15, 0.1, "красный"), (0.2, 0.85, 0.3, "зелёный"), (0.25, 0.45, 1.0, "синий"), (0.7, 0.35, 0.9, "фиолетовый"), (1.0, 0.8, 0.1, "жёлтый")];

impl Pic {
    pub fn word(self) -> &'static str {
        match self {
            Pic::Light(i) => LIGHTS[i as usize].3,
            Pic::Zebra => "по зебре",
            Pic::Cars => "между машинами",
            Pic::Running => "бегом где хочешь",
            Pic::Seatbelt => "ремень",
            Pic::Officer => "полицейский",
            Pic::StopHand => "не идти",
            Pic::Candy => "взять конфету",
            Pic::CarSit => "сесть в машину",
            Pic::Follow => "пойти с ним",
            Pic::Clown => "клоун",
            Pic::Cook => "повар",
            Pic::SignCrossing => "переход",
            Pic::SignStop => "стоп",
            Pic::SignHospital => "больница",
            Pic::SignNoEntry => "въезд запрещён",
            Pic::Playground => "на площадке",
            Pic::RoadPlay => "на дороге",
            Pic::Rails => "у рельсов",
            Pic::Parking => "на стоянке",
            Pic::Reflector => "светоотражатель",
            Pic::HoldHand => "за руку со взрослым",
            Pic::Badge => "значок",
            Pic::Fire(i) => i.word(),
        }
    }
}

/// Вопросы полицейского: текст и ответы (первый — верный).
pub const QUESTIONS: [(&str, [Pic; 4]); 16] = [
    ("Какой свет светофора — «стой»?", [Pic::Light(0), Pic::Light(1), Pic::Light(2), Pic::Light(3)]),
    ("Какой свет светофора — «иди»?", [Pic::Light(1), Pic::Light(0), Pic::Light(2), Pic::Light(3)]),
    ("Где переходить дорогу?", [Pic::Zebra, Pic::Cars, Pic::Running, Pic::Fire(Icon::Ball)]),
    ("Что надевают в машине?", [Pic::Seatbelt, Pic::Fire(Icon::Crown), Pic::Fire(Icon::Bow), Pic::Fire(Icon::Panama)]),
    ("Потерялся в магазине. Что делать?", [Pic::Officer, Pic::Fire(Icon::Door), Pic::Fire(Icon::Wardrobe), Pic::Fire(Icon::Ball)]),
    ("Незнакомец зовёт с собой. Что делать?", [Pic::StopHand, Pic::Candy, Pic::CarSit, Pic::Follow]),
    ("Кто поможет, если что-то украли?", [Pic::Officer, Pic::Clown, Pic::Cook, Pic::Fire(Icon::Crown)]),
    ("Где знак «Пешеходный переход»?", [Pic::SignCrossing, Pic::SignStop, Pic::SignHospital, Pic::SignNoEntry]),
    ("Где знак «Стоп»?", [Pic::SignStop, Pic::SignCrossing, Pic::SignHospital, Pic::SignNoEntry]),
    ("Где знак «Больница»?", [Pic::SignHospital, Pic::SignStop, Pic::SignCrossing, Pic::SignNoEntry]),
    ("Какой свет светофора — «приготовься»?", [Pic::Light(4), Pic::Light(2), Pic::Light(3), Pic::Light(1)]),
    ("Где можно играть в мяч?", [Pic::Playground, Pic::RoadPlay, Pic::Rails, Pic::Parking]),
    ("Что надеть, чтобы тебя видели ночью на дороге?", [Pic::Reflector, Pic::Fire(Icon::Crown), Pic::Fire(Icon::Bow), Pic::Fire(Icon::Panama)]),
    ("Как маленькому переходить дорогу?", [Pic::HoldHand, Pic::Running, Pic::Cars, Pic::Fire(Icon::Ball)]),
    ("Что есть у полицейского?", [Pic::Badge, Pic::Fire(Icon::Crown), Pic::Fire(Icon::Bow), Pic::Fire(Icon::Ball)]),
    ("Какая машина у полицейского?", [Pic::Fire(Icon::Police), Pic::Fire(Icon::Bus), Pic::Fire(Icon::Ambulance), Pic::Fire(Icon::FireTruck)]),
];

// ---------- Погоня ----------

pub struct Chase {
    /// Городок (как у пожарного, только без огня).
    pub town: fire::Town,
    pub thief: Mover,
    /// Сетка: где, скорость, сколько ещё летит.
    pub nets: Vec<(Vec2, Vec2, f32)>,
    pub left: f32,
    /// Поймали: сколько прошло.
    pub caught: Option<f32>,
}

/// Расстояния по клеткам от `from` (-1 — не дойти).
pub fn grid_dist(w: i32, h: i32, from: IVec2, free: &impl Fn(IVec2) -> bool) -> Vec<i32> {
    let idx = |t: IVec2| (t.x + t.y * w) as usize;
    let mut d = vec![-1; (w * h) as usize];
    if !free(from) {
        return d;
    }
    let mut q = VecDeque::new();
    d[idx(from)] = 0;
    q.push_back(from);
    while let Some(c) = q.pop_front() {
        for dir in Direction::all() {
            let n = c + dir.vector();
            if free(n) && d[idx(n)] < 0 {
                d[idx(n)] = d[idx(c)] + 1;
                q.push_back(n);
            }
        }
    }
    d
}

impl Chase {
    /// Воришка — подальше от машины (`car` — клетка машины).
    pub fn new(w: i32, h: i32, car: IVec2, time: f32, free: &impl Fn(IVec2) -> bool) -> Self {
        let dist = grid_dist(w, h, car, free);
        let cells: Vec<(IVec2, i32)> = (0..w).flat_map(|x| (0..h).map(move |y| ivec2(x, y))).map(|t| (t, dist[(t.x + t.y * w) as usize])).filter(|(_, d)| *d > 0).collect();
        let good: Vec<IVec2> = cells.iter().filter(|(_, d)| (10..=16).contains(d)).map(|(t, _)| *t).collect();
        let at = if good.is_empty() {
            cells.iter().max_by_key(|(_, d)| *d).map(|(t, _)| *t).unwrap_or(ivec2(1, 1))
        } else {
            good[rand::gen_range(0, good.len())]
        };
        Self { town: fire::Town::quiet(), thief: Mover::new(at), nets: Vec::new(), left: time, caught: None }
    }

    /// Куда бежать: в соседнюю клетку подальше от машины (назад — только
    /// если больше некуда).
    pub fn flee(&self, w: i32, h: i32, car: IVec2, free: &impl Fn(IVec2) -> bool) -> Option<Direction> {
        let dist = grid_dist(w, h, car, free);
        let at = self.thief.to;
        let mut best: Vec<(Direction, i32)> = Vec::new();
        for d in Direction::all() {
            let n = at + d.vector();
            if !free(n) {
                continue;
            }
            let v = dist[(n.x + n.y * w) as usize];
            let v = if d == self.thief.dir.opposite() && self.thief.moving() { v - 2 } else { v };
            best.push((d, v));
        }
        let top = best.iter().map(|(_, v)| *v).max()?;
        let opts: Vec<Direction> = best.into_iter().filter(|(_, v)| *v == top).map(|(d, _)| d).collect();
        if opts.contains(&self.thief.dir) {
            return Some(self.thief.dir);
        }
        Some(opts[rand::gen_range(0, opts.len())])
    }
}

/// Воришка: полосатая кофта, маска, мешок за спиной; пойман — в сетке.
pub fn draw_thief(c: Vec2, s: f32, t: f32, caught: bool) {
    let sack = c + vec2(-s * 0.2, -s * 0.05);
    draw_circle(sack.x, sack.y, s * 0.13, Color::new(0.75, 0.6, 0.35, 1.0));
    draw_kid(c, s, false, if caught { -1 } else { 0 }, 0.0, false, Color::new(0.15, 0.15, 0.18, 1.0), Color::new(0.98, 0.8, 0.65, 1.0));
    for k in 0..3 {
        let y = c.y - s * 0.07 + k as f32 * s * 0.07;
        draw_line(c.x - s * 0.12, y, c.x + s * 0.12, y, s * 0.025, WHITE);
    }
    // Маска на глаза.
    draw_rectangle(c.x - s * 0.13, c.y - s * 0.33, s * 0.26, s * 0.06, Color::new(0.1, 0.1, 0.1, 1.0));
    for k in [-0.05f32, 0.05] {
        draw_circle(c.x + k * s, c.y - s * 0.3, s * 0.018, WHITE);
    }
    if caught {
        // Сетка.
        let col = Color::new(0.85, 0.85, 0.85, 0.9);
        for k in -3..=3 {
            let o = k as f32 * s * 0.1;
            draw_line(c.x - s * 0.3 + o, c.y - s * 0.45, c.x + s * 0.3 + o, c.y + s * 0.4, s * 0.012, col);
            draw_line(c.x + s * 0.3 + o, c.y - s * 0.45, c.x - s * 0.3 + o, c.y + s * 0.4, s * 0.012, col);
        }
        for k in 0..3 {
            let a = t * 2.0 + k as f32 * 2.1;
            let q = c + vec2(a.cos() * s * 0.4, -s * 0.45 + a.sin() * s * 0.08);
            draw_circle(q.x, q.y, s * 0.03, YELLOW);
        }
    }
}

/// Полицейская машина сверху (`angle` 0 — носом вверх): белая с синей
/// полосой и мигалкой.
pub fn draw_police_car(c: Vec2, len: f32, angle: f32, t: f32) {
    let (sn, cs) = angle.sin_cos();
    let p = |x: f32, y: f32| c + vec2(x * cs - y * sn, x * sn + y * cs) * len;
    let quad = |a: (f32, f32), b: (f32, f32), col: Color| {
        draw_triangle(p(a.0, a.1), p(b.0, a.1), p(b.0, b.1), col);
        draw_triangle(p(a.0, a.1), p(a.0, b.1), p(b.0, b.1), col);
    };
    for (x, y) in [(-0.25, -0.28), (0.25, -0.28), (-0.25, 0.28), (0.25, 0.28)] {
        quad((x - 0.05, y - 0.08), (x + 0.05, y + 0.08), Color::new(0.15, 0.15, 0.15, 1.0));
    }
    quad((-0.23, -0.46), (0.23, 0.46), Color::new(0.95, 0.95, 0.98, 1.0));
    quad((-0.23, -0.05), (0.23, 0.05), Color::new(0.2, 0.35, 0.9, 1.0));
    quad((-0.19, -0.38), (0.19, -0.2), Color::new(0.5, 0.8, 1.0, 1.0));
    quad((-0.19, 0.22), (0.19, 0.34), Color::new(0.5, 0.8, 1.0, 1.0));
    let on = (t * 6.0) as i32 % 2 == 0;
    quad((-0.15, -0.14), (-0.01, -0.07), if on { Color::new(0.3, 0.5, 1.0, 1.0) } else { Color::new(0.1, 0.15, 0.4, 1.0) });
    quad((0.01, -0.14), (0.15, -0.07), if on { Color::new(0.4, 0.1, 0.1, 1.0) } else { Color::new(1.0, 0.2, 0.2, 1.0) });
}

/// Сетка в полёте.
pub fn draw_net(p: Vec2, ts: f32) {
    let col = Color::new(0.9, 0.9, 0.9, 1.0);
    draw_circle_lines(p.x, p.y, ts * 0.45, 2.0, col);
    draw_line(p.x - ts * 0.3, p.y, p.x + ts * 0.3, p.y, 1.5, col);
    draw_line(p.x, p.y - ts * 0.3, p.x, p.y + ts * 0.3, 1.5, col);
}

/// Надпись по центру.
pub fn banner(msg: &str, field: Vec2, ts: f32, col: Color) {
    let d = measure_text_nice(msg, None, 90, 1.0);
    draw_rectangle(field.x / 2.0 - d.width / 2.0 - ts, field.y * 0.45 - d.offset_y - ts * 0.4, d.width + ts * 2.0, d.height + ts * 0.8, Color::new(0.0, 0.0, 0.0, 0.5));
    draw_text_nice(msg, field.x / 2.0 - d.width / 2.0, field.y * 0.45, 90.0, col);
}

/// Полицейский (картинка вопроса и ответ «полицейский»).
pub fn draw_officer(c: Vec2, s: f32, happy: bool) {
    let blue = Color::new(0.2, 0.3, 0.7, 1.0);
    draw_kid(c, s, false, if happy { 1 } else { 0 }, 0.0, false, blue, Color::new(0.98, 0.8, 0.65, 1.0));
    let h = c + vec2(0.0, -s * 0.38);
    draw_rectangle(h.x - s * 0.14, h.y - s * 0.04, s * 0.28, s * 0.07, blue);
    draw_rectangle(h.x - s * 0.17, h.y + s * 0.02, s * 0.34, s * 0.03, Color::new(0.1, 0.1, 0.2, 1.0));
    draw_circle(h.x, h.y, s * 0.025, Color::new(1.0, 0.85, 0.2, 1.0));
    draw_circle(c.x + s * 0.07, c.y - s * 0.05, s * 0.025, Color::new(1.0, 0.85, 0.2, 1.0));
}

/// Дорожный знак: синий квадрат или красный круг/восьмиугольник.
fn sign(c: Vec2, s: f32, kind: Pic) {
    draw_line(c.x, c.y + s * 0.05, c.x, c.y + s * 0.35, s * 0.03, Color::new(0.6, 0.6, 0.65, 1.0));
    let blue = Color::new(0.15, 0.35, 0.85, 1.0);
    let red = Color::new(0.9, 0.12, 0.1, 1.0);
    match kind {
        Pic::SignCrossing => {
            draw_rectangle(c.x - s * 0.2, c.y - s * 0.3, s * 0.4, s * 0.4, blue);
            draw_triangle(vec2(c.x - s * 0.17, c.y + s * 0.07), vec2(c.x + s * 0.17, c.y + s * 0.07), vec2(c.x, c.y - s * 0.27), WHITE);
            // Человечек и зебра.
            draw_circle(c.x, c.y - s * 0.12, s * 0.025, BLACK);
            draw_line(c.x, c.y - s * 0.09, c.x - s * 0.02, c.y - s * 0.01, s * 0.02, BLACK);
            draw_line(c.x - s * 0.02, c.y - s * 0.01, c.x - s * 0.05, c.y + s * 0.03, s * 0.02, BLACK);
            draw_line(c.x - s * 0.02, c.y - s * 0.01, c.x + s * 0.03, c.y + s * 0.03, s * 0.02, BLACK);
            for k in 0..3 {
                draw_rectangle(c.x - s * 0.1 + k as f32 * s * 0.07, c.y + s * 0.04, s * 0.04, s * 0.02, BLACK);
            }
        }
        Pic::SignStop => {
            draw_poly(c.x, c.y - s * 0.1, 8, s * 0.22, 22.5, red);
            let d = measure_text_nice("STOP", None, (s * 0.13) as u16, 1.0);
            draw_text_nice("STOP", c.x - d.width / 2.0, c.y - s * 0.06, s * 0.13, WHITE);
        }
        Pic::SignHospital => {
            draw_rectangle(c.x - s * 0.2, c.y - s * 0.3, s * 0.4, s * 0.4, blue);
            draw_rectangle(c.x - s * 0.14, c.y - s * 0.24, s * 0.28, s * 0.28, WHITE);
            draw_rectangle(c.x - s * 0.03, c.y - s * 0.2, s * 0.06, s * 0.2, red);
            draw_rectangle(c.x - s * 0.1, c.y - s * 0.13, s * 0.2, s * 0.06, red);
        }
        _ => {
            draw_circle(c.x, c.y - s * 0.1, s * 0.22, red);
            draw_rectangle(c.x - s * 0.15, c.y - s * 0.13, s * 0.3, s * 0.06, WHITE);
        }
    }
}

/// Ответ: картинка (центр `c`, размер `s`).
pub fn draw_pic(pic: Pic, c: Vec2, s: f32, t: f32) {
    if let Pic::Fire(ic) = pic {
        fire::draw_icon(ic, c, s, t);
        return;
    }
    let c = c - vec2(0.0, s * 0.1);
    let skin = Color::new(0.98, 0.8, 0.65, 1.0);
    match pic {
        Pic::Light(i) => {
            // Светофор: горит один огонь нужного цвета.
            draw_rectangle(c.x - s * 0.1, c.y - s * 0.28, s * 0.2, s * 0.5, Color::new(0.15, 0.15, 0.18, 1.0));
            let (r, g, b, _) = LIGHTS[i as usize];
            draw_circle(c.x, c.y - s * 0.03, s * 0.08, Color::new(r, g, b, 1.0));
            draw_circle(c.x, c.y - s * 0.03, s * 0.13, Color::new(r, g, b, 0.25));
            for y in [-0.18f32, 0.12] {
                draw_circle(c.x, c.y + y * s, s * 0.06, Color::new(0.3, 0.3, 0.32, 1.0));
            }
        }
        Pic::Zebra => {
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.2, s * 0.6, s * 0.4, Color::new(0.35, 0.35, 0.38, 1.0));
            for k in 0..5 {
                draw_rectangle(c.x - s * 0.27 + k as f32 * s * 0.12, c.y - s * 0.2, s * 0.07, s * 0.4, WHITE);
            }
        }
        Pic::Cars => {
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.2, s * 0.6, s * 0.4, Color::new(0.35, 0.35, 0.38, 1.0));
            draw_rectangle(c.x - s * 0.25, c.y - s * 0.15, s * 0.2, s * 0.1, Color::new(0.9, 0.2, 0.2, 1.0));
            draw_rectangle(c.x + s * 0.05, c.y + s * 0.05, s * 0.2, s * 0.1, Color::new(0.2, 0.5, 0.95, 1.0));
            draw_circle(c.x, c.y, s * 0.04, skin);
        }
        Pic::Running => {
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.05, s * 0.6, s * 0.25, Color::new(0.35, 0.35, 0.38, 1.0));
            draw_kid(c - vec2(0.0, s * 0.05), s * 0.55, false, 0, 0.3, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
            for k in 0..3 {
                let y = c.y - s * 0.12 + k as f32 * s * 0.06;
                draw_line(c.x - s * 0.32, y, c.x - s * 0.2, y, s * 0.015, WHITE);
            }
        }
        Pic::Seatbelt => {
            draw_rectangle(c.x - s * 0.18, c.y - s * 0.25, s * 0.36, s * 0.48, Color::new(0.3, 0.3, 0.35, 1.0));
            draw_kid(c + vec2(0.0, s * 0.02), s * 0.5, false, 1, 0.0, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
            draw_line(c.x - s * 0.15, c.y - s * 0.12, c.x + s * 0.12, c.y + s * 0.12, s * 0.04, Color::new(0.9, 0.2, 0.2, 1.0));
        }
        Pic::Officer => draw_officer(c + vec2(0.0, s * 0.04), s * 0.7, true),
        Pic::StopHand => {
            let col = skin;
            draw_rectangle(c.x - s * 0.13, c.y - s * 0.05, s * 0.26, s * 0.25, col);
            for k in 0..4 {
                let x = c.x - s * 0.11 + k as f32 * s * 0.075;
                draw_rectangle(x, c.y - s * 0.25, s * 0.055, s * 0.22, col);
                draw_circle(x + s * 0.027, c.y - s * 0.25, s * 0.027, col);
            }
            draw_line(c.x - s * 0.13, c.y + s * 0.05, c.x - s * 0.26, c.y - s * 0.08, s * 0.06, col);
            draw_circle_lines(c.x, c.y, s * 0.34, 3.0, Color::new(0.9, 0.15, 0.1, 1.0));
        }
        Pic::Candy => {
            let col = Color::new(1.0, 0.4, 0.7, 1.0);
            draw_ellipse(c.x, c.y, s * 0.17, s * 0.11, 0.0, col);
            for k in [-1.0f32, 1.0] {
                draw_triangle(c + vec2(k * s * 0.15, 0.0), c + vec2(k * s * 0.32, -s * 0.12), c + vec2(k * s * 0.32, s * 0.12), col);
            }
        }
        Pic::CarSit => {
            draw_rectangle(c.x - s * 0.32, c.y - s * 0.08, s * 0.64, s * 0.2, Color::new(0.25, 0.25, 0.28, 1.0));
            draw_rectangle(c.x - s * 0.15, c.y - s * 0.22, s * 0.32, s * 0.15, Color::new(0.25, 0.25, 0.28, 1.0));
            draw_rectangle(c.x - s * 0.1, c.y - s * 0.19, s * 0.22, s * 0.1, Color::new(0.5, 0.7, 0.9, 1.0));
            for x in [-0.2f32, 0.2] {
                draw_circle(c.x + x * s, c.y + s * 0.12, s * 0.06, Color::new(0.1, 0.1, 0.1, 1.0));
            }
        }
        Pic::Follow => {
            draw_kid(c + vec2(-s * 0.12, -s * 0.02), s * 0.62, false, 0, 0.0, false, Color::new(0.3, 0.3, 0.3, 1.0), skin);
            draw_kid(c + vec2(s * 0.17, s * 0.09), s * 0.38, false, 0, 0.0, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
        }
        Pic::Clown => {
            draw_kid(c + vec2(0.0, s * 0.04), s * 0.7, false, 1, 0.0, false, Color::new(0.95, 0.75, 0.1, 1.0), skin);
            draw_circle(c.x, c.y - s * 0.15, s * 0.035, Color::new(0.95, 0.1, 0.1, 1.0));
            draw_triangle(vec2(c.x - s * 0.08, c.y - s * 0.3), vec2(c.x + s * 0.08, c.y - s * 0.3), vec2(c.x, c.y - s * 0.48), Color::new(0.3, 0.7, 1.0, 1.0));
        }
        Pic::Cook => {
            draw_kid(c + vec2(0.0, s * 0.04), s * 0.7, false, 1, 0.0, false, WHITE, skin);
            draw_rectangle(c.x - s * 0.08, c.y - s * 0.36, s * 0.16, s * 0.1, WHITE);
            draw_circle(c.x, c.y - s * 0.38, s * 0.1, WHITE);
        }
        Pic::SignCrossing | Pic::SignStop | Pic::SignHospital | Pic::SignNoEntry => sign(c, s, pic),
        Pic::Playground => {
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.2, s * 0.6, s * 0.42, Color::new(0.45, 0.75, 0.4, 1.0));
            draw_triangle(c + vec2(-s * 0.25, s * 0.15), c + vec2(-s * 0.05, s * 0.15), c + vec2(-s * 0.05, -s * 0.12), Color::new(0.95, 0.4, 0.3, 1.0));
            draw_circle(c.x + s * 0.12, c.y + s * 0.05, s * 0.08, Color::new(1.0, 0.5, 0.2, 1.0));
        }
        Pic::RoadPlay | Pic::Parking => {
            draw_rectangle(c.x - s * 0.32, c.y - s * 0.18, s * 0.64, s * 0.38, Color::new(0.35, 0.35, 0.38, 1.0));
            if pic == Pic::RoadPlay {
                for k in 0..3 {
                    draw_rectangle(c.x - s * 0.28 + k as f32 * s * 0.22, c.y - s * 0.01, s * 0.12, s * 0.03, WHITE);
                }
                draw_rectangle(c.x + s * 0.05, c.y - s * 0.14, s * 0.22, s * 0.1, Color::new(0.9, 0.2, 0.2, 1.0));
            } else {
                for k in 0..4 {
                    draw_line(c.x - s * 0.3 + k as f32 * s * 0.2, c.y - s * 0.18, c.x - s * 0.3 + k as f32 * s * 0.2, c.y + s * 0.05, s * 0.02, WHITE);
                }
                draw_rectangle(c.x - s * 0.08, c.y - s * 0.14, s * 0.13, s * 0.17, Color::new(0.25, 0.5, 0.95, 1.0));
            }
            draw_circle(c.x - s * 0.15, c.y + s * 0.12, s * 0.06, Color::new(1.0, 0.5, 0.2, 1.0));
        }
        Pic::Rails => {
            for k in [-1.0f32, 1.0] {
                draw_line(c.x - s * 0.32, c.y + k * s * 0.08, c.x + s * 0.32, c.y + k * s * 0.08, s * 0.03, Color::new(0.6, 0.6, 0.65, 1.0));
            }
            for k in 0..6 {
                let x = c.x - s * 0.28 + k as f32 * s * 0.11;
                draw_rectangle(x, c.y - s * 0.12, s * 0.04, s * 0.24, Color::new(0.5, 0.35, 0.2, 1.0));
            }
        }
        Pic::Reflector => {
            // Жилет с блестящими полосками.
            let vest = Color::new(1.0, 0.6, 0.1, 1.0);
            draw_rectangle(c.x - s * 0.18, c.y - s * 0.18, s * 0.36, s * 0.4, vest);
            for y in [-0.05f32, 0.1] {
                draw_rectangle(c.x - s * 0.18, c.y + y * s, s * 0.36, s * 0.05, Color::new(0.85, 0.95, 1.0, 1.0));
            }
            for k in 0..3 {
                let a = t * 2.0 + k as f32 * 2.1;
                draw_circle(c.x + a.cos() * s * 0.25, c.y + a.sin() * s * 0.25, s * 0.02, WHITE);
            }
        }
        Pic::HoldHand => {
            draw_kid(c + vec2(-s * 0.1, -s * 0.02), s * 0.62, true, 1, 0.0, false, Color::new(0.85, 0.4, 0.5, 1.0), skin);
            draw_kid(c + vec2(s * 0.17, s * 0.09), s * 0.38, false, 1, 0.0, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
        }
        Pic::Badge => draw_badge(c, s * 0.7),
        Pic::Fire(_) => {}
    }
}

/// Подпись снизу в пузыре (у знаков подписи нет — иначе это подсказка).
pub fn pic_caption(pic: Pic, c: Vec2, width: f32, alpha: f32) {
    if matches!(pic, Pic::SignCrossing | Pic::SignStop | Pic::SignHospital | Pic::SignNoEntry) {
        return;
    }
    caption(pic.word(), c, width, alpha);
}

/// Фон вопроса: полицейский участок — тёмно-синяя стена, плитка.
pub fn draw_station(field: Vec2, ts: f32) {
    draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.07, 0.1, 0.25, 1.0));
    let floor = field.y * 0.62;
    let cell = ts * 2.0;
    let mut y = floor;
    let mut j = 0;
    while y < field.y {
        let mut x = 0.0;
        let mut i = 0;
        while x < field.x {
            let col = if (i + j) % 2 == 0 { Color::new(0.11, 0.14, 0.32, 1.0) } else { Color::new(0.09, 0.12, 0.28, 1.0) };
            draw_rectangle(x, y, cell.min(field.x - x), cell.min(field.y - y), col);
            x += cell;
            i += 1;
        }
        y += cell;
        j += 1;
    }
    draw_rectangle(0.0, floor - ts * 0.15, field.x, ts * 0.15, Color::new(0.2, 0.25, 0.45, 1.0));
}

/// Значок бонуса «Полиция»: золотой значок-звезда на синем.
pub fn draw_badge(c: Vec2, s: f32) {
    draw_circle(c.x, c.y, s * 0.45, Color::new(0.15, 0.3, 0.8, 1.0));
    let gold = Color::new(1.0, 0.82, 0.2, 1.0);
    for k in 0..5 {
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 / 5.0 * std::f32::consts::TAU;
        let tip = c + Vec2::from_angle(a) * s * 0.36;
        let l = c + Vec2::from_angle(a - 0.63) * s * 0.15;
        let r = c + Vec2::from_angle(a + 0.63) * s * 0.15;
        draw_triangle(tip, l, r, gold);
    }
    draw_circle(c.x, c.y, s * 0.15, gold);
}
