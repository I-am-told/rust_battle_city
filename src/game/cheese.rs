//! «Мышка-воришка сыра» — зверёк с колеса «Зверята» (runner_show.rs).
//!
//! Кухня сверху. Ребёнок — мышка: из норки у стены собирает кусочки сыра
//! и возвращается в норку. Посередине спит кот, вокруг него — тихий круг
//! (пунктир). Внутри круга нельзя бежать без остановки: пока мышка
//! бежит, кот ворочается (над ним «з-з-з» всё меньше); постоял тихо —
//! снова крепко спит. Под столом мышку не слышно. Разбудила — «Мяу!»,
//! кот прыгает и ловит мышку (игра кончилась, награды нет). Весь сыр в
//! норке — «Мышка дома с сыром!», награда и монетка.
//!
//! Учимся осторожности: идти чуть-чуть, замереть, ещё чуть-чуть.

use macroquad::prelude::*;
use crate::entities::direction::Direction;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::runner_show::Mover;

/// Поле — клеток.
const N: i32 = 26;
/// Мышка бегает клеток в секунду.
const SPEED: f32 = 3.2;
/// Тихий круг вокруг кота (клетки).
const QUIET: f32 = 5.0;
/// Сколько можно бежать в круге без остановки (дальше — проснётся).
const WAKE: f32 = 2.0;
/// Стоит тихо — «шум» убывает так быстро (в секунду).
const CALM: f32 = 1.5;
/// Кусочков сыра.
const CRUMBS: usize = 5;

pub struct Cheese {
    pub me: Mover,
    pub hole: IVec2,
    /// Мебель, сквозь которую не пройти (плита, холодильник, диван).
    solid: Vec<Rect>,
    /// Стол: под ним можно ходить, и там не слышно.
    table: Rect,
    crumbs: Vec<IVec2>,
    /// Сколько сыра уже у мышки.
    pub got: usize,
    cat: Vec2,
    /// «Шум»: сколько набегала в тихом круге (до `WAKE` — проснётся).
    noise: f32,
    /// Кот не спит: сколько ещё.
    /// Кот проснулся и поймал мышку: сколько прошло.
    pub lost: Option<f32>,
    /// Сколько раз будила.
    pub t: f32,
    /// Пришла домой со всем сыром: сколько прошло.
    pub home_t: Option<f32>,
    /// Только что взяла кусочек / разбудила кота (звук — в runner_show).
    pub picked: bool,
    pub meowed: bool,
}

impl Cheese {
    pub fn new() -> Self {
        loop {
            if let Some(c) = Self::try_new() {
                return c;
            }
        }
    }

    fn try_new() -> Option<Self> {
        // Норка — в нижней стене, в случайном месте; кот — посередине.
        let hole = ivec2(rand::gen_range(3, 23), N - 2);
        let cat = vec2(rand::gen_range(10.0, 16.0), rand::gen_range(10.0, 14.0));
        let solid = vec![
            Rect::new(1.0, 1.0, 6.0, 3.0),   // плита и шкафчики
            Rect::new(20.0, 1.0, 5.0, 4.0),  // холодильник
            Rect::new(1.0, 16.0, 3.0, 7.0),  // диванчик у стены
        ];
        let table = Rect::new(rand::gen_range(16.0, 19.0), rand::gen_range(15.0, 18.0), 5.0, 3.0);
        let mut c = Self {
            me: Mover::new(hole),
            hole,
            solid,
            table,
            crumbs: Vec::new(),
            got: 0,
            cat,
            noise: 0.0,
            lost: None,
            t: 0.0,
            home_t: None,
            picked: false,
            meowed: false,
        };
        // Сыр: 2 кусочка в тихом круге, остальные — где угодно подальше от норки.
        let mut tries = 0;
        while c.crumbs.len() < CRUMBS && tries < 2000 {
            tries += 1;
            let p = ivec2(rand::gen_range(1, N - 1), rand::gen_range(1, N - 2));
            let d_cat = (p.as_vec2() + 0.5 - cat).length();
            let want_inside = c.crumbs.len() < 2;
            if !c.free(p) || (p - hole).abs().element_sum() < 6 || d_cat < 2.0 || (want_inside && d_cat > QUIET - 1.0) || (!want_inside && d_cat < QUIET) {
                continue;
            }
            if c.crumbs.iter().any(|q| (*q - p).abs().element_sum() < 4) {
                continue;
            }
            c.crumbs.push(p);
        }
        (c.crumbs.len() == CRUMBS).then_some(c)
    }

    /// Можно ли в клетку: не стена, не мебель, не сам кот.
    fn free(&self, p: IVec2) -> bool {
        let inside = p.x >= 1 && p.y >= 1 && p.x < N - 1 && p.y < N - 1;
        let c = p.as_vec2() + 0.5;
        inside && !self.solid.iter().any(|r| r.contains(c)) && (c - self.cat).length() > 1.4
    }

    fn cell(&self) -> IVec2 {
        if self.me.u < 0.5 { self.me.from } else { self.me.to }
    }

    /// Кадр: `want` — стрелки ребёнка, `skip` — родитель нажал свою кнопку (как
    /// будто всё собрала). Вернуть true, когда только что пришла домой со
    /// всем сыром.
    pub fn tick(&mut self, dt: f32, want: Option<Direction>, skip: bool, ready: bool) -> bool {
        self.t += dt;
        if let Some(h) = &mut self.home_t {
            *h += dt;
            return false;
        }
        if let Some(l) = &mut self.lost {
            *l += dt;
            return false;
        }
        if skip {
            self.got += self.crumbs.len();
            self.crumbs.clear();
            self.home_t = Some(0.0);
            return true;
        }
        if ready {
            return false;
        }
        let was = self.me.pos(1.0);
        let mut me = self.me;
        let free = |p: IVec2| self.free(p);
        me.step(want, SPEED, dt, true, &free);
        self.me = me;
        let moved = (self.me.pos(1.0) - was).length() > 1e-4;
        let at = self.me.pos(1.0);
        let in_quiet = (at - self.cat).length() < QUIET && !self.table.contains(at);
        if moved && in_quiet {
            self.noise += dt;
        } else {
            self.noise = (self.noise - CALM * dt).max(0.0);
        }
        if self.noise >= WAKE {
            // Проснулся: «Мяу!» — и поймал мышку.
            self.lost = Some(0.0);
            self.meowed = true;
            return false;
        }
        let cell = self.cell();
        if let Some(k) = self.crumbs.iter().position(|c| *c == cell) {
            self.crumbs.remove(k);
            self.got += 1;
            self.picked = true;
        }
        if self.crumbs.is_empty() && cell == self.hole && !self.me.moving() {
            self.home_t = Some(0.0);
            return true;
        }
        false
    }

    /// Кухня: пол, мебель, стол, норка, сыр, кот с тихим кругом, мышка.
    pub fn draw(&self, ts: f32, t: f32) {
        let field = N as f32 * ts;
        // Пол — доски.
        draw_rectangle(0.0, 0.0, field, field, Color::new(0.78, 0.66, 0.5, 1.0));
        for k in 0..N {
            draw_line(0.0, k as f32 * ts, field, k as f32 * ts, 1.0, Color::new(0.7, 0.58, 0.43, 1.0));
        }
        // Стены.
        let wall = Color::new(0.88, 0.85, 0.78, 1.0);
        draw_rectangle(0.0, 0.0, field, ts, wall);
        draw_rectangle(0.0, field - ts, field, ts, wall);
        draw_rectangle(0.0, 0.0, ts, field, wall);
        draw_rectangle(field - ts, 0.0, ts, field, wall);
        // Коврик под котом.
        draw_ellipse(self.cat.x * ts, self.cat.y * ts, ts * 3.0, ts * 2.2, 0.0, Color::new(0.65, 0.5, 0.55, 1.0));
        // Мебель.
        let cols = [Color::new(0.85, 0.85, 0.82, 1.0), Color::new(0.92, 0.93, 0.95, 1.0), Color::new(0.55, 0.62, 0.72, 1.0)];
        for (k, r) in self.solid.iter().enumerate() {
            draw_rectangle(r.x * ts + ts * 0.1, r.y * ts + ts * 0.15, r.w * ts, r.h * ts, Color::new(0.0, 0.0, 0.0, 0.15));
            draw_rectangle(r.x * ts, r.y * ts, r.w * ts, r.h * ts, cols[k % cols.len()]);
        }
        // Плита: конфорки.
        for k in 0..2 {
            draw_circle_lines((2.5 + k as f32 * 2.5) * ts, 2.5 * ts, ts * 0.7, 3.0, Color::new(0.35, 0.35, 0.38, 1.0));
        }
        // Норка.
        let h = (self.hole.as_vec2() + vec2(0.5, 1.0)) * ts;
        draw_circle(h.x, h.y, ts * 0.9, Color::new(0.25, 0.17, 0.1, 1.0));
        draw_rectangle(h.x - ts * 1.0, h.y, ts * 2.0, ts * 0.6, wall);
        // Сыр.
        for c in &self.crumbs {
            draw_cheese((c.as_vec2() + 0.5) * ts, ts * 1.4);
        }
        // Тихий круг и кот.
        let cp = self.cat * ts;
        let quiet = self.noise / WAKE;
        let ring = Color::new(1.0, 1.0, 1.0, 0.25 + 0.35 * quiet);
        for k in 0..40 {
            if k % 2 == 0 {
                let a0 = k as f32 / 40.0 * std::f32::consts::TAU;
                let a1 = (k + 1) as f32 / 40.0 * std::f32::consts::TAU;
                let (p0, p1) = (cp + Vec2::from_angle(a0) * QUIET * ts, cp + Vec2::from_angle(a1) * QUIET * ts);
                draw_line(p0.x, p0.y, p1.x, p1.y, 3.0, ring);
            }
        }
        // Мышка (под столом — видно сквозь стол); поймали — кот прыгнул на
        // неё и держит лапой.
        let p = self.me.pos(ts);
        if let Some(l) = self.lost {
            draw_mouse_top(p, ts * 2.1, if self.me.left { -1.0 } else { 1.0 }, false);
            let at = cp.lerp(p, (l / 0.4).min(1.0));
            draw_sleeping_cat(at, ts * 3.2, true, 1.0, t);
        } else {
            draw_sleeping_cat(cp, ts * 3.2, false, quiet, t);
            draw_circle(p.x, p.y, ts * 0.9, Color::new(1.0, 1.0, 0.8, 0.25));
            let flip = if self.me.left { -1.0 } else { 1.0 };
            draw_mouse_top(p, ts * 2.1, flip, self.got > 0);
        }
        // Стол — полупрозрачная столешница сверху.
        let r = self.table;
        draw_rectangle(r.x * ts, r.y * ts, r.w * ts, r.h * ts, Color::new(0.6, 0.42, 0.28, 0.55));
        draw_rectangle_lines(r.x * ts, r.y * ts, r.w * ts, r.h * ts, 3.0, Color::new(0.45, 0.3, 0.2, 0.9));
        // Сколько сыра собрано.
        let txt = format!("Сыр: {} из {}", self.got, self.got + self.crumbs.len());
        let d = measure_text_nice(&txt, None, (ts * 0.9) as u16, 1.0);
        draw_rectangle(field / 2.0 - d.width / 2.0 - ts * 0.3, ts * 0.1, d.width + ts * 0.6, ts * 1.2, Color::new(0.0, 0.0, 0.0, 0.45));
        draw_text_nice(&txt, field / 2.0 - d.width / 2.0, ts * 0.95, ts * 0.9, Color::new(1.0, 0.9, 0.4, 1.0));
    }
}

/// Кусочек сыра: жёлтый клинышек с дырочками.
pub fn draw_cheese(c: Vec2, s: f32) {
    draw_triangle(c + vec2(-s * 0.45, s * 0.3), c + vec2(s * 0.45, s * 0.3), c + vec2(s * 0.3, -s * 0.3), Color::new(1.0, 0.82, 0.25, 1.0));
    draw_circle(c.x + s * 0.05, c.y + s * 0.12, s * 0.07, Color::new(0.9, 0.68, 0.15, 1.0));
    draw_circle(c.x + s * 0.25, c.y - s * 0.05, s * 0.05, Color::new(0.9, 0.68, 0.15, 1.0));
}

/// Мышка сверху: серая капелька, ушки, хвостик; с сыром — кусочек во рту.
fn draw_mouse_top(c: Vec2, s: f32, k: f32, cheese: bool) {
    let fur = Color::new(0.6, 0.6, 0.64, 1.0);
    draw_line(c.x - k * s * 0.3, c.y, c.x - k * s * 0.65, c.y + s * 0.1, s * 0.05, Color::new(0.85, 0.65, 0.65, 1.0));
    draw_ellipse(c.x, c.y, s * 0.3, s * 0.2, 0.0, fur);
    draw_circle(c.x + k * s * 0.25, c.y, s * 0.14, fur);
    for d in [-1.0f32, 1.0] {
        draw_circle(c.x + k * s * 0.18, c.y + d * s * 0.14, s * 0.08, Color::new(0.85, 0.7, 0.72, 1.0));
    }
    draw_circle(c.x + k * s * 0.38, c.y, s * 0.035, Color::new(0.2, 0.15, 0.15, 1.0));
    if cheese {
        draw_cheese(c + vec2(k * s * 0.45, s * 0.05), s * 0.35);
    }
}

/// Спящий кот сверху — рыжий калачик; над ним «з-з-з» (чем ближе к
/// пробуждению, тем меньше); проснулся — сидит, глаза открыты, «Мяу!».
pub fn draw_sleeping_cat(c: Vec2, s: f32, awake: bool, stir: f32, t: f32) {
    let fur = Color::new(1.0, 0.62, 0.2, 1.0);
    let dark = Color::new(0.85, 0.42, 0.1, 1.0);
    let breathe = 1.0 + (t * 1.5).sin() * 0.02;
    draw_circle(c.x, c.y, s * 0.36 * breathe, fur);
    draw_circle(c.x + s * 0.22, c.y - s * 0.08, s * 0.18, fur);
    for k in [-1.0f32, 1.0] {
        let e = c + vec2(s * 0.22 + k * s * 0.1, -s * 0.22);
        draw_triangle(e + vec2(-s * 0.06, s * 0.04), e + vec2(s * 0.06, s * 0.04), e + vec2(0.0, -s * 0.08), fur);
    }
    draw_line(c.x - s * 0.2, c.y + s * 0.25, c.x + s * 0.25, c.y + s * 0.22, s * 0.07, dark);
    for k in 0..3 {
        let a = -0.9 + k as f32 * 0.6;
        let p = c + Vec2::from_angle(a + std::f32::consts::PI) * s * 0.25;
        draw_line(p.x, p.y, p.x + s * 0.08, p.y + s * 0.1, s * 0.03, dark);
    }
    let eye = c + vec2(s * 0.22, -s * 0.08);
    if awake {
        for k in [-1.0f32, 1.0] {
            draw_circle(eye.x + k * s * 0.07, eye.y, s * 0.04, Color::new(0.3, 0.75, 0.3, 1.0));
        }
        draw_text_nice("Мяу!", c.x + s * 0.3, c.y - s * 0.35, s * 0.35, WHITE);
    } else {
        for k in [-1.0f32, 1.0] {
            draw_line(eye.x + k * s * 0.07 - s * 0.03, eye.y, eye.x + k * s * 0.07 + s * 0.03, eye.y, s * 0.02, dark);
        }
        // «з-з-з»: спит крепко — три больших; ворочается — меньше и бледнее.
        let n = 3 - (stir * 3.0).floor().clamp(0.0, 2.0) as i32;
        for k in 0..n {
            let fs = s * (0.18 + 0.05 * k as f32);
            let y = c.y - s * 0.45 - k as f32 * s * 0.15 - (t * 0.6).fract() * s * 0.05;
            draw_text_nice("з", c.x + s * (0.3 + 0.1 * k as f32), y, fs, Color::new(1.0, 1.0, 1.0, 0.8 - 0.25 * stir));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Сыр и норка достижимы; мышка, которая бежит без остановки по
    /// кратчайшему пути, будит кота; та, что ходит «шаг-стоп» в тихом
    /// круге, собирает всё и не будит.
    #[test]
    fn careful_mouse_wins_running_mouse_wakes_cat() {
        let path_to = |c: &Cheese, goal: IVec2| {
            let mut dist = vec![-1i32; (N * N) as usize];
            let ix = |p: IVec2| (p.x + p.y * N) as usize;
            let mut q = std::collections::VecDeque::from([goal]);
            dist[ix(goal)] = 0;
            while let Some(p) = q.pop_front() {
                for d in Direction::all() {
                    let n = p + d.vector();
                    if c.free(n) && dist[ix(n)] < 0 {
                        dist[ix(n)] = dist[ix(p)] + 1;
                        q.push_back(n);
                    }
                }
            }
            let at = c.me.to;
            Direction::all().into_iter().filter(|d| c.free(at + d.vector()) && dist[ix(at + d.vector())] >= 0).min_by_key(|d| dist[ix(at + d.vector())])
        };
        let mut careful_wins = 0;
        let mut runner_woke = 0;
        for _ in 0..30 {
            // Бегун без остановки.
            let mut c = Cheese::new();
            let mut t = 0.0;
            while c.home_t.is_none() && c.lost.is_none() && t < 60.0 {
                let goal = c.crumbs.first().copied().unwrap_or(c.hole);
                let want = if c.me.to == goal && c.crumbs.is_empty() { None } else { path_to(&c, goal) };
                c.tick(1.0 / 30.0, want, false, false);
                t += 1.0 / 30.0;
            }
            runner_woke += c.lost.is_some() as i32;
            // Осторожная: в тихом круге идёт 1 с, стоит 1,5 с.
            let mut c = Cheese::new();
            let mut t = 0.0;
            let mut phase = 0.0;
            while c.home_t.is_none() && c.lost.is_none() && t < 240.0 {
                let goal = c.crumbs.first().copied().unwrap_or(c.hole);
                let near = (c.me.pos(1.0) - c.cat).length() < QUIET + 1.0;
                phase += 1.0 / 30.0;
                let rest = near && phase % 2.5 > 1.0;
                let want = if rest || (c.me.to == goal && c.crumbs.is_empty() && !c.me.moving()) { None } else { path_to(&c, goal) };
                c.tick(1.0 / 30.0, want, false, false);
                t += 1.0 / 30.0;
            }
            careful_wins += c.home_t.is_some() as i32;
        }
        assert!(runner_woke >= 20, "бегун будит кота: {runner_woke}/30");
        assert!(careful_wins >= 21, "осторожная собирает всё и не будит: {careful_wins}/30");
    }
}
