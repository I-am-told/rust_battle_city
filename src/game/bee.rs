//! «Пчёлка и дождь» — зверёк с колеса «Зверята» (runner_show.rs).
//!
//! Луг, начинается дождик. Ребёнок — пчёлка: облететь три цветка с
//! пыльцой (они помечены жёлтым кружком) и вернуться в улей. Капли падают
//! не сразу: сначала на траве темнеет пятнышко-тень (оно растёт), потом
//! «плюх». Попала под каплю — «Ой, мокро!», пчёлка 2 секунды летит
//! медленно (крылышки сохнут). Под большими листьями-зонтиками капли не
//! достают — там можно переждать. Злодея нет — только погода. Намокла
//! три раза — крылышки совсем мокрые, пчёлка садится на травку (игра
//! кончилась, награды нет).
//!
//! Пыльца со всех трёх цветков в улье — «Пчёлка дома!», награда и монетка.

use macroquad::prelude::*;
use crate::entities::direction::Direction;
use crate::ui_text::{draw_text_nice, measure_text_nice};

/// Поле — клеток.
const N: f32 = 26.0;
/// Пчёлка летит клеток в секунду.
const SPEED: f32 = 4.0;
/// Мокрая — медленнее во столько раз, столько секунд.
const WET_SLOW: f32 = 0.45;
const WET: f32 = 2.0;
/// Капля: тень растёт столько секунд, потом «плюх».
const FALL: f32 = 1.3;
/// Радиус «плюха», клетки.
const SPLASH: f32 = 1.3;
/// Новая капля — раз в столько секунд.
const DROP_EVERY: f32 = 0.28;
/// Сколько капель из десяти — рядом с пчёлкой.
const NEAR: i32 = 4;
/// Намокла столько раз — не долетела.
pub const MAX_HITS: u32 = 3;
/// Цветков с пыльцой.
const FLOWERS: usize = 3;
/// Листьев-зонтиков.
const LEAVES: usize = 3;
/// Радиус листа (клетки).
const LEAF: f32 = 1.8;

struct Drop {
    at: Vec2,
    t: f32,
}

pub struct Bee {
    pub pos: Vec2,
    pub hive: Vec2,
    flowers: Vec<(Vec2, bool)>,
    leaves: Vec<Vec2>,
    drops: Vec<Drop>,
    /// Плюхи (где, сколько прошло) — для кружочков на траве.
    splashes: Vec<(Vec2, f32)>,
    next_drop: f32,
    /// Мокрая: сколько ещё.
    wet: f32,
    /// Сколько раз намокла.
    pub hits: u32,
    left: bool,
    pub t: f32,
    pub home_t: Option<f32>,
    /// Намокла совсем: сколько прошло.
    pub lost: Option<f32>,
    /// Только что взяла пыльцу / намокла (звук — в runner_show).
    pub picked: bool,
    pub splashed: bool,
}

impl Bee {
    pub fn new() -> Self {
        // Улей в одном углу, пчёлка — в противоположном.
        let corners = [(vec2(3.0, 23.0), vec2(23.0, 3.5)), (vec2(23.0, 23.0), vec2(3.0, 3.5)), (vec2(3.0, 3.5), vec2(23.0, 23.0)), (vec2(23.0, 3.5), vec2(3.0, 23.0))];
        let (start, hive) = corners[rand::gen_range(0, corners.len())];
        let mut flowers: Vec<(Vec2, bool)> = Vec::new();
        while flowers.len() < FLOWERS {
            let p = vec2(rand::gen_range(3.0, 23.0), rand::gen_range(4.0, 23.0));
            if (p - start).length() > 5.0 && (p - hive).length() > 5.0 && flowers.iter().all(|(f, _)| (*f - p).length() > 6.0) {
                flowers.push((p, true));
            }
        }
        let mut leaves: Vec<Vec2> = Vec::new();
        while leaves.len() < LEAVES {
            let p = vec2(rand::gen_range(4.0, 22.0), rand::gen_range(5.0, 22.0));
            if (p - start).length() > 3.0 && (p - hive).length() > 4.0 && leaves.iter().all(|l| (*l - p).length() > 7.0) && flowers.iter().all(|(f, _)| (*f - p).length() > 3.0) {
                leaves.push(p);
            }
        }
        Self {
            pos: start,
            hive,
            flowers,
            leaves,
            drops: Vec::new(),
            splashes: Vec::new(),
            next_drop: 1.0,
            wet: 0.0,
            hits: 0,
            left: hive.x < start.x,
            t: 0.0,
            home_t: None,
            lost: None,
            picked: false,
            splashed: false,
        }
    }

    fn under_leaf(&self, p: Vec2) -> bool {
        self.leaves.iter().any(|l| (*l - p).length() < LEAF)
    }

    pub fn pollen_left(&self) -> usize {
        self.flowers.iter().filter(|(_, p)| *p).count()
    }

    /// Кадр: `want` — стрелки ребёнка, `skip` — родитель нажал свою кнопку (как
    /// будто долетела). Вернуть true, когда только что вернулась в улей.
    pub fn tick(&mut self, dt: f32, want: Option<Direction>, skip: bool, ready: bool) -> bool {
        self.t += dt;
        for s in self.splashes.iter_mut() {
            s.1 += dt;
        }
        self.splashes.retain(|s| s.1 < 0.6);
        if let Some(h) = &mut self.home_t {
            *h += dt;
            return false;
        }
        if let Some(l) = &mut self.lost {
            *l += dt;
            return false;
        }
        if skip {
            for f in self.flowers.iter_mut() {
                f.1 = false;
            }
            self.home_t = Some(0.0);
            return true;
        }
        if ready {
            return false;
        }
        self.wet = (self.wet - dt).max(0.0);
        if let Some(d) = want {
            let v = d.vector().as_vec2();
            let speed = if self.wet > 0.0 { SPEED * WET_SLOW } else { SPEED };
            self.pos = (self.pos + v * speed * dt).clamp(vec2(1.0, 1.0), vec2(N - 1.0, N - 1.0));
            if v.x != 0.0 {
                self.left = v.x < 0.0;
            }
        }
        // Дождик: новые капли — часть рядом с пчёлкой, часть где угодно.
        self.next_drop -= dt;
        if self.next_drop <= 0.0 {
            self.next_drop = DROP_EVERY;
            let at = if rand::gen_range(0, 10) < NEAR {
                self.pos + vec2(rand::gen_range(-3.5, 3.5), rand::gen_range(-3.5, 3.5))
            } else {
                vec2(rand::gen_range(1.0, N - 1.0), rand::gen_range(1.0, N - 1.0))
            };
            // Под листом и в улье капли не падают.
            if !self.under_leaf(at) && (at - self.hive).length() > 2.0 {
                self.drops.push(Drop { at, t: 0.0 });
            }
        }
        let mut landed = Vec::new();
        for d in self.drops.iter_mut() {
            d.t += dt;
            if d.t >= FALL {
                landed.push(d.at);
            }
        }
        self.drops.retain(|d| d.t < FALL);
        for at in landed {
            self.splashes.push((at, 0.0));
            if (at - self.pos).length() < SPLASH && !self.under_leaf(self.pos) && self.wet <= 0.0 {
                self.wet = WET;
                self.hits += 1;
                self.splashed = true;
                if self.hits >= MAX_HITS {
                    self.lost = Some(0.0);
                    return false;
                }
            }
        }
        // Пыльца.
        for f in self.flowers.iter_mut() {
            if f.1 && (f.0 - self.pos).length() < 1.2 {
                f.1 = false;
                self.picked = true;
            }
        }
        if self.pollen_left() == 0 && (self.pos - self.hive).length() < 1.5 {
            self.home_t = Some(0.0);
            return true;
        }
        false
    }

    /// Луг, цветы, листья, тени и плюхи капель, улей, пчёлка, тучка.
    pub fn draw(&self, ts: f32) {
        let field = N * ts;
        draw_rectangle(0.0, 0.0, field, field, Color::new(0.5, 0.66, 0.44, 1.0));
        // Пасмурно: лёгкая серая дымка и тучки сверху.
        for k in 0..4 {
            let x = ((k as f32 * 7.0 + self.t * 0.6) % (N + 6.0) - 3.0) * ts;
            for j in 0..3 {
                draw_circle(x + j as f32 * ts * 1.2, ts * (0.8 + (j % 2) as f32 * 0.4), ts * 1.1, Color::new(0.75, 0.78, 0.82, 0.85));
            }
        }
        // Цветы: с пыльцой — жёлтый кружок вокруг.
        for (p, pollen) in &self.flowers {
            let c = *p * ts;
            if *pollen {
                draw_circle(c.x, c.y, ts * 1.2, Color::new(1.0, 0.9, 0.3, 0.3));
            }
            for k in 0..5 {
                let a = k as f32 * 1.256;
                draw_circle(c.x + a.cos() * ts * 0.35, c.y + a.sin() * ts * 0.35, ts * 0.3, Color::new(0.95, 0.6, 0.75, 1.0));
            }
            draw_circle(c.x, c.y, ts * 0.22, if *pollen { Color::new(1.0, 0.85, 0.2, 1.0) } else { Color::new(0.7, 0.6, 0.35, 1.0) });
        }
        // Тени будущих капель (растут) и плюхи (расходятся кружки).
        for d in &self.drops {
            let k = d.t / FALL;
            draw_circle(d.at.x * ts, d.at.y * ts, SPLASH * ts * (0.3 + 0.7 * k), Color::new(0.1, 0.2, 0.35, 0.12 + 0.2 * k));
        }
        for (at, a) in &self.splashes {
            draw_circle_lines(at.x * ts, at.y * ts, SPLASH * ts * (0.6 + a), 2.0, Color::new(0.75, 0.88, 1.0, 1.0 - a / 0.6));
        }
        // Листья-зонтики.
        for l in &self.leaves {
            let c = *l * ts;
            draw_circle(c.x + ts * 0.2, c.y + ts * 0.25, LEAF * ts, Color::new(0.0, 0.0, 0.0, 0.12));
            draw_circle(c.x, c.y, LEAF * ts, Color::new(0.3, 0.55, 0.28, 0.9));
            draw_line(c.x - LEAF * ts * 0.8, c.y, c.x + LEAF * ts * 0.8, c.y, 2.0, Color::new(0.22, 0.42, 0.2, 1.0));
        }
        // Улей: полосатый купол и леток.
        let h = self.hive * ts;
        for k in 0..4 {
            let w = ts * (1.6 - k as f32 * 0.3);
            draw_ellipse(h.x, h.y + ts * 0.8 - k as f32 * ts * 0.45, w, ts * 0.32, 0.0, Color::new(0.88, 0.7, 0.35, 1.0));
        }
        draw_circle(h.x, h.y + ts * 0.6, ts * 0.22, Color::new(0.25, 0.17, 0.08, 1.0));
        // Пчёлка.
        // Намокла совсем — плавно садится на травку.
        let p = self.pos * ts + vec2(0.0, self.lost.map_or(0.0, |l| (l * 2.0).min(1.0) * ts * 0.8));
        draw_circle(p.x, p.y, ts * 1.0, Color::new(1.0, 1.0, 0.8, 0.2));
        draw_bee(p, ts * 2.2, self.t, self.left, self.wet > 0.0 || self.lost.is_some());
        if self.wet > 0.0 && self.lost.is_none() {
            let m = "Ой, мокро!";
            let d = measure_text_nice(m, None, (ts * 0.8) as u16, 1.0);
            draw_text_nice(m, p.x - d.width / 2.0, p.y - ts * 1.3, ts * 0.8, Color::new(0.8, 0.92, 1.0, 1.0));
        }
        let txt = format!("Пыльца: {} из {}   Намокла: {} из {}", FLOWERS - self.pollen_left(), FLOWERS, self.hits.min(MAX_HITS), MAX_HITS);
        let d = measure_text_nice(&txt, None, (ts * 0.9) as u16, 1.0);
        draw_rectangle(field / 2.0 - d.width / 2.0 - ts * 0.3, ts * 2.2, d.width + ts * 0.6, ts * 1.2, Color::new(0.0, 0.0, 0.0, 0.4));
        draw_text_nice(&txt, field / 2.0 - d.width / 2.0, ts * 3.05, ts * 0.9, Color::new(1.0, 0.9, 0.4, 1.0));
    }
}

/// Пчёлка сбоку: полосатое брюшко, крылышки (машут), голова, жало.
/// Мокрая — крылышки опущены, капельки.
pub fn draw_bee(c: Vec2, s: f32, t: f32, left: bool, wet: bool) {
    let k = if left { -1.0 } else { 1.0 };
    let flap = if wet { 0.0 } else { (t * 30.0).sin() * 0.25 };
    let wing = Color::new(0.85, 0.93, 1.0, 0.8);
    draw_ellipse(c.x - k * s * 0.05, c.y - s * (0.25 + flap * 0.2), s * 0.2, s * 0.12, k * (0.5 + flap), wing);
    draw_ellipse(c.x + k * s * 0.08, c.y - s * (0.22 - flap * 0.2), s * 0.17, s * 0.1, -k * (0.4 + flap), wing);
    draw_ellipse(c.x, c.y, s * 0.3, s * 0.2, 0.0, Color::new(1.0, 0.8, 0.15, 1.0));
    for x in [-0.12f32, 0.04] {
        draw_rectangle(c.x + k * x * s - s * 0.04, c.y - s * 0.19, s * 0.08, s * 0.38, Color::new(0.15, 0.12, 0.1, 1.0));
    }
    draw_triangle(c + vec2(-k * s * 0.28, -s * 0.05), c + vec2(-k * s * 0.28, s * 0.05), c + vec2(-k * s * 0.4, 0.0), Color::new(0.15, 0.12, 0.1, 1.0));
    draw_circle(c.x + k * s * 0.3, c.y - s * 0.02, s * 0.13, Color::new(0.15, 0.12, 0.1, 1.0));
    draw_circle(c.x + k * s * 0.35, c.y - s * 0.06, s * 0.035, WHITE);
    if wet {
        for j in 0..3 {
            let y = c.y + s * 0.3 + ((t * 2.0 + j as f32 * 0.33) % 1.0) * s * 0.3;
            draw_circle(c.x + (j as f32 - 1.0) * s * 0.15, y, s * 0.04, Color::new(0.6, 0.8, 1.0, 1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Летит к цветам и в улей. `dodge` — переждать, если впереди тень
    /// капли (так и учим). Вернуть: долетела ли.
    fn fly(dodge: bool) -> bool {
        let mut b = Bee::new();
        assert_eq!(b.flowers.len(), FLOWERS);
        assert_eq!(b.leaves.len(), LEAVES);
        let mut t = 0.0;
        while b.home_t.is_none() && b.lost.is_none() && t < 120.0 {
            let goal = b.flowers.iter().find(|(_, p)| *p).map(|(f, _)| *f).unwrap_or(b.hive);
            let d = goal - b.pos;
            let mut want = if d.x.abs() > 0.3 {
                Some(if d.x > 0.0 { Direction::Right } else { Direction::Left })
            } else if d.y.abs() > 0.3 {
                Some(if d.y > 0.0 { Direction::Down } else { Direction::Up })
            } else {
                None
            };
            if dodge {
                let near = |p: Vec2| b.drops.iter().any(|dr| dr.t > FALL * 0.4 && (dr.at - p).length() < SPLASH + 0.4);
                if near(b.pos) {
                    // Тень прямо тут — отлететь от ближайшей.
                    let dr = b.drops.iter().filter(|dr| dr.t > FALL * 0.4).min_by(|a, c| (a.at - b.pos).length().total_cmp(&(c.at - b.pos).length())).unwrap();
                    let away = b.pos - dr.at;
                    want = Some(if away.x.abs() > away.y.abs() {
                        if away.x > 0.0 { Direction::Right } else { Direction::Left }
                    } else if away.y > 0.0 { Direction::Down } else { Direction::Up });
                } else if let Some(w) = want {
                    if near(b.pos + w.vector().as_vec2() * 1.2) {
                        want = None;
                    }
                }
            }
            b.tick(1.0 / 30.0, want, false, false);
            t += 1.0 / 30.0;
        }
        b.home_t.is_some()
    }

    /// Осторожная пчёлка почти всегда долетает; та, что летит напролом,
    /// иногда намокает три раза и садится на травку.
    #[test]
    fn careful_bee_gets_home() {
        let careful = (0..40).filter(|_| fly(true)).count();
        let straight = (0..40).filter(|_| fly(false)).count();
        assert!(careful >= 30, "осторожная долетает: {careful}/40");
        assert!(straight >= 10, "напролом тоже бывает: {straight}/40");
    }

    /// Три капли — не долетела.
    #[test]
    fn three_drops_lose() {
        let mut b = Bee::new();
        b.pos = vec2(13.0, 13.0);
        b.leaves.clear();
        for _ in 0..MAX_HITS {
            b.wet = 0.0;
            b.drops.push(Drop { at: b.pos, t: FALL });
            b.tick(0.01, None, false, false);
        }
        assert!(b.lost.is_some() && b.hits == MAX_HITS);
    }
}
