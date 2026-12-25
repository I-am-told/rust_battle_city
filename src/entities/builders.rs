//! Строители из бонуса «Стройка»: приходят с края поля, несут кирпичи и
//! достраивают кирпичные блоки — чтобы бегущему герою (следующий бонус)
//! было что разбивать. Кто строит — выбирается в меню (BUILDERS), по
//! умолчанию случайно. Новых строителей добавлять так: вариант в
//! `BuilderKind`, строчка в `ALL`/`label` и функция рисования.

use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuilderKind {
    /// Гномы в касках.
    Gnome,
    /// Муравьи.
    Ant,
    /// Бобры.
    Beaver,
    /// Роботы-помощники.
    Robot,
}

impl BuilderKind {
    pub const ALL: [BuilderKind; 4] = [BuilderKind::Gnome, BuilderKind::Ant, BuilderKind::Beaver, BuilderKind::Robot];

    pub fn label(self) -> &'static str {
        match self {
            BuilderKind::Gnome => "GNOMES",
            BuilderKind::Ant => "ANTS",
            BuilderKind::Beaver => "BEAVERS",
            BuilderKind::Robot => "ROBOTS",
        }
    }
}

/// Что сейчас делает строитель (для рисунка).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    /// Идёт с кирпичом.
    Carry,
    /// Стучит молотком / утрамбовывает.
    Hammer,
    /// Идёт обратно налегке.
    Walk,
}

/// Нарисовать строителя: `c` — центр, `s` — размер (примерно тайл с
/// половиной), `t` — время для анимации, `left` — смотрит влево.
pub fn draw_builder(kind: BuilderKind, c: Vec2, s: f32, t: f32, pose: Pose, left: bool) {
    let dir = if left { -1.0 } else { 1.0 };
    // Покачивание при ходьбе / замах при стуке.
    let step = (t * 14.0).sin();
    let bob = if pose == Pose::Hammer { 0.0 } else { step.abs() * s * 0.05 };
    let c = c - vec2(0.0, bob);
    match kind {
        BuilderKind::Gnome => gnome(c, s, t, step, pose, dir),
        BuilderKind::Ant => ant(c, s, t, step, pose, dir),
        BuilderKind::Beaver => beaver(c, s, t, step, pose, dir),
        BuilderKind::Robot => robot(c, s, t, step, pose, dir),
    }
}

/// Кирпичик в руках/на спине.
fn brick(c: Vec2, s: f32) {
    let w = s * 0.42;
    let h = s * 0.22;
    draw_rectangle(c.x - w / 2.0, c.y - h / 2.0, w, h, Color::new(0.75, 0.33, 0.12, 1.0));
    draw_line(c.x - w / 2.0, c.y, c.x + w / 2.0, c.y, s * 0.02, Color::new(0.95, 0.75, 0.55, 1.0));
    draw_line(c.x, c.y - h / 2.0, c.x, c.y, s * 0.02, Color::new(0.95, 0.75, 0.55, 1.0));
}

/// Молоток: рукоять от `hand` под углом `a`.
fn hammer(hand: Vec2, s: f32, a: f32) {
    let tip = hand + vec2(a.cos(), a.sin()) * s * 0.3;
    draw_line(hand.x, hand.y, tip.x, tip.y, s * 0.05, Color::new(0.6, 0.4, 0.2, 1.0));
    let side = vec2(-a.sin(), a.cos()) * s * 0.09;
    draw_line(tip.x - side.x, tip.y - side.y, tip.x + side.x, tip.y + side.y, s * 0.09, Color::new(0.55, 0.55, 0.6, 1.0));
}

fn hammer_angle(t: f32, dir: f32) -> f32 {
    // Замах вверх-вниз, ~4 удара в секунду.
    let swing = (t * 25.0).sin() * 0.8;
    if dir > 0.0 { -0.6 + swing } else { std::f32::consts::PI + 0.6 - swing }
}

/// Гном в каске: борода, оранжевый жилет, жёлтая каска.
fn gnome(c: Vec2, s: f32, t: f32, step: f32, pose: Pose, dir: f32) {
    let skin = Color::new(0.98, 0.8, 0.65, 1.0);
    let vest = Color::new(1.0, 0.5, 0.1, 1.0);
    let pants = Color::new(0.25, 0.35, 0.65, 1.0);
    let beard = Color::new(0.95, 0.95, 0.92, 1.0);
    let hat = Color::new(1.0, 0.85, 0.1, 1.0);
    // Ножки.
    for k in [-1.0, 1.0] {
        let lx = c.x + k * s * 0.1 + if pose == Pose::Hammer { 0.0 } else { k * step * s * 0.06 };
        draw_rectangle(lx - s * 0.05, c.y + s * 0.2, s * 0.1, s * 0.22, pants);
        draw_rectangle(lx - s * 0.06, c.y + s * 0.4, s * 0.14, s * 0.06, Color::new(0.3, 0.2, 0.1, 1.0));
    }
    // Тело-жилет.
    draw_circle(c.x, c.y + s * 0.12, s * 0.2, vest);
    draw_rectangle(c.x - s * 0.16, c.y + s * 0.1, s * 0.32, s * 0.04, Color::new(1.0, 1.0, 0.6, 1.0));
    // Голова, борода, нос.
    let h = c - vec2(0.0, s * 0.16);
    draw_circle(h.x, h.y, s * 0.15, skin);
    draw_triangle(h + vec2(-s * 0.13, s * 0.02), h + vec2(s * 0.13, s * 0.02), h + vec2(0.0, s * 0.26), beard);
    draw_circle(h.x + dir * s * 0.05, h.y, s * 0.04, Color::new(0.95, 0.55, 0.5, 1.0));
    draw_circle(h.x + dir * s * 0.02, h.y - s * 0.05, s * 0.02, BLACK);
    // Каска с козырьком.
    draw_circle(h.x, h.y - s * 0.08, s * 0.15, hat);
    draw_rectangle(h.x - s * 0.15, h.y - s * 0.09, s * 0.3, s * 0.1, Color::new(0.0, 0.0, 0.0, 0.0));
    draw_rectangle(h.x - s * 0.2 + dir * s * 0.03, h.y - s * 0.08, s * 0.4, s * 0.04, hat);
    hands(c, s, t, pose, dir, skin);
}

/// Муравей: три сегмента, шесть лапок, усики; кирпич несёт над головой.
fn ant(c: Vec2, s: f32, t: f32, step: f32, pose: Pose, dir: f32) {
    let body = Color::new(0.35, 0.18, 0.08, 1.0);
    let shine = Color::new(0.6, 0.35, 0.2, 1.0);
    // Лапки: по три с каждой стороны, шевелятся.
    for i in 0..3 {
        let x = c.x + (i as f32 - 1.0) * s * 0.14;
        let wig = if pose == Pose::Hammer { 0.0 } else { ((t * 14.0) + i as f32 * 2.0).sin() * s * 0.05 };
        draw_line(x, c.y + s * 0.08, x - s * 0.06 + wig, c.y + s * 0.3, s * 0.035, body);
        draw_line(x, c.y + s * 0.08, x + s * 0.06 - wig, c.y + s * 0.3, s * 0.035, body);
    }
    // Брюшко, грудь, голова.
    draw_circle(c.x - dir * s * 0.2, c.y + s * 0.04, s * 0.14, body);
    draw_circle(c.x, c.y + s * 0.06, s * 0.09, body);
    let h = c + vec2(dir * s * 0.18, -s * 0.02);
    draw_circle(h.x, h.y, s * 0.1, body);
    draw_circle(c.x - dir * s * 0.23, c.y, s * 0.04, shine);
    draw_circle(h.x + dir * s * 0.04, h.y - s * 0.03, s * 0.025, WHITE);
    // Усики.
    for k in [0.0, 0.08] {
        let base = h + vec2(dir * s * 0.03, -s * 0.07);
        draw_line(base.x, base.y, base.x + dir * s * (0.1 + k), base.y - s * (0.14 - k), s * 0.02, body);
    }
    match pose {
        Pose::Carry => brick(c - vec2(0.0, s * 0.22 + step.abs() * s * 0.02), s),
        Pose::Hammer => {
            // Утрамбовывает головой: кивает.
            let nod = (t * 25.0).sin() * s * 0.04;
            draw_circle(h.x + dir * s * 0.06, h.y + nod, s * 0.03, shine);
        }
        Pose::Walk => {}
    }
}

/// Бобёр: коричневый, плоский хвост, большие зубы, каска; хлопает хвостом.
fn beaver(c: Vec2, s: f32, t: f32, step: f32, pose: Pose, dir: f32) {
    let fur = Color::new(0.55, 0.33, 0.15, 1.0);
    let dark = Color::new(0.35, 0.2, 0.08, 1.0);
    let belly = Color::new(0.8, 0.6, 0.4, 1.0);
    // Хвост-лопата: при «стройке» хлопает вверх-вниз.
    let flap = if pose == Pose::Hammer { (t * 25.0).sin() * 0.5 } else { 0.0 };
    let tail = c + vec2(-dir * s * 0.32, s * 0.25);
    draw_ellipse(tail.x, tail.y, s * 0.16, s * 0.07, flap.to_degrees() * dir, dark);
    // Лапки.
    for k in [-1.0, 1.0] {
        let lx = c.x + k * s * 0.1 + if pose == Pose::Hammer { 0.0 } else { k * step * s * 0.05 };
        draw_circle(lx, c.y + s * 0.34, s * 0.06, dark);
    }
    // Тело и животик.
    draw_ellipse(c.x, c.y + s * 0.12, s * 0.22, s * 0.24, 0.0, fur);
    draw_ellipse(c.x + dir * s * 0.04, c.y + s * 0.16, s * 0.12, s * 0.15, 0.0, belly);
    // Голова, уши, нос, зубы.
    let h = c + vec2(dir * s * 0.05, -s * 0.17);
    draw_circle(h.x - dir * s * 0.1, h.y - s * 0.1, s * 0.05, dark);
    draw_circle(h.x, h.y, s * 0.15, fur);
    draw_circle(h.x + dir * s * 0.1, h.y + s * 0.03, s * 0.06, belly);
    draw_circle(h.x + dir * s * 0.13, h.y + s * 0.01, s * 0.03, BLACK);
    draw_rectangle(h.x + dir * s * 0.08 - s * 0.03, h.y + s * 0.07, s * 0.06, s * 0.07, WHITE);
    draw_circle(h.x + dir * s * 0.02, h.y - s * 0.05, s * 0.025, BLACK);
    // Каска.
    draw_circle(h.x, h.y - s * 0.1, s * 0.12, Color::new(1.0, 0.85, 0.1, 1.0));
    hands(c, s, t, if pose == Pose::Hammer { Pose::Walk } else { pose }, dir, fur);
}

/// Робот: коробка-корпус на колесе, антенна с огоньком, рука-кран.
fn robot(c: Vec2, s: f32, t: f32, _step: f32, pose: Pose, dir: f32) {
    let metal = Color::new(0.7, 0.75, 0.8, 1.0);
    let dark = Color::new(0.35, 0.4, 0.45, 1.0);
    let glow = if ((t * 6.0) as i32) % 2 == 0 { Color::new(0.3, 1.0, 0.4, 1.0) } else { Color::new(1.0, 0.3, 0.3, 1.0) };
    // Колесо (крутится).
    let w = c + vec2(0.0, s * 0.32);
    draw_circle(w.x, w.y, s * 0.11, dark);
    let a = t * 12.0 * dir;
    draw_line(w.x - a.cos() * s * 0.09, w.y - a.sin() * s * 0.09, w.x + a.cos() * s * 0.09, w.y + a.sin() * s * 0.09, s * 0.03, metal);
    // Корпус и экран-лицо.
    draw_rectangle(c.x - s * 0.18, c.y - s * 0.14, s * 0.36, s * 0.38, metal);
    draw_rectangle(c.x - s * 0.18, c.y + s * 0.2, s * 0.36, s * 0.04, dark);
    draw_rectangle(c.x - s * 0.12 + dir * s * 0.02, c.y - s * 0.08, s * 0.24, s * 0.14, Color::new(0.1, 0.2, 0.3, 1.0));
    for k in [-0.05, 0.05] {
        draw_circle(c.x + dir * s * 0.02 + k * s, c.y - s * 0.01, s * 0.03, Color::new(0.4, 0.9, 1.0, 1.0));
    }
    // Антенна.
    draw_line(c.x, c.y - s * 0.14, c.x, c.y - s * 0.3, s * 0.03, dark);
    draw_circle(c.x, c.y - s * 0.32, s * 0.05, glow);
    // Рука-кран: несёт кирпич на крюке или стучит.
    let shoulder = c + vec2(dir * s * 0.18, -s * 0.02);
    match pose {
        Pose::Carry => {
            let end = shoulder + vec2(dir * s * 0.16, -s * 0.12);
            draw_line(shoulder.x, shoulder.y, end.x, end.y, s * 0.05, dark);
            draw_line(end.x, end.y, end.x, end.y + s * 0.12, s * 0.02, BLACK);
            brick(end + vec2(0.0, s * 0.2), s);
        }
        Pose::Hammer => hammer(shoulder, s, hammer_angle(t, dir)),
        Pose::Walk => {
            let end = shoulder + vec2(dir * s * 0.12, s * 0.1);
            draw_line(shoulder.x, shoulder.y, end.x, end.y, s * 0.05, dark);
        }
    }
}

/// Руки «человекоподобных» строителей: кирпич перед собой или молоток.
fn hands(c: Vec2, s: f32, t: f32, pose: Pose, dir: f32, skin: Color) {
    let hand = c + vec2(dir * s * 0.2, s * 0.08);
    match pose {
        Pose::Carry => {
            brick(c + vec2(dir * s * 0.12, -s * 0.0), s);
            draw_circle(hand.x, hand.y - s * 0.04, s * 0.045, skin);
        }
        Pose::Hammer => {
            hammer(hand, s, hammer_angle(t, dir));
            draw_circle(hand.x, hand.y, s * 0.045, skin);
        }
        Pose::Walk => draw_circle(hand.x, hand.y, s * 0.045, skin),
    }
}
