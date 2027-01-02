//! Бонус «Вертолёт» (лёгкий режим): выпадает, только когда врагов на поле
//! много (`heli_min_enemies` и больше).
//!
//! Взял — снизу вверх через всё поле пролетает вертолёт (над колонной
//! того, кто взял). На середине пути он один раз даёт залп: по ракете в
//! каждого врага на поле, включая бонусных и усыплённых. Ракеты
//! самонаводящиеся и летят не по прямой: вылетают в стороны, виляют и
//! по дуге догоняют цель. Попала — враг взрывается; очки — тому, кто взял
//! вертолёт; из бонусного врага выпадает бонус, как от пули.

use macroquad::prelude::*;
use crate::sound::Sfx;
use super::state::Game;

/// Сколько секунд вертолёт летит через поле.
const FLY: f32 = 3.6;
/// Скорость ракеты, тайлов в секунду, и как быстро она поворачивает к цели.
const MISSILE_SPEED: f32 = 9.0;
const TURN: f32 = 4.0;
/// Не догнала за столько секунд — всё равно попала (чтобы никто не ушёл).
const MISSILE_MAX: f32 = 3.0;

pub struct Heli {
    /// Кто взял (ему очки).
    pub owner: usize,
    /// Колонна полёта (центр по x) и сколько прошло, секунд.
    pub x: f32,
    pub t: f32,
    pub fired: bool,
    pub missiles: Vec<Missile>,
}

pub struct Missile {
    pub pos: Vec2,
    /// Куда смотрит, радианы.
    pub ang: f32,
    /// id врага-цели.
    pub target: u32,
    pub age: f32,
    pub seed: f32,
    /// Дымный след: последние точки.
    pub trail: Vec<Vec2>,
}

impl Heli {
    /// Где сейчас вертолёт (центр).
    fn center(&self, field: Vec2, s: f32) -> Vec2 {
        let u = (self.t / FLY).clamp(0.0, 1.0);
        vec2(self.x, field.y + s - u * (field.y + 2.0 * s))
    }
}

impl Game {
    /// Взяли вертолёт: летит над колонной взявшего. Уже летит — ещё один
    /// не нужен (просто очки за бонус).
    pub(crate) fn start_heli(&mut self, pi: usize) {
        if self.heli.is_some() {
            return;
        }
        let field_w = self.map.width as f32 * self.tile_size;
        let s = self.tank_size * 1.6;
        let x = self
            .players
            .get(pi)
            .map(|p| p.tank.pos.x + p.tank.size / 2.0)
            .unwrap_or(field_w / 2.0)
            .clamp(s, field_w - s);
        self.heli = Some(Heli { owner: pi, x, t: 0.0, fired: false, missiles: Vec::new() });
    }

    pub(crate) fn heli_step(&mut self, dt: f32) {
        let Some(mut h) = self.heli.take() else { return };
        let ts = self.tile_size;
        let field = vec2(self.map.width as f32, self.map.height as f32) * ts;
        let s = self.tank_size * 1.6;
        h.t += dt;
        let c = h.center(field, s);
        // Залп на середине поля: по ракете в каждого живого врага.
        if !h.fired && c.y < field.y * 0.6 {
            h.fired = true;
            let targets: Vec<u32> = self.enemies.iter().filter(|e| e.alive).map(|e| e.id).collect();
            for (i, id) in targets.into_iter().enumerate() {
                // Вылетают по очереди то влево, то вправо, немного вверх.
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let ang = -std::f32::consts::FRAC_PI_2 + side * rand::gen_range(0.9, 1.6);
                let pos = c + vec2(side * s * 0.35, 0.0);
                h.missiles.push(Missile { pos, ang, target: id, age: -(i as f32) * 0.05, seed: rand::gen_range(0.0, 100.0), trail: Vec::new() });
            }
            if !h.missiles.is_empty() {
                self.sfx.push(Sfx::Shot);
            }
        }
        let owner = h.owner;
        let mut hits: Vec<u32> = Vec::new();
        for m in h.missiles.iter_mut() {
            m.age += dt;
            if m.age < 0.0 {
                // Ещё не вылетела — висит у вертолёта.
                m.pos = c;
                continue;
            }
            // Цель погибла раньше — к ближайшему живому врагу.
            let alive = |id: u32| self.enemies.iter().any(|e| e.alive && e.id == id);
            if !alive(m.target) {
                let near = self
                    .enemies
                    .iter()
                    .filter(|e| e.alive)
                    .min_by(|a, b| (a.pos - m.pos).length().total_cmp(&(b.pos - m.pos).length()));
                match near {
                    Some(e) => m.target = e.id,
                    None => {
                        m.age = f32::MAX;
                        continue;
                    }
                }
            }
            let Some(e) = self.enemies.iter().find(|e| e.id == m.target) else { continue };
            let goal = e.pos + vec2(e.size, e.size) / 2.0;
            let to = goal - m.pos;
            // Поворачиваем к цели не сразу, да ещё и виляем — дуга, не прямая.
            let want = to.y.atan2(to.x);
            let mut d = want - m.ang;
            while d > std::f32::consts::PI {
                d -= std::f32::consts::TAU;
            }
            while d < -std::f32::consts::PI {
                d += std::f32::consts::TAU;
            }
            let turn = TURN * (1.0 + m.age * 2.0);
            m.ang += d.clamp(-turn * dt, turn * dt) + (m.age * 9.0 + m.seed).sin() * 2.2 * dt;
            m.pos += Vec2::from_angle(m.ang) * MISSILE_SPEED * ts * dt;
            m.trail.push(m.pos);
            if m.trail.len() > 14 {
                m.trail.remove(0);
            }
            if to.length() < e.size * 0.45 || m.age > MISSILE_MAX {
                hits.push(m.target);
                m.age = f32::MAX;
            }
        }
        h.missiles.retain(|m| m.age != f32::MAX);
        for id in hits {
            let Some(e) = self.enemies.iter_mut().find(|e| e.id == id && e.alive) else { continue };
            e.hp = 0;
            e.alive = false;
            if e.is_bonus {
                e.is_bonus = false;
                self.heli_bonuses += 1;
            }
            let at = e.pos + vec2(e.size, e.size) / 2.0;
            if let Some(kind) = e.kind {
                if let Some(p) = self.players.get_mut(owner) {
                    p.kills[kind.index()] += 1;
                }
                self.award(owner, kind.score(), at);
            }
        }
        // Улетел за верх и все ракеты попали — всё.
        if h.t < FLY || !h.missiles.is_empty() {
            self.heli = Some(h);
        }
    }

    pub(crate) fn draw_heli(&self) {
        let Some(h) = &self.heli else { return };
        let field = vec2(self.map.width as f32, self.map.height as f32) * self.tile_size;
        let s = self.tank_size * 1.6;
        let t = get_time() as f32;
        for m in &h.missiles {
            if m.age >= 0.0 {
                draw_missile(m, self.tank_size);
            }
        }
        if h.t < FLY {
            draw_helicopter(h.center(field, s), s, t);
        }
    }
}

/// Ракета: дымный след, огонёк сзади, белый корпус с красным носом.
fn draw_missile(m: &Missile, ts: f32) {
    let n = m.trail.len();
    for (i, p) in m.trail.iter().enumerate() {
        let k = i as f32 / n.max(1) as f32;
        draw_circle(p.x, p.y, ts * (0.06 + 0.1 * (1.0 - k)), Color::new(0.85, 0.85, 0.85, 0.5 * k));
    }
    let d = Vec2::from_angle(m.ang);
    let len = ts * 0.4;
    let tail = m.pos - d * len * 0.5;
    let nose = m.pos + d * len * 0.5;
    let flame = tail - d * ts * (0.12 + 0.06 * (m.age * 40.0).sin().abs());
    draw_line(tail.x, tail.y, flame.x, flame.y, ts * 0.1, ORANGE);
    draw_line(tail.x, tail.y, nose.x, nose.y, ts * 0.12, WHITE);
    draw_circle(nose.x, nose.y, ts * 0.065, RED);
}

/// Вертолёт сверху (носом вверх): тень, хвост с винтиком, корпус, кабина,
/// полозья, ракеты по бокам и большой крутящийся винт.
pub fn draw_helicopter(c: Vec2, s: f32, t: f32) {
    draw_helicopter_ex(c, s, t, true);
}

/// Вертолёт; `rockets` — с ракетами по бокам (боевой), иначе пожарный —
/// без ракет.
pub fn draw_helicopter_ex(c: Vec2, s: f32, t: f32, rockets: bool) {
    let red = Color::new(0.9, 0.2, 0.2, 1.0);
    let dark = Color::new(0.6, 0.1, 0.1, 1.0);
    let grey = Color::new(0.25, 0.25, 0.28, 1.0);
    // Тень на земле.
    draw_ellipse(c.x + s * 0.25, c.y + s * 0.3, s * 0.22, s * 0.3, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
    // Полозья.
    for k in [-1.0f32, 1.0] {
        draw_line(c.x + k * s * 0.2, c.y - s * 0.22, c.x + k * s * 0.2, c.y + s * 0.2, s * 0.03, grey);
    }
    // Хвост и хвостовой винт.
    draw_line(c.x, c.y + s * 0.1, c.x, c.y + s * 0.55, s * 0.07, red);
    draw_triangle(c + vec2(0.0, s * 0.45), c + vec2(-s * 0.1, s * 0.58), c + vec2(s * 0.1, s * 0.58), dark);
    let a = t * 50.0;
    let tr = vec2(0.0, a.cos()) * s * 0.08;
    let tp = c + vec2(s * 0.06, s * 0.55);
    draw_line(tp.x - tr.x, tp.y - tr.y, tp.x + tr.x, tp.y + tr.y, s * 0.025, grey);
    // Ракеты по бокам.
    for k in [-1.0f32, 1.0].into_iter().filter(|_| rockets) {
        draw_line(c.x + k * s * 0.27, c.y - s * 0.1, c.x + k * s * 0.27, c.y + s * 0.08, s * 0.05, WHITE);
        draw_circle(c.x + k * s * 0.27, c.y - s * 0.11, s * 0.025, RED);
    }
    // Корпус и кабина.
    draw_ellipse(c.x, c.y, s * 0.17, s * 0.26, 0.0, red);
    draw_ellipse(c.x, c.y - s * 0.12, s * 0.12, s * 0.1, 0.0, Color::new(0.6, 0.85, 1.0, 1.0));
    draw_circle(c.x - s * 0.04, c.y - s * 0.15, s * 0.025, WHITE);
    // Большой винт: прозрачный диск и две лопасти.
    draw_circle(c.x, c.y, s * 0.55, Color::new(1.0, 1.0, 1.0, 0.12));
    let r = t * 25.0;
    for k in 0..2 {
        let v = Vec2::from_angle(r + k as f32 * std::f32::consts::FRAC_PI_2) * s * 0.55;
        draw_line(c.x - v.x, c.y - v.y, c.x + v.x, c.y + v.y, s * 0.05, Color::new(0.15, 0.15, 0.15, 0.85));
    }
    draw_circle(c.x, c.y, s * 0.05, grey);
}
