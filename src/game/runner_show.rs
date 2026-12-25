//! Бонус «Бегун» — мишень для ребёнка (лёгкий режим).
//!
//! Герой (выбор в меню — RUNNER) пробегает карту слева направо, обходя
//! стены (путь ищется по тайлам), `run_laps` раз — каждый раз по другой
//! дороге. Ребёнок должен в него попасть.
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

/// Идущий забег.
pub struct RunShow {
    pub kind: RunnerKind,
    /// Прошло реальных секунд.
    pub t: f32,
    /// Точки пути текущего круга (центры тайлов, пиксели).
    path: Vec<Vec2>,
    /// Сколько пройдено по пути, пиксели.
    dist: f32,
    /// Осталось кругов после текущего.
    laps_left: u32,
    /// Попали: сколько прошло после.
    hit: Option<f32>,
    /// Где был бегун при попадании.
    hit_at: Vec2,
}

impl RunShow {
    /// Где бегун сейчас (центр, пиксели).
    fn pos(&self) -> Vec2 {
        let mut d = self.dist;
        for w in self.path.windows(2) {
            let len = (w[1] - w[0]).length();
            if d <= len {
                return w[0].lerp(w[1], if len > 0.0 { d / len } else { 1.0 });
            }
            d -= len;
        }
        self.path.last().copied().unwrap_or_default()
    }

    fn length(&self) -> f32 {
        self.path.windows(2).map(|w| (w[1] - w[0]).length()).sum()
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
        let path = self.runner_path();
        let laps = self.tuning.run_laps.max(1);
        self.quiet_enemy_bullets();
        self.show = Some(Show::Run(RunShow { kind, t: 0.0, path, dist: 0.0, laps_left: laps - 1, hit: None, hit_at: Vec2::ZERO }));
    }

    /// Путь слева направо в обход стен: поиск в ширину по тайлам от
    /// случайного свободного тайла левого края до случайного достижимого
    /// тайла правого края. Не нашлось — бежит прямо (перепрыгивая стены).
    fn runner_path(&self) -> Vec<Vec2> {
        let (w, h) = (self.map.width, self.map.height);
        let ts = self.tile_size;
        let free = |x: i32, y: i32| {
            x >= 0 && y >= 0 && x < w && y < h && !matches!(self.map.get_tile(x, y), Tile::Brick | Tile::Steel | Tile::Water | Tile::Eagle)
        };
        let center = |t: IVec2| (t.as_vec2() + vec2(0.5, 0.5)) * ts;
        // Нижние ряды (штаб, старты игроков) — не для бегуна.
        let max_row = h - 5;
        for _ in 0..30 {
            let sy = rand::gen_range(1, max_row);
            if !free(0, sy) {
                continue;
            }
            let idx = |x: i32, y: i32| (x + y * w) as usize;
            let mut prev: Vec<i32> = vec![-2; (w * h) as usize];
            let mut q = VecDeque::new();
            prev[idx(0, sy)] = -1;
            q.push_back(ivec2(0, sy));
            let mut ends = Vec::new();
            while let Some(c) = q.pop_front() {
                if c.x == w - 1 {
                    ends.push(c);
                }
                // Чуть перемешать порядок соседей — пути разнообразнее.
                let mut dirs = [ivec2(1, 0), ivec2(0, 1), ivec2(0, -1), ivec2(-1, 0)];
                if rand::gen_range(0, 2) == 0 {
                    dirs.swap(1, 2);
                }
                for d in dirs {
                    let n = c + d;
                    if n.y < max_row && free(n.x, n.y) && prev[idx(n.x, n.y)] == -2 {
                        prev[idx(n.x, n.y)] = idx(c.x, c.y) as i32;
                        q.push_back(n);
                    }
                }
            }
            if ends.is_empty() {
                continue;
            }
            let mut cur = ends[rand::gen_range(0, ends.len())];
            let mut tiles = vec![cur];
            while prev[idx(cur.x, cur.y)] >= 0 {
                let p = prev[idx(cur.x, cur.y)] as usize;
                cur = ivec2(p as i32 % w, p as i32 / w);
                tiles.push(cur);
            }
            tiles.reverse();
            // Выбегает из-за левого края и убегает за правый.
            let mut path = vec![center(tiles[0]) - vec2(ts * 1.5, 0.0)];
            path.extend(tiles.iter().map(|t| center(*t)));
            path.push(center(*tiles.last().unwrap()) + vec2(ts * 1.5, 0.0));
            return path;
        }
        let y = (rand::gen_range(2, max_row) as f32 + 0.5) * ts;
        vec![vec2(-ts * 1.5, y), vec2(w as f32 * ts + ts * 1.5, y)]
    }

    /// Кадр забега: бег по пути, проверка попаданий, конец.
    pub(crate) fn run_tick(&mut self, dt: f32) {
        let ts = self.tile_size;
        let speed = self.tuning.run_speed.max(0.5) * ts;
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
        r.dist += speed * dt;
        if r.dist >= r.length() {
            if r.laps_left == 0 {
                // Убежал.
                self.show = None;
                return;
            }
            r.laps_left -= 1;
            r.dist = 0.0;
            r.path = Vec::new();
        }
        let need_path = r.path.is_empty();
        if need_path {
            let path = self.runner_path();
            let Some(Show::Run(r)) = &mut self.show else { return };
            r.path = path;
        }
        let Some(Show::Run(r)) = &mut self.show else { return };
        // Попадание: волшебная пуля ребёнка в бегуна.
        let c = r.pos();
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
        let c = r.pos();
        // Мишень вокруг — видно, куда стрелять.
        let pulse = 0.5 + 0.5 * (r.t * 6.0).sin();
        draw_circle_lines(c.x, c.y, ts * (1.1 + 0.1 * pulse), 2.0, Color::new(1.0, 0.3, 0.3, 0.7));
        draw_runner(r.kind, c, s, r.t, RunPose::Run);
    }
}
