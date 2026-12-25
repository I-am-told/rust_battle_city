//! «Представления» — бонусы, во время которых остальная игра затихает:
//! всё замедляется (кроме самого представления), враги не стреляют, а уже
//! летящие вражеские пули гаснут и никому не вредят. Игрок стрелять может.
//! Стройка длится `build_time` секунд (по умолчанию 5), бегун —
//! `show_time` (7).
//!
//! Представления:
//! 1. «Стройка»: строители перестраивают карту — ставят фигуры из кирпича
//!    и бетона (от половинки тайла до фигур на несколько тайлов) и ломают
//!    куски кирпичных стен. Пока идёт стройка, места будущих фигур заняты
//!    (`GameMap::reserved`): танки туда не заезжают.
//! 2. «Бегун» (старый, по ступенькам из `run_plan`): сейчас не выпадает —
//!    будет переделан в мишень для ребёнка.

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

/// План стройки для бегуна. Каждый кирпичный блок — 2x2 тайла (как
/// танк); в плане — левый верхний тайл блока.
#[derive(Clone, Debug, Default)]
pub struct RunPlan {
    /// Кирпичики-ступеньки слева направо: бегун приземляется на их верх.
    pub stones: Vec<IVec2>,
    /// Блоки «для головы»: (номер прыжка, тайл) — висит над серединой
    /// прыжка. Прыжок k — тот, что заканчивается на ступеньке k; последний
    /// (k = число ступенек) — со ступеньки к правому краю. Прыжок 0 — с
    /// левого края на первую ступеньку.
    pub heads: Vec<(usize, IVec2)>,
    /// Базовый ряд дорожки (если ступенек не осталось — бежит по нему).
    pub ground: i32,
}

/// «Стройка»: строители перестраивают карту — ставят фигуры из кирпича
/// и бетона и ломают часть стен.
pub struct BuildShow {
    pub kind: BuilderKind,
    /// Прошло реальных секунд.
    pub t: f32,
    pub jobs: Vec<Job>,
}

/// Один строитель и его работа.
pub struct Job {
    /// Строит (true) или ломает.
    pub build: bool,
    pub cells: Vec<Cell>,
    /// Середина фигуры, пиксели.
    pub center: Vec2,
    /// Полуширина фигуры, пиксели (строитель встаёт сбоку).
    pub half_w: f32,
    /// Откуда приходит (центр, в пикселях) — край поля.
    pub from: Vec2,
    /// Когда выходит, секунд от начала.
    pub start: f32,
    pub done: bool,
}

/// Тайл работы: что станет (кирпич/бетон/пусто) и какие четвертинки
/// кирпича (не всегда целый тайл).
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub tile: IVec2,
    pub what: Tile,
    pub mask: u8,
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
const WALK: f32 = 1.3;
const HAMMER: f32 = 0.6;
/// Сколько фигур строят и сколько раз ломают за одну стройку.
const BUILD_JOBS: usize = 5;
const BREAK_JOBS: usize = 3;

/// Фигуры для стройки (тайлы от угла). Поворачиваются и отражаются.
const SHAPES: &[&[(i32, i32)]] = &[
    &[(0, 0)],
    &[(0, 0), (1, 0)],
    &[(0, 0), (1, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (2, 0)],
    &[(0, 0), (1, 0), (2, 0), (3, 0)],
    &[(0, 0), (0, 1), (0, 2), (1, 2), (2, 2)],
    &[(0, 0), (1, 0), (2, 0), (1, 1), (1, 2)],
    &[(1, 0), (0, 1), (1, 1), (2, 1), (1, 2)],
    &[(0, 0), (0, 1), (0, 2), (1, 2), (2, 2), (2, 1), (2, 0)],
    &[(0, 0), (1, 0), (1, 1), (2, 1), (2, 2)],
    &[(0, 0), (2, 0), (1, 1), (0, 2), (2, 2)],
    &[(0, 0), (1, 0), (2, 0), (3, 0), (0, 1), (3, 1)],
];

/// Половинки и три четверти кирпичного тайла (биты четвертинок).
const PART_MASKS: [u8; 8] = [0b0011, 0b1100, 0b0101, 0b1010, 0b0111, 0b1011, 0b1101, 0b1110];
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

impl Job {
    /// Где строитель работает (сбоку от фигуры, со стороны, откуда пришёл).
    fn work_pos(&self, ts: f32, field_w: f32) -> (Vec2, f32) {
        let side = if self.from.x < self.center.x { -1.0 } else { 1.0 };
        let w = self.center + vec2(side * (self.half_w + ts * 1.0), 0.0);
        (vec2(w.x.clamp(ts * 0.6, field_w - ts * 0.6), w.y), side)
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
        // Не у штаба.
        if let Some(b) = self.map.base_origin {
            if (t.x - b.x).abs() <= 4 && t.y >= b.y - 4 {
                return false;
            }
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

    /// Фигура для стройки: случайная форма (с поворотом), кирпич и иногда
    /// бетон, иногда неполные кирпичи. None — не нашлось места.
    fn plan_build(&self, taken: &[IVec2]) -> Option<Vec<Cell>> {
        let (w, h) = (self.map.width, self.map.height);
        for _ in 0..60 {
            let shape = SHAPES[rand::gen_range(0, SHAPES.len())];
            let rot = rand::gen_range(0, 4);
            let flip = rand::gen_range(0, 2) == 1;
            let cells: Vec<IVec2> = shape
                .iter()
                .map(|&(x, y)| {
                    let (x, y) = if flip { (-x, y) } else { (x, y) };
                    match rot {
                        0 => ivec2(x, y),
                        1 => ivec2(-y, x),
                        2 => ivec2(-x, -y),
                        _ => ivec2(y, -x),
                    }
                })
                .collect();
            let at = ivec2(rand::gen_range(1, w - 1), rand::gen_range(1, h - 1));
            let tiles: Vec<IVec2> = cells.iter().map(|c| at + *c).collect();
            // Чужие фигуры не задеваем (и вплотную к ним не ставим).
            let near_taken = tiles.iter().any(|t| taken.iter().any(|q| (q.x - t.x).abs() <= 1 && (q.y - t.y).abs() <= 1));
            if near_taken || !tiles.iter().all(|t| self.buildable(*t)) {
                continue;
            }
            // Бетон: маленькая фигура — часто целиком, большая — 1–2 тайла.
            let n = tiles.len();
            let steel: Vec<bool> = if n <= 2 {
                vec![rand::gen_range(0, 10) < 4; n]
            } else {
                let mut v = vec![false; n];
                if rand::gen_range(0, 4) == 0 {
                    for _ in 0..rand::gen_range(1, 3) {
                        v[rand::gen_range(0, n)] = true;
                    }
                }
                v
            };
            return Some(
                tiles
                    .into_iter()
                    .zip(steel)
                    .map(|(tile, st)| {
                        if st {
                            Cell { tile, what: Tile::Steel, mask: 0 }
                        } else {
                            // Иногда — половинка или три четверти кирпича.
                            let mask = if rand::gen_range(0, 100) < 20 { PART_MASKS[rand::gen_range(0, PART_MASKS.len())] } else { crate::map::BRICK_FULL };
                            Cell { tile, what: Tile::Brick, mask }
                        }
                    })
                    .collect(),
            );
        }
        None
    }

    /// Что сломать: кусок существующей кирпичной стены (2–6 соседних
    /// тайлов), иногда не целиком — по половинке тайла. Стены штаба, бетон
    /// (в т.ч. домики) и стены у точек появления не трогаем.
    fn plan_break(&self, taken: &[IVec2]) -> Option<Vec<Cell>> {
        let (w, h) = (self.map.width, self.map.height);
        let base_walls = self.map.base_wall_tiles();
        let ok = |t: IVec2| {
            self.map.get_tile(t.x, t.y) == Tile::Brick
                && !base_walls.contains(&t)
                && !taken.iter().any(|q| (q.x - t.x).abs() <= 1 && (q.y - t.y).abs() <= 1)
                && self.map.base_origin.is_none_or(|b| !((t.x - b.x).abs() <= 3 && t.y >= b.y - 2))
        };
        for _ in 0..80 {
            let start = ivec2(rand::gen_range(0, w), rand::gen_range(0, h));
            if !ok(start) {
                continue;
            }
            let want = rand::gen_range(2, 7);
            let mut got = vec![start];
            let mut i = 0;
            while got.len() < want && i < got.len() {
                let c = got[i];
                for d in [ivec2(1, 0), ivec2(-1, 0), ivec2(0, 1), ivec2(0, -1)] {
                    let n = c + d;
                    if got.len() < want && !got.contains(&n) && ok(n) {
                        got.push(n);
                    }
                }
                i += 1;
            }
            return Some(
                got.into_iter()
                    .map(|tile| {
                        let mask = if rand::gen_range(0, 100) < 30 { PART_MASKS[rand::gen_range(0, 4)] } else { 0 };
                        Cell { tile, what: if mask == 0 { Tile::Empty } else { Tile::Brick }, mask }
                    })
                    .collect(),
            );
        }
        None
    }

    /// Бонус «Стройка»: строители ставят фигуры из кирпича и бетона и ломают
    /// часть стен — карта заметно меняется. Места будущих фигур сразу
    /// заняты для танков.
    pub(crate) fn start_build_show(&mut self) {
        let kind = self.builders.pick();
        let ts = self.tile_size;
        let field_w = self.map.width as f32 * ts;
        let mut taken: Vec<IVec2> = Vec::new();
        let mut plans: Vec<(bool, Vec<Cell>)> = Vec::new();
        for i in 0..(BUILD_JOBS + BREAK_JOBS) {
            let build = i < BUILD_JOBS;
            let plan = if build { self.plan_build(&taken) } else { self.plan_break(&taken) };
            if let Some(cells) = plan {
                taken.extend(cells.iter().map(|c| c.tile));
                plans.push((build, cells));
            }
        }
        let n = plans.len();
        // Выходят вразнобой, но так, чтобы успеть сделать и уйти.
        let latest = (self.tuning.build_time - WALK - HAMMER - 0.9).max(0.0);
        let mut order: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            order.swap(i, rand::gen_range(0, i + 1));
        }
        let mut jobs = Vec::new();
        for ((build, cells), k) in plans.into_iter().zip(order) {
            let (mut lo, mut hi) = (cells[0].tile, cells[0].tile);
            for c in &cells {
                lo = lo.min(c.tile);
                hi = hi.max(c.tile);
            }
            let center = (lo.as_vec2() + hi.as_vec2() + vec2(1.0, 1.0)) * ts / 2.0;
            let half_w = (hi.x - lo.x + 1) as f32 * ts / 2.0;
            let from_x = if center.x < field_w / 2.0 { ts * 0.6 } else { field_w - ts * 0.6 };
            if build {
                for c in &cells {
                    self.map.set_reserved(c.tile.x, c.tile.y, true);
                }
            }
            jobs.push(Job { build, cells, center, half_w, from: vec2(from_x, center.y), start: latest * k as f32 / n.max(1) as f32, done: false });
        }
        self.quiet_enemy_bullets();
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
        // Блок жив, пока цел хоть один его верхний тайл (на них встают) /
        // хоть один тайл (по нему бьют головой).
        let stone_ok = |t: IVec2| (0..2).any(|dx| self.map.get_tile(t.x + dx, t.y) == Tile::Brick);
        let brick = |t: IVec2| block_tiles(t).iter().any(|c| self.map.get_tile(c.x, c.y) == Tile::Brick);
        // Точки, куда встают ступни: верх каждой уцелевшей ступеньки, и
        // кирпич для головы на прыжке к следующей.
        let mut feet: Vec<(Vec2, Option<IVec2>)> = Vec::new();
        for (i, st) in plan.stones.iter().enumerate() {
            if !stone_ok(*st) {
                continue;
            }
            // Блок над прыжком, который заканчивается на этой ступеньке.
            let head = plan.heads.iter().find(|(k, t)| *k == i && brick(*t)).map(|(_, t)| *t);
            feet.push((vec2((st.x as f32 + 1.0) * ts, st.y as f32 * ts), head));
        }
        let edge_y = feet.first().map(|f| f.0.y).unwrap_or(plan.ground as f32 * ts);
        let end_y = feet.last().map(|f| f.0.y).unwrap_or(edge_y);
        let hop = |a: Vec2, b: Vec2, head: Option<IVec2>| {
            let dx = (b.x - a.x).abs() / ts;
            let mid = a.y.min(b.y) - (a.y + b.y) / 2.0;
            let h = match head {
                // Макушка в верхней точке — ровно в низ кирпича.
                Some(t) => (a.y + b.y) / 2.0 - ((t.y as f32 + 2.0) * ts + s * HEAD_TOP),
                // Высокие прыжки: над верхней из двух опор ещё 2–3 тайла.
                None => ts * (2.0 + 0.25 * dx.min(4.0)) - mid,
            };
            (Leg { a, b, h, head }, 0.32 + 0.05 * dx)
        };
        let mut legs: Vec<(Leg, f32)> = Vec::new();
        let mut prev = vec2(ts * 0.6, edge_y);
        for f in &feet {
            legs.push(hop(prev, f.0, f.1));
            // Приземлился — мгновение на ступеньке, потом следующий прыжок.
            legs.push((Leg { a: f.0, b: f.0, h: 0.0, head: None }, 0.12));
            prev = f.0;
        }
        let last = plan.stones.len();
        let last_head = plan.heads.iter().find(|(k, t)| *k == last && brick(*t)).map(|(_, t)| *t);
        legs.push(hop(prev, vec2(field_w - ts * 0.6, end_y), last_head));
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
        let slow = self.tuning.show_time_scale.clamp(0.05, 1.0);
        let Some(show) = &mut self.show else { return 1.0 };
        let show_time = match show {
            Show::Build(_) => self.tuning.build_time,
            Show::Run(_) => self.tuning.show_time,
        };
        let mut place: Vec<(bool, Vec<Cell>)> = Vec::new();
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
                    if !j.done && b.t >= j.start + WALK + HAMMER {
                        j.done = true;
                        place.push((j.build, j.cells.clone()));
                    }
                }
            }
        }
        let t = show.t();
        for (build, cells) in place {
            self.do_job(build, &cells);
        }
        for tile in smash {
            self.smash_tile(tile);
        }
        if t >= show_time {
            // Всё, что не успели построить, — освободить.
            if let Some(Show::Build(b)) = &self.show {
                for c in b.jobs.iter().flat_map(|j| j.cells.iter()) {
                    self.map.set_reserved(c.tile.x, c.tile.y, false);
                }
            }
            self.show = None;
            return 1.0;
        }
        // Последние полсекунды — плавно к обычной скорости.
        let k = ((show_time - t) / 0.5).clamp(0.0, 1.0);
        slow + (1.0 - slow) * (1.0 - k)
    }

    /// Работа строителя готова: поставить фигуру (места заняты с начала
    /// стройки, танка там нет; где уже что-то стоит — не трогаем) или
    /// сломать кусок стены.
    fn do_job(&mut self, build: bool, cells: &[Cell]) {
        let ts = self.tile_size;
        for c in cells {
            let (x, y) = (c.tile.x, c.tile.y);
            if build {
                self.map.set_reserved(x, y, false);
                if !open_ground(self.map.get_tile(x, y)) {
                    continue;
                }
            } else if self.map.get_tile(x, y) != Tile::Brick {
                continue;
            }
            self.map.set_tile(x, y, c.what);
            if c.what == Tile::Brick {
                let idx = (x + y * self.map.width) as usize;
                self.map.brick_mask[idx] = c.mask;
            }
            if !build {
                let p = (c.tile.as_vec2() + vec2(0.5, 0.5)) * ts;
                self.effects.push(Effect::new(p, EffectKind::Small, self.tank_size * 0.6));
            }
        }
        if let Some(c) = cells.first() {
            let p = (c.tile.as_vec2() + vec2(0.5, 0.5)) * ts;
            self.effects.push(Effect::new(p, EffectKind::Small, self.tank_size * 0.5));
        }
        self.sfx.push(if build { Sfx::HitBrick } else { Sfx::HitSteel });
    }

    /// Разбить кирпичный блок 2x2 головой.
    fn smash_tile(&mut self, block: IVec2) {
        let mut hit = false;
        for c in block_tiles(block) {
            if self.map.get_tile(c.x, c.y) == Tile::Brick {
                self.map.set_tile(c.x, c.y, Tile::Empty);
                hit = true;
            }
        }
        if hit {
            let c = (block.as_vec2() + vec2(1.0, 1.0)) * self.tile_size;
            self.effects.push(Effect::new(c, EffectKind::Big, self.tank_size));
            self.sfx.push(Sfx::HitBrick);
        }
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
                    let lt = b.t - j.start;
                    // Разметка: где строят — жёлтая рамка, где сломают — красная.
                    if !j.done && lt < WALK + HAMMER {
                        let a = 0.5 + 0.3 * (b.t * 8.0).sin();
                        let col = if j.build { Color::new(1.0, 0.85, 0.1, a) } else { Color::new(1.0, 0.3, 0.2, a) };
                        for c in &j.cells {
                            let p = c.tile.as_vec2() * ts;
                            draw_rectangle_lines(p.x + 1.0, p.y + 1.0, ts - 2.0, ts - 2.0, 2.0, col);
                        }
                    }
                    if lt < 0.0 {
                        continue;
                    }
                    let (work, side) = j.work_pos(ts, field_w);
                    let carry = if j.build { Pose::Carry } else { Pose::Walk };
                    let (pos, pose, left) = if lt < WALK {
                        (j.from + (work - j.from) * (lt / WALK), carry, side > 0.0)
                    } else if lt < WALK + HAMMER {
                        (work, Pose::Hammer, side > 0.0)
                    } else {
                        let k = ((lt - WALK - HAMMER) / WALK).min(1.0);
                        (work + (j.from - work) * k, Pose::Walk, side < 0.0)
                    };
                    if (WALK..WALK + HAMMER).contains(&lt) {
                        let k = (lt - WALK) / HAMMER;
                        for c in &j.cells {
                            let p = c.tile.as_vec2() * ts;
                            if j.build {
                                // Растёт снизу вверх: кирпич — рыжий, бетон — серый.
                                let col = if c.what == Tile::Steel { Color::new(0.75, 0.75, 0.8, 0.85) } else { Color::new(0.8, 0.38, 0.12, 0.85) };
                                draw_rectangle(p.x, p.y + ts * (1.0 - k), ts, ts * k, col);
                            } else {
                                // Трещины по ломаемым кирпичам.
                                let cr = Color::new(0.1, 0.05, 0.0, 0.8);
                                let m = p + vec2(ts, ts) * 0.5;
                                for (dx, dy) in [(-0.4, -0.3), (0.35, -0.4), (0.4, 0.3), (-0.3, 0.4)] {
                                    let e = m + vec2(dx, dy) * ts * k;
                                    draw_line(m.x, m.y, e.x, e.y, 2.0, cr);
                                }
                            }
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

/// Тайлы блока 2x2 с левым верхним `t`.
fn block_tiles(t: IVec2) -> [IVec2; 4] {
    [t, t + ivec2(1, 0), t + ivec2(0, 1), t + ivec2(1, 1)]
}
