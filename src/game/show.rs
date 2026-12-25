//! «Представления» — бонусы, во время которых остальная игра затихает:
//! всё замедляется (кроме самого представления), враги не стреляют, а уже
//! летящие вражеские пули гаснут и никому не вредят. Игрок стрелять может.
//! Длится `show_time` секунд реального времени (по умолчанию 5).
//!
//! Сейчас одно представление — «Стройка»: строители приходят с краёв поля
//! и достраивают кирпичные блоки. Следующее (бегущий герой) добавляется
//! вариантом в `Show`.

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
}

/// «Стройка».
pub struct BuildShow {
    pub kind: BuilderKind,
    /// Прошло реальных секунд.
    pub t: f32,
    pub jobs: Vec<Job>,
}

/// Один строитель и его кирпичный блок 2x2.
pub struct Job {
    /// Левый верхний тайл блока.
    pub tile: IVec2,
    /// Откуда приходит (центр, в пикселях) — край поля.
    pub from: Vec2,
    /// Когда выходит, секунд от начала.
    pub start: f32,
    pub placed: bool,
}

// Расписание одного строителя (секунды от его выхода).
const WALK: f32 = 1.6;
const HAMMER: f32 = 0.6;

impl Show {
    fn t(&self) -> f32 {
        match self {
            Show::Build(b) => b.t,
        }
    }
}

impl Game {
    /// Бонус «Стройка»: выбрать места и вызвать строителей.
    pub(crate) fn start_build_show(&mut self) {
        let kind = self.builders.pick();
        let n = self.tuning.build_blocks as usize;
        let spots = self.build_spots(n);
        let ts = self.tile_size;
        let field_w = self.map.width as f32 * ts;
        let show_time = self.tuning.show_time;
        // Выходят вразнобой, но так, чтобы успеть построить и уйти.
        let latest = (show_time - WALK - HAMMER - 0.8).max(0.0);
        let jobs = spots
            .into_iter()
            .enumerate()
            .map(|(i, tile)| {
                let cy = (tile.y as f32 + 1.0) * ts;
                // С ближайшего бокового края (сразу внутри поля — за краем
                // рамка и панель справа).
                let from_x = if (tile.x as f32 + 1.0) * ts < field_w / 2.0 { ts * 0.6 } else { field_w - ts * 0.6 };
                Job {
                    tile,
                    from: vec2(from_x, cy),
                    start: latest * i as f32 / n.max(1) as f32,
                    placed: false,
                }
            })
            .collect();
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

    /// Где строить: случайные свободные блоки 2x2 (по сетке блоков), не у
    /// точек появления, не у штаба, не возле танков и не у бетона (чтобы
    /// не замуровать вход в домик).
    fn build_spots(&self, n: usize) -> Vec<IVec2> {
        let ts = self.tile_size;
        let mut tanks: Vec<(Vec2, f32)> = self.players.iter().filter(|p| p.tank.alive).map(|p| (p.tank.pos, p.tank.size)).collect();
        tanks.extend(self.enemies.iter().filter(|e| e.alive).map(|e| (e.pos, e.size)));
        tanks.extend(self.pending.iter().map(|(e, _)| (e.pos, e.size)));
        let mut keep_clear: Vec<IVec2> = self.spawner.spawn_points().to_vec();
        keep_clear.extend(self.players.iter().map(|p| p.spawn_tile));
        let base = self.map.base_origin.unwrap_or(ivec2(-100, -100));
        let mut cands = Vec::new();
        for by in (0..self.map.height - 1).step_by(2) {
            for bx in (0..self.map.width - 1).step_by(2) {
                let t = ivec2(bx, by);
                let all_empty = (0..2).all(|dx| (0..2).all(|dy| self.map.get_tile(bx + dx, by + dy) == Tile::Empty));
                if !all_empty {
                    continue;
                }
                // Вокруг блока (кольцо в 1 тайл) — нет бетона, штаба и воды.
                let ring_ok = (-1..3).all(|dx| {
                    (-1..3).all(|dy| !matches!(self.map.get_tile(bx + dx, by + dy), Tile::Steel | Tile::Eagle | Tile::Water))
                });
                if !ring_ok {
                    continue;
                }
                if keep_clear.iter().any(|s| (s.x - bx).abs() <= 3 && (s.y - by).abs() <= 3) {
                    continue;
                }
                if (bx - base.x).abs() <= 4 && by >= base.y - 5 {
                    continue;
                }
                // Не ближе 1.5 танка к танкам (и не под ними).
                let c = (t.as_vec2() + vec2(1.0, 1.0)) * ts;
                if tanks.iter().any(|(p, s)| (*p + vec2(*s, *s) / 2.0 - c).length() < s * 1.8) {
                    continue;
                }
                cands.push(t);
            }
        }
        // Случайные, но не вплотную друг к другу.
        let mut out: Vec<IVec2> = Vec::new();
        while out.len() < n && !cands.is_empty() {
            let i = rand::gen_range(0, cands.len());
            let t = cands.swap_remove(i);
            if out.iter().all(|o| (o.x - t.x).abs() > 2 || (o.y - t.y).abs() > 2) {
                out.push(t);
            }
        }
        out
    }

    /// Продвинуть представление на `real_dt`; вернуть множитель скорости
    /// остальной игры.
    pub(crate) fn show_tick(&mut self, real_dt: f32) -> f32 {
        let show_time = self.tuning.show_time;
        let slow = self.tuning.show_time_scale.clamp(0.05, 1.0);
        let Some(show) = &mut self.show else { return 1.0 };
        let mut place: Vec<IVec2> = Vec::new();
        match show {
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
            self.place_block(tile);
        }
        if t >= show_time {
            self.show = None;
            return 1.0;
        }
        // Последние полсекунды — плавно к обычной скорости.
        let k = ((show_time - t) / 0.5).clamp(0.0, 1.0);
        slow + (1.0 - slow) * (1.0 - k)
    }

    /// Поставить кирпичный блок 2x2, если там по-прежнему пусто и нет танка.
    fn place_block(&mut self, tile: IVec2) {
        let ts = self.tile_size;
        let (p0, p1) = (tile.as_vec2() * ts, (tile.as_vec2() + vec2(2.0, 2.0)) * ts);
        let tank_here = self
            .players
            .iter()
            .map(|p| &p.tank)
            .chain(self.enemies.iter())
            .any(|t| t.alive && t.pos.x < p1.x && t.pos.x + t.size > p0.x && t.pos.y < p1.y && t.pos.y + t.size > p0.y);
        let empty = (0..2).all(|dx| (0..2).all(|dy| self.map.get_tile(tile.x + dx, tile.y + dy) == Tile::Empty));
        if tank_here || !empty {
            return;
        }
        for dx in 0..2 {
            for dy in 0..2 {
                self.map.set_tile(tile.x + dx, tile.y + dy, Tile::Brick);
            }
        }
        self.effects.push(Effect::new((p0 + p1) / 2.0, EffectKind::Small, self.tank_size));
        self.sfx.push(Sfx::HitBrick);
    }

    /// Нарисовать строителей (поверх всего на поле).
    pub(crate) fn draw_show(&self) {
        let Some(show) = &self.show else { return };
        let ts = self.tile_size;
        match show {
            Show::Build(b) => {
                let s = ts * 1.8;
                for j in &b.jobs {
                    let lt = b.t - j.start;
                    if lt < 0.0 {
                        continue;
                    }
                    let target = (j.tile.as_vec2() + vec2(1.0, 1.0)) * ts;
                    // Стоит сбоку от блока, со стороны, откуда пришёл.
                    let side = if j.from.x < target.x { -1.0 } else { 1.0 };
                    let field_w = self.map.width as f32 * ts;
                    let work = target + vec2(side * ts * 1.5, 0.0);
                    let work = vec2(work.x.clamp(ts * 0.6, field_w - ts * 0.6), work.y);
                    let (pos, pose, left) = if lt < WALK {
                        let k = lt / WALK;
                        (j.from + (work - j.from) * k, Pose::Carry, side > 0.0)
                    } else if lt < WALK + HAMMER {
                        (work, Pose::Hammer, side > 0.0)
                    } else {
                        let k = ((lt - WALK - HAMMER) / WALK).min(1.0);
                        (work + (j.from - work) * k, Pose::Walk, side < 0.0)
                    };
                    // Пока стучит — блок «растёт» полупрозрачным.
                    if (WALK..WALK + HAMMER).contains(&lt) {
                        let k = (lt - WALK) / HAMMER;
                        let p = j.tile.as_vec2() * ts;
                        let top = p.y + 2.0 * ts * (1.0 - k);
                        draw_rectangle(p.x, top, 2.0 * ts, 2.0 * ts * k, Color::new(0.8, 0.38, 0.12, 0.85));
                        // Швы кладки — чтобы было видно, что это кирпичи.
                        let mortar = Color::new(0.95, 0.8, 0.6, 0.85);
                        let row = ts / 2.0;
                        let mut y = p.y + 2.0 * ts - row;
                        while y > top {
                            draw_line(p.x, y, p.x + 2.0 * ts, y, 1.5, mortar);
                            y -= row;
                        }
                    }
                    draw_builder(b.kind, pos, s, b.t + j.start * 3.0, pose, left);
                }
            }
        }
    }
}
