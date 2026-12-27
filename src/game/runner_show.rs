//! Бонус «Бегун» — салки «кот и мышка» (лёгкий режим).
//!
//! На время забега с поля пропадают все танки (и игроков, и врагов),
//! пули, бонусы и звёздочки — остаются только стены. Ребёнок — кот,
//! управляет своими стрелками. Мышкой управляет родитель (своими
//! стрелками) или компьютер — выбор в меню (MOUSE). Оба бегают по клеткам
//! (как в «Пакмане»): поворот можно нажать заранее — свернёт на ближайшем
//! перекрёстке; отпустил кнопку — остановится на клетке.
//! Кот быстрее мышки (`cat_speed`, `mouse_speed`).
//!
//! Догнал за `chase_time` секунд — награда ребёнку: щит, «граната»
//! (бонусные танки замирают), «лопата» и +1 жизнь. Не догнал — мышка
//! убегает в норку, ничего не будет.
//!
//! Пока идёт забег, враги стоят и не стреляют, танки игроков стоят.

use std::collections::VecDeque;
use macroquad::prelude::*;
use crate::config::RunnerChoice;
use crate::entities::bonus::BonusKind;
use crate::entities::direction::Direction;
use crate::entities::runners::{draw_cat, draw_mouse};
use crate::map::Tile;
use crate::sound::Sfx;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::show::Show;
use super::state::{player_color, Game};

/// «Приготовились»: сколько секунд оба стоят и видна надпись.
const READY: f32 = 1.5;
/// После поимки (или побега) — сколько ещё длится представление.
const AFTER: f32 = 1.2;

/// Бегун по клеткам: из клетки `from` в соседнюю `to`, пройдено `u` (0..1).
/// Им же бегает воришка у полицейского (police.rs).
#[derive(Clone, Copy)]
pub(crate) struct Mover {
    pub(crate) from: IVec2,
    pub(crate) to: IVec2,
    pub(crate) u: f32,
    pub(crate) dir: Direction,
    /// Смотрит влево (для рисунка).
    pub(crate) left: bool,
}

impl Mover {
    pub(crate) fn new(at: IVec2) -> Self {
        Self { from: at, to: at, u: 0.0, dir: Direction::Right, left: false }
    }

    pub(crate) fn moving(&self) -> bool {
        self.from != self.to
    }

    /// Центр, пиксели.
    pub(crate) fn pos(&self, ts: f32) -> Vec2 {
        let a = (self.from.as_vec2() + 0.5) * ts;
        let b = (self.to.as_vec2() + 0.5) * ts;
        a.lerp(b, self.u)
    }

    /// Шаг: `want` — куда хотят (None — остановиться на клетке);
    /// `turn_back` — можно ли развернуться посреди клетки.
    pub(crate) fn step(&mut self, want: Option<Direction>, speed: f32, dt: f32, turn_back: bool, free: &impl Fn(IVec2) -> bool) {
        if let Some(d) = want {
            if !self.moving() {
                self.go(self.from, d, free);
            } else if turn_back && d == self.dir.opposite() {
                std::mem::swap(&mut self.from, &mut self.to);
                self.u = 1.0 - self.u;
                self.set_dir(d);
            }
        }
        if !self.moving() {
            return;
        }
        self.u += speed * dt;
        while self.u >= 1.0 {
            self.u -= 1.0;
            self.from = self.to;
            // На клетке: свернуть, куда просят; нельзя — дальше прямо,
            // пока кнопку держат; отпустили — стоп.
            let dir = self.dir;
            let ok = match want {
                Some(d) => self.go(self.from, d, free) || self.go(self.from, dir, free),
                None => false,
            };
            if !ok {
                self.to = self.from;
                self.u = 0.0;
                break;
            }
        }
    }

    fn go(&mut self, at: IVec2, d: Direction, free: &impl Fn(IVec2) -> bool) -> bool {
        let n = at + d.vector();
        if free(n) {
            self.from = at;
            self.to = n;
            self.set_dir(d);
            true
        } else {
            false
        }
    }

    fn set_dir(&mut self, d: Direction) {
        self.dir = d;
        match d {
            Direction::Left => self.left = true,
            Direction::Right => self.left = false,
            _ => {}
        }
    }
}

/// Чем кончилось.
#[derive(Clone, Copy, PartialEq)]
enum End {
    Caught(Vec2),
    Escaped(Vec2),
}

/// Идущие салки.
pub struct RunShow {
    /// Прошло реальных секунд.
    pub t: f32,
    cat: Mover,
    mouse: Mover,
    /// Индекс игрока-родителя, если мышкой управляет он.
    parent: Option<usize>,
    /// Конец и сколько прошло после него.
    end: Option<(End, f32)>,
}

impl Game {
    /// Идёт забег (танки спрятаны и стоят).
    pub fn run_active(&self) -> bool {
        matches!(self.show, Some(Show::Run(_)))
    }

    /// Можно ли коту или мышке в клетку: не стена, не вода, не штаб.
    fn chase_free(&self, t: IVec2) -> bool {
        let (w, h) = (self.map.width, self.map.height);
        t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && !matches!(self.map.get_tile(t.x, t.y), Tile::Brick | Tile::Steel | Tile::Water | Tile::Eagle)
    }

    /// Расстояния по клеткам от `from` до всех клеток (-1 — не дойти).
    fn chase_dist(&self, from: IVec2) -> Vec<i32> {
        let (w, h) = (self.map.width, self.map.height);
        let idx = |t: IVec2| (t.x + t.y * w) as usize;
        let mut d = vec![-1; (w * h) as usize];
        if !self.chase_free(from) {
            return d;
        }
        let mut q = VecDeque::new();
        d[idx(from)] = 0;
        q.push_back(from);
        while let Some(c) = q.pop_front() {
            for dir in Direction::all() {
                let n = c + dir.vector();
                if self.chase_free(n) && d[idx(n)] < 0 {
                    d[idx(n)] = d[idx(c)] + 1;
                    q.push_back(n);
                }
            }
        }
        d
    }

    /// Бонус «Бегун»: начать салки.
    pub(crate) fn start_run_show(&mut self) {
        let ts = self.tile_size;
        let (w, h) = (self.map.width, self.map.height);
        // Кот — там, где ребёнок (или где он появится), в ближайшей
        // свободной клетке.
        let child_at = self
            .players
            .get(self.child)
            .map(|p| if p.tank.alive { p.tank.pos } else { p.spawn })
            .map(|p| ((p + vec2(ts, ts) * 0.5) / ts).floor().as_ivec2())
            .unwrap_or(ivec2(w / 2, h - 3));
        let all: Vec<IVec2> = (0..w).flat_map(|x| (0..h).map(move |y| ivec2(x, y))).filter(|t| self.chase_free(*t)).collect();
        let Some(cat_at) = all.iter().copied().min_by_key(|t| (*t - child_at).abs().element_sum()) else { return };
        // Мышка — далеко от кота (по пути 10–16 клеток, а если таких нет —
        // самая дальняя достижимая).
        let dist = self.chase_dist(cat_at);
        let reach: Vec<(IVec2, i32)> = all.iter().map(|t| (*t, dist[(t.x + t.y * w) as usize])).filter(|(_, d)| *d > 0).collect();
        let good: Vec<IVec2> = reach.iter().filter(|(_, d)| (10..=16).contains(d)).map(|(t, _)| *t).collect();
        let mouse_at = if good.is_empty() {
            reach.iter().max_by_key(|(_, d)| *d).map(|(t, _)| *t).unwrap_or(cat_at)
        } else {
            good[rand::gen_range(0, good.len())]
        };
        let parent = match self.runner {
            RunnerChoice::Parent if self.players.len() > 1 => Some(1 - self.child.min(1)),
            _ => None,
        };
        self.quiet_enemy_bullets();
        self.bullets.clear();
        let mut cat = Mover::new(cat_at);
        cat.left = mouse_at.x < cat_at.x;
        let mut mouse = Mover::new(mouse_at);
        mouse.left = cat_at.x > mouse_at.x;
        self.show = Some(Show::Run(RunShow { t: 0.0, cat, mouse, parent, end: None }));
    }

    /// Компьютер за мышку: в соседнюю клетку, где дальше всего от кота
    /// (из равных — случайно).
    fn mouse_ai(&self, r: &RunShow) -> Option<Direction> {
        let w = self.map.width;
        let dist = self.chase_dist(r.cat.to);
        let at = r.mouse.to;
        let mut best: Vec<(Direction, i32)> = Vec::new();
        for d in Direction::all() {
            let n = at + d.vector();
            if !self.chase_free(n) {
                continue;
            }
            let v = dist[(n.x + n.y * w) as usize];
            // Не бежать назад, если есть куда ещё (меньше метаний).
            let v = if d == r.mouse.dir.opposite() && r.mouse.moving() { v - 1 } else { v };
            best.push((d, v));
        }
        let top = best.iter().map(|(_, v)| *v).max()?;
        let opts: Vec<Direction> = best.into_iter().filter(|(_, v)| *v == top).map(|(d, _)| d).collect();
        // Держим направление, если оно среди лучших.
        if opts.contains(&r.mouse.dir) {
            return Some(r.mouse.dir);
        }
        Some(opts[rand::gen_range(0, opts.len())])
    }

    /// Кадр салок.
    pub(crate) fn run_tick(&mut self, dt: f32) {
        let ts = self.tile_size;
        let child = self.child;
        let (cat_v, mouse_v, limit) = (self.tuning.cat_speed, self.tuning.mouse_speed, self.tuning.chase_time);
        let Some(Show::Run(r)) = &self.show else { return };
        let ready = r.t < READY;
        let parent = r.parent;
        let ai = if parent.is_none() && !ready && r.end.is_none() { self.mouse_ai(r) } else { None };
        // Кнопки (читаем всегда — чтобы зажатые заранее сработали сразу).
        let mut want_cat = None;
        if let Some(p) = self.players.get_mut(child) {
            want_cat = p.dir_input.update(&p.keys);
        }
        let mut want_mouse = ai;
        if let Some(pi) = parent {
            if let Some(p) = self.players.get_mut(pi) {
                want_mouse = p.dir_input.update(&p.keys);
            }
        }
        let free = |t: IVec2| self.chase_free(t);
        let Some(Show::Run(r)) = &self.show else { return };
        let mut cat = r.cat;
        let mut mouse = r.mouse;
        let mut end = r.end;
        let t = r.t + dt;
        if let Some((_, after)) = &mut end {
            *after += dt;
        } else if !ready {
            cat.step(want_cat, cat_v, dt, true, &free);
            mouse.step(want_mouse, mouse_v, dt, parent.is_some(), &free);
            let (cp, mp) = (cat.pos(ts), mouse.pos(ts));
            if (cp - mp).length() < ts * 1.1 {
                end = Some((End::Caught(mp), 0.0));
            } else if t >= READY + limit {
                end = Some((End::Escaped(mp), 0.0));
            }
        }
        let finished = end.is_some_and(|(_, a)| a >= AFTER);
        let caught_now = matches!(end, Some((End::Caught(_), a)) if a == 0.0);
        if let Some(Show::Run(r)) = &mut self.show {
            r.t = t;
            r.cat = cat;
            r.mouse = mouse;
            r.end = end;
        }
        if caught_now {
            if let Some((End::Caught(at), _)) = end {
                self.mouse_caught(at);
            }
        }
        if finished {
            self.show = None;
        }
    }

    /// Кот поймал мышку: звёздочки и награда ребёнку — щит, граната (бонусные
    /// танки замирают, а не взрываются), лопата, +1 жизнь.
    fn mouse_caught(&mut self, at: Vec2) {
        let child = self.child;
        // Без взрыва (это же игра в салки) — только звёздочки (draw_run).
        self.sfx.push(Sfx::LifeUp);
        for k in [BonusKind::Helmet, BonusKind::Grenade, BonusKind::Timer, BonusKind::Shovel, BonusKind::Life] {
            self.apply_bonus(child, k);
        }
        let points = self.tuning.bonus_points;
        self.award(child, points, at);
    }

    /// Нарисовать салки (поверх карты; танков в это время не видно).
    pub(crate) fn draw_run(&self, r: &RunShow) {
        let ts = self.tile_size;
        let field = vec2(self.map.width as f32, self.map.height as f32) * ts;
        let cat_col = player_color(self.child);
        let mouse_col = match r.parent {
            Some(p) => player_color(p),
            None => Color::new(0.7, 0.7, 0.7, 1.0),
        };
        let playing = r.end.is_none() && r.t >= READY;
        let cp = r.cat.pos(ts);
        let mp = r.mouse.pos(ts);
        // Мышка (пока не поймали и не убежала).
        if r.end.is_none() {
            self.mirrored(mp, r.mouse.left, || draw_mouse(mp, ts * 2.6, r.t, playing && r.mouse.moving(), mouse_col));
        }
        if let Some((End::Escaped(at), a)) = r.end {
            // Убежала: норка на месте мышки.
            let k = (a / AFTER).min(1.0);
            draw_ellipse(at.x, at.y + ts * 0.3, ts * 0.5, ts * 0.25, 0.0, Color::new(0.1, 0.06, 0.03, 1.0 - k));
        }
        self.mirrored(cp, r.cat.left, || draw_cat(cp, ts * 3.2, r.t, playing && r.cat.moving(), cat_col));
        if let Some((End::Caught(at), a)) = r.end {
            for k in 0..10 {
                let ang = k as f32 / 10.0 * std::f32::consts::TAU;
                let p = at + vec2(ang.cos(), ang.sin()) * ts * 3.0 * a;
                draw_circle(p.x, p.y, ts * 0.2 * (1.0 - a / AFTER).max(0.0), YELLOW);
            }
        }
        // Надпись и полоска времени.
        let msg = match r.end {
            _ if r.t < READY => Some("Лови мышку!"),
            Some((End::Caught(_), _)) => Some("Поймал!"),
            Some((End::Escaped(_), _)) => Some("Убежала в норку!"),
            None => None,
        };
        if let Some(m) = msg {
            let size = ts * 1.6;
            let d = measure_text_nice(m, None, size as u16, 1.0);
            let (x, y) = (field.x / 2.0 - d.width / 2.0, field.y * 0.45);
            draw_rectangle(x - ts * 0.5, y - d.offset_y - ts * 0.3, d.width + ts, d.height + ts * 0.6, Color::new(0.0, 0.0, 0.0, 0.6));
            draw_text_nice(m, x, y, size, YELLOW);
        }
        if r.end.is_none() {
            let left = 1.0 - ((r.t - READY).max(0.0) / self.tuning.chase_time.max(1.0)).min(1.0);
            draw_rectangle(0.0, 0.0, field.x * left, ts * 0.3, Color::new(1.0, 0.8, 0.2, 0.9));
        }
    }

    /// Нарисовать героя, отражённого по горизонтали, если он смотрит
    /// влево (рисунки — мордой вправо).
    fn mirrored(&self, c: Vec2, left: bool, draw: impl FnOnce()) {
        if !left {
            draw();
            return;
        }
        let ts = self.tile_size;
        let cam = super::hud::game_camera(ts, self.map.width, self.map.height);
        let mut m = super::hud::game_camera(ts, self.map.width, self.map.height);
        m.target.x = 2.0 * c.x - cam.target.x;
        m.zoom.x = -cam.zoom.x;
        set_camera(&m);
        draw();
        set_camera(&cam);
    }
}
