//! Кадр игры по частям (вынесено из `update_playing` без изменений
//! логики): таймеры, танки, новые враги, пули, попадания, бонусы.

use super::*;

impl Game {
    /// Защитные поля, возрождение игроков, заморозка врагов, лопата.
    pub(super) fn timers_step(&mut self, dt: f32) {
        // Защитные поля и возрождение.
        for i in 0..self.players.len() {
            self.players[i].tick_shield(dt);
            self.players[i].guard_cooldown = (self.players[i].guard_cooldown - dt).max(0.0);
            self.players[i].tick_star(dt);

            let Some(t) = self.players[i].respawn_timer else { continue };
            let t = t - dt;
            if t > 0.0 {
                self.players[i].respawn_timer = Some(t);
            } else if self.lives == 0 {
                // Жизней нет — ждём: вдруг напарник подберёт «+».
                self.players[i].respawn_timer = Some(0.0);
            } else if self.spawn_occupied(i) {
                self.players[i].respawn_timer = Some(0.2);
            } else {
                self.lives -= 1;
                self.players[i].begin_spawn();
            }
        }

        if self.freeze_timer > 0.0 {
            self.freeze_timer -= dt;
            if self.freeze_timer < 0.0 { self.freeze_timer = 0.0; }
        }
        let frozen_now = self.freeze_timer > 0.0;
        for e in self.enemies.iter_mut() {
            e.frozen = frozen_now;
        }

        if self.shovel_timer > 0.0 {
            self.shovel_timer -= dt;
            if self.shovel_timer <= 0.0 {
                self.map.remove_shovel(&self.shovel_tiles);
                self.shovel_tiles.clear();
            }
        }
    }

    /// Танки: звёзды появления, ход игроков и врагов (по снимку, чтобы не
    /// въезжали друг в друга).
    pub(super) fn tanks_step(&mut self, dt: f32) {
        // Снимок всех танков для проверок столкновений. После движения
        // каждого танка его позиция в снимке обновляется, чтобы следующие
        // танки видели актуальное положение и не въезжали друг в друга.
        // Догоревшие звёзды врагов — враг появляется.
        let frozen_now = self.freeze_timer > 0.0;
        for (_, t) in self.pending.iter_mut() {
            *t += dt;
        }
        let (ready, waiting): (Vec<_>, Vec<_>) =
            self.pending.drain(..).partition(|(_, t)| *t >= self.tuning.spawn_star_time);
        self.pending = waiting;
        for (mut tank, _) in ready {
            tank.frozen = frozen_now;
            tank.sand_speed_mult = self.tuning.sand_speed_mult;
            self.enemies.push(tank);
        }

        let np = self.players.len();
        // Индексы: игроки, враги, затем звёзды появления (только препятствия).
        let mut snapshot = self.all_tanks();
        snapshot.extend(self.star_obstacles());

        self.blackbox.next_frame();
        for i in 0..np {
            // Танк в портале не ездит и не стреляет; в салках («Бегун»)
            // танки спрятаны и стоят — кнопки у кота и мышки.
            if self.in_portal(i) || self.run_active() {
                continue;
            }
            let p = &mut self.players[i];
            let desired = p.dir_input.update(&p.keys);
            let before = p.tank.pos;
            p.tank.update(dt, desired, &self.map, &snapshot, self.tile_size);
            self.trace_player(i, desired, before);
            let p = &mut self.players[i];
            snapshot[i].pos = p.tank.pos;
            snapshot[i].direction = p.tank.direction;

            // Мёртвый игрок (ожидание возрождения) не стреляет.
            if p.tank.alive && p.keys.fire_pressed() {
                let id = p.tank.id;
                let active = self.bullets
                    .iter()
                    .filter(|b| b.alive && b.owner_id == id)
                    .count() as u8;
                if let Some(bullet) = p.tank.try_fire(
                    active,
                    &self.map,
                    self.tile_size,
                    self.bullet_speed,
                    self.bullet_size,
                ) {
                    // Во время бегуна — волшебные пули (только в бегуна).
                    let mut bullet = bullet;
                    bullet.ghost = self.run_active();
                    self.bullets.push(bullet);
                    self.sfx.push(Sfx::Shot);
                }
            }
        }

        // Второй круг карт и дальше — враги «умнее».
        let smart = self.smart_ai();
        let base_center = self.map.base_origin
            .filter(|_| !self.map.base_destroyed)
            .map(|o| (o.as_vec2() + vec2(1.0, 1.0)) * self.tile_size);
        let player_centers: Vec<Vec2> = self.players.iter()
            .filter(|p| p.tank.alive)
            .map(|p| p.tank.pos + vec2(p.tank.size, p.tank.size) / 2.0)
            .collect();
        let bias = self.tuning.smart_ai_bias;
        let tile_size = self.tile_size;

        let running = self.run_active();
        let quiet = self.show.is_some();
        for (i, enemy) in self.enemies.iter_mut().enumerate() {
            // Цель умного врага: «охотники» (нечётный id) — за ближайшим игроком,
            // остальные — к штабу; но игрока в 5 тайлах атакует любой.
            let goal = if smart && bias > 0.0 {
                let me = enemy.pos + vec2(enemy.size, enemy.size) / 2.0;
                let nearest = player_centers.iter().copied()
                    .min_by(|a, b| (*a - me).length().total_cmp(&(*b - me).length()));
                let close = nearest.filter(|p| (*p - me).length() < 5.0 * tile_size);
                let target = close
                    .or(if enemy.id % 2 == 1 { nearest } else { None })
                    .or(base_center)
                    .or(nearest);
                target.map(|t| AiGoal { target: t, bias })
            } else {
                None
            };
            enemy.ai_goal = goal;
            // Замороженные часами и одурманенные облачком — стоят.
            // Во время бегуна враги стоят.
            if !enemy.alive || enemy.frozen || enemy.gassed || running { continue; }

            let active = self.bullets
                .iter()
                .filter(|b| b.alive && b.owner_id == enemy.id)
                .count() as u8;

            if let Some(bullet) = enemy.update_ai(
                dt,
                &self.map,
                &snapshot,
                self.tile_size,
                BulletSpec {
                    speed: self.bullet_speed * self.tuning.enemy_bullet_speed_mult,
                    size: self.bullet_size,
                },
                active,
            ) {
                // Во время представления враги не стреляют.
                if !quiet {
                    self.bullets.push(bullet);
                }
            }
            snapshot[np + i].pos = enemy.pos;
            snapshot[np + i].direction = enemy.direction;
        }
    }

    /// Новые враги из спавнера (чаще, если у кого-то много звёзд).
    pub(super) fn spawn_step(&mut self, dt: f32) {
        // У кого-то больше 5 звёзд — враги появляются чаще и их больше.
        let rush = self.players.iter().any(|p| p.tank.rank > self.tuning.rush_min_stars);
        self.spawner.rush_speed = if rush { self.tuning.rush_spawn_speed } else { 1.0 };
        self.spawner.rush_extra = if rush { self.tuning.rush_extra_on_field } else { 0 };

        // Враги «на поле» с учётом тех, что уже появляются под звездой.
        let alive_enemies = self.enemies.iter().filter(|e| e.alive).count() + self.pending.len();
        let mut tanks_for_spawn = self.all_tanks();
        tanks_for_spawn.extend(self.star_obstacles());

        if let Some(new_enemy) = self.spawner.update(
            dt,
            alive_enemies,
            &tanks_for_spawn,
            self.tile_size,
            self.tank_size,
            self.tank_speed * self.tuning.enemy_speed_mult,
        ) {
            // Сначала звёздочка, танк выедет через spawn_star_time.
            self.pending.push((new_enemy, 0.0));
        }
    }

    /// Пули летят; маленькие взрывы, звуки, штаб. Вернуть попадания: в кого,
    /// чья пуля, куда летела, бронебойная ли.
    pub(super) fn bullets_step(&mut self, dt: f32) -> Vec<(u32, u32, Direction, bool)> {
        // Пули. Игроки в одной команде — пули проходят сквозь напарника.
        let tanks_now = self.all_tanks();
        // (в кого попали, чья пуля, куда летела, бронебойная ли)
        let mut hit_ids: Vec<(u32, u32, Direction, bool)> = Vec::new();
        for b in self.bullets.iter_mut() {
            if let Some(hit_id) = b.update(dt, &mut self.map, &tanks_now, self.tile_size) {
                hit_ids.push((hit_id, b.owner_id, b.direction, b.heavy));
            }
        }

        Bullet::resolve_mutual_destruction(&mut self.bullets);
        // Маленький взрыв там, где пуля закончила путь (стена, край поля,
        // танк, встречная пуля).
        let pops: Vec<Vec2> = self
            .bullets
            .iter()
            .filter(|b| !b.alive)
            .map(|b| b.pos + vec2(b.size, b.size) / 2.0)
            .collect();
        for p in pops {
            self.explode(p, EffectKind::Small);
        }
        // Звук попаданий — только для пуль игроков (как в оригинале).
        for b in self.bullets.iter().filter(|b| !b.alive && b.owner_team == Team::Player) {
            match b.hit {
                Some(BulletHit::Wall(WallHit::Brick)) => self.sfx.push(Sfx::HitBrick),
                Some(BulletHit::Wall(WallHit::Steel)) | Some(BulletHit::Edge) => self.sfx.push(Sfx::HitSteel),
                _ => {}
            }
        }
        self.bullets.retain(|b| b.alive);

        if self.map.base_destroyed && !self.base_exploded {
            self.base_exploded = true;
            if let Some(b) = self.map.base_origin {
                let c = vec2(b.x as f32 + 1.0, b.y as f32 + 1.0) * self.tile_size;
                self.explode(c, EffectKind::Big);
            }
            self.sfx.push(Sfx::BaseBoom);
        }
        hit_ids
    }

    /// Попадания: урон, очки, бонусные враги, ракета ребёнку.
    pub(super) fn hits_step(&mut self, hit_ids: Vec<(u32, u32, Direction, bool)>) {
        // Бонусные враги, сбитые ракетами вертолёта, тоже дают бонус.
        let mut pending_bonuses: u32 = std::mem::take(&mut self.heli_bonuses);
        let son_rules = self.son_rules();
        let child = self.child;
        let rocket_rank = self.tuning.rocket_rank;
        let mut owe_rocket = false;
        for (id, owner, bullet_dir, heavy) in hit_ids {
            if let Some(p) = self.players.iter_mut().find(|p| p.tank.id == id) {
                // Лёгкий режим: ребёнка не убить в спину — пуля летит
                // туда же, куда смотрит танк, значит попала сзади.
                if son_rules && p.tank.player_slot as usize == child && bullet_dir == p.tank.direction {
                    continue;
                }
                // Player::hit сам проверяет alive/invulnerable: вторая пуля
                // в том же кадре ничего не делает.
                let rank_before = p.tank.rank;
                match p.hit() {
                    HitResult::Died => {
                        // Ребёнок с большим рангом погиб — дальше ракета.
                        if son_rules && p.tank.player_slot as usize == child && rank_before > rocket_rank {
                            owe_rocket = true;
                        }
                        let c = p.tank.pos + vec2(p.tank.size, p.tank.size) / 2.0;
                        self.effects.push(Effect::new(c, EffectKind::Big, self.tank_size));
                        self.sfx.push(Sfx::PlayerBoom);
                    }
                    // Броня приняла удар — танк цел, но броню видно, что сорвало.
                    HitResult::ArmorLost => self.sfx.push(Sfx::HitArmor),
                    HitResult::Nothing => {}
                }
            } else if let Some(e) = self.enemies.iter_mut().find(|e| e.id == id) {
                // Как в оригинале: бонус выпадает при ПЕРВОМ попадании
                // в мигающий танк (у бронированного — не после 4-го),
                // после чего танк перестаёт мигать.
                let was_bonus = e.is_bonus;
                e.is_bonus = false;
                e.take_hit();
                // Бронебойная пуля (8 ранг) снимает вторую «жизнь».
                if heavy {
                    e.take_hit();
                }
                if e.alive {
                    self.sfx.push(Sfx::HitArmor);
                }
                if was_bonus {
                    pending_bonuses += 1;
                }
                if !e.alive {
                    // Очки тому, чья пуля добила.
                    if let (Some(kind), Some(pi)) = (
                        e.kind,
                        self.players.iter().position(|p| p.tank.id == owner),
                    ) {
                        let c = e.pos + vec2(e.size, e.size) / 2.0;
                        self.players[pi].kills[kind.index()] += 1;
                        self.award(pi, kind.score(), c);
                    }
                }
            }
        }
        if owe_rocket {
            self.rocket_owed = true;
        }

        if pending_bonuses > 0 {
            let mut forbidden: Vec<IVec2> = self.spawner.spawn_points().to_vec();
            forbidden.extend(self.players.iter().map(|p| p.spawn_tile));
            // И не под живыми игроками — иначе бонус подберётся сам.
            let ts = self.tile_size;
            // (танк может стоять между тайлами — берём оба соседних).
            for p in self.players.iter().filter(|p| p.tank.alive) {
                let (fx, fy) = (p.tank.pos.x / ts, p.tank.pos.y / ts);
                for x in [fx.floor() as i32, fx.ceil() as i32] {
                    for y in [fy.floor() as i32, fy.ceil() as i32] {
                        forbidden.push(ivec2(x, y));
                    }
                }
            }

            for _ in 0..pending_bonuses {
                // Лёгкий режим: бонус появляется рядом с ребёнком.
                let spot = match self.child_tile() {
                    Some(near) if son_rules => self
                        .map
                        .bonus_spawn_near(near, &forbidden)
                        .or_else(|| self.map.random_bonus_spawn(&forbidden)),
                    _ => self.map.random_bonus_spawn(&forbidden),
                };
                if let Some(tile) = spot {
                    let pos = vec2(
                        tile.x as f32 * self.tile_size,
                        tile.y as f32 * self.tile_size,
                    );
                    let mut bonus = Bonus::new(pos, self.tank_size, self.tuning.bonus_lifetime);
                    if son_rules {
                        bonus.kind = self.easy_bonus_kind();
                        if bonus.kind == BonusKind::Rocket {
                            self.rocket_owed = false;
                        }
                        // Поездки — по кругу (колода в session.rs).
                        // Ракет в колоде две: берём ту, что по очереди.
                        if let Some(i) = trip_index(bonus.kind) {
                            super::super::session::with(|s| {
                                if TRIPS[s.trips.peek()] == bonus.kind {
                                    s.trips.take();
                                } else {
                                    s.trips.used(i);
                                }
                            });
                        }
                    }
                    // Жизней и так много — вместо жизни щит.
                    if bonus.kind == BonusKind::Life && self.lives >= self.tuning.max_lives {
                        bonus.kind = BonusKind::Helmet;
                    }
                    self.prev_bonus = self.last_bonus;
                    self.last_bonus = Some(bonus.kind);
                    self.bonuses.push(bonus);
                    self.sfx.push(Sfx::BonusAppear);
                    forbidden.push(tile);
                }
            }
        }
    }

    /// Взрывы на месте сбитых врагов, бонусы мигают и подбираются.
    pub(super) fn pickups_step(&mut self, dt: f32) {
        // Большой взрыв на месте каждого уничтоженного врага
        // (пулей или гранатой — граната убивает, а убираем здесь).
        let booms: Vec<Vec2> = self
            .enemies
            .iter()
            .filter(|e| !e.alive)
            .map(|e| e.pos + vec2(e.size, e.size) / 2.0)
            .collect();
        for c in booms {
            self.explode(c, EffectKind::Big);
            self.sfx.push(Sfx::EnemyBoom);
        }
        self.enemies.retain(|e| e.alive);

        for b in self.bonuses.iter_mut() {
            b.update(dt);
        }

        // Бонус берёт любой живой игрок; звезда — тому, кто взял,
        // «+» — в общий запас, остальное действует на всех.
        let mut picked: Vec<(usize, BonusKind, Vec2)> = Vec::new();
        for b in self.bonuses.iter_mut() {
            for (pi, p) in self.players.iter().enumerate() {
                // Ракету и «Спасателей» берёт только ребёнок.
                if matches!(b.kind, BonusKind::Rocket | BonusKind::Rescue) && pi != self.child {
                    continue;
                }
                if p.tank.alive && b.try_pickup(p.tank.pos, p.tank.size) {
                    picked.push((pi, b.kind, b.pos + vec2(b.size, b.size) / 2.0));
                }
            }
        }
        self.bonuses.retain(|b| b.alive);
        for (pi, kind, at) in picked {
            self.picked_bonuses += 1;
            self.sfx.push(if kind == BonusKind::Life { Sfx::LifeUp } else { Sfx::BonusPickup });
            self.apply_bonus(pi, kind);
            self.award(pi, self.tuning.bonus_points, at);
        }
    }
}
