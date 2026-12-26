//! Бонусные карты ракеты, кроме планет (см. rocket.rs):
//! - воздушный мир: танк ребёнка — самолёт; небо, облака, ветер, кроны
//!   деревьев внизу; обитатели — птички;
//! - подводный мир: танк — батискаф; всё под водой: лучи света, пузыри,
//!   водоросли, рачки, осьминог, скаты, иногда акула или кит вдалеке;
//!   обитатели — рыбки.
//!
//! Здесь только рисунки и «декорации» (что плавает и летает для красоты).

use macroquad::prelude::*;
use crate::entities::direction::Direction;

/// Где ребёнок: на планете, в небе или под водой.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Space,
    Sky,
    Sea,
}

/// Декорации: облака и порывы ветра в небе; пузыри, рачки, скаты и
/// большие рыбы под водой.
#[derive(Clone, Copy, Debug)]
pub enum DecorKind {
    Cloud,
    Wind,
    Bubble,
    Crab,
    Ray,
    /// Акула или кит вдалеке (seed чётный — акула).
    Giant,
}

#[derive(Clone, Copy, Debug)]
pub struct Decor {
    pub kind: DecorKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: f32,
    pub seed: f32,
}

/// Декорации для мира (в пикселях поля `field`).
pub fn make_decor(place: Place, field: Vec2, ts: f32) -> Vec<Decor> {
    let r = |a: f32, b: f32| rand::gen_range(a, b);
    let at = || vec2(rand::gen_range(0.0, field.x), rand::gen_range(0.0, field.y));
    let mut v = Vec::new();
    match place {
        Place::Space => {}
        Place::Sky => {
            for _ in 0..7 {
                v.push(Decor { kind: DecorKind::Cloud, pos: at(), vel: vec2(r(10.0, 25.0), 0.0), size: ts * r(1.5, 3.0), seed: r(0.0, 100.0) });
            }
            for _ in 0..14 {
                v.push(Decor { kind: DecorKind::Wind, pos: at(), vel: vec2(r(120.0, 220.0), 0.0), size: ts * r(1.5, 3.5), seed: r(0.0, 100.0) });
            }
        }
        Place::Sea => {
            for _ in 0..30 {
                v.push(Decor { kind: DecorKind::Bubble, pos: at(), vel: vec2(0.0, -r(20.0, 60.0)), size: r(2.0, 6.0), seed: r(0.0, 100.0) });
            }
            for _ in 0..3 {
                let x = r(0.0, field.x);
                v.push(Decor { kind: DecorKind::Crab, pos: vec2(x, field.y - ts * 0.8), vel: vec2(if r(0.0, 1.0) < 0.5 { -20.0 } else { 20.0 }, 0.0), size: ts * 1.4, seed: r(0.0, 100.0) });
            }
            for _ in 0..2 {
                v.push(Decor { kind: DecorKind::Ray, pos: at(), vel: vec2(r(25.0, 45.0), r(-8.0, 8.0)), size: ts * 2.2, seed: r(0.0, 100.0) });
            }
            let shark = rand::gen_range(0, 2) == 0;
            v.push(Decor {
                kind: DecorKind::Giant,
                pos: vec2(-ts * 12.0, r(field.y * 0.2, field.y * 0.6)),
                vel: vec2(r(35.0, 55.0), 0.0),
                size: ts * if shark { 4.0 } else { 7.0 },
                seed: if shark { 2.0 } else { 3.0 },
            });
        }
    }
    v
}

/// Сдвинуть декорации; что уплыло за край — вернуть с другой стороны.
pub fn move_decor(v: &mut [Decor], field: Vec2, ts: f32, dt: f32) {
    for d in v.iter_mut() {
        d.pos += d.vel * dt;
        let m = d.size * 2.0;
        match d.kind {
            DecorKind::Bubble => {
                d.pos.x += (d.pos.y * 0.05 + d.seed).sin() * 10.0 * dt;
                if d.pos.y < -m {
                    d.pos = vec2(rand::gen_range(0.0, field.x), field.y + m);
                }
            }
            DecorKind::Crab => {
                if d.pos.x < ts || d.pos.x > field.x - ts {
                    d.vel.x = -d.vel.x;
                    d.pos.x = d.pos.x.clamp(ts, field.x - ts);
                }
            }
            DecorKind::Giant => {
                // Проплывает вдалеке раз в несколько секунд.
                if d.pos.x > field.x + d.size * 2.0 {
                    d.pos = vec2(-d.size * 2.0 - rand::gen_range(0.0, field.x), rand::gen_range(field.y * 0.15, field.y * 0.6));
                    d.seed = if rand::gen_range(0, 2) == 0 { 2.0 } else { 3.0 };
                    d.size = ts * if d.seed == 2.0 { 4.0 } else { 7.0 };
                }
            }
            _ => {
                if d.pos.x > field.x + m {
                    d.pos.x = -m;
                    d.pos.y = rand::gen_range(0.0, field.y);
                }
            }
        }
    }
}

/// Рисовать только внутри поля (облака, кроны и скаты не вылезают на
/// серую рамку). Потом обязательно `unclip`.
pub fn clip_to_field(cam: &Camera2D, field: Vec2) {
    let k = screen_dpi_scale();
    let a = cam.world_to_screen(Vec2::ZERO) * k;
    let b = cam.world_to_screen(field) * k;
    let (x0, y0) = (a.x.min(b.x).round() as i32, a.y.min(b.y).round() as i32);
    let (w, h) = ((a.x - b.x).abs().round() as i32, (a.y - b.y).abs().round() as i32);
    unsafe { get_internal_gl().quad_gl.scissor(Some((x0, y0, w, h))) };
}

pub fn unclip() {
    unsafe { get_internal_gl().quad_gl.scissor(None) };
}

// ---------- Фоны ----------

/// Небо: голубой градиент, солнце, облака, ветер, кроны деревьев внизу.
pub fn draw_sky(decor: &[Decor], field: Vec2, ts: f32, t: f32) {
    let n = 20;
    for i in 0..n {
        let k = i as f32 / n as f32;
        let col = Color::new(0.35 + 0.35 * k, 0.6 + 0.25 * k, 0.95, 1.0);
        draw_rectangle(0.0, field.y * k, field.x, field.y / n as f32 + 1.0, col);
    }
    // Солнце.
    let sun = vec2(field.x * 0.85, field.y * 0.12);
    draw_circle(sun.x, sun.y, ts * 2.6, Color::new(1.0, 0.95, 0.6, 0.35));
    draw_circle(sun.x, sun.y, ts * 1.8, Color::new(1.0, 0.92, 0.4, 1.0));
    for d in decor {
        match d.kind {
            DecorKind::Cloud => {
                let c = Color::new(1.0, 1.0, 1.0, 0.9);
                for (x, y, r) in [(0.0, 0.0, 1.0), (0.9, 0.1, 0.8), (-0.9, 0.15, 0.75), (0.4, -0.45, 0.7), (-0.4, -0.35, 0.65)] {
                    draw_circle(d.pos.x + x * d.size, d.pos.y + y * d.size, r * d.size * 0.7, c);
                }
            }
            DecorKind::Wind => {
                // Порыв: тонкая линия с завитком.
                let a = Color::new(1.0, 1.0, 1.0, 0.45);
                draw_line(d.pos.x - d.size, d.pos.y, d.pos.x, d.pos.y, 2.0, a);
                let curl = d.pos + vec2(ts * 0.2, -ts * 0.2);
                draw_circle_lines(curl.x, curl.y, ts * 0.2, 2.0, a);
            }
            _ => {}
        }
    }
    // Кроны деревьев снизу — покачиваются от ветра.
    let crowns = 14;
    for i in 0..crowns {
        let x = (i as f32 + 0.5) / crowns as f32 * field.x;
        let sway = (t * 1.5 + i as f32).sin() * ts * 0.15;
        let dark = Color::new(0.15, 0.5, 0.2, 1.0);
        let light = Color::new(0.3, 0.7, 0.3, 1.0);
        draw_circle(x + sway, field.y + ts * 0.2, ts * 2.3, dark);
        draw_circle(x + sway - ts * 0.6, field.y - ts * 1.1, ts * 1.2, light);
        draw_circle(x + sway + ts * 0.7, field.y - ts * 0.8, ts * 1.1, light);
        draw_circle(x + sway - ts * 0.8, field.y - ts * 1.4, ts * 0.3, Color::new(0.5, 0.85, 0.45, 1.0));
    }
}

/// Под водой: тёмно-синий градиент, лучи света, кит или акула вдалеке,
/// скаты, водоросли, песок, рачки, осьминог, пузыри.
pub fn draw_sea(decor: &[Decor], field: Vec2, ts: f32, t: f32) {
    let n = 20;
    for i in 0..n {
        let k = i as f32 / n as f32;
        let col = Color::new(0.05, 0.3 - 0.18 * k, 0.55 - 0.3 * k, 1.0);
        draw_rectangle(0.0, field.y * k, field.x, field.y / n as f32 + 1.0, col);
    }
    // Лучи света сверху.
    for i in 0..5 {
        let x = field.x * (0.1 + i as f32 * 0.2) + (t * 0.3 + i as f32).sin() * ts;
        draw_triangle(vec2(x - ts, 0.0), vec2(x + ts, 0.0), vec2(x + ts * 4.0, field.y * 0.8), Color::new(0.7, 0.9, 1.0, 0.06));
    }
    // Вдалеке — силуэты (за всем остальным).
    for d in decor.iter().filter(|d| matches!(d.kind, DecorKind::Giant)) {
        draw_giant(d, t);
    }
    for d in decor.iter().filter(|d| matches!(d.kind, DecorKind::Ray)) {
        draw_ray(d, t);
    }
    // Песок и водоросли.
    draw_rectangle(0.0, field.y - ts * 1.2, field.x, ts * 1.2, Color::new(0.8, 0.7, 0.45, 1.0));
    for i in 0..12 {
        let x = (i as f32 + 0.3) / 12.0 * field.x;
        let h = ts * (2.5 + (i * 7 % 5) as f32 * 0.6);
        let mut prev = vec2(x, field.y - ts * 1.0);
        for k in 1..=8 {
            let u = k as f32 / 8.0;
            let p = vec2(x + (t * 1.5 + i as f32 + u * 3.0).sin() * ts * 0.4 * u, field.y - ts * 1.0 - h * u);
            draw_line(prev.x, prev.y, p.x, p.y, ts * 0.18 * (1.0 - u * 0.6), Color::new(0.15, 0.6, 0.3, 1.0));
            prev = p;
        }
    }
    // Осьминог в углу.
    super::quiz_more::draw_count(6, 0, vec2(field.x - ts * 3.0, field.y - ts * 2.6), ts * 3.0, t);
    for d in decor {
        match d.kind {
            DecorKind::Crab => draw_crab(d, t),
            DecorKind::Bubble => draw_circle_lines(d.pos.x, d.pos.y, d.size, 1.5, Color::new(0.8, 0.95, 1.0, 0.7)),
            _ => {}
        }
    }
}

fn draw_crab(d: &Decor, t: f32) {
    let s = d.size;
    let c = d.pos;
    let red = Color::new(0.9, 0.3, 0.2, 1.0);
    for k in 0..3 {
        let x = (k as f32 - 1.0) * s * 0.18;
        let wig = (t * 12.0 + k as f32).sin() * s * 0.05;
        draw_line(c.x + x, c.y, c.x + x - s * 0.15, c.y + s * 0.25 + wig, s * 0.05, red);
        draw_line(c.x + x, c.y, c.x + x + s * 0.15, c.y + s * 0.25 - wig, s * 0.05, red);
    }
    draw_ellipse(c.x, c.y, s * 0.3, s * 0.18, 0.0, red);
    for k in [-1.0f32, 1.0] {
        draw_circle(c.x + k * s * 0.38, c.y - s * 0.15, s * 0.1, red);
        draw_line(c.x + k * s * 0.08, c.y - s * 0.15, c.x + k * s * 0.1, c.y - s * 0.3, s * 0.03, red);
        draw_circle(c.x + k * s * 0.1, c.y - s * 0.32, s * 0.04, BLACK);
    }
}

fn draw_ray(d: &Decor, t: f32) {
    let s = d.size;
    let c = d.pos;
    let col = Color::new(0.35, 0.45, 0.6, 0.85);
    let flap = (t * 3.0 + d.seed).sin() * s * 0.08;
    draw_triangle(c + vec2(s * 0.35, 0.0), c + vec2(-s * 0.15, -s * 0.45 - flap), c + vec2(-s * 0.3, 0.0), col);
    draw_triangle(c + vec2(s * 0.35, 0.0), c + vec2(-s * 0.15, s * 0.45 + flap), c + vec2(-s * 0.3, 0.0), col);
    draw_line(c.x - s * 0.3, c.y, c.x - s * 0.8, c.y + (t * 4.0).sin() * s * 0.05, s * 0.03, col);
    draw_circle(c.x + s * 0.2, c.y - s * 0.06, s * 0.025, BLACK);
    draw_circle(c.x + s * 0.2, c.y + s * 0.06, s * 0.025, BLACK);
}

fn draw_giant(d: &Decor, t: f32) {
    let s = d.size;
    let c = d.pos;
    let col = Color::new(0.03, 0.12, 0.25, 0.75);
    let tail = (t * 2.0).sin() * s * 0.08;
    if d.seed == 2.0 {
        // Акула: острый нос, спинной плавник, хвост-полумесяц.
        draw_ellipse(c.x, c.y, s * 0.5, s * 0.14, 0.0, col);
        draw_triangle(c + vec2(s * 0.45, -s * 0.05), c + vec2(s * 0.62, 0.02 * s), c + vec2(s * 0.45, s * 0.08), col);
        draw_triangle(c + vec2(-s * 0.05, -s * 0.1), c + vec2(s * 0.12, -s * 0.12), c + vec2(-s * 0.12, -s * 0.32), col);
        draw_triangle(c + vec2(-s * 0.45, 0.0), c + vec2(-s * 0.7, -s * 0.25 + tail), c + vec2(-s * 0.62, 0.0), col);
        draw_triangle(c + vec2(-s * 0.45, 0.0), c + vec2(-s * 0.7, s * 0.2 + tail), c + vec2(-s * 0.62, 0.0), col);
    } else {
        // Кит: большое округлое тело, хвост, фонтанчик.
        draw_ellipse(c.x, c.y, s * 0.5, s * 0.2, 0.0, col);
        draw_circle(c.x + s * 0.3, c.y - s * 0.02, s * 0.2, col);
        draw_triangle(c + vec2(-s * 0.45, 0.0), c + vec2(-s * 0.7, -s * 0.18 + tail), c + vec2(-s * 0.7, s * 0.18 + tail), col);
        for k in 0..3 {
            let a = -1.2 + k as f32 * 0.4;
            let p = c + vec2(s * 0.3, -s * 0.22);
            let q = p + vec2(a.sin(), -a.cos().abs()) * s * 0.1;
            draw_line(p.x, p.y, q.x, q.y, 2.0, Color::new(0.6, 0.8, 1.0, 0.4));
        }
    }
}

// ---------- Обитатели ----------

/// Птичка: круглая, крылья машут; смотрит туда, куда летит (`left`).
pub fn draw_bird(c: Vec2, s: f32, seed: f32, t: f32, left: bool) {
    let dir = if left { -1.0 } else { 1.0 };
    let cols = [Color::new(0.95, 0.3, 0.3, 1.0), Color::new(0.3, 0.55, 1.0, 1.0), Color::new(1.0, 0.8, 0.2, 1.0)];
    let col = cols[(seed as usize) % cols.len()];
    let flap = (t * 12.0 + seed).sin();
    draw_ellipse(c.x - dir * s * 0.32, c.y, s * 0.15, s * 0.06, -dir * 20.0, col);
    draw_circle(c.x, c.y, s * 0.28, col);
    draw_circle(c.x + dir * s * 0.05, c.y + s * 0.08, s * 0.16, Color::new(1.0, 1.0, 1.0, 0.5));
    // Крыло вверх-вниз.
    draw_triangle(c + vec2(-dir * s * 0.1, -s * 0.02), c + vec2(dir * s * 0.12, -s * 0.02), c + vec2(-dir * s * 0.05, -s * 0.45 * flap), Color::new(col.r * 0.8, col.g * 0.8, col.b * 0.8, 1.0));
    draw_triangle(c + vec2(dir * s * 0.26, -s * 0.05), c + vec2(dir * s * 0.26, s * 0.05), c + vec2(dir * s * 0.42, 0.0), ORANGE);
    draw_circle(c.x + dir * s * 0.13, c.y - s * 0.08, s * 0.06, WHITE);
    draw_circle(c.x + dir * s * 0.15, c.y - s * 0.08, s * 0.035, BLACK);
}

/// Рыбка: полосатая, с хвостом; смотрит туда, куда плывёт.
pub fn draw_fish(c: Vec2, s: f32, seed: f32, t: f32, left: bool) {
    let dir = if left { -1.0 } else { 1.0 };
    let cols = [Color::new(1.0, 0.55, 0.1, 1.0), Color::new(1.0, 0.85, 0.2, 1.0), Color::new(0.4, 0.8, 1.0, 1.0), Color::new(1.0, 0.45, 0.7, 1.0)];
    let col = cols[(seed as usize) % cols.len()];
    let wag = (t * 10.0 + seed).sin() * s * 0.08;
    draw_triangle(c + vec2(-dir * s * 0.25, 0.0), c + vec2(-dir * s * 0.48, -s * 0.2 + wag), c + vec2(-dir * s * 0.48, s * 0.2 + wag), col);
    draw_ellipse(c.x, c.y, s * 0.32, s * 0.2, 0.0, col);
    for k in [-0.08f32, 0.08] {
        draw_line(c.x + k * s, c.y - s * 0.18, c.x + k * s, c.y + s * 0.18, s * 0.05, WHITE);
    }
    draw_circle(c.x + dir * s * 0.17, c.y - s * 0.04, s * 0.06, WHITE);
    draw_circle(c.x + dir * s * 0.19, c.y - s * 0.04, s * 0.035, BLACK);
}

// ---------- Машины ребёнка ----------

/// Точка машины, повёрнутой по направлению (рисуем «носом вверх»).
fn turn(c: Vec2, d: Direction, x: f32, y: f32) -> Vec2 {
    c + match d {
        Direction::Up => vec2(x, y),
        Direction::Right => vec2(-y, x),
        Direction::Down => vec2(-x, -y),
        Direction::Left => vec2(y, -x),
    }
}

/// Самолёт (вид сверху): фюзеляж, крылья, хвост, кабина, винт.
pub fn draw_plane(c: Vec2, s: f32, d: Direction, body: Color, t: f32) {
    let p = |x: f32, y: f32| turn(c, d, x * s, y * s);
    let dark = Color::new(body.r * 0.7, body.g * 0.7, body.b * 0.7, 1.0);
    // Крылья и хвост.
    draw_triangle(p(-0.5, 0.0), p(0.5, 0.0), p(0.0, -0.15), dark);
    draw_triangle(p(-0.5, 0.0), p(0.5, 0.0), p(0.5, 0.12), dark);
    draw_triangle(p(-0.5, 0.0), p(-0.5, 0.12), p(0.5, 0.12), dark);
    draw_triangle(p(-0.2, 0.38), p(0.2, 0.38), p(0.0, 0.28), dark);
    draw_triangle(p(-0.2, 0.38), p(0.2, 0.38), p(0.0, 0.45), dark);
    // Фюзеляж.
    let a = p(0.0, -0.42);
    let b = p(0.0, 0.42);
    draw_line(a.x, a.y, b.x, b.y, s * 0.18, body);
    draw_circle(a.x, a.y, s * 0.09, body);
    // Кабина.
    let k = p(0.0, -0.18);
    draw_circle(k.x, k.y, s * 0.07, Color::new(0.6, 0.85, 1.0, 1.0));
    // Винт — крутится.
    let n = p(0.0, -0.5);
    let ang = t * 40.0;
    let v = vec2(ang.cos(), ang.sin()) * s * 0.18;
    draw_line(n.x - v.x, n.y - v.y, n.x + v.x, n.y + v.y, s * 0.04, Color::new(0.2, 0.2, 0.2, 0.9));
}

/// Батискаф (вид сверху): круглый корпус с иллюминатором, боковые
/// двигатели, винт сзади, пузырьки.
pub fn draw_sub(c: Vec2, s: f32, d: Direction, body: Color, t: f32) {
    let p = |x: f32, y: f32| turn(c, d, x * s, y * s);
    let dark = Color::new(body.r * 0.7, body.g * 0.7, body.b * 0.7, 1.0);
    for k in [-1.0f32, 1.0] {
        let e = p(k * 0.38, 0.1);
        draw_circle(e.x, e.y, s * 0.11, dark);
    }
    let tail = p(0.0, 0.42);
    let ang = t * 30.0;
    let v = vec2(ang.cos(), ang.sin()) * s * 0.12;
    draw_line(tail.x - v.x, tail.y - v.y, tail.x + v.x, tail.y + v.y, s * 0.05, Color::new(0.3, 0.3, 0.3, 1.0));
    draw_circle(c.x, c.y, s * 0.36, body);
    let w = p(0.0, -0.12);
    draw_circle(w.x, w.y, s * 0.17, Color::new(0.85, 0.85, 0.9, 1.0));
    draw_circle(w.x, w.y, s * 0.13, Color::new(0.4, 0.75, 1.0, 1.0));
    draw_circle(w.x - s * 0.04, w.y - s * 0.04, s * 0.04, WHITE);
    let lamp = p(0.0, -0.4);
    draw_circle(lamp.x, lamp.y, s * 0.06, Color::new(1.0, 1.0, 0.6, 1.0));
    // Пузырьки за кормой.
    for k in 0..3 {
        let u = (t * 1.5 + k as f32 * 0.33) % 1.0;
        let b = p((k as f32 - 1.0) * 0.08, 0.5 + u * 0.4);
        draw_circle_lines(b.x, b.y, s * 0.04 * (1.0 + u), 1.5, Color::new(0.85, 0.95, 1.0, 1.0 - u));
    }
}
