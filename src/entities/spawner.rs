use macroquad::prelude::*;
use crate::entities::tank::{Tank, Direction};
use crate::game::level::LevelConfig;

pub struct EnemySpawner {
    pub spawn_interval: f32,
    pub retry_interval: f32,
    timer: f32,
    next_point: usize,
    pub remaining_to_spawn: u32,
    pub max_on_field: u32,
    /// «Сильный игрок» (больше 5 звёзд): во сколько раз чаще появляются враги
    /// и сколько их может быть на поле сверх обычного. Ставит игра каждый кадр.
    pub rush_speed: f32,
    pub rush_extra: u32,
    next_id: u32,
    spawned_count: u32,
    spawn_points: Vec<IVec2>,
    level: LevelConfig,
}

impl EnemySpawner {
    pub fn new(level: LevelConfig, grid_width: i32) -> Self {
        Self {
            spawn_interval: level.spawn_interval,
            retry_interval: 0.5,
            timer: 1.5,
            next_point: 0,
            remaining_to_spawn: level.total_enemies,
            max_on_field: level.max_on_field,
            rush_speed: 1.0,
            rush_extra: 0,
            next_id: 1,
            spawned_count: 0,
            spawn_points: Self::compute_spawn_points(grid_width),
            level,
        }
    }

    fn compute_spawn_points(grid_width: i32) -> Vec<IVec2> {
        let left_x = 0;
        let right_x = (grid_width - 2).max(left_x);
        let center_x = ((grid_width - 2) / 2).max(left_x).min(right_x);
        let y = 0;
        vec![
            ivec2(left_x, y),
            ivec2(center_x, y),
            ivec2(right_x, y),
        ]
    }

    pub fn spawn_points(&self) -> &[IVec2] {
        &self.spawn_points
    }

    pub fn update(
        &mut self,
        dt: f32,
        current_enemies: usize,
        all_tanks: &[Tank],
        tile_size: f32,
        tank_size: f32,
        base_enemy_speed: f32,
    ) -> Option<Tank> {
        if self.remaining_to_spawn == 0 {
            return None;
        }
        if (current_enemies as u32) >= self.max_on_field + self.rush_extra {
            return None;
        }

        self.timer -= dt * self.rush_speed.max(0.1);
        if self.timer > 0.0 {
            return None;
        }

        let tile = self.spawn_points[self.next_point];
        let pos = vec2(tile.x as f32 * tile_size, tile.y as f32 * tile_size);

        if Self::point_occupied_by_tank(pos, tank_size, all_tanks) {
            self.timer = self.retry_interval;
            return None;
        }

        self.timer = self.spawn_interval;
        self.next_point = (self.next_point + 1) % self.spawn_points.len();
        self.remaining_to_spawn -= 1;

        let id = self.next_id;
        self.next_id += 1;

        self.spawned_count += 1;
        let is_bonus = self.spawned_count.is_multiple_of(4);

        let kind = self.level.pick_kind();

        Some(Tank::new_enemy(
            pos,
            Direction::Down,
            tank_size,
            base_enemy_speed,
            id,
            is_bonus,
            kind,
        ))
    }

    fn point_occupied_by_tank(pos: Vec2, tank_size: f32, tanks: &[Tank]) -> bool {
        for t in tanks {
            if !t.alive { continue; }
            let dx = (t.pos.x - pos.x).abs();
            let dy = (t.pos.y - pos.y).abs();
            if dx < tank_size && dy < tank_size {
                return true;
            }
        }
        false
    }
}