//! Городок профессий (пожарный, полицейский) — весь на одном экране.
//!
//! Поле 26×26 клеток: участки 3×3 по сетке 5×5, между ними дороги шириной
//! 2 клетки (ровно под машину) — 16 перекрёстков. Районы:
//! - жилой (слева и сверху): домики с черепичными крышами и двориками;
//! - центр (справа): магазины с навесами и вывесками, полиция;
//! - пожарная часть, больница, парк, детская площадка, в середине —
//!   площадь с фонтаном (там машина начинает).
//!
//! Мешают ехать только здания (и заборчик по верхнему и левому краю, где
//! машина не помещается); через парк, площадку и площадь проехать можно.

use macroquad::prelude::*;
use crate::ui_text::{draw_text_nice, measure_text_nice};

/// Сторона участка, шаг сетки (участок + дорога) и отступ от края — в
/// клетках.
pub const LOT: i32 = 3;
const STEP: i32 = 5;
const OFF: i32 = 1;
const N: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lot {
    Home,
    Shop,
    FireStation,
    Hospital,
    Police,
    Park,
    Playground,
    Square,
}

impl Lot {
    /// Здание (машина не проедет).
    pub fn solid(self) -> bool {
        !matches!(self, Lot::Park | Lot::Playground | Lot::Square)
    }
    /// Может загореться.
    pub fn burns(self) -> bool {
        matches!(self, Lot::Home | Lot::Shop)
    }
}

use Lot::*;

/// План: строки сверху вниз. Середина — площадь (машина в центре поля).
const PLAN: [[Lot; N]; N] = [
    [Home, Home, Home, Park, Home],
    [Home, FireStation, Home, Home, Shop],
    [Home, Home, Square, Shop, Shop],
    [Playground, Home, Hospital, Police, Shop],
    [Home, Home, Home, Shop, Home],
];

/// Все участки: левый верхний угол (клетка) и что на нём.
pub fn lots() -> Vec<(IVec2, Lot)> {
    let mut v = Vec::new();
    for (y, row) in PLAN.iter().enumerate() {
        for (x, lot) in row.iter().enumerate() {
            v.push((ivec2(OFF + x as i32 * STEP, OFF + y as i32 * STEP), *lot));
        }
    }
    v
}

/// Клетки, куда нельзя: здания и узкая полоска по верхнему и левому краю.
pub fn solid_tiles(w: i32, h: i32) -> Vec<IVec2> {
    let mut v = Vec::new();
    for (t, lot) in lots() {
        if lot.solid() {
            for y in 0..LOT {
                for x in 0..LOT {
                    v.push(t + ivec2(x, y));
                }
            }
        }
    }
    for k in 0..w.max(h) {
        if k < w {
            v.push(ivec2(k, 0));
        }
        if k < h {
            v.push(ivec2(0, k));
        }
    }
    v
}

/// Где идут дороги: левый/верхний край полосы шириной 2 (в клетках).
fn roads() -> impl Iterator<Item = f32> {
    (0..N as i32).map(|k| (OFF + LOT + k * STEP) as f32)
}

/// Детерминированный «случайный» 0..1 по номеру (картинка не мигает).
fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277_803_737);
    ((x >> 22) ^ x) as f32 / u32::MAX as f32
}

fn shadow(x: f32, y: f32, w: f32, h: f32, ts: f32) {
    draw_rectangle(x + ts * 0.18, y + ts * 0.22, w, h, Color::new(0.0, 0.0, 0.0, 0.25));
}

/// Земля: асфальт, разметка, зебры и светофоры у площади, заборчик по
/// краю, тротуары вокруг участков, парк, площадка, площадь с фонтаном.
/// Здания — `draw_building`.
pub fn draw_ground(field: Vec2, ts: f32, t: f32) {
    let asphalt = Color::new(0.3, 0.3, 0.33, 1.0);
    draw_rectangle(0.0, 0.0, field.x, field.y, asphalt);
    // Прерывистая разметка посередине дорог (не на перекрёстках).
    let dash = Color::new(0.95, 0.9, 0.6, 0.85);
    let on_cross = |v: f32| roads().any(|k| v > k * ts - ts * 0.2 && v < (k + 2.0) * ts + ts * 0.2);
    for k in roads() {
        let mid = (k + 1.0) * ts;
        let mut v = ts * 0.2;
        while v < field.x {
            if !on_cross(v) && !on_cross(v + ts * 0.5) {
                draw_rectangle(v, mid - ts * 0.04, ts * 0.5, ts * 0.08, dash);
                draw_rectangle(mid - ts * 0.04, v, ts * 0.08, ts * 0.5, dash);
            }
            v += ts;
        }
    }
    // Заборчик по верхнему и левому краю.
    let fence = Color::new(0.45, 0.68, 0.36, 1.0);
    draw_rectangle(0.0, 0.0, field.x, ts, fence);
    draw_rectangle(0.0, 0.0, ts, field.y, fence);
    for k in 0..(field.x / ts) as i32 * 2 {
        let v = k as f32 * ts * 0.5;
        draw_rectangle(v, ts * 0.75, ts * 0.12, ts * 0.25, Color::new(0.95, 0.95, 0.9, 1.0));
        draw_rectangle(ts * 0.75, v, ts * 0.25, ts * 0.12, Color::new(0.95, 0.95, 0.9, 1.0));
    }
    // Участки: тротуар с бордюром, внутри — двор / парк / площадь.
    let walk = Color::new(0.78, 0.75, 0.68, 1.0);
    for (i, (tile, lot)) in lots().into_iter().enumerate() {
        let (x, y, s) = (tile.x as f32 * ts, tile.y as f32 * ts, LOT as f32 * ts);
        draw_rectangle(x - ts * 0.06, y - ts * 0.06, s + ts * 0.12, s + ts * 0.12, Color::new(0.85, 0.85, 0.83, 1.0));
        draw_rectangle(x, y, s, s, walk);
        let inner = (x + ts * 0.22, y + ts * 0.22, s - ts * 0.44);
        match lot {
            Park => park(inner, ts, i),
            Playground => playground(inner, ts, t),
            Square => square(inner, ts, t),
            Home => draw_rectangle(inner.0, inner.1, inner.2, inner.2, Color::new(0.45, 0.7, 0.35, 1.0)),
            _ => {}
        }
    }
    // Зебры и светофоры — на четырёх перекрёстках вокруг площади.
    let mid: Vec<f32> = roads().skip(1).take(2).collect();
    for &kx in &mid {
        for &ky in &mid {
            zebra(kx * ts, ky * ts, ts);
            light(vec2(kx * ts - ts * 0.3, ky * ts - ts * 0.3), ts, t + kx * 0.3 + ky * 0.1);
        }
    }
}

/// Зебры с четырёх сторон перекрёстка (угол `x, y`, ширина дороги 2).
fn zebra(x: f32, y: f32, ts: f32) {
    let w = ts * 2.0;
    let col = Color::new(0.95, 0.95, 0.95, 0.9);
    for s in 0..4 {
        let o = ts * 0.15 + s as f32 * w / 4.0;
        draw_rectangle(x + o, y - ts * 0.75, w / 9.0, ts * 0.6, col);
        draw_rectangle(x + o, y + w + ts * 0.15, w / 9.0, ts * 0.6, col);
        draw_rectangle(x - ts * 0.75, y + o, ts * 0.6, w / 9.0, col);
        draw_rectangle(x + w + ts * 0.15, y + o, ts * 0.6, w / 9.0, col);
    }
}

/// Светофор на углу: красный и зелёный по очереди.
fn light(p: Vec2, ts: f32, t: f32) {
    draw_rectangle(p.x - ts * 0.17, p.y - ts * 0.38, ts * 0.34, ts * 0.76, Color::new(0.12, 0.12, 0.12, 1.0));
    let green = ((t * 0.25) as i32) % 2 == 0;
    draw_circle(p.x, p.y - ts * 0.18, ts * 0.11, if green { Color::new(0.35, 0.1, 0.1, 1.0) } else { Color::new(1.0, 0.2, 0.15, 1.0) });
    draw_circle(p.x, p.y + ts * 0.18, ts * 0.11, if green { Color::new(0.2, 1.0, 0.35, 1.0) } else { Color::new(0.1, 0.3, 0.12, 1.0) });
}

fn tree(c: Vec2, s: f32) {
    draw_circle(c.x + s * 0.3, c.y + s * 0.35, s * 0.8, Color::new(0.0, 0.0, 0.0, 0.22));
    draw_circle(c.x, c.y, s * 0.8, Color::new(0.15, 0.45, 0.18, 1.0));
    for k in 0..4 {
        let a = k as f32 * 1.57 + 0.6;
        draw_circle(c.x + a.cos() * s * 0.32, c.y + a.sin() * s * 0.32, s * 0.4, Color::new(0.3, 0.65, 0.28, 1.0));
    }
    draw_circle(c.x - s * 0.15, c.y - s * 0.2, s * 0.25, Color::new(0.5, 0.8, 0.45, 1.0));
}

/// Парк: трава, дорожка наискосок, деревья, скамейка.
fn park((x, y, s): (f32, f32, f32), ts: f32, i: usize) {
    draw_rectangle(x, y, s, s, Color::new(0.38, 0.66, 0.32, 1.0));
    draw_line(x, y + s, x + s, y, ts * 0.45, Color::new(0.82, 0.74, 0.55, 1.0));
    for (k, (u, v)) in [(0.22f32, 0.25f32), (0.75, 0.72), (0.2, 0.75), (0.78, 0.22)].iter().enumerate() {
        tree(vec2(x + u * s, y + v * s), ts * (0.5 + 0.15 * hash((i * 4 + k) as u32)));
    }
    draw_rectangle(x + s * 0.42, y + s * 0.1, ts * 0.7, ts * 0.2, Color::new(0.55, 0.35, 0.2, 1.0));
}

/// Детская площадка: песочница, горка, качели.
fn playground((x, y, s): (f32, f32, f32), ts: f32, t: f32) {
    draw_rectangle(x, y, s, s, Color::new(0.85, 0.72, 0.45, 1.0));
    draw_rectangle_lines(x, y, s, s, ts * 0.12, Color::new(0.6, 0.4, 0.2, 1.0));
    draw_rectangle(x + s * 0.1, y + s * 0.12, s * 0.25, s * 0.45, Color::new(0.95, 0.4, 0.3, 1.0));
    draw_rectangle(x + s * 0.12, y + s * 0.62, s * 0.3, s * 0.28, Color::new(0.95, 0.8, 0.2, 1.0));
    let sw = (t * 2.0).sin() * ts * 0.15;
    draw_line(x + s * 0.5, y + s * 0.2, x + s * 0.9, y + s * 0.2, ts * 0.1, Color::new(0.3, 0.3, 0.35, 1.0));
    draw_rectangle(x + s * 0.6, y + s * 0.3 + sw, s * 0.2, ts * 0.2, Color::new(0.3, 0.6, 0.95, 1.0));
    draw_circle(x + s * 0.72, y + s * 0.72, s * 0.13, Color::new(0.3, 0.8, 0.4, 1.0));
}

/// Площадь: плитка и фонтан.
fn square((x, y, s): (f32, f32, f32), ts: f32, t: f32) {
    draw_rectangle(x, y, s, s, Color::new(0.74, 0.71, 0.66, 1.0));
    let mut k = 0.0;
    while k <= s {
        draw_line(x + k, y, x + k, y + s, 1.0, Color::new(0.64, 0.61, 0.56, 1.0));
        draw_line(x, y + k, x + s, y + k, 1.0, Color::new(0.64, 0.61, 0.56, 1.0));
        k += ts * 0.5;
    }
    let c = vec2(x + s / 2.0, y + s / 2.0);
    draw_circle(c.x, c.y, s * 0.36, Color::new(0.8, 0.78, 0.74, 1.0));
    draw_circle(c.x, c.y, s * 0.3, Color::new(0.35, 0.6, 0.9, 1.0));
    for j in 0..3 {
        let r = s * (0.08 + ((t * 0.8 + j as f32 / 3.0) % 1.0) * 0.2);
        draw_circle_lines(c.x, c.y, r, 1.5, Color::new(0.8, 0.9, 1.0, 0.6));
    }
    draw_circle(c.x, c.y, s * 0.07, Color::new(0.8, 0.78, 0.74, 1.0));
}

/// Названия магазинов (по номеру участка).
const SHOPS: [&str; 6] = ["МАГАЗИН", "КАФЕ", "АПТЕКА", "ПОЧТА", "ИГРУШКИ", "ХЛЕБ"];

/// Надпись по центру, ужатая до ширины `w`, на плашке.
fn sign(text: &str, c: Vec2, w: f32, ts: f32, bg: Color, fg: Color) {
    let mut fs = ts * 0.6;
    let tw = measure_text_nice(text, None, fs as u16, 1.0).width;
    if tw > w {
        fs *= w / tw;
    }
    let d = measure_text_nice(text, None, fs as u16, 1.0);
    draw_rectangle(c.x - d.width / 2.0 - ts * 0.12, c.y - d.offset_y - ts * 0.1, d.width + ts * 0.24, d.height + ts * 0.2, bg);
    draw_text_nice(text, c.x - d.width / 2.0, c.y, fs, fg);
}

/// Здание на участке: угол `x, y` (пиксели), сторона `s`; `i` — номер
/// участка (для разнообразия цветов).
pub fn draw_building(lot: Lot, x: f32, y: f32, s: f32, i: usize, ts: f32) {
    match lot {
        Home => house_roof(x, y, s, i, ts),
        Shop => shop(x, y, s, i, ts),
        FireStation => station(x, y, s, ts, Color::new(0.85, 0.2, 0.15, 1.0), "ПОЖАРНАЯ"),
        Police => station(x, y, s, ts, Color::new(0.2, 0.4, 0.85, 1.0), "ПОЛИЦИЯ"),
        Hospital => hospital(x, y, s, ts),
        Park | Playground | Square => {}
    }
}

/// Домик сверху: вальмовая черепичная крыша, труба, клумба во дворе.
fn house_roof(x: f32, y: f32, s: f32, i: usize, ts: f32) {
    let fl = [Color::new(1.0, 0.4, 0.5, 1.0), Color::new(1.0, 0.85, 0.2, 1.0), Color::new(0.7, 0.5, 1.0, 1.0)];
    for k in 0..4 {
        draw_circle(x + s * (0.2 + k as f32 * 0.2), y + s * 0.86, ts * 0.11, fl[(k + i) % 3]);
    }
    let (rx, ry, rw, rh) = (x + s * 0.12, y + s * 0.1, s * 0.76, s * 0.64);
    shadow(rx, ry, rw, rh, ts);
    let roofs = [(0.78, 0.3, 0.22), (0.55, 0.35, 0.3), (0.3, 0.45, 0.65), (0.4, 0.55, 0.35), (0.65, 0.45, 0.3)];
    let (r, g, b) = roofs[i % roofs.len()];
    let c = |k: f32| Color::new((r * k).min(1.0), (g * k).min(1.0), (b * k).min(1.0), 1.0);
    let (a, bb, cc, d) = (vec2(rx, ry), vec2(rx + rw, ry), vec2(rx + rw, ry + rh), vec2(rx, ry + rh));
    let r1 = vec2(rx + rh * 0.5, ry + rh * 0.5);
    let r2 = vec2(rx + rw - rh * 0.5, ry + rh * 0.5);
    draw_triangle(a, bb, r2, c(1.15));
    draw_triangle(a, r2, r1, c(1.15));
    draw_triangle(d, cc, r2, c(0.75));
    draw_triangle(d, r2, r1, c(0.75));
    draw_triangle(a, d, r1, c(1.0));
    draw_triangle(bb, cc, r2, c(0.88));
    draw_line(r1.x, r1.y, r2.x, r2.y, ts * 0.08, c(1.3));
    let tx = rx + rw * (0.25 + 0.4 * hash(i as u32 + 7));
    draw_rectangle(tx, ry + rh * 0.15, ts * 0.35, ts * 0.35, Color::new(0.55, 0.3, 0.25, 1.0));
    draw_rectangle(tx + ts * 0.07, ry + rh * 0.15 + ts * 0.07, ts * 0.21, ts * 0.21, Color::new(0.15, 0.1, 0.1, 1.0));
}

/// Магазин: плоская крыша с бортиком, кондиционер, навес и вывеска.
fn shop(x: f32, y: f32, s: f32, i: usize, ts: f32) {
    let (x, y, s) = (x + ts * 0.15, y + ts * 0.15, s - ts * 0.3);
    shadow(x, y, s, s, ts);
    let walls = [(0.85, 0.78, 0.65), (0.75, 0.8, 0.85), (0.9, 0.75, 0.7), (0.8, 0.85, 0.75)];
    let (r, g, b) = walls[i % walls.len()];
    draw_rectangle(x, y, s, s, Color::new(r * 0.8, g * 0.8, b * 0.8, 1.0));
    draw_rectangle(x + ts * 0.15, y + ts * 0.15, s - ts * 0.3, s - ts * 0.3, Color::new(r, g, b, 1.0));
    draw_rectangle(x + s * 0.2, y + s * 0.15, ts * 0.6, ts * 0.45, Color::new(0.6, 0.62, 0.65, 1.0));
    draw_circle(x + s * 0.2 + ts * 0.3, y + s * 0.15 + ts * 0.22, ts * 0.15, Color::new(0.4, 0.42, 0.45, 1.0));
    let stripe = [Color::new(0.9, 0.2, 0.2, 1.0), Color::new(0.2, 0.5, 0.9, 1.0), Color::new(0.2, 0.7, 0.35, 1.0), Color::new(0.95, 0.6, 0.15, 1.0)][i % 4];
    let ay = y + s - ts * 0.6;
    for k in 0..6 {
        draw_rectangle(x + k as f32 * s / 6.0, ay, s / 6.0, ts * 0.5, if k % 2 == 0 { stripe } else { WHITE });
    }
    // Номер магазина по порядку — у всех разные вывески.
    let k = lots().iter().take(i).filter(|(_, l)| *l == Shop).count();
    sign(SHOPS[k % SHOPS.len()], vec2(x + s / 2.0, y + s * 0.6), s - ts * 0.3, ts, Color::new(0.15, 0.2, 0.4, 1.0), Color::new(1.0, 0.9, 0.4, 1.0));
}

/// Пожарная часть / полиция: крыша цвета службы, ворота гаража, вывеска.
fn station(x: f32, y: f32, s: f32, ts: f32, col: Color, name: &str) {
    let (x, y, s) = (x + ts * 0.1, y + ts * 0.1, s - ts * 0.2);
    shadow(x, y, s, s, ts);
    draw_rectangle(x, y, s, s, Color::new(col.r * 0.7, col.g * 0.7, col.b * 0.7, 1.0));
    draw_rectangle(x + ts * 0.15, y + ts * 0.15, s - ts * 0.3, s - ts * 0.3, col);
    // Ворота внизу.
    for k in 0..2 {
        let gx = x + s * (0.12 + k as f32 * 0.46);
        draw_rectangle(gx, y + s - ts * 0.55, s * 0.3, ts * 0.45, Color::new(0.9, 0.9, 0.9, 1.0));
        for j in 1..3 {
            draw_line(gx, y + s - ts * 0.55 + j as f32 * ts * 0.15, gx + s * 0.3, y + s - ts * 0.55 + j as f32 * ts * 0.15, 1.0, Color::new(0.6, 0.6, 0.6, 1.0));
        }
    }
    // Мигалка на крыше.
    draw_circle(x + s / 2.0, y + s * 0.25, ts * 0.22, Color::new(1.0, 0.9, 0.3, 1.0));
    sign(name, vec2(x + s / 2.0, y + s * 0.6), s - ts * 0.3, ts, WHITE, Color::new(col.r * 0.6, col.g * 0.6, col.b * 0.6, 1.0));
}

/// Больница: белая крыша с красным крестом и вертолётной площадкой.
fn hospital(x: f32, y: f32, s: f32, ts: f32) {
    let (x, y, s) = (x + ts * 0.1, y + ts * 0.1, s - ts * 0.2);
    shadow(x, y, s, s, ts);
    draw_rectangle(x, y, s, s, Color::new(0.78, 0.8, 0.82, 1.0));
    draw_rectangle(x + ts * 0.15, y + ts * 0.15, s - ts * 0.3, s - ts * 0.3, Color::new(0.96, 0.96, 0.97, 1.0));
    let c = vec2(x + s / 2.0, y + s * 0.38);
    let red = Color::new(0.9, 0.15, 0.15, 1.0);
    draw_rectangle(c.x - s * 0.08, c.y - s * 0.24, s * 0.16, s * 0.48, red);
    draw_rectangle(c.x - s * 0.24, c.y - s * 0.08, s * 0.48, s * 0.16, red);
    sign("БОЛЬНИЦА", vec2(x + s / 2.0, y + s * 0.84), s - ts * 0.3, ts, red, WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Машина (2×2) может доехать до каждого участка, который горит, и
    /// дороги связны; середина поля свободна (там машина начинает).
    #[test]
    fn roads_connect_everything() {
        let (w, h) = (26, 26);
        let solid = solid_tiles(w, h);
        let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && !solid.contains(&t);
        // Клетки, где может стоять левый верхний угол машины 2×2.
        let fits = |t: IVec2| free(t) && free(t + ivec2(1, 0)) && free(t + ivec2(0, 1)) && free(t + ivec2(1, 1));
        let start = ivec2(12, 12);
        assert!(fits(start));
        let mut seen = vec![start];
        let mut i = 0;
        while i < seen.len() {
            let c = seen[i];
            for d in [ivec2(1, 0), ivec2(-1, 0), ivec2(0, 1), ivec2(0, -1)] {
                let n = c + d;
                if fits(n) && !seen.contains(&n) {
                    seen.push(n);
                }
            }
            i += 1;
        }
        // Около каждого горящего дома машина может встать вплотную.
        for (t, lot) in lots() {
            if lot.burns() {
                let near = seen.iter().any(|c| {
                    let gap_x = (c.x - (t.x + LOT)).max(t.x - (c.x + 2));
                    let gap_y = (c.y - (t.y + LOT)).max(t.y - (c.y + 2));
                    (gap_x == 0 && gap_y < 0) || (gap_y == 0 && gap_x < 0)
                });
                assert!(near, "к дому {t} не подъехать");
            }
        }
        // Около 20 зданий.
        let buildings = lots().iter().filter(|(_, l)| l.solid()).count();
        assert!((18..=24).contains(&buildings), "{buildings}");
    }
}
