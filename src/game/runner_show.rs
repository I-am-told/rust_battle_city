//! Бонус «Бегун» — мишень для ребёнка (лёгкий режим).
//!
//! Герой (выбор в меню — RUNNER) выбегает с любого края (слева, справа
//! или сверху), петляет по карте через `run_waypoints` случайных точек в
//! обход стен (путь ищется по тайлам) — то быстрее, то медленнее, иногда
//! останавливается оглядеться — и убегает за случайный край. Заранее не
//! угадать, где он будет. Ребёнок должен в него попасть.
//!
//! Пока бегун на поле:
//! - враги стоят и не стреляют, их пули гаснут;
//! - пули игроков «волшебные»: пролетают сквозь стены, танки и штаб и
//!   ничего не ломают; убить ими можно только бегуна (и только пулей
//!   ребёнка).
//!
//! Попал — награда ребёнку: щит, «граната» (бонусные танки не взрываются,
//! а замирают вместе со всеми — как от часов), «лопата» и +1 жизнь.
//! Не попал — бегун убегает, ничего не будет.

use std::collections::VecDeque;
use macroquad::prelude::*;
use crate::entities::bonus::BonusKind;
use crate::entities::effects::{Effect, EffectKind};
use crate::entities::runners::{draw_runner, RunPose, RunnerKind};
use crate::map::Tile;
use crate::sound::Sfx;
use super::show::Show;
use super::state::Game;

/// Размер рисунка бегуна, тайлов.
const SIZE: f32 = 2.0;
/// После попадания — сколько ещё секунд длится представление (салют).
const AFTER_HIT: f32 = 1.0;

/// Кусок пути: откуда, куда, сколько секунд (пауза — откуда = куда).
#[derive(Clone, Copy)]
struct Leg {
    a: Vec2,
    b: Vec2,
    dur: f32,
}

/// Идущий забег.
pub struct RunShow {
    pub kind: RunnerKind,
    /// Прошло реальных секунд.
    pub t: f32,
    legs: Vec<Leg>,
    /// Попали: сколько прошло после.
    hit: Option<f32>,
    /// Где был бегун при попадании.
    hit_at: Vec2,
}

impl RunShow {
    /// Где бегун сейчас (центр, пиксели) и куда смотрит (влево — true).
    fn pos(&self) -> (Vec2, bool) {
        let mut t = self.t;
        let mut left = false;
        for l in &self.legs {
            if l.b.x != l.a.x {
                left = l.b.x < l.a.x;
            }
            if t <= l.dur {
                let u = if l.dur > 0.0 { t / l.dur } else { 1.0 };
                return (l.a.lerp(l.b, u), left);
            }
            t -= l.dur;
        }
        (self.legs.last().map(|l| l.b).unwrap_or_default(), left)
    }

    fn total(&self) -> f32 {
        self.legs.iter().map(|l| l.dur).sum()
    }
}

impl Game {
    /// Идёт забег (пули игроков — волшебные, враги стоят).
    pub fn run_active(&self) -> bool {
        matches!(self.show, Some(Show::Run(_)))
    }

    /// Бонус «Бегун»: выпустить героя.
    pub(crate) fn start_run_show(&mut self) {
        let kind = self.runner.pick();
        let legs = self.runner_route();
        self.quiet_enemy_bullets();
        self.show = Some(Show::Run(RunShow { kind, t: 0.0, legs, hit: None, hit_at: Vec2::ZERO }));
    }

    /// Можно ли бегуну в тайл (стены, вода и штаб — нет; нижние ряды со
    /// штабом и стартами игроков — тоже нет).
    fn runner_free(&self, t: IVec2) -> bool {
        let (w, h) = (self.map.width, self.map.height);
        t.x >= 0 && t.y >= 0 && t.x < w && t.y < h - 5 && !matches!(self.map.get_tile(t.x, t.y), Tile::Brick | Tile::Steel | Tile::Water | Tile::Eagle)
    }

    /// Кратчайший путь по тайлам от `from` до любой из `goals` (поиск в
    /// ширину; порядок соседей перемешан — пути разнообразнее).
    fn runner_bfs(&self, from: IVec2, goal: impl Fn(IVec2) -> bool) -> Option<Vec<IVec2>> {
        let (w, h) = (self.map.width, self.map.height);
        let idx = |t: IVec2| (t.x + t.y * w) as usize;
        let mut prev: Vec<i32> = vec![-2; (w * h) as usize];
        let mut q = VecDeque::new();
        prev[idx(from)] = -1;
        q.push_back(from);
        let mut ends = Vec::new();
        while let Some(c) = q.pop_front() {
            if goal(c) {
                ends.push(c);
            }
            let mut dirs = [ivec2(1, 0), ivec2(0, 1), ivec2(0, -1), ivec2(-1, 0)];
            for i in (1..4).rev() {
                dirs.swap(i, rand::gen_range(0, i + 1));
            }
            for d in dirs {
                let n = c + d;
                if self.runner_free(n) && prev[idx(n)] == -2 {
                    prev[idx(n)] = idx(c) as i32;
                    q.push_back(n);
                }
            }
        }
        if ends.is_empty() {
            return None;
        }
        // Из подходящих — случайная (а не ближайшая) цель.
        let mut cur = ends[rand::gen_range(0, ends.len())];
        let mut tiles = vec![cur];
        while prev[idx(cur)] >= 0 {
            let p = prev[idx(cur)];
            cur = ivec2(p % w, p / w);
            tiles.push(cur);
        }
        tiles.reverse();
        Some(tiles)
    }

    /// Маршрут на 10–22 секунды: если с выбранного края далеко не убежать
    /// (закуток), пробуем другой край.
    fn runner_route(&self) -> Vec<Leg> {
        let mut best = self.runner_route_once();
        for _ in 0..12 {
            let t: f32 = best.iter().map(|l| l.dur).sum();
            if t >= 10.0 {
                break;
            }
            best = self.runner_route_once();
        }
        best
    }

    /// Маршрут: с края поля через несколько случайных точек (недалеко друг
    /// от друга) за край, со случайной скоростью на каждом отрезке и
    /// паузами. Точки добавляются, пока бег не займёт ~14 секунд.
    fn runner_route_once(&self) -> Vec<Leg> {
        let (w, h) = (self.map.width, self.map.height);
        let ts = self.tile_size;
        let center = |t: IVec2| (t.as_vec2() + vec2(0.5, 0.5)) * ts;
        let edge = |t: IVec2| t.x == 0 || t.x == w - 1 || t.y == 0;
        // Шаг за край — снаружи поля.
        let outside = |t: IVec2| {
            let c = center(t);
            if t.y == 0 && t.x != 0 && t.x != w - 1 {
                c - vec2(0.0, ts * 1.5)
            } else if t.x == 0 {
                c - vec2(ts * 1.5, 0.0)
            } else {
                c + vec2(ts * 1.5, 0.0)
            }
        };
        let avg = self.tuning.run_speed.max(0.5);
        let mut legs: Vec<Leg> = Vec::new();
        let add_path = |legs: &mut Vec<Leg>, tiles: &[IVec2], speed: f32| {
            for w2 in tiles.windows(2) {
                legs.push(Leg { a: center(w2[0]), b: center(w2[1]), dur: 1.0 / (speed) });
            }
        };
        // Откуда выбегает: случайная свободная клетка на краю.
        let edges: Vec<IVec2> = (0..w)
            .flat_map(|x| (0..h).map(move |y| ivec2(x, y)))
            .filter(|t| edge(*t) && self.runner_free(*t))
            .collect();
        if edges.is_empty() {
            let y = (h as f32 / 3.0) * ts;
            return vec![Leg { a: vec2(-ts, y), b: vec2(w as f32 * ts + ts, y), dur: (w as f32 + 2.0) / avg }];
        }
        let start = edges[rand::gen_range(0, edges.len())];
        legs.push(Leg { a: outside(start), b: center(start), dur: 1.5 / avg });
        let mut cur = start;
        let points = self.tuning.run_waypoints.max(1);
        for _ in 0..points {
            let so_far: f32 = legs.iter().map(|l| l.dur).sum();
            if so_far > 14.0 {
                break;
            }
            // Следующая точка — в 5–10 клетках (не рядом и не через всю карту).
            let near = |t: IVec2| {
                let d = (t - cur).abs();
                (5..=10).contains(&d.max_element()) && d.x + d.y <= 14
            };
            let Some(path) = self.runner_bfs(cur, near) else { break };
            let speed = avg * rand::gen_range(0.6, 1.4);
            add_path(&mut legs, &path, speed);
            cur = *path.last().unwrap();
            // Иногда — остановиться и оглядеться.
            if rand::gen_range(0, 10) < 3 {
                let c = center(cur);
                legs.push(Leg { a: c, b: c, dur: rand::gen_range(0.4, 1.0) });
            }
        }
        // И убежать за случайный край.
        if let Some(path) = self.runner_bfs(cur, edge) {
            add_path(&mut legs, &path, avg * rand::gen_range(0.8, 1.3));
            let last = *path.last().unwrap();
            legs.push(Leg { a: center(last), b: outside(last), dur: 1.5 / avg });
        }
        legs
    }

    /// Кадр забега: бег по маршруту, проверка попаданий, конец.
    pub(crate) fn run_tick(&mut self, dt: f32) {
        let ts = self.tile_size;
        let child_id = self.players.get(self.child).map(|p| p.tank.id);
        let Some(Show::Run(r)) = &mut self.show else { return };
        r.t += dt;
        if let Some(h) = &mut r.hit {
            *h += dt;
            if *h >= AFTER_HIT {
                self.show = None;
            }
            return;
        }
        if r.t >= r.total() {
            // Убежал.
            self.show = None;
            return;
        }
        // Попадание: волшебная пуля ребёнка в бегуна.
        let (c, _) = r.pos();
        let (hw, hh) = (ts * 0.7, ts * 0.9);
        let mut hit = false;
        for b in self.bullets.iter_mut().filter(|b| b.alive && b.ghost && Some(b.owner_id) == child_id) {
            let bc = b.pos + vec2(b.size, b.size) / 2.0;
            if (bc.x - c.x).abs() < hw + b.size / 2.0 && (bc.y - c.y).abs() < hh + b.size / 2.0 {
                b.alive = false;
                hit = true;
            }
        }
        if hit {
            r.hit = Some(0.0);
            r.hit_at = c;
            self.runner_caught(c);
        }
    }

    /// Ребёнок попал в бегуна: салют и награда — щит, граната (бонусные
    /// танки замирают, а не взрываются), лопата, +1 жизнь.
    fn runner_caught(&mut self, at: Vec2) {
        let child = self.child;
        self.effects.push(Effect::new(at, EffectKind::Big, self.tank_size * 1.5));
        self.sfx.push(Sfx::EnemyBoom);
        self.sfx.push(Sfx::LifeUp);
        for k in [BonusKind::Helmet, BonusKind::Grenade, BonusKind::Timer, BonusKind::Shovel, BonusKind::Life] {
            self.apply_bonus(child, k);
        }
        let points = self.tuning.bonus_points;
        self.award(child, points, at);
    }

    /// Нарисовать бегуна (поверх всего).
    pub(crate) fn draw_run(&self, r: &RunShow) {
        let ts = self.tile_size;
        let s = ts * SIZE;
        if let Some(h) = r.hit {
            // Попали: звёздочки разлетаются.
            for k in 0..10 {
                let a = k as f32 / 10.0 * std::f32::consts::TAU;
                let p = r.hit_at + vec2(a.cos(), a.sin()) * ts * 3.0 * h;
                draw_circle(p.x, p.y, ts * 0.2 * (1.0 - h / AFTER_HIT), YELLOW);
            }
            return;
        }
        let (c, left) = r.pos();
        // Мишень вокруг — видно, куда стрелять.
        let pulse = 0.5 + 0.5 * (r.t * 6.0).sin();
        draw_circle_lines(c.x, c.y, ts * (1.1 + 0.1 * pulse), 2.0, Color::new(1.0, 0.3, 0.3, 0.7));
        if left {
            // Бежит влево — рисуем отражённым: камера, зеркальная по x
            // относительно бегуна.
            let cam = super::hud::game_camera(ts, self.map.width, self.map.height);
            let mut m = super::hud::game_camera(ts, self.map.width, self.map.height);
            m.target.x = 2.0 * c.x - cam.target.x;
            m.zoom.x = -cam.zoom.x;
            set_camera(&m);
            draw_runner(r.kind, c, s, r.t, RunPose::Run);
            set_camera(&cam);
        } else {
            draw_runner(r.kind, c, s, r.t, RunPose::Run);
        }
    }
}
