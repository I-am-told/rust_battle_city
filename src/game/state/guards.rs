//! Помощники на поле (вынесено из state.rs без изменений): обезьянка,
//! охранники базы, телепорт охранника, звезда брони, поиск мест у базы.

use super::*;

impl Game {
    /// Обезьянка: пукает облачками в ближайшего ещё не одурманенного
    /// врага; облачко летит сквозь стены и навсегда усыпляет первого,
    /// кого заденет.
    pub(super) fn monkey_step(&mut self, dt: f32) {
        let guarded = self.guarded_center();
        if let Some(m) = &mut self.monkey {
            m.tick(dt);
            if let Some(c) = guarded {
                let r = self.tuning.monkey_orbit_radius * self.tank_size;
                m.orbit_around(c, r, self.tuning.monkey_orbit_speed, dt);
            }
            if m.cooldown <= 0.0 {
                let target = self
                    .enemies
                    .iter()
                    .filter(|e| e.alive && !e.gassed)
                    .map(|e| (e.id, e.pos + vec2(e.size, e.size) / 2.0))
                    .min_by(|a, b| {
                        (a.1 - m.pos).length().total_cmp(&(b.1 - m.pos).length())
                    });
                if let Some((id, t)) = target {
                    let speed = self.tuning.cloud_speed * self.tile_size;
                    let cloud = m.shoot(t, id, speed, self.tuning.monkey_fire_interval);
                    self.clouds.push(cloud);
                    self.sfx.push(m.kind.sfx());
                }
            }
            if !m.alive() {
                self.monkey = None;
            }
        }

        let field = vec2(self.map.width as f32, self.map.height as f32) * self.tile_size;
        for c in self.clouds.iter_mut() {
            // Наведение: за своей целью; если её уже нет или она в дымке —
            // на ближайшего свободного врага.
            let free = |e: &&Tank| e.alive && !e.gassed;
            let aim = c
                .target
                .and_then(|id| self.enemies.iter().filter(free).find(|e| e.id == id))
                .or_else(|| {
                    self.enemies.iter().filter(free).min_by(|a, b| {
                        (a.pos - c.pos).length().total_cmp(&(b.pos - c.pos).length())
                    })
                })
                .map(|e| (e.id, e.pos + vec2(e.size, e.size) / 2.0));
            if let Some((id, to)) = aim {
                c.target = Some(id);
                c.steer(to);
            }
            c.update(dt);
            if c.pos.x < -c.radius || c.pos.y < -c.radius || c.pos.x > field.x + c.radius || c.pos.y > field.y + c.radius {
                c.alive = false;
            }
            if !c.alive {
                continue;
            }
            if let Some(e) = self.enemies.iter_mut().find(|e| e.alive && !e.gassed && c.touches(e.pos, e.size)) {
                e.gassed = true;
                e.gas_tint = c.kind.haze();
                c.alive = false;
                let at = e.pos + vec2(e.size, e.size) / 2.0;
                self.effects.push(Effect::new(at, EffectKind::Gas(c.kind.haze()), self.tank_size));
            }
        }
        self.clouds.retain(|c| c.alive);
    }

    /// Ранг 6 — телепорт-защитник. Если вражеская пуля вот-вот попадёт
    /// в напарника, танк 6-го ранга мгновенно встаёт вплотную к напарнику
    /// со стороны пули, стволом к врагу, и принимает удар на себя
    /// (на броню, если она есть). Потом — перезарядка guardian_cooldown.
    pub(super) fn guardian_step(&mut self) {
        // Один телепорт за раз.
        if !self.portal.is_empty() {
            return;
        }
        // Сначала штаб: на одного — с 6 ранга, на двоих — с 9 (оба игрока).
        self.base_guard_step();
        // В игре на одного напарника нет; и один перенос за раз.
        if self.players.len() < 2 || !self.portal.is_empty() {
            return;
        }
        let size = self.tank_size;
        let field = vec2(self.map.width as f32, self.map.height as f32) * self.tile_size;
        // Защищают друг друга оба: и первый второго, и второй первого
        // (ребёнок может играть любым из них).
        for gi in 0..self.players.len() {
            let qi = (gi + 1) % self.players.len();
            if !self.portal.is_empty() {
                break;
            }
            let (g, q) = (&self.players[gi], &self.players[qi]);
            if !g.tank.alive || g.tank.rank < 6 || g.guard_cooldown > 0.0 {
                continue;
            }
            if !q.tank.alive || q.tank.invulnerable {
                continue;
            }
            // Вражеская пуля, которая на ближайших полутора танках пути
            // попадёт в напарника.
            let look = size * 1.5;
            let (q0, q1) = (q.tank.pos, q.tank.pos + vec2(size, size));
            let threat = self
                .bullets
                .iter()
                .filter(|b| b.alive && b.owner_team == Team::Enemy)
                .find_map(|b| {
                    let v = b.direction.vector();
                    let d = vec2(v.x as f32, v.y as f32);
                    let (a, e) = (b.pos, b.pos + d * look);
                    let (lo, hi) = (a.min(e), a.max(e) + vec2(b.size, b.size));
                    let hits = lo.x < q1.x && hi.x > q0.x && lo.y < q1.y && hi.y > q0.y;
                    hits.then_some(b.direction)
                });
            let Some(bullet_dir) = threat else { continue };
            let v = bullet_dir.vector();
            let spot = q.tank.pos - vec2(v.x as f32, v.y as f32) * size;

            // Место должно быть свободно: поле, стены/вода, другие танки.
            if spot.x < 0.0 || spot.y < 0.0 || spot.x + size > field.x || spot.y + size > field.y {
                continue;
            }
            if self.map.rect_blocked(spot, vec2(size, size), self.tile_size, false) {
                continue;
            }
            let g_id = g.tank.id;
            let overlaps = |t: &Tank| {
                t.alive && t.id != g_id
                    && spot.x < t.pos.x + t.size - 0.01 && spot.x + size > t.pos.x + 0.01
                    && spot.y < t.pos.y + t.size - 0.01 && spot.y + size > t.pos.y + 0.01
            };
            if self.enemies.iter().any(overlaps) || self.players.iter().any(|p| overlaps(&p.tank)) {
                continue;
            }

            // Стволом к врагу — навстречу пуле.
            self.guard_teleport(gi, spot, bullet_dir.opposite());
        }
    }

    /// Перенести игрока `gi` в `spot` (телепорт-защитник), стволом в `face`.
    pub(super) fn guard_teleport(&mut self, gi: usize, spot: Vec2, face: Direction) {
        let size = self.tank_size;
        let half = vec2(size, size) / 2.0;
        let from = self.players[gi].tank.pos + half;
        let g = &mut self.players[gi];
        g.tank.pos = spot;
        g.tank.prev_pos = spot;
        g.tank.slide_target = None;
        g.tank.ice_glide = 0.0;
        g.tank.direction = face;
        g.guard_cooldown = self.tuning.guardian_cooldown;
        self.start_portal(gi, from, spot + half);
        self.sfx.push(Sfx::Teleport);
    }

    /// Телепорт к штабу. На одного — с 6 ранга, на двоих — с 9 (у каждого,
    /// у кого он есть): если вражеская пуля вот-вот попадёт в штаб (летит в
    /// него, и стены на пути уже нет), первый готовый игрок переносится на
    /// линию огня — стволом к пуле — и принимает удар на себя, а второй
    /// (если и у него 9 ранг) встаёт рядом со штабом.
    pub(super) fn base_guard_step(&mut self) {
        let Some(origin) = self.map.base_origin else { return };
        if self.map.base_destroyed {
            return;
        }
        // Кто может прыгнуть к штабу: на одного — с 6 ранга, на двоих — с 9.
        let need = if self.players.len() < 2 { 6 } else { 9 };
        let ready: Vec<usize> = (0..self.players.len())
            .filter(|&i| {
                let g = &self.players[i];
                g.tank.alive && g.tank.rank >= need && g.guard_cooldown <= 0.0 && !self.in_portal(i)
            })
            .collect();
        let Some(&blocker) = ready.first() else { return };
        let Some((spot, face)) = self.base_threat_spot(origin, blocker) else { return };
        self.guard_teleport(blocker, spot, face);
        // На двоих — второй игрок с 9 рангом тоже прыгает к штабу и встаёт рядом.
        for &other in ready.iter().skip(1) {
            if let Some(near) = self.free_spot_near_base(origin, other, spot) {
                self.guard_teleport(other, near, Direction::Up);
            }
        }
    }

    /// Максимальный ранг, а броня побита: раз в armor_star_interval секунд
    /// рядом с таким игроком выпадает звезда (звезда чинит броню) — пока
    /// броня не станет целой. Одновременно на поле одна такая звезда.
    pub(super) fn armor_star_step(&mut self, dt: f32) {
        self.armor_star_timer -= dt;
        if self.armor_star_timer > 0.0 {
            return;
        }
        let full = Tank::armor_for_rank(MAX_RANK);
        let Some(pi) = self
            .players
            .iter()
            .position(|p| p.tank.alive && p.tank.rank >= MAX_RANK && p.tank.armor < full)
        else {
            self.armor_star_timer = 0.5;
            return;
        };
        if self.bonuses.iter().any(|b| b.kind == BonusKind::Star) {
            self.armor_star_timer = 0.5;
            return;
        }
        let ts = self.tile_size;
        let mut forbidden: Vec<IVec2> = self.spawner.spawn_points().to_vec();
        forbidden.extend(self.players.iter().map(|p| p.spawn_tile));
        for p in self.players.iter().filter(|p| p.tank.alive) {
            let (fx, fy) = (p.tank.pos.x / ts, p.tank.pos.y / ts);
            for x in [fx.floor() as i32, fx.ceil() as i32] {
                for y in [fy.floor() as i32, fy.ceil() as i32] {
                    forbidden.push(ivec2(x, y));
                }
            }
        }
        let near = (self.players[pi].tank.pos / ts).round().as_ivec2();
        if let Some(tile) = self.map.bonus_spawn_near(near, &forbidden) {
            let mut bonus = Bonus::new(tile.as_vec2() * ts, self.tank_size, self.tuning.bonus_lifetime);
            bonus.kind = BonusKind::Star;
            self.bonuses.push(bonus);
            self.sfx.push(Sfx::BonusAppear);
        }
        self.armor_star_timer = self.tuning.armor_star_interval;
    }

    /// Свободное место рядом со штабом (над стеной или сбоку) для второго
    /// защитника; не там, где встал первый (`taken`).
    pub(super) fn free_spot_near_base(&self, origin: IVec2, gi: usize, taken: Vec2) -> Option<Vec2> {
        let (ts, size) = (self.tile_size, self.tank_size);
        let o = origin.as_vec2();
        let cands = [
            o + vec2(-2.0, -3.0), o + vec2(2.0, -3.0), o + vec2(0.0, -3.0),
            o + vec2(-3.0, 0.0), o + vec2(3.0, 0.0), o + vec2(-4.0, -3.0), o + vec2(4.0, -3.0),
        ];
        let g_id = self.players[gi].tank.id;
        cands.iter().map(|c| *c * ts).find(|&spot| {
            let field = vec2(self.map.width as f32, self.map.height as f32) * ts;
            if spot.x < 0.0 || spot.y < 0.0 || spot.x + size > field.x || spot.y + size > field.y {
                return false;
            }
            if self.map.rect_blocked(spot, vec2(size, size), ts, false) {
                return false;
            }
            let hit = |p: Vec2| spot.x < p.x + size - 0.01 && spot.x + size > p.x + 0.01
                && spot.y < p.y + size - 0.01 && spot.y + size > p.y + 0.01;
            !hit(taken)
                && !self.enemies.iter().any(|t| t.alive && hit(t.pos))
                && !self.players.iter().any(|p| p.tank.alive && p.tank.id != g_id && hit(p.tank.pos))
        })
    }

    /// Если вражеская пуля вот-вот попадёт в штаб (летит в него, и стены на
    /// пути уже нет) — место на линии огня между пулей и штабом для игрока
    /// `gi` и направление «стволом к пуле».
    pub(super) fn base_threat_spot(&self, origin: IVec2, gi: usize) -> Option<(Vec2, Direction)> {
        let (ts, size) = (self.tile_size, self.tank_size);
        let field = vec2(self.map.width as f32, self.map.height as f32) * ts;
        let e0 = origin.as_vec2() * ts;
        let e1 = e0 + vec2(2.0 * ts, 2.0 * ts);
        let eagle_center = (e0 + e1) / 2.0;
        // Как далеко вперёд смотреть: три танка пути пули.
        let look = size * 3.0;
        let inside_eagle = |p: Vec2| p.x >= e0.x && p.x <= e1.x && p.y >= e0.y && p.y <= e1.y;

        for b in self.bullets.iter().filter(|b| b.alive && b.owner_team == Team::Enemy) {
            let d = b.direction.vector().as_vec2();
            let bc = b.pos + vec2(b.size, b.size) / 2.0;
            // Траектория на `look` вперёд задевает штаб?
            let (a, e) = (b.pos, b.pos + d * look);
            let (lo, hi) = (a.min(e), a.max(e) + vec2(b.size, b.size));
            if !(lo.x < e1.x && hi.x > e0.x && lo.y < e1.y && hi.y > e0.y) {
                continue;
            }
            // Стена (кирпич/сталь) на пути ещё есть — её и так пуля заденет.
            let step = ts / 4.0;
            let mut p = bc;
            let mut walled = false;
            for _ in 0..((look / step) as i32 + 1) {
                if inside_eagle(p) {
                    break;
                }
                if self.map.rect_blocked(p - vec2(0.5, 0.5), vec2(1.0, 1.0), ts, true) {
                    walled = true;
                    break;
                }
                p += d * step;
            }
            if walled {
                continue;
            }
            // Место: на линии пули, между ней и штабом — от штаба к пуле
            // с шагом в полтайла, первое свободное.
            let u = -d;
            let lateral = |c: Vec2| {
                // Поперёк полёта — выровнять по сетке так, чтобы танк накрыл пулю.
                let v = if d.x != 0.0 { bc.y } else { bc.x };
                let snapped = ((v - size / 2.0) / ts).round() * ts;
                let snapped = snapped.clamp(v - size + b.size, v - b.size);
                if d.x != 0.0 { vec2(c.x - size / 2.0, snapped) } else { vec2(snapped, c.y - size / 2.0) }
            };
            let mut found = None;
            for k in 0..16 {
                let center = eagle_center + u * (ts + size / 2.0 + k as f32 * ts / 2.0);
                // Пуля должна быть ещё впереди танка.
                if (bc - center).dot(u) <= size / 2.0 + b.size {
                    break;
                }
                let spot = lateral(center);
                if spot.x < 0.0 || spot.y < 0.0 || spot.x + size > field.x || spot.y + size > field.y {
                    continue;
                }
                if self.map.rect_blocked(spot, vec2(size, size), ts, false) {
                    continue;
                }
                let g_id = self.players[gi].tank.id;
                let overlaps = |t: &Tank| {
                    t.alive && t.id != g_id
                        && spot.x < t.pos.x + t.size - 0.01 && spot.x + size > t.pos.x + 0.01
                        && spot.y < t.pos.y + t.size - 0.01 && spot.y + size > t.pos.y + 0.01
                };
                if self.enemies.iter().any(overlaps) || self.players.iter().any(|p| overlaps(&p.tank)) {
                    continue;
                }
                found = Some((spot, b.direction.opposite()));
                break;
            }
            if found.is_some() {
                return found;
            }
        }
        None
    }
}
