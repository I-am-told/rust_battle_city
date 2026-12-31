//! Рисование поля и итогов уровня (вынесено из state.rs без изменений).

use super::*;

impl Game {
    /// Экран подсчёта после уровня (как на Dandy): по каждому типу врага —
    /// сколько уничтожено и сколько это очков, у каждого игрока свой столбец.
    pub(super) fn draw_tally(&self, w: f32, h: f32) {
        let ts = self.tile_size;
        draw_rectangle(0.0, 0.0, w, h, BLACK);
        let center = |text: &str, x: f32, y: f32, size: f32, color: Color| {
            let d = measure_text(text, None, size as u16, 1.0);
            draw_text(text, x - d.width / 2.0, y, size, color);
        };
        center(&format!("HI-SCORE  {}", self.hiscore), w / 2.0, ts * 2.5, ts * 1.1, ORANGE);
        center(&format!("STAGE  {}", self.current_level), w / 2.0, ts * 4.5, ts * 1.2, WHITE);

        let n = self.players.len();
        // Столбцы игроков; значки врагов — посередине (на двоих)
        // или справа от столбца (на одного). 
        let cols: Vec<f32> = if n == 1 { vec![w * 0.38] } else { vec![w * 0.22, w * 0.78] };
        let icon_x = if n == 1 { w * 0.68 } else { w * 0.5 };
        let icon = ts * 1.3;

        for (i, p) in self.players.iter().enumerate() {
            let x = cols[i];
            center(&format!("{} PLAYER", if i == 0 { "I" } else { "II" }), x, ts * 7.5, ts * 0.9, player_color(i));
            center(&p.score.to_string(), x, ts * 9.0, ts * 1.0, ORANGE);
        }

        let mut y = ts * 11.5;
        for kind in EnemyKind::all() {
            draw_tank_icon(icon_x - icon / 2.0, y - icon * 0.85, icon, enemy_color(kind));
            for (i, p) in self.players.iter().enumerate() {
                let count = p.kills[kind.index()];
                let line = format!("{:>2} x{:>3} = {:>4}", count, kind.score(), count * kind.score());
                center(&line, cols[i], y, ts * 0.8, WHITE);
            }
            y += ts * 2.2;
        }

        // Итого: всего врагов у каждого.
        draw_rectangle(w * 0.1, y - ts * 1.2, w * 0.8, ts * 0.1, WHITE);
        for (i, p) in self.players.iter().enumerate() {
            let total: u32 = p.kills.iter().sum();
            center(&format!("TOTAL {total}"), cols[i], y + ts * 0.2, ts * 0.9, WHITE);
        }

        center("Press ENTER for next level", w / 2.0, h - ts * 1.5, ts * 0.75, LIGHTGRAY);
    }

    pub fn draw(&self) {
        clear_background(BLACK);

        let playfield_w = self.map.width as f32 * self.tile_size;
        let playfield_h = self.map.height as f32 * self.tile_size;

        // Камера с рамкой; пропорции сохраняются при любом размере окна.
        let cam = hud::game_camera(self.tile_size, self.map.width, self.map.height);
        set_camera(&cam);
        hud::draw_frame(self.tile_size, self.map.width, self.map.height);
        // Ребёнок в космосе или на планете — вместо карты.
        if self.draw_trip_scene() {
            if self.paused {
                let pw = self.map.width as f32 * self.tile_size;
                let ph = self.map.height as f32 * self.tile_size;
                draw_rectangle(0.0, 0.0, pw, ph, Color::new(0.0, 0.0, 0.0, 0.5));
                let d = measure_text("PAUSE", None, 64, 1.0);
                draw_text("PAUSE", pw / 2.0 - d.width / 2.0, ph / 2.0, 64.0, RED);
            }
            self.draw_wallet();
            set_default_camera();
            return;
        }

        self.map.draw(self.tile_size);
        // Салки («Бегун»): на поле только стены, кот и мышка.
        let chase = self.run_active();
        if !chase {
            for b in self.bullets.iter() { b.draw(); }
            for e in self.enemies.iter() { e.draw(); }
            for (i, p) in self.players.iter().enumerate() {
                if !self.in_portal(i) && !self.hidden_in_rocket(i) {
                    p.tank.draw();
                }
            }
        }
        // Лес поверх танков и пуль (как в оригинале), бонусы — поверх леса.
        self.map.draw_forest(self.tile_size);
        if !chase {
            // Танки игроков видны и в лесу (враги — прячутся, как в оригинале).
            for (i, p) in self.players.iter().enumerate() {
                if !self.in_portal(i) && !self.hidden_in_rocket(i) {
                    p.tank.draw();
                }
            }
            for b in self.bonuses.iter() { b.draw(); }
            // Звёздочки появления.
            let half = vec2(self.tank_size, self.tank_size) / 2.0;
            for (t, el) in self.pending.iter() {
                draw_spawn_star(t.pos + half, self.tank_size, *el, self.tuning.spawn_star_time);
            }
            for p in self.players.iter() {
                if let Some(el) = p.star {
                    draw_spawn_star(p.spawn + half, self.tank_size, el, self.tuning.spawn_star_time);
                }
            }
            for c in self.clouds.iter() { c.draw(); }
            if let Some(m) = &self.monkey { m.draw(); }
        }
        for fx in self.effects.iter() { fx.draw(); }
        self.draw_heli();
        self.draw_portal_jump();
        self.draw_show();
        self.draw_trip_overlay();

        match self.state {
            GameState::Victory => self.draw_tally(playfield_w, playfield_h),
            GameState::Defeat => {
                // Тёмная плашка, чтобы текст читался поверх карты.
                let box_h = 175.0 + self.players.len() as f32 * 36.0;
                draw_rectangle(
                    playfield_w * 0.15,
                    playfield_h / 2.0 - 100.0,
                    playfield_w * 0.7,
                    box_h,
                    Color::new(0.0, 0.0, 0.0, 0.8),
                );
                let text = "GAME OVER";
                let fs = 64;
                let dims = measure_text(text, None, fs, 1.0);
                draw_text(
                    text,
                    playfield_w / 2.0 - dims.width / 2.0,
                    playfield_h / 2.0 - 40.0,
                    fs as f32,
                    RED,
                );
                // Очки игроков и рекорд.
                let mut y = playfield_h / 2.0 + 10.0;
                for (i, p) in self.players.iter().enumerate() {
                    let line = format!("P{}  {}", i + 1, p.score);
                    let d = measure_text(&line, None, 32, 1.0);
                    draw_text(&line, playfield_w / 2.0 - d.width / 2.0, y, 32.0, player_color(i));
                    y += 36.0;
                }
                let hs = format!("HI-SCORE  {}", self.hiscore);
                let d = measure_text(&hs, None, 28, 1.0);
                draw_text(&hs, playfield_w / 2.0 - d.width / 2.0, y + 6.0, 28.0, ORANGE);
                let hint = "Press ENTER for menu";
                let hfs = 24;
                let hdims = measure_text(hint, None, hfs, 1.0);
                draw_text(
                    hint,
                    playfield_w / 2.0 - hdims.width / 2.0,
                    y + 50.0,
                    hfs as f32,
                    LIGHTGRAY,
                );
            }
            GameState::Playing => {
                if self.paused {
                    // Мигающая надпись, как в оригинале.
                    if ((get_time() * 2.0) as i32) % 2 == 0 {
                        let text = "PAUSE";
                        let fs = 64;
                        let dims = measure_text(text, None, fs, 1.0);
                        draw_text(
                            text,
                            playfield_w / 2.0 - dims.width / 2.0,
                            playfield_h / 2.0,
                            fs as f32,
                            RED,
                        );
                    }
                }
            }
        }

        // Боковая панель (в той же камере).
        let colors: Vec<Color> = self
            .players
            .iter()
            .map(|p| player_color(p.tank.player_slot as usize))
            .collect();
        hud::draw_panel(
            self.tile_size,
            self.map.width,
            self.map.height,
            &hud::PanelInfo {
                enemies_left: self.spawner.remaining_to_spawn,
                lives: self.lives,
                player_colors: &colors,
                level: self.current_level,
                freeze_timer: self.freeze_timer,
                shovel_timer: self.shovel_timer,
                mama_timer: self.monkey.as_ref().map_or(0.0, |m| m.time_left),
            },
        );
        // Копилка на рамке.
        self.draw_wallet();

        set_default_camera();
    }
}
