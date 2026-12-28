//! Ещё задания для ракеты (см. quiz.rs):
//! - «Сколько?»: «Сколько лапок у паука?» — картинка, на которой всё
//!   видно и можно посчитать, ответы — числа с точками;
//! - времена года: «Выбери летний месяц» — значок времени года, ответы —
//!   названия месяцев (один верный, три из других времён года).
//!
//! Новый вопрос «Сколько?» добавлять так: строка в `COUNT` и рисунок в
//! `draw_count`.

use macroquad::prelude::*;

/// Вопросы «Сколько?» и ответы. Для цветка число лепестков случайное
/// (ответ берётся из задания).
pub const COUNT: [(&str, u32); 30] = [
    ("Сколько лапок у паука?", 8),
    ("Сколько лапок у жука?", 6),
    ("Сколько лап у кошки?", 4),
    ("Сколько лап у курицы?", 2),
    ("Сколько ног у змеи?", 0),
    ("Сколько крыльев у бабочки?", 4),
    ("Сколько щупалец у осьминога?", 8),
    ("Сколько ушей у зайца?", 2),
    ("Сколько горбов у верблюда?", 2),
    ("Сколько рогов у коровы?", 2),
    ("Сколько листиков у клевера?", 3),
    ("Сколько лепестков у цветка?", 0),
    ("Сколько пальцев на руке?", 5),
    ("Сколько ног у рыбы?", 0),
    // Тот же вопрос, но верблюд одногорбый (дромадер): ребёнок должен
    // смотреть на картинку, а не отвечать по памяти.
    ("Сколько горбов у верблюда?", 1),
    // 15–29.
    ("Сколько лап у собаки?", 4),
    ("Сколько колёс у велосипеда?", 2),
    ("Сколько колёс у машины?", 4),
    ("Сколько лучей у звезды?", 5),
    ("Сколько ножек у стула?", 4),
    ("Сколько лап у утки?", 2),
    ("Сколько колёс у самоката?", 2),
    ("Сколько ног у муравья?", 6),
    ("Сколько крыльев у птицы?", 2),
    ("Сколько точек у божьей коровки?", 0),
    ("Сколько шариков?", 0),
    ("Сколько хвостов у кошки?", 1),
    ("Сколько свечек на торте?", 0),
    ("Сколько клешней у рака?", 2),
    ("Сколько ножек у табуретки?", 3),
];

/// Вопросы, где число на картинке случайное (номер, от, до).
pub const RANDOM_N: [(usize, u32, u32); 4] = [(FLOWER, 4, 8), (24, 2, 7), (25, 2, 7), (27, 1, 7)];

/// Номер вопроса про цветок (лепестков — случайно 4–8).
pub const FLOWER: usize = 11;

pub const MONTHS: [&str; 12] = [
    "январь", "февраль", "март", "апрель", "май", "июнь", "июль", "август", "сентябрь", "октябрь", "ноябрь", "декабрь",
];

/// Время года: 0 — зима, 1 — весна, 2 — лето, 3 — осень.
pub fn season_of(month: usize) -> usize {
    match month {
        11 | 0 | 1 => 0,
        2..=4 => 1,
        5..=7 => 2,
        _ => 3,
    }
}

pub const SEASON_ADJ: [&str; 4] = ["зимний", "весенний", "летний", "осенний"];

/// Значок времени года: снежинка, тюльпан, солнце, падающий лист.
pub fn draw_season(season: usize, c: Vec2, s: f32, t: f32) {
    match season {
        0 => {
            let col = Color::new(0.75, 0.9, 1.0, 1.0);
            for k in 0..6 {
                let a = k as f32 / 6.0 * std::f32::consts::TAU + t * 0.3;
                let d = vec2(a.cos(), a.sin());
                let e = c + d * s * 0.42;
                draw_line(c.x, c.y, e.x, e.y, s * 0.05, col);
                for (f, l) in [(0.25, 0.12), (0.32, 0.09)] {
                    let p = c + d * s * f;
                    for side in [-1.0, 1.0] {
                        let b = a + side * 0.7;
                        let q = p + vec2(b.cos(), b.sin()) * s * l;
                        draw_line(p.x, p.y, q.x, q.y, s * 0.035, col);
                    }
                }
            }
            draw_circle(c.x, c.y, s * 0.06, WHITE);
        }
        1 => {
            // Тюльпан и травка.
            let g = Color::new(0.3, 0.75, 0.3, 1.0);
            draw_line(c.x, c.y + s * 0.42, c.x, c.y - s * 0.05, s * 0.05, g);
            draw_ellipse(c.x - s * 0.12, c.y + s * 0.22, s * 0.14, s * 0.05, -40.0, g);
            draw_ellipse(c.x + s * 0.13, c.y + s * 0.15, s * 0.14, s * 0.05, 40.0, g);
            let pink = Color::new(1.0, 0.4, 0.6, 1.0);
            draw_ellipse(c.x, c.y - s * 0.17, s * 0.17, s * 0.2, 0.0, pink);
            draw_triangle(c + vec2(-0.17, -0.2) * s, c + vec2(-0.08, -0.2) * s, c + vec2(-0.14, -0.42) * s, pink);
            draw_triangle(c + vec2(-0.06, -0.25) * s, c + vec2(0.06, -0.25) * s, c + vec2(0.0, -0.45) * s, pink);
            draw_triangle(c + vec2(0.08, -0.2) * s, c + vec2(0.17, -0.2) * s, c + vec2(0.14, -0.42) * s, pink);
            draw_rectangle(c.x - s * 0.45, c.y + s * 0.42, s * 0.9, s * 0.05, Color::new(0.4, 0.3, 0.15, 1.0));
        }
        2 => {
            // Солнце с лучами.
            let y = Color::new(1.0, 0.85, 0.15, 1.0);
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU + t * 0.5;
                let (p, q) = (c + vec2(a.cos(), a.sin()) * s * 0.28, c + vec2(a.cos(), a.sin()) * s * 0.45);
                draw_line(p.x, p.y, q.x, q.y, s * 0.05, y);
            }
            draw_circle(c.x, c.y, s * 0.24, y);
            draw_circle(c.x - s * 0.08, c.y - s * 0.04, s * 0.03, Color::new(0.5, 0.3, 0.0, 1.0));
            draw_circle(c.x + s * 0.08, c.y - s * 0.04, s * 0.03, Color::new(0.5, 0.3, 0.0, 1.0));
            draw_line(c.x - s * 0.08, c.y + s * 0.08, c.x + s * 0.08, c.y + s * 0.08, s * 0.025, Color::new(0.5, 0.3, 0.0, 1.0));
        }
        _ => {
            // Падающие листья.
            let cols = [Color::new(0.95, 0.5, 0.1, 1.0), Color::new(0.85, 0.2, 0.1, 1.0), Color::new(0.95, 0.8, 0.2, 1.0)];
            for (k, col) in cols.iter().enumerate() {
                let fall = ((t * 0.3 + k as f32 * 0.33) % 1.0) * s * 0.5;
                let p = c + vec2((k as f32 - 1.0) * s * 0.28 + (t * 2.0 + k as f32).sin() * s * 0.05, -s * 0.25 + fall);
                leaf(p, s * 0.32, (t + k as f32) * 0.8, *col);
            }
        }
    }
}

/// Лист: ромбик со стебельком.
fn leaf(c: Vec2, s: f32, a: f32, col: Color) {
    let d = vec2(a.cos(), a.sin());
    let n = vec2(-d.y, d.x);
    let (tip, back) = (c + d * s * 0.5, c - d * s * 0.5);
    draw_triangle(tip, c + n * s * 0.25, back, col);
    draw_triangle(tip, c - n * s * 0.25, back, col);
    let stem = back - d * s * 0.2;
    draw_line(back.x, back.y, stem.x, stem.y, s * 0.06, Color::new(0.45, 0.25, 0.1, 1.0));
    draw_line(back.x, back.y, tip.x, tip.y, s * 0.03, Color::new(0.5, 0.25, 0.05, 0.8));
}

/// Нога палочкой с коленом.
fn limb(a: Vec2, knee: Vec2, b: Vec2, w: f32, col: Color) {
    draw_line(a.x, a.y, knee.x, knee.y, w, col);
    draw_line(knee.x, knee.y, b.x, b.y, w, col);
}

fn eyes(c: Vec2, r: f32, gap: f32) {
    for k in [-1.0, 1.0] {
        draw_circle(c.x + k * gap, c.y, r, WHITE);
        draw_circle(c.x + k * gap + r * 0.15, c.y + r * 0.1, r * 0.55, BLACK);
    }
}

/// Картинка к вопросу «Сколько?» номер `i` (центр `c`, размер `s`).
/// `n` — число лепестков у цветка.
pub fn draw_count(i: usize, n: u32, c: Vec2, s: f32, t: f32) {
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    match i {
        0 => {
            // Паук: 8 лапок, по 4 с каждой стороны.
            let col = Color::new(0.25, 0.2, 0.3, 1.0);
            let leg = Color::new(0.55, 0.45, 0.65, 1.0);
            for side in [-1.0f32, 1.0] {
                for k in 0..4 {
                    let y = -0.12 + k as f32 * 0.09;
                    let wig = (t * 6.0 + k as f32).sin() * 0.02;
                    limb(p(side * 0.1, y), p(side * 0.3, y - 0.12 + wig), p(side * 0.44, y + 0.12), s * 0.03, leg);
                }
            }
            draw_circle(c.x, c.y + s * 0.08, s * 0.16, col);
            draw_circle(c.x, c.y - s * 0.12, s * 0.11, col);
            eyes(p(0.0, -0.13), s * 0.035, s * 0.045);
        }
        1 => {
            // Жук (божья коровка): 6 лапок.
            let leg = Color::new(0.15, 0.15, 0.15, 1.0);
            for side in [-1.0f32, 1.0] {
                for k in 0..3 {
                    let y = -0.1 + k as f32 * 0.15;
                    limb(p(side * 0.15, y), p(side * 0.3, y - 0.05), p(side * 0.38, y + 0.07), s * 0.03, leg);
                }
            }
            draw_circle(c.x, c.y + s * 0.03, s * 0.24, Color::new(0.9, 0.15, 0.15, 1.0));
            draw_line(c.x, c.y - s * 0.2, c.x, c.y + s * 0.27, s * 0.02, BLACK);
            for (x, y) in [(-0.12, -0.02), (0.12, -0.02), (-0.1, 0.13), (0.1, 0.13)] {
                draw_circle(c.x + x * s, c.y + y * s, s * 0.045, BLACK);
            }
            draw_circle(c.x, c.y - s * 0.24, s * 0.11, BLACK);
            eyes(p(0.0, -0.27), s * 0.025, s * 0.045);
        }
        2 => {
            // Кошка сбоку: 4 лапы, хвост.
            let fur = Color::new(1.0, 0.6, 0.2, 1.0);
            for x in [-0.25, -0.12, 0.12, 0.25] {
                draw_rectangle(c.x + x * s - s * 0.035, c.y + s * 0.05, s * 0.07, s * 0.25, fur);
                draw_circle(c.x + x * s, c.y + s * 0.3, s * 0.045, fur);
            }
            draw_ellipse(c.x, c.y, s * 0.32, s * 0.14, 0.0, fur);
            let tail = (t * 3.0).sin() * 0.05;
            draw_line(c.x - s * 0.3, c.y - s * 0.02, c.x - s * 0.45, c.y - s * (0.25 + tail), s * 0.05, fur);
            let h = p(0.32, -0.15);
            draw_triangle(h + vec2(-0.1, -0.05) * s, h + vec2(-0.02, -0.08) * s, h + vec2(-0.08, -0.2) * s, fur);
            draw_triangle(h + vec2(0.1, -0.05) * s, h + vec2(0.02, -0.08) * s, h + vec2(0.08, -0.2) * s, fur);
            draw_circle(h.x, h.y, s * 0.12, fur);
            eyes(h + vec2(0.0, -0.01) * s, s * 0.028, s * 0.045);
            draw_triangle(h + vec2(-0.015, 0.04) * s, h + vec2(0.015, 0.04) * s, h + vec2(0.0, 0.06) * s, PINK);
        }
        3 => {
            // Курица: 2 лапы, гребешок, клюв.
            let white = Color::new(0.97, 0.97, 0.95, 1.0);
            let orange = Color::new(1.0, 0.6, 0.1, 1.0);
            for x in [-0.06, 0.08] {
                limb(p(x, 0.15), p(x, 0.3), p(x + 0.06, 0.38), s * 0.03, orange);
            }
            draw_ellipse(c.x, c.y + s * 0.03, s * 0.25, s * 0.18, 0.0, white);
            draw_triangle(p(-0.22, -0.05), p(-0.38, -0.2), p(-0.3, 0.05), white);
            draw_circle(c.x + s * 0.2, c.y - s * 0.17, s * 0.11, white);
            for k in 0..3 {
                draw_circle(c.x + s * (0.15 + k as f32 * 0.05), c.y - s * 0.29, s * 0.04, RED);
            }
            draw_triangle(p(0.3, -0.19), p(0.3, -0.13), p(0.4, -0.16), orange);
            draw_circle(c.x + s * 0.23, c.y - s * 0.19, s * 0.022, BLACK);
            draw_ellipse(c.x - s * 0.03, c.y + s * 0.02, s * 0.12, s * 0.07, -15.0, Color::new(0.85, 0.85, 0.82, 1.0));
        }
        4 => {
            // Змея: волнистая, без ног.
            let g = Color::new(0.35, 0.75, 0.3, 1.0);
            let n = 24;
            for k in 0..n {
                let u = k as f32 / (n - 1) as f32;
                let x = -0.42 + u * 0.75;
                let y = (u * 9.0 + t * 3.0).sin() * 0.1 + 0.1;
                draw_circle(c.x + x * s, c.y + y * s, s * (0.04 + 0.03 * u), g);
            }
            let h = p(0.38, 0.1 + (9.0 + t * 3.0).sin() * 0.1);
            draw_ellipse(h.x, h.y, s * 0.1, s * 0.075, 0.0, g);
            eyes(h + vec2(0.02, -0.03) * s, s * 0.022, s * 0.035);
            draw_line(h.x + s * 0.09, h.y + s * 0.02, h.x + s * 0.16, h.y + s * 0.02, s * 0.012, RED);
        }
        5 => {
            // Бабочка: 4 крыла.
            let w1 = Color::new(0.6, 0.4, 1.0, 1.0);
            let w2 = Color::new(1.0, 0.55, 0.85, 1.0);
            let flap = 1.0 - (t * 4.0).sin().abs() * 0.25;
            for side in [-1.0f32, 1.0] {
                draw_ellipse(c.x + side * s * 0.2 * flap, c.y - s * 0.12, s * 0.19 * flap, s * 0.17, side * 20.0, w1);
                draw_ellipse(c.x + side * s * 0.16 * flap, c.y + s * 0.16, s * 0.14 * flap, s * 0.13, -side * 20.0, w2);
                draw_circle(c.x + side * s * 0.22 * flap, c.y - s * 0.13, s * 0.05, Color::new(1.0, 1.0, 1.0, 0.6));
            }
            draw_ellipse(c.x, c.y, s * 0.04, s * 0.25, 0.0, Color::new(0.25, 0.2, 0.2, 1.0));
            draw_line(c.x, c.y - s * 0.22, c.x - s * 0.08, c.y - s * 0.38, s * 0.015, BLACK);
            draw_line(c.x, c.y - s * 0.22, c.x + s * 0.08, c.y - s * 0.38, s * 0.015, BLACK);
        }
        6 => {
            // Осьминог: 8 щупалец.
            let col = Color::new(0.95, 0.4, 0.55, 1.0);
            for k in 0..8 {
                let x0 = -0.21 + k as f32 * 0.06;
                let mut prev = p(x0, 0.05);
                for j in 1..=6 {
                    let v = j as f32 / 6.0;
                    let q = p(x0 + (x0) * v * 0.8 + (t * 3.0 + k as f32 + v * 4.0).sin() * 0.03, 0.05 + v * 0.35);
                    draw_line(prev.x, prev.y, q.x, q.y, s * 0.045 * (1.0 - v * 0.6), col);
                    prev = q;
                }
            }
            draw_ellipse(c.x, c.y - s * 0.1, s * 0.24, s * 0.2, 0.0, col);
            eyes(p(0.0, -0.1), s * 0.05, s * 0.09);
        }
        7 => {
            // Заяц: 2 длинных уха.
            let fur = Color::new(0.85, 0.85, 0.88, 1.0);
            for side in [-1.0f32, 1.0] {
                draw_ellipse(c.x + side * s * 0.1, c.y - s * 0.28, s * 0.06, s * 0.2, side * 10.0, fur);
                draw_ellipse(c.x + side * s * 0.1, c.y - s * 0.28, s * 0.03, s * 0.14, side * 10.0, PINK);
            }
            draw_circle(c.x, c.y + s * 0.05, s * 0.22, fur);
            eyes(p(0.0, 0.0), s * 0.04, s * 0.08);
            draw_circle(c.x, c.y + s * 0.1, s * 0.03, PINK);
            draw_rectangle(c.x - s * 0.04, c.y + s * 0.15, s * 0.035, s * 0.05, WHITE);
            draw_rectangle(c.x + s * 0.005, c.y + s * 0.15, s * 0.035, s * 0.05, WHITE);
        }
        8 => {
            // Верблюд: 2 горба.
            let col = Color::new(0.85, 0.65, 0.35, 1.0);
            for x in [-0.22, -0.12, 0.12, 0.22] {
                draw_rectangle(c.x + x * s - s * 0.025, c.y + s * 0.08, s * 0.05, s * 0.28, col);
            }
            draw_ellipse(c.x, c.y + s * 0.05, s * 0.3, s * 0.1, 0.0, col);
            draw_circle(c.x - s * 0.12, c.y - s * 0.03, s * 0.12, col);
            draw_circle(c.x + s * 0.1, c.y - s * 0.03, s * 0.12, col);
            draw_line(c.x + s * 0.26, c.y + s * 0.03, c.x + s * 0.34, c.y - s * 0.22, s * 0.07, col);
            draw_ellipse(c.x + s * 0.38, c.y - s * 0.24, s * 0.09, s * 0.05, 0.0, col);
            draw_circle(c.x + s * 0.38, c.y - s * 0.26, s * 0.018, BLACK);
        }
        9 => {
            // Корова — та же картинка, что в английском (2 рога).
            super::quiz::draw_item(super::quiz::Item { topic: super::quiz::Topic::Animals, i: 6 }, c, s, t);
        }
        10 => {
            // Клевер: 3 листика-сердечка.
            let g = Color::new(0.25, 0.7, 0.3, 1.0);
            draw_line(c.x, c.y + s * 0.05, c.x + s * 0.05, c.y + s * 0.42, s * 0.04, g);
            for k in 0..3 {
                let a = -std::f32::consts::FRAC_PI_2 + (k as f32 - 1.0) * 2.1;
                let d = vec2(a.cos(), a.sin());
                let m = c + d * s * 0.17;
                let n = vec2(-d.y, d.x);
                draw_circle(m.x + n.x * s * 0.06, m.y + n.y * s * 0.06, s * 0.1, g);
                draw_circle(m.x - n.x * s * 0.06, m.y - n.y * s * 0.06, s * 0.1, g);
                draw_triangle(c, m + n * s * 0.15, m - n * s * 0.15, g);
            }
        }
        11 => {
            // Цветок: n лепестков (посчитать).
            let n = n.max(3);
            draw_line(c.x, c.y + s * 0.05, c.x, c.y + s * 0.45, s * 0.04, Color::new(0.3, 0.7, 0.3, 1.0));
            for k in 0..n {
                let a = k as f32 / n as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                draw_ellipse(c.x + a.cos() * s * 0.2, c.y + a.sin() * s * 0.2, s * 0.13, s * 0.07, a.to_degrees(), WHITE);
            }
            draw_circle(c.x, c.y, s * 0.1, Color::new(1.0, 0.8, 0.15, 1.0));
        }
        12 => {
            // Ладошка: 5 пальцев.
            let skin = Color::new(0.98, 0.78, 0.6, 1.0);
            draw_rectangle(c.x - s * 0.17, c.y - s * 0.05, s * 0.34, s * 0.35, skin);
            draw_circle(c.x, c.y + s * 0.28, s * 0.17, skin);
            for (k, len) in [0.22f32, 0.28, 0.25, 0.2].iter().enumerate() {
                let x = c.x - s * 0.13 + k as f32 * s * 0.087;
                draw_rectangle(x - s * 0.035, c.y - s * (0.05 + len), s * 0.07, s * len, skin);
                draw_circle(x, c.y - s * (0.05 + len), s * 0.035, skin);
            }
            draw_line(c.x - s * 0.16, c.y + s * 0.1, c.x - s * 0.36, c.y - s * 0.08, s * 0.075, skin);
            draw_circle(c.x - s * 0.36, c.y - s * 0.08, s * 0.037, skin);
        }
        14 => {
            // Одногорбый верблюд (дромадер): посветлее, один высокий горб.
            let col = Color::new(0.92, 0.75, 0.48, 1.0);
            for x in [-0.22, -0.12, 0.12, 0.22] {
                draw_rectangle(c.x + x * s - s * 0.025, c.y + s * 0.08, s * 0.05, s * 0.28, col);
            }
            draw_ellipse(c.x, c.y + s * 0.05, s * 0.3, s * 0.1, 0.0, col);
            draw_circle(c.x - s * 0.01, c.y - s * 0.04, s * 0.15, col);
            draw_line(c.x + s * 0.26, c.y + s * 0.03, c.x + s * 0.34, c.y - s * 0.22, s * 0.07, col);
            draw_ellipse(c.x + s * 0.38, c.y - s * 0.24, s * 0.09, s * 0.05, 0.0, col);
            draw_circle(c.x + s * 0.38, c.y - s * 0.26, s * 0.018, BLACK);
            draw_line(c.x - s * 0.3, c.y + s * 0.03, c.x - s * 0.36, c.y + s * 0.2, s * 0.025, col);
        }
        15 => {
            // Собака сбоку: 4 лапы.
            let fur = Color::new(0.75, 0.55, 0.3, 1.0);
            for x in [-0.22f32, -0.12, 0.12, 0.22] {
                draw_rectangle(c.x + x * s - s * 0.025, c.y + s * 0.08, s * 0.05, s * 0.25, fur);
            }
            draw_ellipse(c.x, c.y + s * 0.05, s * 0.3, s * 0.12, 0.0, fur);
            draw_circle(c.x + s * 0.3, c.y - s * 0.1, s * 0.12, fur);
            draw_ellipse(c.x + s * 0.24, c.y - s * 0.12, s * 0.05, s * 0.1, 20.0, Color::new(0.5, 0.35, 0.2, 1.0));
            draw_circle(c.x + s * 0.42, c.y - s * 0.08, s * 0.03, BLACK);
            eyes(p(0.32, -0.14), s * 0.025, s * 0.04);
            draw_line(c.x - s * 0.28, c.y, c.x - s * 0.4, c.y - s * 0.15 + (t * 8.0).sin() * s * 0.03, s * 0.04, fur);
        }
        16 | 21 => {
            // Велосипед (16) или самокат (21): 2 колеса.
            let w = Color::new(0.2, 0.2, 0.22, 1.0);
            let frame = if i == 16 { Color::new(0.9, 0.2, 0.2, 1.0) } else { Color::new(0.2, 0.6, 0.95, 1.0) };
            for x in [-0.25f32, 0.25] {
                draw_circle_lines(c.x + x * s, c.y + s * 0.15, s * 0.15, s * 0.03, w);
                draw_circle(c.x + x * s, c.y + s * 0.15, s * 0.02, w);
            }
            if i == 16 {
                draw_line(c.x - s * 0.25, c.y + s * 0.15, c.x, c.y - s * 0.05, s * 0.03, frame);
                draw_line(c.x, c.y - s * 0.05, c.x + s * 0.25, c.y + s * 0.15, s * 0.03, frame);
                draw_line(c.x, c.y - s * 0.05, c.x + s * 0.2, c.y - s * 0.12, s * 0.03, frame);
                draw_line(c.x + s * 0.2, c.y - s * 0.12, c.x + s * 0.25, c.y + s * 0.15, s * 0.03, frame);
                draw_rectangle(c.x - s * 0.07, c.y - s * 0.1, s * 0.12, s * 0.04, BLACK);
            } else {
                draw_rectangle(c.x - s * 0.27, c.y + s * 0.06, s * 0.5, s * 0.05, frame);
                draw_line(c.x + s * 0.22, c.y + s * 0.08, c.x + s * 0.18, c.y - s * 0.3, s * 0.03, frame);
                draw_line(c.x + s * 0.1, c.y - s * 0.3, c.x + s * 0.26, c.y - s * 0.3, s * 0.03, frame);
            }
        }
        17 => {
            // Машина сверху: 4 колеса.
            for (x, y) in [(-0.2f32, -0.22f32), (0.2, -0.22), (-0.2, 0.22), (0.2, 0.22)] {
                draw_rectangle(c.x + x * s - s * 0.05, c.y + y * s - s * 0.08, s * 0.1, s * 0.16, Color::new(0.15, 0.15, 0.15, 1.0));
            }
            draw_rectangle(c.x - s * 0.15, c.y - s * 0.35, s * 0.3, s * 0.7, Color::new(0.2, 0.5, 0.95, 1.0));
            draw_rectangle(c.x - s * 0.12, c.y - s * 0.2, s * 0.24, s * 0.1, Color::new(0.6, 0.85, 1.0, 1.0));
            draw_rectangle(c.x - s * 0.12, c.y + s * 0.12, s * 0.24, s * 0.08, Color::new(0.6, 0.85, 1.0, 1.0));
        }
        18 => {
            // Звезда: 5 лучей.
            let gold = Color::new(1.0, 0.82, 0.2, 1.0);
            for k in 0..5 {
                let a = -std::f32::consts::FRAC_PI_2 + k as f32 / 5.0 * std::f32::consts::TAU;
                let tip = c + Vec2::from_angle(a) * s * 0.38;
                draw_triangle(tip, c + Vec2::from_angle(a - 0.63) * s * 0.15, c + Vec2::from_angle(a + 0.63) * s * 0.15, gold);
            }
            draw_circle(c.x, c.y, s * 0.15, gold);
        }
        19 | 29 => {
            // Стул (19, 4 ножки) или табуретка (29, 3 ножки) — немного сверху.
            let wood = Color::new(0.65, 0.42, 0.22, 1.0);
            let dark = Color::new(0.5, 0.3, 0.15, 1.0);
            let legs: &[(f32, f32)] = if i == 19 { &[(-0.24, 0.0), (0.24, 0.0), (-0.08, -0.06), (0.08, -0.06)] } else { &[(-0.2, 0.0), (0.2, 0.0), (0.0, -0.08)] };
            for (x, y) in legs {
                draw_line(c.x + x * s, c.y + y * s, c.x + x * s, c.y + (y + 0.35) * s, s * 0.04, dark);
            }
            draw_ellipse(c.x, c.y - s * 0.04, s * 0.26, s * 0.08, 0.0, wood);
            if i == 19 {
                draw_rectangle(c.x - s * 0.2, c.y - s * 0.42, s * 0.4, s * 0.06, wood);
                for x in [-0.18f32, 0.14] {
                    draw_rectangle(c.x + x * s, c.y - s * 0.42, s * 0.04, s * 0.36, wood);
                }
            }
        }
        20 => {
            // Утка сбоку: 2 лапы.
            let y = Color::new(1.0, 0.85, 0.2, 1.0);
            let o = Color::new(1.0, 0.55, 0.1, 1.0);
            for x in [-0.06f32, 0.06] {
                draw_line(c.x + x * s, c.y + s * 0.12, c.x + x * s, c.y + s * 0.3, s * 0.03, o);
                draw_triangle(p(x - 0.06, 0.32), p(x + 0.08, 0.32), p(x, 0.28), o);
            }
            draw_ellipse(c.x, c.y + s * 0.03, s * 0.25, s * 0.14, 0.0, y);
            draw_circle(c.x + s * 0.2, c.y - s * 0.15, s * 0.11, y);
            draw_triangle(p(0.29, -0.15), p(0.42, -0.12), p(0.29, -0.1), o);
            eyes(p(0.22, -0.18), s * 0.02, s * 0.0);
        }
        22 => {
            // Муравей сверху: 6 ног.
            let col = Color::new(0.35, 0.18, 0.12, 1.0);
            for side in [-1.0f32, 1.0] {
                for k in 0..3 {
                    let y = -0.06 + k as f32 * 0.08;
                    limb(p(side * 0.04, y), p(side * 0.18, y - 0.06), p(side * 0.3, y + 0.06), s * 0.025, col);
                }
            }
            draw_circle(c.x, c.y - s * 0.2, s * 0.08, col);
            draw_circle(c.x, c.y, s * 0.07, col);
            draw_ellipse(c.x, c.y + s * 0.2, s * 0.1, s * 0.13, 0.0, col);
            draw_line(c.x - s * 0.03, c.y - s * 0.27, c.x - s * 0.1, c.y - s * 0.38, s * 0.015, col);
            draw_line(c.x + s * 0.03, c.y - s * 0.27, c.x + s * 0.1, c.y - s * 0.38, s * 0.015, col);
        }
        23 => {
            // Птица в полёте спереди: 2 крыла.
            let col = Color::new(0.3, 0.55, 0.95, 1.0);
            let flap = (t * 6.0).sin() * 0.06;
            for k in [-1.0f32, 1.0] {
                draw_triangle(p(k * 0.05, -0.02), p(k * 0.42, -0.18 + flap), p(k * 0.38, 0.06), col);
            }
            draw_ellipse(c.x, c.y, s * 0.08, s * 0.14, 0.0, col);
            draw_circle(c.x, c.y - s * 0.15, s * 0.07, col);
            draw_triangle(p(-0.025, -0.12), p(0.025, -0.12), p(0.0, -0.06), Color::new(1.0, 0.6, 0.1, 1.0));
        }
        24 => {
            // Божья коровка: n точек.
            draw_circle(c.x, c.y - s * 0.26, s * 0.1, BLACK);
            draw_circle(c.x, c.y, s * 0.28, Color::new(0.9, 0.15, 0.1, 1.0));
            draw_line(c.x, c.y - s * 0.28, c.x, c.y + s * 0.28, s * 0.02, BLACK);
            let spots = [(-0.12, -0.12), (0.12, -0.12), (-0.15, 0.03), (0.15, 0.03), (-0.1, 0.17), (0.1, 0.17), (0.0, 0.08)];
            for (x, y) in spots.iter().take(n as usize) {
                draw_circle(c.x + x * s, c.y + y * s, s * 0.045, BLACK);
            }
        }
        25 => {
            // Связка шариков: n штук.
            let cols = [Color::new(0.95, 0.25, 0.3, 1.0), Color::new(0.3, 0.6, 1.0, 1.0), Color::new(1.0, 0.8, 0.2, 1.0), Color::new(0.4, 0.85, 0.4, 1.0)];
            let hand = p(0.0, 0.42);
            for k in 0..n {
                let a = -std::f32::consts::FRAC_PI_2 + (k as f32 - (n as f32 - 1.0) / 2.0) * 0.32;
                let b = hand + Vec2::from_angle(a) * s * 0.6;
                draw_line(hand.x, hand.y, b.x, b.y + s * 0.1, 1.5, Color::new(0.8, 0.8, 0.8, 1.0));
                draw_ellipse(b.x, b.y, s * 0.08, s * 0.1, 0.0, cols[k as usize % cols.len()]);
            }
        }
        26 => {
            // Кошка сзади: хвост — 1.
            let fur = Color::new(0.55, 0.55, 0.6, 1.0);
            draw_ellipse(c.x, c.y + s * 0.12, s * 0.2, s * 0.2, 0.0, fur);
            draw_circle(c.x, c.y - s * 0.17, s * 0.13, fur);
            draw_triangle(p(-0.12, -0.22), p(-0.04, -0.26), p(-0.12, -0.34), fur);
            draw_triangle(p(0.12, -0.22), p(0.04, -0.26), p(0.12, -0.34), fur);
            let sway = (t * 2.0).sin() * 0.05;
            let mut prev = p(0.15, 0.25);
            for k in 1..=6 {
                let u = k as f32 / 6.0;
                let q = p(0.15 + u * 0.15 + sway * u, 0.25 - u * 0.35);
                draw_line(prev.x, prev.y, q.x, q.y, s * 0.05, fur);
                prev = q;
            }
        }
        27 => {
            // Торт: n свечек.
            draw_rectangle(c.x - s * 0.3, c.y, s * 0.6, s * 0.28, Color::new(0.95, 0.75, 0.8, 1.0));
            draw_rectangle(c.x - s * 0.3, c.y, s * 0.6, s * 0.06, Color::new(1.0, 1.0, 1.0, 1.0));
            for k in 0..n {
                let x = c.x - s * 0.24 + (k as f32 + 0.5) * s * 0.48 / n as f32;
                draw_rectangle(x - s * 0.015, c.y - s * 0.16, s * 0.03, s * 0.16, Color::new(0.4, 0.7, 1.0, 1.0));
                draw_circle(x, c.y - s * 0.19 + (t * 9.0 + k as f32).sin() * s * 0.005, s * 0.025, Color::new(1.0, 0.7, 0.1, 1.0));
            }
        }
        28 => {
            // Рак: 2 клешни.
            let red = Color::new(0.85, 0.25, 0.15, 1.0);
            draw_ellipse(c.x, c.y + s * 0.1, s * 0.12, s * 0.25, 0.0, red);
            for k in [-1.0f32, 1.0] {
                draw_line(c.x + k * s * 0.08, c.y - s * 0.08, c.x + k * s * 0.2, c.y - s * 0.22, s * 0.04, red);
                draw_triangle(p(k * 0.16, -0.22), p(k * 0.3, -0.24), p(k * 0.22, -0.4), red);
                draw_triangle(p(k * 0.2, -0.22), p(k * 0.3, -0.24), p(k * 0.3, -0.36), Color::new(0.7, 0.18, 0.1, 1.0));
                for j in 0..3 {
                    let y = 0.02 + j as f32 * 0.08;
                    draw_line(c.x + k * s * 0.1, c.y + y * s, c.x + k * s * 0.22, c.y + (y + 0.05) * s, s * 0.015, red);
                }
            }
            eyes(p(0.0, -0.12), s * 0.02, s * 0.05);
        }
        _ => {
            // Рыбка — как в английском (без ног).
            super::quiz::draw_item(super::quiz::Item { topic: super::quiz::Topic::Animals, i: 2 }, c, s, t);
        }
    }
}
