//! «Ёжик идёт домой» — зверёк с колеса «Зверята» (runner_show.rs).
//!
//! Ночь, лес. Ребёнок — ёжик: стрелками собирает по лесу жучков (ёжик —
//! хищник, ест жуков и червяков, а не яблоки) и несёт их к своей норке
//! (тёплый огонёк в другом углу). Пока не собраны все — в норку рано:
//! «Сначала собери жучков!». Над лесом кружит сова, под ней пятно
//! лунного света — куда она смотрит. Сова замечает ёжика, только если он
//! в пятне, идёт и не прячется в кучке листьев. Стоит или в листьях — не
//! видно. Заметила — «Уху!», сова хватает ёжика и уносит (игра кончилась,
//! награды нет). Собрал всех и дошёл до норки — «Ёжик дома!», награда и
//! монетка.
//!
//! Тут ребёнок не охотник, а маленький и осторожный: учимся терпению и
//! тому, как страшно бывает маленьким.

use macroquad::prelude::*;
use crate::entities::direction::Direction;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::runner_show::Mover;

/// Поле — клеток.
const N: i32 = 26;
/// Ёжик ходит клеток в секунду.
const SPEED: f32 = 3.0;
/// Сова делает круг за столько секунд.
const OWL_LAP: f32 = 11.0;
/// Радиус пятна света под совой, клетки.
const LIGHT: f32 = 3.2;
/// Сколько видно «Уху!».
const HOOT: f32 = 1.2;
/// Сколько жучков собрать.
pub const BUGS: usize = 4;
/// Сколько видно «Сначала собери жучков!».
const NUDGE: f32 = 1.8;

pub struct Hedge {
    /// Деревья (клетки, где не пройти).
    trees: Vec<bool>,
    /// Кучки листьев — где можно спрятаться.
    leaves: Vec<IVec2>,
    /// Жучки, которых ещё не собрал.
    pub bugs: Vec<IVec2>,
    /// Только что собрал жучка (для звука).
    pub picked: bool,
    /// «Сначала собери жучков!»: сколько ещё показывать.
    nudge: f32,
    pub me: Mover,
    pub home: IVec2,
    /// Сколько секунд прошло.
    pub t: f32,
    hoot: f32,
    /// Сова поймала: сколько прошло.
    pub lost: Option<f32>,
    /// Сколько стоит на месте (замер — не видно).
    still: f32,
    /// Сова: центр круга, радиусы, где начинает и куда летит.
    owl_c: Vec2,
    owl_r: Vec2,
    owl_phase: f32,
    owl_dir: f32,
    /// Дошёл: сколько прошло.
    pub home_t: Option<f32>,
}

fn idx(c: IVec2) -> usize {
    (c.x + c.y * N) as usize
}

fn inside(c: IVec2) -> bool {
    c.x >= 0 && c.y >= 0 && c.x < N && c.y < N
}

impl Hedge {
    /// Новый лес: ёжик в одном углу, норка — в противоположном, путь есть
    /// всегда; кучки листьев — вдоль пути.
    pub fn new() -> Self {
        loop {
            if let Some(h) = Self::try_new() {
                return h;
            }
        }
    }

    fn try_new() -> Option<Self> {
        let corners = [(ivec2(2, 23), ivec2(23, 2)), (ivec2(23, 23), ivec2(2, 2)), (ivec2(2, 2), ivec2(23, 23)), (ivec2(23, 2), ivec2(2, 23))];
        let (start, home) = corners[rand::gen_range(0, corners.len())];
        let mut trees = vec![false; (N * N) as usize];
        for y in 0..N {
            for x in 0..N {
                let c = ivec2(x, y);
                if rand::gen_range(0, 100) < 18 && (c - start).abs().max_element() > 1 && (c - home).abs().max_element() > 1 {
                    trees[idx(c)] = true;
                }
            }
        }
        // Путь от ёжика до норки (в ширину).
        let mut prev = vec![-1i32; (N * N) as usize];
        let mut q = std::collections::VecDeque::from([start]);
        prev[idx(start)] = idx(start) as i32;
        while let Some(c) = q.pop_front() {
            for d in Direction::all() {
                let n = c + d.vector();
                if inside(n) && !trees[idx(n)] && prev[idx(n)] < 0 {
                    prev[idx(n)] = idx(c) as i32;
                    q.push_back(n);
                }
            }
        }
        if prev[idx(home)] < 0 {
            return None;
        }
        let mut path = vec![home];
        let mut c = idx(home);
        while c != idx(start) {
            c = prev[c] as usize;
            path.push(ivec2(c as i32 % N, c as i32 / N));
        }
        path.reverse();
        if path.len() < 30 {
            return None;
        }
        // Листья: на пути через каждые ~5 клеток, иногда на клетку в сторону.
        let mut leaves = Vec::new();
        for (k, p) in path.iter().enumerate() {
            if k > 2 && k + 3 < path.len() && k % 5 == 0 {
                leaves.push(*p);
            }
        }
        // Жучки: на клетках, куда можно дойти, подальше от начала, норки и
        // друг от друга.
        let mut spots: Vec<IVec2> = (0..N * N)
            .map(|i| ivec2(i % N, i / N))
            .filter(|c| prev[idx(*c)] >= 0 && (*c - start).abs().max_element() >= 5 && (*c - home).abs().max_element() >= 4)
            .collect();
        for i in (1..spots.len()).rev() {
            spots.swap(i, rand::gen_range(0, i + 1));
        }
        let mut bugs: Vec<IVec2> = Vec::new();
        for c in spots {
            if bugs.len() < BUGS && bugs.iter().all(|b| (*b - c).abs().max_element() >= 5) && !leaves.contains(&c) {
                bugs.push(c);
            }
        }
        if bugs.len() < BUGS {
            return None;
        }
        let mut me = Mover::new(start);
        me.left = home.x < start.x;
        let owl_c = vec2(13.0, 13.0) + vec2(rand::gen_range(-2.0, 2.0), rand::gen_range(-2.0, 2.0));
        let owl_r = vec2(rand::gen_range(7.0, 9.5), rand::gen_range(6.0, 9.0));
        Some(Self {
            trees,
            leaves,
            bugs,
            picked: false,
            nudge: 0.0,
            me,
            home,
            t: 0.0,
            hoot: 0.0,
            lost: None,
            still: 0.0,
            owl_c,
            owl_r,
            owl_phase: rand::gen_range(0.0, std::f32::consts::TAU),
            owl_dir: if rand::gen_range(0, 2) == 0 { 1.0 } else { -1.0 },
            home_t: None,
        })
    }

    fn free(&self, c: IVec2) -> bool {
        inside(c) && !self.trees[idx(c)]
    }

    /// Сова (центр, клетки) и куда смотрит — пятно света (центр, клетки).
    fn owl(&self) -> (Vec2, Vec2) {
        let a = self.owl_phase + self.owl_dir * self.t / OWL_LAP * std::f32::consts::TAU;
        let p = self.owl_c + vec2(a.cos() * self.owl_r.x, a.sin() * self.owl_r.y);
        // Смотрит чуть вперёд по ходу полёта.
        let v = vec2(-a.sin() * self.owl_r.x, a.cos() * self.owl_r.y).normalize_or_zero() * self.owl_dir;
        (p, p + v * 1.5)
    }

    /// Спрятался: стоит или сидит в кучке листьев.
    fn hidden(&self) -> bool {
        let cell = if self.me.u < 0.5 { self.me.from } else { self.me.to };
        self.leaves.contains(&cell) || self.still > 0.05
    }

    /// Кадр: `want` — стрелки ребёнка; `skip` — родитель нажал свою кнопку (как
    /// будто дошёл). Вернуть true, когда ёжик только что пришёл домой.
    pub fn tick(&mut self, dt: f32, want: Option<Direction>, skip: bool, ready: bool) -> bool {
        self.t += dt;
        self.hoot = (self.hoot - dt).max(0.0);
        self.nudge = (self.nudge - dt).max(0.0);
        if let Some(h) = &mut self.home_t {
            *h += dt;
            return false;
        }
        if let Some(l) = &mut self.lost {
            *l += dt;
            return false;
        }
        if skip {
            self.home_t = Some(0.0);
            return true;
        }
        if ready {
            return false;
        }
        let was = self.me.pos(1.0);
        let free = |c: IVec2| self.free(c);
        let mut me = self.me;
        me.step(want, SPEED, dt, true, &free);
        self.me = me;
        if (self.me.pos(1.0) - was).length() < 1e-4 {
            self.still += dt;
        } else {
            self.still = 0.0;
        }
        // Сова видит?
        let (_, look) = self.owl();
        let at = self.me.pos(1.0);
        if (at - look).length() < LIGHT && !self.hidden() {
            self.lost = Some(0.0);
            self.hoot = HOOT;
            return false;
        }
        // Жучок под ёжиком — собрал.
        let cell = if self.me.u < 0.5 { self.me.from } else { self.me.to };
        if let Some(i) = self.bugs.iter().position(|b| *b == cell) {
            self.bugs.remove(i);
            self.picked = true;
        }
        if self.me.from == self.home && !self.me.moving() || self.me.to == self.home && self.me.u > 0.6 {
            if self.bugs.is_empty() {
                self.home_t = Some(0.0);
                return true;
            }
            if self.nudge <= 0.0 {
                self.nudge = NUDGE;
            }
        }
        false
    }

    /// Нарисовать лес, листья, норку, сову со светом и ёжика.
    pub fn draw(&self, ts: f32) {
        let field = N as f32 * ts;
        draw_rectangle(0.0, 0.0, field, field, Color::new(0.1, 0.16, 0.14, 1.0));
        // Луна в углу.
        draw_circle(field - ts * 2.2, ts * 2.0, ts * 1.1, Color::new(0.92, 0.9, 0.78, 0.9));
        let (owl, look) = self.owl();
        // Пятно света.
        draw_circle(look.x * ts, look.y * ts, LIGHT * ts, Color::new(0.95, 0.92, 0.7, 0.13));
        draw_circle_lines(look.x * ts, look.y * ts, LIGHT * ts, 2.0, Color::new(0.95, 0.92, 0.7, 0.25));
        for l in &self.leaves {
            let c = (l.as_vec2() + 0.5) * ts;
            for k in 0..5 {
                let a = k as f32 * 1.26;
                draw_circle(c.x + a.cos() * ts * 0.25, c.y + a.sin() * ts * 0.18, ts * 0.28, [Color::new(0.62, 0.38, 0.16, 1.0), Color::new(0.75, 0.5, 0.2, 1.0)][k % 2]);
            }
        }
        // Жучки: мягкое свечение вокруг, чтобы видно было ночью.
        for (k, b) in self.bugs.iter().enumerate() {
            let c = (b.as_vec2() + 0.5) * ts;
            let glow = 0.18 + 0.08 * (self.t * 3.0 + k as f32).sin();
            draw_circle(c.x, c.y, ts * 0.9, Color::new(0.7, 1.0, 0.6, glow));
            draw_bug(c, ts * 1.1, self.t + k as f32);
        }
        // Норка: холмик, тёмный вход, тёплый огонёк (ярче, когда все
        // жучки собраны — пора домой).
        let h = (self.home.as_vec2() + 0.5) * ts;
        let warm = if self.bugs.is_empty() { 0.3 + 0.1 * (self.t * 4.0).sin() } else { 0.12 };
        draw_circle(h.x, h.y, ts * 1.5, Color::new(0.95, 0.75, 0.35, warm));
        draw_circle(h.x, h.y, ts * 0.9, Color::new(0.45, 0.32, 0.2, 1.0));
        draw_circle(h.x, h.y + ts * 0.15, ts * 0.45, Color::new(0.12, 0.08, 0.05, 1.0));
        draw_circle(h.x, h.y + ts * 0.15, ts * 0.15, Color::new(1.0, 0.8, 0.4, 0.8));
        for y in 0..N {
            for x in 0..N {
                if self.trees[idx(ivec2(x, y))] {
                    let c = (vec2(x as f32, y as f32) + 0.5) * ts;
                    draw_circle(c.x, c.y, ts * 0.62, Color::new(0.08, 0.26, 0.15, 1.0));
                    draw_circle(c.x - ts * 0.12, c.y - ts * 0.12, ts * 0.32, Color::new(0.14, 0.36, 0.2, 1.0));
                }
            }
        }
        // Ёжик покрупнее, под ним мягкий кружок — чтобы сразу найти себя.
        // Сова поймала — летит к ёжику, хватает и уносит вверх.
        let mut p = self.me.pos(ts);
        let mut owl = owl;
        if let Some(l) = self.lost {
            let grab = (l / 0.5).min(1.0);
            owl = owl.lerp(p / ts - vec2(0.0, 0.6), grab);
            if l > 0.5 {
                let up = (l - 0.5) * 4.0;
                owl -= vec2(0.0, up);
                p -= vec2(0.0, up * ts);
            }
        } else {
            draw_circle(p.x, p.y, ts * 1.1, Color::new(1.0, 0.9, 0.6, 0.12));
        }
        draw_hedgehog(p, ts * 2.0, self.lost.is_some(), self.hidden() && self.lost.is_none());
        draw_owl(owl * ts, ts * 1.8, self.t);
        if self.hoot > 0.0 {
            let o = owl * ts;
            draw_text_nice("Уху!", o.x + ts * 0.9, o.y - ts * 0.6, ts * 1.0, Color::new(1.0, 0.95, 0.8, 1.0));
        }
        if self.nudge > 0.0 {
            let m = "Сначала собери жучков!";
            let d = measure_text_nice(m, None, (ts * 0.9) as u16, 1.0);
            let q = self.me.pos(ts);
            let x = (q.x - d.width / 2.0).clamp(ts * 0.3, field - d.width - ts * 0.3);
            draw_rectangle(x - ts * 0.2, q.y - ts * 2.3, d.width + ts * 0.4, ts * 1.2, Color::new(0.0, 0.0, 0.0, 0.5));
            draw_text_nice(m, x, q.y - ts * 1.4, ts * 0.9, Color::new(1.0, 0.9, 0.5, 1.0));
        }
        // Счётчик сверху.
        let txt = format!("Жучки: {} из {}", BUGS - self.bugs.len(), BUGS);
        let d = measure_text_nice(&txt, None, (ts * 0.9) as u16, 1.0);
        draw_rectangle(field / 2.0 - d.width / 2.0 - ts * 0.3, ts * 2.2, d.width + ts * 0.6, ts * 1.2, Color::new(0.0, 0.0, 0.0, 0.4));
        draw_text_nice(&txt, field / 2.0 - d.width / 2.0, ts * 3.05, ts * 0.9, Color::new(0.75, 1.0, 0.6, 1.0));
    }
}

/// Жучок сверху: зелёная блестящая спинка с полоской, головка, лапки
/// (чуть шевелятся).
pub fn draw_bug(c: Vec2, s: f32, t: f32) {
    let leg = Color::new(0.12, 0.1, 0.08, 1.0);
    let w = (t * 8.0).sin() * s * 0.03;
    for k in [-1.0f32, 1.0] {
        for (j, y) in [-0.12f32, 0.02, 0.16].iter().enumerate() {
            let sw = if j % 2 == 0 { w } else { -w };
            draw_line(c.x + k * s * 0.12, c.y + y * s, c.x + k * s * 0.3, c.y + y * s + sw + s * 0.05, s * 0.04, leg);
        }
    }
    draw_ellipse(c.x, c.y + s * 0.03, s * 0.2, s * 0.26, 0.0, Color::new(0.15, 0.55, 0.3, 1.0));
    draw_line(c.x, c.y - s * 0.18, c.x, c.y + s * 0.28, s * 0.03, Color::new(0.05, 0.25, 0.12, 1.0));
    draw_circle(c.x - s * 0.07, c.y - s * 0.05, s * 0.05, Color::new(0.7, 1.0, 0.8, 0.7));
    draw_circle(c.x, c.y - s * 0.24, s * 0.1, Color::new(0.08, 0.15, 0.1, 1.0));
}

/// Ёжик сбоку (мордой вправо): колючая спинка, светлая мордочка. Клубком —
/// колючий шарик; спрятался — полупрозрачный.
pub fn draw_hedgehog(c: Vec2, s: f32, curled: bool, hidden: bool) {
    let a = if hidden { 0.45 } else { 1.0 };
    let spike = Color::new(0.38, 0.27, 0.18, a);
    let body = Color::new(0.55, 0.42, 0.3, a);
    let face = Color::new(0.85, 0.72, 0.55, a);
    if curled {
        for k in 0..12 {
            let ang = k as f32 / 12.0 * std::f32::consts::TAU;
            let d = Vec2::from_angle(ang);
            draw_triangle(c + d * s * 0.42, c + d.perp() * s * 0.12 + d * s * 0.3, c - d.perp() * s * 0.12 + d * s * 0.3, spike);
        }
        draw_circle(c.x, c.y, s * 0.33, body);
        return;
    }
    // Колючки по спинке.
    for k in 0..7 {
        let ang = std::f32::consts::PI * (1.05 + 0.13 * k as f32);
        let d = Vec2::from_angle(ang);
        let b = c + vec2(-s * 0.05, s * 0.05);
        draw_triangle(b + d * s * 0.48, b + d.perp() * s * 0.1 + d * s * 0.25, b - d.perp() * s * 0.1 + d * s * 0.25, spike);
    }
    draw_ellipse(c.x - s * 0.05, c.y + s * 0.05, s * 0.36, s * 0.24, 0.0, spike);
    // Мордочка, нос, глаз, лапки.
    draw_triangle(c + vec2(s * 0.15, -s * 0.08), c + vec2(s * 0.15, s * 0.2), c + vec2(s * 0.48, s * 0.12), face);
    draw_circle(c.x + s * 0.48, c.y + s * 0.12, s * 0.05, Color::new(0.1, 0.08, 0.06, a));
    draw_circle(c.x + s * 0.28, c.y + s * 0.04, s * 0.035, Color::new(0.1, 0.08, 0.06, a));
    for x in [-0.2f32, 0.12] {
        draw_circle(c.x + x * s, c.y + s * 0.28, s * 0.06, body);
    }
}

/// Сова сверху: крылья, круглая голова, большие глаза.
pub fn draw_owl(c: Vec2, s: f32, t: f32) {
    let flap = (t * 3.0).sin() * 0.08;
    let wing = Color::new(0.45, 0.36, 0.28, 1.0);
    for k in [-1.0f32, 1.0] {
        draw_ellipse(c.x + k * s * 0.38, c.y + s * 0.05, s * 0.3, s * (0.14 + flap), k * 0.3, wing);
    }
    draw_circle(c.x, c.y + s * 0.08, s * 0.24, Color::new(0.58, 0.47, 0.36, 1.0));
    draw_circle(c.x, c.y - s * 0.16, s * 0.2, Color::new(0.62, 0.5, 0.38, 1.0));
    for k in [-1.0f32, 1.0] {
        draw_circle(c.x + k * s * 0.08, c.y - s * 0.17, s * 0.075, Color::new(1.0, 0.85, 0.3, 1.0));
        draw_circle(c.x + k * s * 0.08, c.y - s * 0.17, s * 0.035, Color::new(0.1, 0.08, 0.05, 1.0));
    }
    draw_triangle(c + vec2(-s * 0.03, -s * 0.1), c + vec2(s * 0.03, -s * 0.1), c + vec2(0.0, -s * 0.04), Color::new(0.9, 0.7, 0.3, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Лес проходим, листья — на проходимых клетках. Ёжик, который идёт к
    /// норке не прячась, часто попадается сове; осторожный (замирает, когда
    /// свет близко) обычно доходит.
    #[test]
    fn careful_hedgehog_gets_home() {
        let run = |careful: bool| {
            let mut h = Hedge::new();
            assert!(h.free(h.home) && h.free(h.me.from));
            assert!(h.leaves.iter().all(|l| h.free(*l)));
            assert!(h.bugs.len() == BUGS && h.bugs.iter().all(|b| h.free(*b)));
            let mut t = 0.0;
            let dt = 1.0 / 30.0;
            while h.home_t.is_none() && h.lost.is_none() && t < 240.0 {
                // Цель: ближайший жучок, собрал всех — норка.
                let goal = h.bugs.iter().copied().min_by_key(|b| (*b - h.me.to).abs().element_sum()).unwrap_or(h.home);
                let mut dist = vec![-1i32; (N * N) as usize];
                let mut q = std::collections::VecDeque::from([goal]);
                dist[idx(goal)] = 0;
                while let Some(c) = q.pop_front() {
                    for d in Direction::all() {
                        let n = c + d.vector();
                        if h.free(n) && dist[idx(n)] < 0 {
                            dist[idx(n)] = dist[idx(c)] + 1;
                            q.push_back(n);
                        }
                    }
                }
                let at = h.me.to;
                let (_, look) = h.owl();
                let danger = careful && (h.me.pos(1.0) - look).length() < LIGHT + 3.5;
                let want = if danger {
                    None
                } else if at == goal {
                    Some(h.me.dir)
                } else {
                    Direction::all().into_iter().filter(|d| h.free(at + d.vector())).min_by_key(|d| dist[idx(at + d.vector())])
                };
                h.tick(dt, want, false, false);
                t += dt;
            }
            h.home_t.is_some()
        };
        let careless = (0..30).filter(|_| run(false)).count();
        let careful = (0..30).filter(|_| run(true)).count();
        assert!(careful >= 20, "осторожный доходит: {careful}/30");
        assert!(careless < careful, "неосторожный попадается чаще: {careless} против {careful}");
    }
}
