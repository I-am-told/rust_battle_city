//! «Представления» — бонусы, во время которых остальная игра затихает:
//! всё замедляется (кроме самого представления), враги не стреляют, а уже
//! летящие вражеские пули гаснут и никому не вредят. Игрок стрелять может.
//! Длится `show_time` секунд реального времени (по умолчанию 5).
//!
//! Представления идут парой, всегда по порядку:
//! 1. «Стройка»: строители готовят поле для бегуна — ставят кирпичики-
//!    ступеньки (по ним он прыгает) и кирпичи повыше, между некоторыми
//!    ступеньками (их он разобьёт головой в прыжке). План стройки
//!    сохраняется в `run_plan`.
//! 2. «Бегун»: следующий бонус после стройки. Герой бежит слева направо,
//!    прыгая с кирпичика на кирпичик, и 3–5 раз в прыжке разбивает головой
//!    кирпич над собой. Без подготовленного поля бегун не появляется.
//!
//! Пока идёт стройка, места будущих кирпичей заняты (`GameMap::reserved`):
//! танки туда не заезжают, поэтому кирпич всегда встаёт на своё место.

use macroquad::prelude::*;
use crate::entities::builders::{draw_builder, BuilderKind, Pose};
use crate::entities::effects::{Effect, EffectKind};
use crate::entities::runners::{draw_runner, RunPose, RunnerKind};
use crate::entities::tank::Team;
use crate::map::Tile;
use crate::sound::Sfx;
use super::state::Game;

/// Идущее представление.
pub enum Show {
    Build(BuildShow),
    Run(RunShow),
}

/// План стройки для бегуна (тайлы).
#[derive(Clone, Debug, Default)]
pub struct RunPlan {
    /// Кирпичики-ступеньки слева направо: бегун приземляется на их верх.
    pub stones: Vec<IVec2>,
    /// Кирпичи «для головы»: (номер ступеньки, тайл) — висит над серединой
    /// прыжка с этой ступеньки на следующую.
    pub heads: Vec<(usize, IVec2)>,
    /// Базовый ряд дорожки (если ступенек не осталось — бежит по нему).
    pub ground: i32,
}

/// «Стройка».
pub struct BuildShow {
    pub kind: BuilderKind,
    /// Прошло реальных секунд.
    pub t: f32,
    pub jobs: Vec<Job>,
}

/// Один строитель и его кирпичик (один тайл).
pub struct Job {
    pub tile: IVec2,
    /// Откуда приходит (центр, в пикселях) — край поля.
    pub from: Vec2,
    /// Когда выходит, секунд от начала.
    pub start: f32,
    pub placed: bool,
}

/// Прыжок бегуна с точки на точку (ступни), высота дуги и кирпич, который
/// он разобьёт головой в верхней точке.
#[derive(Clone, Copy, Debug)]
struct Leg {
    a: Vec2,
    b: Vec2,
    h: f32,
    head: Option<IVec2>,
}

/// «Бегун».
pub struct RunShow {
    pub kind: RunnerKind,
    /// Прошло реальных секунд.
    pub t: f32,
    /// Куски пути: (кусок, начало, длительность), секунды.
    legs: Vec<(Leg, f32, f32)>,
    /// Какие удары головой уже были (по номеру прыжка).
    hit: Vec<bool>,
    /// Когда разбил последний кирпич (для позы удара).
    last_smash: f32,
}

// Расписание одного строителя (секунды от его выхода).
const WALK: f32 = 1.6;
const HAMMER: f32 = 0.6;
/// Размер бегуна в тайлах (рисунок).
const RUNNER_SIZE: f32 = 2.6;
/// Насколько голова бегуна выше ступней, в долях размера рисунка.
const HEAD_TOP: f32 = 0.87;

impl Show {
    fn t(&self) -> f32 {
        match self {
            Show::Build(b) => b.t,
            Show::Run(r) => r.t,
        }
    }
}

impl RunShow {
    /// Где ступни бегуна, высота над опорой (для тени) и поза в момент `t`.
    fn at(&self, t: f32) -> (Vec2, f32, RunPose) {
        let Some(&(leg, start, dur)) = self.legs.iter().find(|(_, s, d)| t < s + d).or(self.legs.last()) else {
            return (Vec2::ZERO, 0.0, RunPose::Run);
        };
        let u = ((t - start) / dur).clamp(0.0, 1.0);
        let arc = 4.0 * u * (1.0 - u);
        let smash = t - self.last_smash < 0.2;
        let p = leg.a.lerp(leg.b, u) - vec2(0.0, leg.h * arc);
        // Высота над опорой — для тени (опора между точками — по прямой).
        let pose = if smash {
            RunPose::Smash
        } else if leg.h <= 0.0 {
            // Стоит на ступеньке — перебирает ногами перед прыжком.
            RunPose::Run
        } else {
            RunPose::Jump
        };
        (p, leg.h * arc, pose)
    }
}

impl Game {
    /// Можно ли ставить кирпичик в тайл: там пусто (или песок/лёд), рядом
    /// нет бетона и штаба
    /// (не закрыть вход в домик), не у точек появления и не у танков.
    fn buildable(&self, t: IVec2) -> bool {
        let ts = self.tile_size;
        if t.x < 0 || t.y < 0 || t.x >= self.map.width || t.y >= self.map.height || !open_ground(self.map.get_tile(t.x, t.y)) {
            return false;
        }
        let near_hard = [ivec2(1, 0), ivec2(-1, 0), ivec2(0, 1), ivec2(0, -1)]
            .iter()
            .any(|d| matches!(self.map.get_tile(t.x + d.x, t.y + d.y), Tile::Steel | Tile::Eagle));
        if near_hard {
            return false;
        }
        let mut keep_clear: Vec<IVec2> = self.spawner.spawn_points().to_vec();
        keep_clear.extend(self.players.iter().map(|p| p.spawn_tile));
        if keep_clear.iter().any(|s| t.x >= s.x - 1 && t.x <= s.x + 2 && t.y >= s.y - 1 && t.y <= s.y + 2) {
            return false;
        }
        // Не под танком и не вплотную к нему (полтайла запаса).
        let (p0, p1) = (t.as_vec2() * ts - vec2(ts, ts) * 0.5, (t.as_vec2() + vec2(1.5, 1.5)) * ts);
        let mut tanks: Vec<(Vec2, f32)> = self.players.iter().filter(|p| p.tank.alive).map(|p| (p.tank.pos, p.tank.size)).collect();
        tanks.extend(self.enemies.iter().filter(|e| e.alive).map(|e| (e.pos, e.size)));
        tanks.extend(self.pending.iter().map(|(e, _)| (e.pos, e.size)));
        !tanks.iter().any(|(p, s)| p.x < p1.x && p.x + s > p0.x && p.y < p1.y && p.y + s > p0.y)
    }

    /// Годится ли тайл для плана бегуна: можно построить или там уже целый
    /// кирпич (тогда строить не нужно).
    fn usable(&self, t: IVec2) -> bool {
        let whole_brick = self.map.in_bounds(t.x, t.y)
            && self.map.get_tile(t.x, t.y) == Tile::Brick
            && self.map.brick_mask[(t.x + t.y * self.map.width) as usize] == crate::map::BRICK_FULL;
        whole_brick || self.buildable(t)
    }

    /// Придумать стройку для бегуна: ряд ступенек слева направо (на разной
    /// высоте) и 3–5 кирпичей над серединами прыжков — для ударов головой
    /// (на 5 рядов выше верхней из двух ступенек).
    /// Перебирает дорожки и берёт ту, где поместилось больше всего.
    fn plan_run(&self) -> RunPlan {
        let w = self.map.width;
        let lo = self.tuning.run_head_hits_min.max(1) as usize;
        let hi = (self.tuning.run_head_hits_max as usize).max(lo);
        let want = rand::gen_range(lo, hi + 1);
        let mut best: Option<(usize, RunPlan)> = None;
        // Ряд 9..=20: над ступеньками место для удара головой (5 рядов),
        // а внизу — штаб и старты игроков, туда не лезем.
        for _ in 0..80 {
            let ground = rand::gen_range(9, 21);
            let mut stones = Vec::new();
            let mut x = rand::gen_range(2, 4);
            let mut h: i32 = rand::gen_range(0, 3);
            while x <= w - 3 {
                let row = ground - h;
                // Если точно здесь нельзя — на тайл левее или правее.
                let spot = [0, 1, -1].iter().map(|dx| ivec2(x + dx, row)).find(|t| self.usable(*t));
                if let Some(t) = spot {
                    stones.push(t);
                    x = t.x;
                }
                x += rand::gen_range(3, 5);
                h = (h + rand::gen_range(-1, 2)).clamp(0, 2);
            }
            // Удары головой — над случайными прыжками.
            let mut order: Vec<usize> = (0..stones.len().saturating_sub(1)).collect();
            for i in (1..order.len()).rev() {
                order.swap(i, rand::gen_range(0, i + 1));
            }
            let mut heads: Vec<(usize, IVec2)> = order
                .into_iter()
                .filter_map(|i| {
                    // Над серединой прыжка, на 5 (или 6) рядов выше верхней
                    // ступеньки; если там нельзя — на тайл в сторону.
                    let (a, b) = (stones[i], stones[i + 1]);
                    let (mx, top) = ((a.x + b.x + 1) / 2, a.y.min(b.y));
                    [(0, 5), (-1, 5), (1, 5), (0, 6), (-1, 6), (1, 6)]
                        .iter()
                        .map(|(dx, up)| ivec2(mx + dx, top - up))
                        .find(|t| t.x > a.x && t.x < b.x && self.usable(*t))
                        .map(|t| (i, t))
                })
                .take(want)
                .collect();
            heads.sort_by_key(|(i, _)| *i);
            // Главное — набрать нужное число ударов головой, потом — ступеньки.
            let score = heads.len() * 100 + stones.len().min(8);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, RunPlan { stones, heads, ground }));
            }
        }
        best.map(|(_, p)| p).unwrap_or_default()
    }

    /// Бонус «Стройка»: придумать стройку для бегуна, занять её места и
    /// вызвать строителей.
    pub(crate) fn start_build_show(&mut self) {
        let kind = self.builders.pick();
        let plan = self.plan_run();
        let ts = self.tile_size;
        let field_w = self.map.width as f32 * ts;
        let show_time = self.tuning.show_time;
        let mut tiles: Vec<IVec2> = plan.stones.clone();
        tiles.extend(plan.heads.iter().map(|(_, t)| *t));
        // Где кирпич уже стоит — строить не нужно.
        tiles.retain(|t| open_ground(self.map.get_tile(t.x, t.y)));
        tiles.sort_by_key(|t| t.x);
        let n = tiles.len();
        // Выходят вразнобой, но так, чтобы успеть построить и уйти.
        let latest = (show_time - WALK - HAMMER - 0.8).max(0.0);
        let mut order: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            order.swap(i, rand::gen_range(0, i + 1));
        }
        let jobs = tiles
            .iter()
            .zip(order)
            .map(|(&tile, k)| {
                let cy = (tile.y as f32 + 0.5) * ts;
                // С ближайшего бокового края (сразу внутри поля).
                let from_x = if (tile.x as f32 + 0.5) * ts < field_w / 2.0 { ts * 0.6 } else { field_w - ts * 0.6 };
                Job { tile, from: vec2(from_x, cy), start: latest * k as f32 / n.max(1) as f32, placed: false }
            })
            .collect();
        for t in &tiles {
            self.map.set_reserved(t.x, t.y, true);
        }
        self.quiet_enemy_bullets();
        self.run_plan = Some(plan);
        self.show = Some(Show::Build(BuildShow { kind, t: 0.0, jobs }));
    }

    /// Бонус «Бегун»: по готовой стройке. Ступеньки и кирпичи для головы,
    /// которые успели разбить танки, пропускаются.
    pub(crate) fn start_run_show(&mut self) {
        let Some(plan) = self.run_plan.take() else { return };
        let kind = self.runner.pick();
        let ts = self.tile_size;
        let field_w = self.map.width as f32 * ts;
        let s = ts * RUNNER_SIZE;
        let brick = |t: IVec2| self.map.get_tile(t.x, t.y) == Tile::Brick;
        // Точки, куда встают ступни: верх каждой уцелевшей ступеньки, и
        // кирпич для головы на прыжке к следующей.
        let mut feet: Vec<(Vec2, Option<IVec2>)> = Vec::new();
        for (i, st) in plan.stones.iter().enumerate() {
            if !brick(*st) {
                continue;
            }
            let head = plan.heads.iter().find(|(k, t)| *k == i && brick(*t)).map(|(_, t)| *t);
            feet.push((vec2((st.x as f32 + 0.5) * ts, st.y as f32 * ts), head));
        }
        let edge_y = feet.first().map(|f| f.0.y).unwrap_or(plan.ground as f32 * ts);
        let end_y = feet.last().map(|f| f.0.y).unwrap_or(edge_y);
        let hop = |a: Vec2, b: Vec2, head: Option<IVec2>| {
            let dx = (b.x - a.x).abs() / ts;
            let mid = a.y.min(b.y) - (a.y + b.y) / 2.0;
            let h = match head {
                // Макушка в верхней точке — ровно в низ кирпича.
                Some(t) => (a.y + b.y) / 2.0 - ((t.y as f32 + 1.0) * ts + s * HEAD_TOP),
                // Высокие прыжки: над верхней из двух опор ещё 2–3 тайла.
                None => ts * (2.0 + 0.25 * dx.min(4.0)) - mid,
            };
            (Leg { a, b, h, head }, 0.32 + 0.05 * dx)
        };
        let mut legs: Vec<(Leg, f32)> = Vec::new();
        let mut prev = (vec2(ts * 0.6, edge_y), None);
        for f in &feet {
            legs.push(hop(prev.0, f.0, prev.1));
            // Приземлился — мгновение на ступеньке, потом следующий прыжок.
            legs.push((Leg { a: f.0, b: f.0, h: 0.0, head: None }, 0.12));
            prev = *f;
        }
        legs.push(hop(prev.0, vec2(field_w - ts * 0.6, end_y), None));
        // Растянуть на всё представление (без последних 0.3 с).
        let total: f32 = legs.iter().map(|(_, d)| d).sum();
        let k = run_time(self.tuning.show_time) / total.max(0.01);
        let mut t0 = 0.0;
        let legs: Vec<(Leg, f32, f32)> = legs
            .into_iter()
            .map(|(l, d)| {
                let r = (l, t0, d * k);
                t0 += d * k;
                r
            })
            .collect();
        let hit = vec![false; legs.len()];
        self.quiet_enemy_bullets();
        self.show = Some(Show::Run(RunShow { kind, t: 0.0, legs, hit, last_smash: -1.0 }));
    }

    /// Погасить летящие вражеские пули (с маленькой вспышкой).
    pub(crate) fn quiet_enemy_bullets(&mut self) {
        for b in self.bullets.iter_mut().filter(|b| b.alive && b.owner_team == Team::Enemy) {
            b.alive = false;
            let c = b.pos + vec2(b.size, b.size) / 2.0;
            self.effects.push(Effect::new(c, EffectKind::Small, self.tank_size * 0.5));
        }
    }

    /// Продвинуть представление на `real_dt`; вернуть множитель скорости
    /// остальной игры.
    pub(crate) fn show_tick(&mut self, real_dt: f32) -> f32 {
        let show_time = self.tuning.show_time;
        let slow = self.tuning.show_time_scale.clamp(0.05, 1.0);
        let Some(show) = &mut self.show else { return 1.0 };
        let mut place: Vec<IVec2> = Vec::new();
        let mut smash: Vec<IVec2> = Vec::new();
        match show {
            Show::Run(r) => {
                r.t += real_dt;
                for (i, (leg, start, dur)) in r.legs.iter().enumerate() {
                    // Удар головой — в верхней точке прыжка.
                    if let Some(tile) = leg.head {
                        if !r.hit[i] && r.t >= start + dur * 0.5 {
                            r.hit[i] = true;
                            r.last_smash = r.t;
                            smash.push(tile);
                        }
                    }
                }
            }
            Show::Build(b) => {
                b.t += real_dt;
                for j in b.jobs.iter_mut() {
                    if !j.placed && b.t >= j.start + WALK + HAMMER {
                        j.placed = true;
                        place.push(j.tile);
                    }
                }
            }
        }
        let t = show.t();
        for tile in place {
            self.place_brick(tile);
        }
        for tile in smash {
            self.smash_tile(tile);
        }
        if t >= show_time {
            // Всё, что не успели построить, — освободить.
            if let Some(Show::Build(b)) = &self.show {
                for j in &b.jobs {
                    self.map.set_reserved(j.tile.x, j.tile.y, false);
                }
            }
            self.show = None;
            return 1.0;
        }
        // Последние полсекунды — плавно к обычной скорости.
        let k = ((show_time - t) / 0.5).clamp(0.0, 1.0);
        slow + (1.0 - slow) * (1.0 - k)
    }

    /// Поставить кирпичик. Место занято с начала стройки, поэтому танка
    /// там нет; если тайл кто-то занял чем-то другим — не трогаем.
    fn place_brick(&mut self, tile: IVec2) {
        self.map.set_reserved(tile.x, tile.y, false);
        if !open_ground(self.map.get_tile(tile.x, tile.y)) {
            return;
        }
        self.map.set_tile(tile.x, tile.y, Tile::Brick);
        let c = (tile.as_vec2() + vec2(0.5, 0.5)) * self.tile_size;
        self.effects.push(Effect::new(c, EffectKind::Small, self.tank_size * 0.6));
        self.sfx.push(Sfx::HitBrick);
    }

    /// Разбить кирпич головой.
    fn smash_tile(&mut self, tile: IVec2) {
        if self.map.get_tile(tile.x, tile.y) != Tile::Brick {
            return;
        }
        self.map.set_tile(tile.x, tile.y, Tile::Empty);
        let c = (tile.as_vec2() + vec2(0.5, 0.5)) * self.tile_size;
        self.effects.push(Effect::new(c, EffectKind::Small, self.tank_size));
        self.sfx.push(Sfx::HitBrick);
    }

    /// Нарисовать представление (поверх всего на поле).
    pub(crate) fn draw_show(&self) {
        let Some(show) = &self.show else { return };
        let ts = self.tile_size;
        match show {
            Show::Run(r) => {
                let s = ts * RUNNER_SIZE;
                let (feet, h, pose) = r.at(r.t);
                // Тень под ногами (меньше, когда высоко).
                draw_ellipse(feet.x, feet.y + h - 2.0, s * 0.2 / (1.0 + h / ts), s * 0.05, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
                draw_runner(r.kind, feet - vec2(0.0, s * 0.42), s, r.t, pose);
            }
            Show::Build(b) => {
                let s = ts * 1.8;
                let field_w = self.map.width as f32 * ts;
                for j in &b.jobs {
                    let p = j.tile.as_vec2() * ts;
                    let lt = b.t - j.start;
                    // Разметка будущего кирпича — жёлтая рамка.
                    if !j.placed && lt < WALK {
                        let a = 0.5 + 0.3 * (b.t * 8.0).sin();
                        draw_rectangle_lines(p.x + 1.0, p.y + 1.0, ts - 2.0, ts - 2.0, 2.0, Color::new(1.0, 0.85, 0.1, a));
                    }
                    if lt < 0.0 {
                        continue;
                    }
                    let target = p + vec2(ts, ts) * 0.5;
                    // Стоит сбоку от кирпичика, со стороны, откуда пришёл.
                    let side = if j.from.x < target.x { -1.0 } else { 1.0 };
                    let work = target + vec2(side * ts * 1.1, 0.0);
                    let work = vec2(work.x.clamp(ts * 0.6, field_w - ts * 0.6), work.y);
                    let (pos, pose, left) = if lt < WALK {
                        (j.from + (work - j.from) * (lt / WALK), Pose::Carry, side > 0.0)
                    } else if lt < WALK + HAMMER {
                        (work, Pose::Hammer, side > 0.0)
                    } else {
                        let k = ((lt - WALK - HAMMER) / WALK).min(1.0);
                        (work + (j.from - work) * k, Pose::Walk, side < 0.0)
                    };
                    // Пока стучит — кирпичик «растёт» снизу вверх.
                    if (WALK..WALK + HAMMER).contains(&lt) {
                        let k = (lt - WALK) / HAMMER;
                        let top = p.y + ts * (1.0 - k);
                        draw_rectangle(p.x, top, ts, ts * k, Color::new(0.8, 0.38, 0.12, 0.85));
                        let mortar = Color::new(0.95, 0.8, 0.6, 0.85);
                        let y = p.y + ts * 0.5;
                        if y > top {
                            draw_line(p.x, y, p.x + ts, y, 1.5, mortar);
                        }
                    }
                    draw_builder(b.kind, pos, s, b.t + j.start * 3.0, pose, left);
                }
            }
        }
    }
}

/// Бег длится чуть меньше всего представления — в конце герой уже у края.
fn run_time(show_time: f32) -> f32 {
    (show_time - 0.3).max(0.5)
}

/// Где можно строить: пусто, песок или лёд (лес — нет, в нём прячутся).
fn open_ground(t: Tile) -> bool {
    matches!(t, Tile::Empty | Tile::Sand | Tile::Ice)
}
