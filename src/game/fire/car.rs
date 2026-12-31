//! Пожарный: «Горит машина». На улице стоит горящая машина. Водой её не
//! потушить (вода только раздувает огонь — «Водой машину не потушить!»),
//! нужна пена: сначала заехать к бочке с пеной (стрелка ведёт туда), бак
//! наполняется пеной — и тушить. Пена кончилась — снова к бочке (гидрант
//! даёт только воду). Машина горит долго, но если не тушить, сгорает
//! (штраф, как за домик).
//!
//! Мусорные баки («Горят баки») — то же устройство, только маленькие, во
//! дворах, и гасятся обычной водой.

use super::*;

/// Горящая машина сгорает совсем за столько секунд.
pub const CAR_BURN: f32 = 40.0;
/// Горящий бак сгорает совсем за столько секунд.
pub const BIN_BURN: f32 = 35.0;
/// Сколько баков горит.
pub const BINS: usize = 3;
/// Бочка с пеной заправляет, если центр машины ближе стольких клеток.
pub const FOAM_REACH: f32 = 1.6;

/// Машина на улице: центр и размер (клетки), огонь, сколько простоит.
pub struct CarFire {
    pub at: Vec2,
    pub size: Vec2,
    pub fire: f32,
    pub hp: f32,
    pub out: Option<f32>,
    pub burnt: Option<f32>,
    /// Потушила подмога.
    pub missed: bool,
    /// Где на машину попала пена (остаётся белыми хлопьями).
    pub foam: Vec<Vec2>,
    /// Это мусорный бак (гасится водой), а не машина.
    pub bin: bool,
}

impl CarFire {
    pub fn rect(&self, ts: f32) -> Rect {
        let c = self.at * ts;
        let s = self.size * ts;
        Rect::new(c.x - s.x / 2.0, c.y - s.y / 2.0, s.x, s.y)
    }
}

/// Сюжет «Горит машина»: машина на прямом участке улицы подальше от
/// начала, бочка с пеной — на улице недалеко от начала. Клетки — центры
/// (в тайлах).
pub fn place(l: &town::Layout) -> (CarFire, Vec2) {
    let roads: Vec<IVec2> = (0..town::GRID * town::GRID).map(|i| ivec2(i % town::GRID, i / town::GRID)).filter(|c| l.road(*c)).collect();
    let far = |c: &IVec2, k: i32| (*c - town::START).abs().element_sum() >= k;
    // Прямой участок: дорога слева и справа (машина вдоль) или сверху и снизу.
    let straight: Vec<(IVec2, bool)> = roads
        .iter()
        .filter(|c| far(c, 4))
        .filter_map(|c| {
            if l.road(*c + IVec2::X) && l.road(*c - IVec2::X) {
                Some((*c, true))
            } else if l.road(*c + IVec2::Y) && l.road(*c - IVec2::Y) {
                Some((*c, false))
            } else {
                None
            }
        })
        .collect();
    let any: Vec<(IVec2, bool)> = roads.iter().filter(|c| far(c, 3)).map(|c| (*c, true)).collect();
    let pool = if straight.is_empty() { &any } else { &straight };
    let (cell, along_x) = pool[rand::gen_range(0, pool.len())];
    let center = |c: IVec2| (c * town::CELL).as_vec2() + vec2(1.0, 1.0);
    let size = if along_x { vec2(2.6, 1.5) } else { vec2(1.5, 2.6) };
    let car = CarFire { at: center(cell), size, fire: 0.7, hp: 1.0, out: None, burnt: None, missed: false, foam: Vec::new(), bin: false };
    // Бочка: 2–3 клетки от начала, не на машине.
    let near: Vec<IVec2> = roads.iter().copied().filter(|c| *c != cell && (2..=3).contains(&(*c - town::START).abs().element_sum())).collect();
    let near = if near.is_empty() { roads.iter().copied().filter(|c| *c != cell).collect() } else { near };
    let barrel = center(near[rand::gen_range(0, near.len())]);
    (car, barrel)
}

/// Баки: во дворах или скверах вплотную к улице (чтобы достала струя),
/// подальше от начала и друг от друга.
pub fn place_bins(l: &town::Layout) -> Vec<CarFire> {
    let mut cells: Vec<IVec2> = (0..town::GRID * town::GRID)
        .map(|i| ivec2(i % town::GRID, i / town::GRID))
        .filter(|c| matches!(l.at(*c), Some(town::Ground::Yard) | Some(town::Ground::Park)))
        .filter(|c| [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y].iter().any(|d| l.road(*c + *d)))
        .filter(|c| (*c - town::START).abs().element_sum() >= 3)
        .collect();
    for i in (1..cells.len()).rev() {
        cells.swap(i, rand::gen_range(0, i + 1));
    }
    let mut out: Vec<IVec2> = Vec::new();
    for c in cells {
        if out.len() < BINS && out.iter().all(|o| (*o - c).abs().element_sum() >= 3) {
            out.push(c);
        }
    }
    out.into_iter()
        .map(|c| CarFire { at: (c * town::CELL).as_vec2() + vec2(1.0, 1.0), size: vec2(1.3, 1.3), fire: 0.6, hp: 1.0, out: None, burnt: None, missed: false, foam: Vec::new(), bin: true })
        .collect()
}

/// Мусорный бак сверху: зелёный бак с крышкой; горит — огонь сверху;
/// сгорел — чёрное пятно.
fn draw_bin(b: &CarFire, ts: f32, t: f32) {
    let r = b.rect(ts);
    let c = r.center();
    if b.burnt.is_some() {
        draw_circle(c.x, c.y, r.w * 0.6, Color::new(0.15, 0.14, 0.13, 1.0));
        return;
    }
    draw_rectangle(r.x + ts * 0.1, r.y + ts * 0.12, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.25));
    let k = 1.0 - b.hp.clamp(0.0, 1.0);
    let body = Color::new(0.2 + 0.1 * (1.0 - k), 0.5 * (1.0 - k * 0.7), 0.3 * (1.0 - k * 0.7), 1.0);
    draw_rectangle(r.x, r.y, r.w, r.h, body);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.1, Color::new(0.1, 0.25, 0.15, 1.0));
    for x in [0.3f32, 0.5, 0.7] {
        draw_line(r.x + r.w * x, r.y + r.h * 0.2, r.x + r.w * x, r.y + r.h * 0.85, ts * 0.06, Color::new(0.1, 0.3, 0.15, 1.0));
    }
    if b.fire > 0.0 {
        draw_fire(vec2(c.x, c.y + r.h * 0.1), r.w * (0.9 + 0.6 * b.fire), b.fire, t);
    }
}

/// Горящая машина: кузов, крыша, стёкла; горит — темнеет, сверху огонь;
/// сгорела — чёрный остов; на ней хлопья пены. (Бак — `draw_bin`.)
pub fn draw_car_fire(car: &CarFire, ts: f32, t: f32) {
    if car.bin {
        draw_bin(car, ts, t);
        return;
    }
    let r = car.rect(ts);
    let along_x = r.w >= r.h;
    if car.burnt.is_some() {
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.15, 0.14, 0.14, 1.0));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.12, Color::new(0.35, 0.3, 0.28, 1.0));
        let c = r.center();
        draw_rectangle(c.x - r.w * 0.25, c.y - r.h * 0.25, r.w * 0.5, r.h * 0.5, Color::new(0.05, 0.05, 0.05, 1.0));
        return;
    }
    let k = 1.0 - car.hp.clamp(0.0, 1.0);
    let body = Color::new(0.25 + 0.1 * (1.0 - k), 0.45 * (1.0 - k * 0.7), 0.85 * (1.0 - k * 0.7), 1.0);
    draw_rectangle(r.x + ts * 0.1, r.y + ts * 0.12, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.25));
    draw_rectangle(r.x, r.y, r.w, r.h, body);
    let c = r.center();
    let roof = if along_x { vec2(r.w * 0.45, r.h * 0.8) } else { vec2(r.w * 0.8, r.h * 0.45) };
    draw_rectangle(c.x - roof.x / 2.0, c.y - roof.y / 2.0, roof.x, roof.y, Color::new(body.r * 0.8, body.g * 0.8, body.b * 0.8, 1.0));
    // Колёса.
    for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let p = if along_x { vec2(c.x + dx * r.w * 0.32, c.y + dy * r.h * 0.5) } else { vec2(c.x + dx * r.w * 0.5, c.y + dy * r.h * 0.32) };
        draw_circle(p.x, p.y, ts * 0.22, Color::new(0.1, 0.1, 0.1, 1.0));
    }
    if k > 0.0 {
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.08, 0.05, 0.04, 0.5 * k));
    }
    for f in &car.foam {
        draw_circle(f.x, f.y, ts * 0.28, Color::new(1.0, 1.0, 1.0, 0.92));
    }
    if car.fire > 0.0 {
        let s = r.w.max(r.h);
        draw_fire(vec2(c.x, c.y + s * 0.15), s * (0.55 + 0.5 * car.fire), car.fire, t);
    }
}

/// Бочка с пеной: жёлтая бочка с надписью «ПЕНА» и шапкой пены.
pub fn draw_barrel(at: Vec2, ts: f32, t: f32) {
    let c = at * ts;
    let (w, h) = (ts * 1.3, ts * 1.6);
    draw_circle(c.x, c.y, ts * 1.4, Color::new(1.0, 1.0, 0.6, 0.15 + 0.08 * (t * 3.0).sin()));
    draw_rectangle(c.x - w / 2.0, c.y - h / 2.0, w, h, Color::new(0.95, 0.75, 0.15, 1.0));
    for y in [-0.25f32, 0.25] {
        draw_rectangle(c.x - w / 2.0, c.y + y * h - ts * 0.05, w, ts * 0.1, Color::new(0.6, 0.45, 0.1, 1.0));
    }
    for k in 0..4 {
        draw_circle(c.x - w * 0.35 + k as f32 * w * 0.23, c.y - h / 2.0, ts * 0.25, WHITE);
    }
    let m = "ПЕНА";
    let d = measure_text_nice(m, None, (ts * 0.45) as u16, 1.0);
    draw_text_nice(m, c.x - d.width / 2.0, c.y + d.height / 2.0, ts * 0.45, Color::new(0.35, 0.2, 0.05, 1.0));
}
