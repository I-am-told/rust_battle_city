//! «Рыбка и большая рыба» — зверёк с колеса «Зверята» (runner_show.rs).
//!
//! Под водой. Ребёнок — маленькая рыбка: собрать корм (4 крошки, они
//! светятся) и вернуться в свой грот-ракушку. Плавает большая рыба:
//! обычно не спеша кружит по морю, но если увидит рыбку близко — плывёт
//! за ней (не дольше 3 секунд — потом устаёт). В водорослях и кораллах рыбку не видно — большая рыба
//! покрутится и уплывёт. Догнала — поймала рыбку (игра кончилась,
//! награды нет). Доплыла с кормом домой — награда и монетка.
//!
//! Пара к старой игре, где ребёнок сам ловил рыбок: теперь он маленькая
//! рыбка и знает, каково это.

use macroquad::prelude::*;
use crate::entities::direction::Direction;
use crate::ui_text::{draw_text_nice, measure_text_nice};

/// Поле — клеток.
const N: f32 = 26.0;
/// Рыбка плавает клеток в секунду.
const SPEED: f32 = 4.0;
/// Большая рыба: гуляет и гонится (медленнее рыбки), клеток в секунду.
const BIG_WANDER: f32 = 2.0;
const BIG_CHASE: f32 = 2.7;
/// Заметила рыбку — столько секунд замирает («!»), потом гонится.
const NOTICE: f32 = 0.8;
/// Видит рыбку ближе стольких клеток (если та не в водорослях).
const SEE: f32 = 6.0;
/// Гонится не дольше стольких секунд — устаёт и отдыхает `REST`.
const CHASE_MAX: f32 = 3.0;
const REST: f32 = 3.0;
/// Рыбка спряталась от погони — большая рыба теряет её и столько секунд
/// плавает по своим делам; в начале игры — столько же не замечает.
const LOSE_SIGHT: f32 = 3.0;
/// Крошек корма.
const FOOD: usize = 4;
/// Зарослей (водоросли и кораллы) и их радиус.
const WEEDS: usize = 5;
const WEED: f32 = 1.7;

pub struct Fish {
    pub pos: Vec2,
    pub home: Vec2,
    food: Vec<Vec2>,
    weeds: Vec<Vec2>,
    big: Vec2,
    big_to: Vec2,
    big_left: bool,
    /// Большая рыба сейчас гонится.
    chasing: bool,
    /// Не гонится после испуга или устала: сколько ещё.
    calm: f32,
    /// Сколько уже гонится без перерыва.
    chase_t: f32,
    /// Заметила рыбку: сколько уже смотрит (до погони).
    notice: f32,
    /// Большая рыба поймала: сколько прошло.
    pub lost: Option<f32>,
    left: bool,
    pub t: f32,
    pub home_t: Option<f32>,
    /// Только что съела крошку / испугалась (звук — в runner_show).
    pub ate: bool,
    pub fright: bool,
}

impl Fish {
    pub fn new() -> Self {
        let corners = [(vec2(3.0, 22.5), vec2(23.0, 22.5)), (vec2(23.0, 22.5), vec2(3.0, 22.5)), (vec2(3.0, 4.0), vec2(23.0, 22.5)), (vec2(23.0, 4.0), vec2(3.0, 22.5))];
        let (start, home) = corners[rand::gen_range(0, corners.len())];
        let mut weeds: Vec<Vec2> = Vec::new();
        while weeds.len() < WEEDS {
            let p = vec2(rand::gen_range(3.0, 23.0), rand::gen_range(4.0, 22.0));
            if weeds.iter().all(|w| (*w - p).length() > 6.0) && (p - home).length() > 3.0 {
                weeds.push(p);
            }
        }
        let mut food: Vec<Vec2> = Vec::new();
        while food.len() < FOOD {
            let p = vec2(rand::gen_range(2.0, 24.0), rand::gen_range(3.0, 23.0));
            if (p - start).length() > 5.0 && food.iter().all(|f| (*f - p).length() > 5.0) && weeds.iter().all(|w| (*w - p).length() > WEED + 0.5) {
                food.push(p);
            }
        }
        let big = vec2(13.0, 12.0);
        Self {
            pos: start,
            home,
            food,
            weeds,
            big,
            big_to: vec2(rand::gen_range(4.0, 22.0), rand::gen_range(4.0, 22.0)),
            big_left: false,
            chasing: false,
            calm: LOSE_SIGHT,
            chase_t: 0.0,
            notice: 0.0,
            lost: None,
            left: home.x < start.x,
            t: 0.0,
            home_t: None,
            ate: false,
            fright: false,
        }
    }

    fn hidden(&self) -> bool {
        self.weeds.iter().any(|w| (*w - self.pos).length() < WEED)
    }

    /// Кадр: `want` — стрелки ребёнка, `skip` — родитель нажал свою кнопку (как
    /// будто доплыла). Вернуть true, когда только что вернулась в грот.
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
            self.food.clear();
            self.home_t = Some(0.0);
            return true;
        }
        if ready {
            return false;
        }
        if let Some(d) = want {
            let v = d.vector().as_vec2();
            self.pos = (self.pos + v * SPEED * dt).clamp(vec2(1.0, 2.0), vec2(N - 1.0, N - 1.5));
            if v.x != 0.0 {
                self.left = v.x < 0.0;
            }
        }
        // Большая рыба: видит — гонится, нет — гуляет от точки к точке.
        self.calm = (self.calm - dt).max(0.0);
        let was = self.chasing;
        let sees = self.calm <= 0.0 && !self.hidden() && ((self.pos - self.big).length() < SEE || was);
        if sees && !was {
            self.notice += dt;
        } else if !sees {
            self.notice = 0.0;
        }
        self.chasing = sees && (was || self.notice >= NOTICE);
        if was && self.hidden() {
            // Потеряла: покрутилась и уплыла подальше.
            self.calm = LOSE_SIGHT;
            self.big_to = vec2(if self.pos.x < 13.0 { 21.0 } else { 5.0 }, if self.pos.y < 13.0 { 20.0 } else { 6.0 });
        }
        if self.chasing {
            self.chase_t += dt;
            if self.chase_t > CHASE_MAX {
                // Устала: отдыхает и плывёт по своим делам.
                self.calm = REST;
                self.chasing = false;
                self.big_to = vec2(rand::gen_range(3.0, 23.0), rand::gen_range(4.0, 22.0));
            }
        } else {
            self.chase_t = 0.0;
        }
        let (goal, speed) = if self.chasing {
            (self.pos, BIG_CHASE)
        } else if self.notice > 0.0 {
            (self.big, 0.0)
        } else {
            (self.big_to, BIG_WANDER)
        };
        let d = goal - self.big;
        if d.length() < 0.5 && !self.chasing && self.notice <= 0.0 {
            self.big_to = vec2(rand::gen_range(3.0, 23.0), rand::gen_range(4.0, 22.0));
        } else if d.length() > 0.01 {
            let step = d.normalize() * speed * dt;
            self.big += step;
            if step.x.abs() > 1e-3 {
                self.big_left = step.x < 0.0;
            }
        }
        // Догнала — поймала (только в погоне: мимо проплывающая не хватает).
        if self.chasing && (self.big - self.pos).length() < 1.5 && !self.hidden() {
            self.lost = Some(0.0);
            self.fright = true;
            return false;
        }
        if let Some(k) = self.food.iter().position(|f| (*f - self.pos).length() < 1.1) {
            self.food.remove(k);
            self.ate = true;
        }
        if self.food.is_empty() && (self.pos - self.home).length() < 1.5 {
            self.home_t = Some(0.0);
            return true;
        }
        false
    }

    /// Вода, песок, пузырьки, водоросли и кораллы, корм, грот, рыбы.
    pub fn draw(&self, ts: f32) {
        let field = N * ts;
        // Вода сверху светлее, к дну — темнее.
        for k in 0..13 {
            let a = k as f32 / 12.0;
            draw_rectangle(0.0, k as f32 * field / 13.0, field, field / 13.0 + 1.0, Color::new(0.3 - 0.12 * a, 0.6 - 0.2 * a, 0.78 - 0.18 * a, 1.0));
        }
        draw_rectangle(0.0, field - ts * 1.2, field, ts * 1.2, Color::new(0.85, 0.78, 0.58, 1.0));
        // Пузырьки поднимаются медленно.
        for k in 0..8 {
            let x = (k as f32 * 3.3 + 1.5) * ts;
            let y = field - ((self.t * 1.2 + k as f32 * 3.7) % N) * ts;
            draw_circle_lines(x, y, ts * 0.15, 1.5, Color::new(0.85, 0.95, 1.0, 0.5));
        }
        // Грот-ракушка.
        let h = self.home * ts;
        draw_circle(h.x, h.y, ts * 1.6, Color::new(1.0, 0.95, 0.7, 0.15));
        draw_ellipse(h.x, h.y, ts * 1.3, ts * 0.9, 0.0, Color::new(0.95, 0.75, 0.7, 1.0));
        for k in 0..5 {
            let a = std::f32::consts::PI * (1.1 + 0.2 * k as f32);
            let p = h + Vec2::from_angle(a) * ts * 1.1;
            draw_line(h.x, h.y + ts * 0.4, p.x, p.y, 2.0, Color::new(0.8, 0.55, 0.5, 1.0));
        }
        draw_ellipse(h.x, h.y + ts * 0.3, ts * 0.55, ts * 0.3, 0.0, Color::new(0.2, 0.25, 0.35, 1.0));
        // Корм — светящиеся крошки.
        for f in &self.food {
            let c = *f * ts;
            draw_circle(c.x, c.y, ts * 0.55, Color::new(1.0, 0.95, 0.6, 0.25));
            draw_circle(c.x, c.y, ts * 0.22, Color::new(1.0, 0.85, 0.4, 1.0));
        }
        // Водоросли и кораллы: через раз.
        for (i, w) in self.weeds.iter().enumerate() {
            let c = *w * ts;
            draw_circle(c.x, c.y, WEED * ts, Color::new(0.1, 0.25, 0.3, 0.25));
            if i % 2 == 0 {
                for k in 0..7 {
                    let x = c.x + (k as f32 - 3.0) * ts * 0.45;
                    let sway = (self.t * 1.2 + k as f32).sin() * ts * 0.15;
                    draw_line(x, c.y + WEED * ts * 0.9, x + sway, c.y - WEED * ts * 0.8, ts * 0.22, Color::new(0.2, 0.55, 0.3, 0.95));
                }
            } else {
                for k in 0..5 {
                    let a = std::f32::consts::PI * (1.15 + 0.17 * k as f32);
                    let p = c + vec2(0.0, WEED * ts * 0.7) + Vec2::from_angle(a) * WEED * ts * 1.2;
                    draw_line(c.x, c.y + WEED * ts * 0.7, p.x, p.y, ts * 0.3, Color::new(0.95, 0.5, 0.55, 0.95));
                    draw_circle(p.x, p.y, ts * 0.22, Color::new(0.98, 0.6, 0.65, 1.0));
                }
            }
        }
        // Рыбка (в зарослях — полупрозрачная: её не видно).
        let p = self.pos * ts;
        if !self.hidden() {
            draw_circle(p.x, p.y, ts * 0.9, Color::new(1.0, 1.0, 0.8, 0.18));
        }
        // Поймали — рыбка тает за большой рыбой.
        let a = match self.lost {
            Some(l) => (1.0 - l).max(0.0),
            None if self.hidden() => 0.55,
            None => 1.0,
        };
        draw_fish(p, ts * 2.4, Color::new(1.0, 0.6, 0.2, a), self.left, self.t);
        // Большая рыба.
        let b = self.big * ts;
        draw_fish(b, ts * 6.0, Color::new(0.45, 0.55, 0.65, 1.0), self.big_left, self.t * 0.6);
        if !self.chasing && self.calm <= 0.0 && (self.pos - self.big).length() < SEE && self.hidden() {
            draw_text_nice("?", b.x - ts * 0.3, b.y - ts * 1.6, ts * 1.2, WHITE);
        }
        if self.notice > 0.0 && !self.chasing && self.lost.is_none() {
            draw_text_nice("!", b.x - ts * 0.2, b.y - ts * 1.6, ts * 1.4, Color::new(1.0, 0.85, 0.3, 1.0));
        }
        let txt = format!("Корм: {} из {}", FOOD - self.food.len(), FOOD);
        let d = measure_text_nice(&txt, None, (ts * 0.9) as u16, 1.0);
        draw_rectangle(field / 2.0 - d.width / 2.0 - ts * 0.3, ts * 0.2, d.width + ts * 0.6, ts * 1.2, Color::new(0.0, 0.0, 0.0, 0.35));
        draw_text_nice(&txt, field / 2.0 - d.width / 2.0, ts * 1.05, ts * 0.9, Color::new(1.0, 0.9, 0.4, 1.0));
    }
}

/// Рыбка сбоку (мордой вправо): тело, хвостик (виляет), плавник, глаз.
pub fn draw_fish(c: Vec2, s: f32, col: Color, left: bool, t: f32) {
    let k = if left { -1.0 } else { 1.0 };
    let wag = (t * 6.0).sin() * s * 0.05;
    let fin = Color::new(col.r * 0.85, col.g * 0.85, col.b * 0.85, col.a);
    draw_triangle(c + vec2(-k * s * 0.25, 0.0), c + vec2(-k * s * 0.5, -s * 0.18 + wag), c + vec2(-k * s * 0.5, s * 0.18 + wag), fin);
    draw_ellipse(c.x, c.y, s * 0.3, s * 0.18, 0.0, col);
    draw_triangle(c + vec2(-k * s * 0.05, -s * 0.15), c + vec2(k * s * 0.1, -s * 0.15), c + vec2(-k * s * 0.05, -s * 0.28), fin);
    draw_circle(c.x + k * s * 0.16, c.y - s * 0.04, s * 0.045, Color::new(1.0, 1.0, 1.0, col.a));
    draw_circle(c.x + k * s * 0.17, c.y - s * 0.04, s * 0.022, Color::new(0.1, 0.1, 0.15, col.a));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Плывёт к корму и домой. `careful` — когда большая рыба гонится
    /// близко, прячется в ближайшие водоросли и ждёт. Вернуть: доплыла ли.
    fn swim(careful: bool) -> bool {
        let mut f = Fish::new();
        assert_eq!(f.food.len(), FOOD);
        assert!(f.food.iter().all(|p| f.weeds.iter().all(|w| (*w - *p).length() > WEED)));
        let mut t = 0.0;
        let dir = |d: Vec2| {
            if d.x.abs() > 0.3 && d.x.abs() >= d.y.abs() * 0.5 {
                Some(if d.x > 0.0 { Direction::Right } else { Direction::Left })
            } else if d.y.abs() > 0.3 {
                Some(if d.y > 0.0 { Direction::Down } else { Direction::Up })
            } else {
                None
            }
        };
        while f.home_t.is_none() && f.lost.is_none() && t < 150.0 {
            let goal = f.food.first().copied().unwrap_or(f.home);
            let near = f.chasing;
            let want = if careful && near {
                // В водоросли, до которых ближе, чем большой рыбе; нет таких —
                // уплывать от неё.
                let safe = f.weeds.iter().copied().filter(|w| (*w - f.pos).length() + 1.0 < (*w - f.big).length());
                match safe.min_by(|a, b| (*a - f.pos).length().total_cmp(&(*b - f.pos).length())) {
                    Some(w) if (w - f.pos).length() < WEED * 0.6 => None,
                    Some(w) => dir(w - f.pos),
                    None => {
                        // От неё; упёрлась в край — вбок, к середине.
                        let mut a = f.pos - f.big;
                        if (f.pos.x < 2.5 && a.x < 0.0) || (f.pos.x > N - 2.5 && a.x > 0.0) {
                            a = vec2(0.0, if f.pos.y < N / 2.0 { 1.0 } else { -1.0 });
                        } else if (f.pos.y < 3.5 && a.y < 0.0) || (f.pos.y > N - 3.0 && a.y > 0.0) {
                            a = vec2(if f.pos.x < N / 2.0 { 1.0 } else { -1.0 }, 0.0);
                        }
                        dir(a)
                    }
                }
            } else {
                dir(goal - f.pos)
            };
            f.tick(1.0 / 30.0, want, false, false);
            t += 1.0 / 30.0;
        }
        f.home_t.is_some()
    }

    /// Осторожная рыбка обычно доплывает; та, что не прячется, чаще
    /// попадается большой рыбе.
    #[test]
    fn careful_fish_gets_home() {
        let careful = (0..40).filter(|_| swim(true)).count();
        let careless = (0..40).filter(|_| swim(false)).count();
        assert!(careful >= 24, "осторожная доплывает: {careful}/40");
        assert!(careless < careful, "неосторожная попадается чаще: {careless} против {careful}");
    }
}
