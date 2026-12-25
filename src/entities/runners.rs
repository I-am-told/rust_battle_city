//! Бегущий герой из бонуса «Бегун»: пробегает по полю слева направо,
//! прыгает через препятствия и разбивает часть кирпичей. Кто бежит —
//! выбирается в меню (RUNNER), по умолчанию случайно. Новых героев
//! добавлять так: вариант в `RunnerKind`, строчка в `ALL`/`label` и
//! функция рисования.

use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RunnerKind {
    /// Маленький человечек: футболка, шорты, кеды, вихор.
    Kid,
    /// Робот на пружине.
    SpringBot,
    /// Кенгуру-боксёр.
    Kangaroo,
    /// Кот в плаще.
    CapeCat,
    /// Маленький космонавт в скафандре.
    Astronaut,
}

impl RunnerKind {
    pub const ALL: [RunnerKind; 5] =
        [RunnerKind::Kid, RunnerKind::SpringBot, RunnerKind::Kangaroo, RunnerKind::CapeCat, RunnerKind::Astronaut];

    pub fn label(self) -> &'static str {
        match self {
            RunnerKind::Kid => "KID",
            RunnerKind::SpringBot => "SPRING BOT",
            RunnerKind::Kangaroo => "KANGAROO",
            RunnerKind::CapeCat => "CAPE CAT",
            RunnerKind::Astronaut => "ASTRONAUT",
        }
    }
}

/// Что сейчас делает герой (для рисунка).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RunPose {
    Run,
    /// В прыжке.
    Jump,
    /// Только что разбил кирпич (удар).
    Smash,
}

/// Нарисовать героя: `c` — центр, `s` — размер (примерно два тайла),
/// `t` — время для анимации. Бежит всегда вправо.
pub fn draw_runner(kind: RunnerKind, c: Vec2, s: f32, t: f32, pose: RunPose) {
    let ph = (t * 16.0).sin();
    match kind {
        RunnerKind::Kid => kid(c, s, t, ph, pose),
        RunnerKind::SpringBot => spring_bot(c, s, t, ph, pose),
        RunnerKind::Kangaroo => kangaroo(c, s, t, ph, pose),
        RunnerKind::CapeCat => cape_cat(c, s, t, ph, pose),
        RunnerKind::Astronaut => astronaut(c, s, t, ph, pose),
    }
}

/// Пара ног-палочек с ботинками: бег (ножницы) или поджатые в прыжке.
fn legs(hip: Vec2, s: f32, ph: f32, pose: RunPose, col: Color, shoe: Color, len: f32) {
    for k in [-1.0f32, 1.0] {
        let foot = match pose {
            RunPose::Run => hip + vec2(k * ph * s * 0.16, s * len),
            _ => hip + vec2(k * s * 0.09 - s * 0.04, s * len * 0.6),
        };
        draw_line(hip.x, hip.y, foot.x, foot.y, s * 0.07, col);
        draw_ellipse(foot.x + s * 0.03, foot.y, s * 0.07, s * 0.04, 0.0, shoe);
    }
}

/// Рука: от плеча вперёд кулаком при ударе, иначе машет.
fn arm(shoulder: Vec2, s: f32, ph: f32, pose: RunPose, col: Color, fist: Color) {
    let hand = match pose {
        RunPose::Smash => shoulder + vec2(s * 0.28, -s * 0.08),
        RunPose::Jump => shoulder + vec2(s * 0.12, -s * 0.22),
        RunPose::Run => shoulder + vec2(ph * s * 0.14, s * 0.14),
    };
    draw_line(shoulder.x, shoulder.y, hand.x, hand.y, s * 0.06, col);
    draw_circle(hand.x, hand.y, s * 0.05, fist);
}

/// Маленький человечек: зелёная футболка, синие шорты, рыжий вихор и
/// развевающийся шарф. Ни кепки, ни усов, ни комбинезона.
fn kid(c: Vec2, s: f32, t: f32, ph: f32, pose: RunPose) {
    let skin = Color::new(0.98, 0.8, 0.65, 1.0);
    let shirt = Color::new(0.2, 0.75, 0.35, 1.0);
    let shorts = Color::new(0.2, 0.35, 0.75, 1.0);
    let hair = Color::new(0.85, 0.45, 0.1, 1.0);
    let scarf = Color::new(0.95, 0.25, 0.3, 1.0);
    legs(c + vec2(0.0, s * 0.12), s, ph, pose, skin, WHITE, 0.26);
    draw_rectangle(c.x - s * 0.1, c.y + s * 0.06, s * 0.2, s * 0.1, shorts);
    draw_rectangle(c.x - s * 0.11, c.y - s * 0.14, s * 0.22, s * 0.22, shirt);
    // Шарф развевается назад.
    let wave = (t * 20.0).sin() * s * 0.04;
    draw_triangle(c + vec2(-s * 0.04, -s * 0.15), c + vec2(-s * 0.34, -s * 0.2 + wave), c + vec2(-s * 0.3, -s * 0.08 - wave), scarf);
    draw_rectangle(c.x - s * 0.1, c.y - s * 0.17, s * 0.2, s * 0.05, scarf);
    arm(c + vec2(s * 0.04, -s * 0.1), s, -ph, pose, skin, skin);
    // Голова, глаз, улыбка, вихор.
    let h = c + vec2(s * 0.03, -s * 0.3);
    draw_circle(h.x, h.y, s * 0.13, skin);
    draw_circle(h.x + s * 0.06, h.y - s * 0.02, s * 0.022, BLACK);
    draw_line(h.x + s * 0.03, h.y + s * 0.06, h.x + s * 0.09, h.y + s * 0.04, s * 0.02, Color::new(0.6, 0.2, 0.2, 1.0));
    draw_triangle(h + vec2(-s * 0.13, -s * 0.03), h + vec2(s * 0.1, -s * 0.11), h + vec2(-s * 0.08, -s * 0.2), hair);
    draw_triangle(h + vec2(-s * 0.02, -s * 0.12), h + vec2(s * 0.12, -s * 0.06), h + vec2(s * 0.06, -s * 0.2), hair);
}

/// Робот на пружине: коробка-голова с глазом-экраном, вместо ног —
/// пружина, которая сжимается и разжимается.
fn spring_bot(c: Vec2, s: f32, t: f32, _ph: f32, pose: RunPose) {
    let metal = Color::new(0.55, 0.7, 0.9, 1.0);
    let dark = Color::new(0.25, 0.3, 0.4, 1.0);
    let squash = match pose {
        RunPose::Run => ((t * 16.0).sin() * 0.5 + 0.5) * 0.12,
        _ => 0.0,
    };
    let top = c.y - s * 0.05 + squash * s;
    let bottom = c.y + s * 0.4;
    // Пружина — зигзаг.
    let n = 6;
    let mut prev = vec2(c.x, top);
    for i in 1..=n {
        let y = top + (bottom - top) * i as f32 / n as f32;
        let x = c.x + if i % 2 == 0 { -s * 0.1 } else { s * 0.1 };
        let p = if i == n { vec2(c.x, y) } else { vec2(x, y) };
        draw_line(prev.x, prev.y, p.x, p.y, s * 0.04, Color::new(0.85, 0.85, 0.3, 1.0));
        prev = p;
    }
    draw_rectangle(c.x - s * 0.12, bottom - s * 0.02, s * 0.24, s * 0.05, dark);
    // Корпус-голова.
    let b = vec2(c.x, top - s * 0.18);
    draw_rectangle(b.x - s * 0.2, b.y - s * 0.17, s * 0.4, s * 0.34, metal);
    draw_rectangle_lines(b.x - s * 0.2, b.y - s * 0.17, s * 0.4, s * 0.34, s * 0.03, dark);
    draw_rectangle(b.x - s * 0.02, b.y - s * 0.09, s * 0.19, s * 0.12, Color::new(0.1, 0.15, 0.25, 1.0));
    let blink: f32 = if ((t * 3.0) as i32) % 4 == 0 { 0.5 } else { 1.0 };
    draw_circle(b.x + s * 0.08, b.y - s * 0.03, s * 0.04 * blink, Color::new(1.0, 0.5, 0.1, 1.0));
    // Антенна-пропеллер.
    draw_line(b.x, b.y - s * 0.17, b.x, b.y - s * 0.28, s * 0.03, dark);
    let w = (t * 30.0).sin() * s * 0.1;
    draw_line(b.x - w, b.y - s * 0.28, b.x + w, b.y - s * 0.28, s * 0.04, Color::new(1.0, 0.4, 0.4, 1.0));
    // Рука-манипулятор.
    arm(b + vec2(s * 0.2, s * 0.06), s, 0.0, pose, dark, metal);
}

/// Кенгуру-боксёр: прыгает на мощных лапах, красные перчатки.
fn kangaroo(c: Vec2, s: f32, t: f32, _ph: f32, pose: RunPose) {
    let fur = Color::new(0.8, 0.55, 0.3, 1.0);
    let light = Color::new(0.95, 0.8, 0.6, 1.0);
    let glove = Color::new(0.9, 0.1, 0.12, 1.0);
    // Хвост.
    draw_triangle(c + vec2(-s * 0.08, s * 0.1), c + vec2(-s * 0.08, s * 0.24), c + vec2(-s * 0.42, s * 0.34), fur);
    // Лапы: при беге поджимаются и выпрямляются (кенгуру скачет).
    let hop = if pose == RunPose::Run { (t * 16.0).sin().abs() } else { 0.4 };
    let foot = c + vec2(s * 0.08, s * (0.3 + 0.1 * hop));
    draw_line(c.x, c.y + s * 0.15, foot.x - s * 0.05, foot.y - s * 0.05, s * 0.1, fur);
    draw_ellipse(foot.x + s * 0.05, foot.y, s * 0.14, s * 0.04, 0.0, fur);
    // Тело и животик.
    draw_ellipse(c.x, c.y, s * 0.15, s * 0.22, -15.0, fur);
    draw_ellipse(c.x + s * 0.05, c.y + s * 0.03, s * 0.08, s * 0.14, -15.0, light);
    // Голова, уши, нос, глаз.
    let h = c + vec2(s * 0.1, -s * 0.28);
    draw_ellipse(h.x - s * 0.04, h.y - s * 0.14, s * 0.035, s * 0.09, -10.0, fur);
    draw_ellipse(h.x + s * 0.02, h.y - s * 0.15, s * 0.035, s * 0.09, 10.0, fur);
    draw_circle(h.x, h.y, s * 0.1, fur);
    draw_ellipse(h.x + s * 0.1, h.y + s * 0.03, s * 0.08, s * 0.05, 0.0, fur);
    draw_circle(h.x + s * 0.17, h.y + s * 0.02, s * 0.025, BLACK);
    draw_circle(h.x + s * 0.04, h.y - s * 0.03, s * 0.022, BLACK);
    // Боксёрские перчатки: при ударе одна вылетает вперёд.
    let jab = if pose == RunPose::Smash { s * 0.2 } else { 0.0 };
    draw_circle(c.x + s * 0.18 + jab, c.y - s * 0.08, s * 0.08, glove);
    draw_circle(c.x + s * 0.12, c.y + s * 0.02, s * 0.075, Color::new(0.75, 0.05, 0.08, 1.0));
}

/// Кот в плаще: бежит на задних лапах, красный плащ развевается.
fn cape_cat(c: Vec2, s: f32, t: f32, ph: f32, pose: RunPose) {
    let fur = Color::new(0.95, 0.6, 0.2, 1.0);
    let stripe = Color::new(0.75, 0.4, 0.1, 1.0);
    let cape = Color::new(0.85, 0.15, 0.25, 1.0);
    // Плащ — волнуется за спиной.
    let w1 = (t * 18.0).sin() * s * 0.06;
    let w2 = (t * 18.0 + 1.5).sin() * s * 0.06;
    draw_triangle(c + vec2(-s * 0.02, -s * 0.18), c + vec2(-s * 0.45, -s * 0.05 + w1), c + vec2(-s * 0.32, s * 0.2 + w2), cape);
    // Хвост.
    let tail = c + vec2(-s * 0.3, s * 0.2 + (t * 10.0).sin() * s * 0.04);
    draw_line(c.x - s * 0.08, c.y + s * 0.12, tail.x, tail.y, s * 0.06, stripe);
    draw_circle(tail.x, tail.y, s * 0.03, stripe);
    legs(c + vec2(0.0, s * 0.12), s, ph, pose, fur, fur, 0.24);
    draw_ellipse(c.x, c.y, s * 0.13, s * 0.18, 0.0, fur);
    draw_line(c.x - s * 0.1, c.y - s * 0.02, c.x + s * 0.08, c.y - s * 0.04, s * 0.03, stripe);
    draw_line(c.x - s * 0.1, c.y + s * 0.06, c.x + s * 0.09, c.y + s * 0.05, s * 0.03, stripe);
    arm(c + vec2(s * 0.05, -s * 0.08), s, -ph, pose, fur, WHITE);
    // Голова: уши-треугольники, глаза, нос, усы-вибриссы.
    let h = c + vec2(s * 0.03, -s * 0.28);
    draw_triangle(h + vec2(-s * 0.12, -s * 0.04), h + vec2(-s * 0.04, -s * 0.11), h + vec2(-s * 0.11, -s * 0.2), fur);
    draw_triangle(h + vec2(s * 0.12, -s * 0.04), h + vec2(s * 0.04, -s * 0.11), h + vec2(s * 0.11, -s * 0.2), fur);
    draw_circle(h.x, h.y, s * 0.13, fur);
    draw_circle(h.x + s * 0.02, h.y - s * 0.02, s * 0.025, Color::new(0.2, 0.7, 0.2, 1.0));
    draw_circle(h.x + s * 0.08, h.y - s * 0.02, s * 0.025, Color::new(0.2, 0.7, 0.2, 1.0));
    draw_circle(h.x + s * 0.06, h.y + s * 0.04, s * 0.018, PINK);
    for dy in [0.03, 0.06] {
        draw_line(h.x + s * 0.08, h.y + s * dy, h.x + s * 0.2, h.y + s * (dy - 0.02), s * 0.01, WHITE);
    }
}

/// Маленький космонавт: белый скафандр, круглый шлем с голубым стеклом,
/// ранец; прыгает плавно, как на Луне.
fn astronaut(c: Vec2, s: f32, t: f32, ph: f32, pose: RunPose) {
    let suit = Color::new(0.95, 0.95, 0.97, 1.0);
    let shade = Color::new(0.7, 0.72, 0.78, 1.0);
    let visor = Color::new(0.35, 0.65, 0.95, 1.0);
    // Ранец за спиной, с огоньком.
    draw_rectangle(c.x - s * 0.22, c.y - s * 0.16, s * 0.1, s * 0.26, shade);
    let flame = if pose == RunPose::Jump { s * (0.1 + (t * 40.0).sin().abs() * 0.06) } else { 0.0 };
    if flame > 0.0 {
        draw_triangle(c + vec2(-s * 0.21, s * 0.1), c + vec2(-s * 0.13, s * 0.1), c + vec2(-s * 0.17, s * 0.1 + flame), ORANGE);
    }
    legs(c + vec2(0.0, s * 0.12), s, ph * 0.7, pose, suit, shade, 0.24);
    draw_rectangle(c.x - s * 0.12, c.y - s * 0.16, s * 0.24, s * 0.3, suit);
    draw_rectangle(c.x - s * 0.06, c.y - s * 0.08, s * 0.12, s * 0.07, Color::new(0.9, 0.3, 0.3, 1.0));
    draw_circle(c.x + s * 0.03, c.y - s * 0.045, s * 0.015, Color::new(0.3, 0.9, 0.3, 1.0));
    arm(c + vec2(s * 0.06, -s * 0.1), s, -ph * 0.7, pose, suit, shade);
    // Шлем со стеклом и бликом.
    let h = c + vec2(s * 0.02, -s * 0.3);
    draw_circle(h.x, h.y, s * 0.16, suit);
    draw_circle_lines(h.x, h.y, s * 0.16, s * 0.02, shade);
    draw_ellipse(h.x + s * 0.04, h.y, s * 0.1, s * 0.08, 0.0, visor);
    draw_circle(h.x + s * 0.08, h.y - s * 0.03, s * 0.025, WHITE);
}
