//! «Представления» — бонусы, во время которых остальная игра затихает:
//! всё замедляется (кроме самого представления), враги не стреляют, а уже
//! летящие вражеские пули гаснут и никому не вредят. Игрок стрелять может.
//! Стройка длится `build_time` секунд (по умолчанию 5).
//!
//! Представления:
//! 1. «Стройка»: строители кардинально перестраивают карту — ставят фигуры
//!    из кирпича и бетона (от половинки тайла до фигур на несколько тайлов),
//!    ломают куски кирпичных стен, проводят реки (с бродами), кладут лёд,
//!    сажают лес, насыпают песок и убирают старые воду, лес, лёд и песок.
//!    Карта всегда остаётся проходимой. Пока идёт стройка, места будущих фигур заняты
//!    (`GameMap::reserved`): танки туда не заезжают.
//! 2. «Бегун» — мишень для ребёнка, см. runner_show.rs.

use macroquad::prelude::*;
use crate::entities::builders::{draw_builder, BuilderKind, Pose};
use crate::entities::effects::{Effect, EffectKind};
use crate::entities::tank::Team;
use crate::map::Tile;
use crate::sound::Sfx;
use super::state::Game;

/// Идущее представление.
pub enum Show {
    Build(BuildShow),
    Run(super::runner_show::RunShow),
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

// Расписание одного строителя (секунды от его выхода).
const WALK: f32 = 1.3;
const HAMMER: f32 = 0.6;
/// Сколько за одну стройку: фигур из кирпича и бетона, сломанных кусков
/// стен, новых участков земли (река, лёд, лес, песок) и убранных (осушить,
/// вырубить, расчистить).
const BUILD_JOBS: usize = 7;
const BREAK_JOBS: usize = 5;
const TERRAIN_JOBS: usize = 4;
const CLEAR_JOBS: usize = 2;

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
    &[(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)],
    &[(0, 0), (1, 0), (2, 0), (0, 1), (2, 1), (0, 2), (1, 2), (2, 2)],
    &[(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)],
    &[(2, 0), (2, 1), (0, 2), (1, 2), (2, 2), (3, 2), (4, 2), (2, 3), (2, 4)],
    &[(0, 0), (1, 0), (2, 0), (3, 0), (3, 1), (3, 2), (2, 2), (1, 2)],
];

/// Половинки и три четверти кирпичного тайла (биты четвертинок).
const PART_MASKS: [u8; 8] = [0b0011, 0b1100, 0b0101, 0b1010, 0b0111, 0b1011, 0b1101, 0b1110];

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

    /// Новый участок земли: река (извилистая полоса в 2 тайла с бродами —
    /// чтобы не перегородить карту) или пятно льда, леса или песка.
    fn plan_terrain(&self, what: Tile, taken: &[IVec2]) -> Option<Vec<Cell>> {
        let (w, h) = (self.map.width, self.map.height);
        let free = |t: IVec2| self.buildable(t) && !taken.iter().any(|q| (q.x - t.x).abs() <= 1 && (q.y - t.y).abs() <= 1);
        for _ in 0..40 {
            let mut tiles: Vec<IVec2> = Vec::new();
            if what == Tile::Water {
                let horizontal = rand::gen_range(0, 2) == 0;
                let mut p = ivec2(rand::gen_range(2, w - 2), rand::gen_range(2, h - 8));
                let len = rand::gen_range(8, 15);
                let ford = rand::gen_range(5, 8);
                for k in 0..len {
                    // Брод — два тайла суши через каждые несколько.
                    if k % ford < ford - 2 {
                        let side = if horizontal { ivec2(0, 1) } else { ivec2(1, 0) };
                        tiles.push(p);
                        tiles.push(p + side);
                    }
                    let along = if horizontal { ivec2(1, 0) } else { ivec2(0, 1) };
                    let across = if horizontal { ivec2(0, 1) } else { ivec2(1, 0) };
                    p += along;
                    if rand::gen_range(0, 4) == 0 {
                        p += if rand::gen_range(0, 2) == 0 { across } else { -across };
                    }
                }
            } else {
                let c = vec2(rand::gen_range(2.0, w as f32 - 2.0), rand::gen_range(2.0, h as f32 - 6.0));
                let (rx, ry) = (rand::gen_range(1.5, 3.2), rand::gen_range(1.5, 3.2));
                for y in (c.y - ry) as i32..=(c.y + ry) as i32 + 1 {
                    for x in (c.x - rx) as i32..=(c.x + rx) as i32 + 1 {
                        let d = (vec2(x as f32 + 0.5, y as f32 + 0.5) - c) / vec2(rx, ry);
                        if d.length() <= 1.0 {
                            tiles.push(ivec2(x, y));
                        }
                    }
                }
            }
            tiles.retain(|t| free(*t));
            tiles.dedup();
            if tiles.len() >= 5 {
                return Some(tiles.into_iter().map(|tile| Cell { tile, what, mask: 0 }).collect());
            }
        }
        None
    }

    /// Что убрать из земли: кусок воды, леса, льда или песка (осушить,
    /// вырубить, расчистить) — 4–10 соседних тайлов одного вида.
    fn plan_clear(&self, taken: &[IVec2]) -> Option<Vec<Cell>> {
        let (w, h) = (self.map.width, self.map.height);
        for _ in 0..80 {
            let start = ivec2(rand::gen_range(0, w), rand::gen_range(0, h));
            let kind = self.map.get_tile(start.x, start.y);
            if !matches!(kind, Tile::Water | Tile::Forest | Tile::Ice | Tile::Sand) {
                continue;
            }
            let ok = |t: IVec2| self.map.get_tile(t.x, t.y) == kind && !taken.iter().any(|q| (q.x - t.x).abs() <= 1 && (q.y - t.y).abs() <= 1);
            if !ok(start) {
                continue;
            }
            let want = rand::gen_range(4, 11);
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
            return Some(got.into_iter().map(|tile| Cell { tile, what: Tile::Empty, mask: 0 }).collect());
        }
        None
    }

    /// Проходима ли карта после стройки: танк (2x2) может доехать от старта
    /// игрока до остальных стартов и до всех точек появления врагов.
    /// Кирпич считается проходимым (его можно прострелить), бетон и вода —
    /// нет.
    fn still_connected(&self, plans: &[(bool, Vec<Cell>)]) -> bool {
        let (w, h) = (self.map.width, self.map.height);
        let mut tiles = self.map.tiles.clone();
        for (build, cells) in plans {
            for c in cells {
                let idx = (c.tile.x + c.tile.y * w) as usize;
                let cur = tiles[idx];
                let ok = if *build { open_ground(cur) || (c.what != Tile::Brick && c.what != Tile::Steel && c.what != Tile::Water) } else { cur != Tile::Steel && cur != Tile::Eagle };
                if ok {
                    tiles[idx] = c.what;
                }
            }
        }
        let solid = |x: i32, y: i32| x < 0 || y < 0 || x >= w || y >= h || matches!(tiles[(x + y * w) as usize], Tile::Steel | Tile::Water | Tile::Eagle);
        let open = |p: IVec2| !(solid(p.x, p.y) || solid(p.x + 1, p.y) || solid(p.x, p.y + 1) || solid(p.x + 1, p.y + 1));
        let Some(start) = self.players.first().map(|p| p.spawn_tile) else { return true };
        let mut seen = vec![false; (w * h) as usize];
        let mut q = std::collections::VecDeque::new();
        seen[(start.x + start.y * w) as usize] = true;
        q.push_back(start);
        while let Some(c) = q.pop_front() {
            for d in [ivec2(1, 0), ivec2(-1, 0), ivec2(0, 1), ivec2(0, -1)] {
                let n = c + d;
                if n.x >= 0 && n.y >= 0 && n.x < w - 1 && n.y < h - 1 && !seen[(n.x + n.y * w) as usize] && open(n) {
                    seen[(n.x + n.y * w) as usize] = true;
                    q.push_back(n);
                }
            }
        }
        let mut targets: Vec<IVec2> = self.spawner.spawn_points().to_vec();
        targets.extend(self.players.iter().map(|p| p.spawn_tile));
        targets.iter().all(|t| t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && seen[(t.x + t.y * w) as usize])
    }

    /// Что сломать: кусок существующей кирпичной стены (4–10 соседних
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
            let want = rand::gen_range(4, 11);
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

    /// Бонус «Стройка»: строители перестраивают карту — ставят фигуры из
    /// кирпича и бетона, ломают стены, проводят реки, кладут лёд, сажают лес,
    /// насыпают песок и убирают старые воду, лес, лёд, песок. Карта
    /// остаётся проходимой (см. `still_connected`). Места будущих стен и
    /// воды сразу заняты для танков.
    pub(crate) fn start_build_show(&mut self) {
        let kind = self.builders.pick();
        let ts = self.tile_size;
        let field_w = self.map.width as f32 * ts;
        let mut taken: Vec<IVec2> = Vec::new();
        let mut plans: Vec<(bool, Vec<Cell>)> = Vec::new();
        // Что строить (true — ставить, false — убирать) и как.
        let mut todo: Vec<(bool, Option<Tile>)> = Vec::new();
        todo.extend((0..BUILD_JOBS).map(|_| (true, None)));
        todo.extend((0..BREAK_JOBS).map(|_| (false, None)));
        for k in 0..TERRAIN_JOBS {
            // Река — в каждой стройке почти всегда одна.
            let what = if k == 0 && rand::gen_range(0, 10) < 8 {
                Tile::Water
            } else {
                [Tile::Ice, Tile::Forest, Tile::Sand][rand::gen_range(0, 3)]
            };
            todo.push((true, Some(what)));
        }
        todo.extend((0..CLEAR_JOBS).map(|_| (false, Some(Tile::Empty))));
        for (build, terrain) in todo {
            let plan = match (build, terrain) {
                (true, None) => self.plan_build(&taken),
                (true, Some(t)) => self.plan_terrain(t, &taken),
                (false, None) => self.plan_break(&taken),
                (false, Some(_)) => self.plan_clear(&taken),
            };
            if let Some(cells) = plan {
                taken.extend(cells.iter().map(|c| c.tile));
                plans.push((build, cells));
            }
        }
        // Не перегородить карту: если стало непроходимо — убираем бетон и
        // реки с конца, пока не станет проходимо.
        if self.still_connected(&[]) {
            while !self.still_connected(&plans) {
                let Some(i) = plans.iter().rposition(|(b, c)| *b && c.iter().any(|c| matches!(c.what, Tile::Steel | Tile::Water))) else { break };
                plans.remove(i);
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
                for c in cells.iter().filter(|c| matches!(c.what, Tile::Brick | Tile::Steel | Tile::Water)) {
                    self.map.set_reserved(c.tile.x, c.tile.y, true);
                }
            }
            jobs.push(Job { build, cells, center, half_w, from: vec2(from_x, center.y), start: latest * k as f32 / n.max(1) as f32, done: false });
        }
        self.quiet_enemy_bullets();
        self.show = Some(Show::Build(BuildShow { kind, t: 0.0, jobs }));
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
        // Бегун — игра идёт с обычной скоростью (враги стоят, см. run_tick).
        if matches!(self.show, Some(Show::Run(_))) {
            self.run_tick(real_dt);
            return 1.0;
        }
        let slow = self.tuning.show_time_scale.clamp(0.05, 1.0);
        let show_time = self.tuning.build_time;
        let Some(show) = &mut self.show else { return 1.0 };
        let mut place: Vec<(bool, Vec<Cell>)> = Vec::new();
        match show {
            Show::Run(_) => {}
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
            } else if !matches!(self.map.get_tile(x, y), Tile::Brick | Tile::Water | Tile::Forest | Tile::Ice | Tile::Sand) {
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

    /// Нарисовать представление (поверх всего на поле).
    pub(crate) fn draw_show(&self) {
        let Some(show) = &self.show else { return };
        let ts = self.tile_size;
        match show {
            Show::Run(r) => self.draw_run(r),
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
                                // Растёт снизу вверх, своим цветом.
                                let col = match c.what {
                                    Tile::Steel => Color::new(0.75, 0.75, 0.8, 0.85),
                                    Tile::Water => Color::new(0.2, 0.45, 0.95, 0.85),
                                    Tile::Ice => Color::new(0.8, 0.95, 1.0, 0.85),
                                    Tile::Forest => Color::new(0.2, 0.65, 0.2, 0.85),
                                    Tile::Sand => Color::new(0.9, 0.8, 0.5, 0.85),
                                    _ => Color::new(0.8, 0.38, 0.12, 0.85),
                                };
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

/// Где можно строить: пусто, песок или лёд (лес — нет, в нём прячутся).
fn open_ground(t: Tile) -> bool {
    matches!(t, Tile::Empty | Tile::Sand | Tile::Ice)
}
