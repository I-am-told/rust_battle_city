use macroquad::prelude::*;
use crate::ui_text::{draw_text, measure_text};
use crate::config::Config;
use crate::input::KeyBindings;
use crate::map::GameMap;
use crate::entities::tank::{AiGoal, Tank, Direction, Team, TurnAssist};
use crate::entities::bullet::{Bullet, BulletHit, BulletSpec};
use crate::map::WallHit;
use crate::sound::Sfx;
use crate::entities::spawner::EnemySpawner;
use crate::config::{BuilderChoice, RunnerChoice, Difficulty, Gameplay, HelperChoice, PlaySettings};
use crate::entities::bonus::{Bonus, BonusKind};
use crate::entities::effects::{draw_spawn_star, Effect, EffectKind};
use crate::entities::monkey::{Cloud, Monkey};
use crate::game::level::LevelConfig;
use crate::game::hud::{self, draw_tank_icon};
use crate::entities::enemy_kind::EnemyKind;
use crate::entities::tank_render::enemy_color;
use crate::game::player::{HitResult, Player, PLAYER_ID_BASE};
use crate::levels::LevelSet;
use std::rc::Rc;

mod draw;
mod guards;

/// Максимальный ранг игрока (см. Tank::apply_rank).
pub use crate::entities::tank::MAX_RANK;

/// Что переносится между уровнями.
pub struct Progress {
    pub level: u32,
    /// Общий запас жизней.
    pub lives: u32,
    /// Ранг каждого игрока.
    pub ranks: Vec<u8>,
    /// Очки каждого игрока.
    pub scores: Vec<u32>,
    /// Рекорд (лучший результат за всё время).
    pub hiscore: u32,
    /// Сложность (переносится между уровнями).
    pub difficulty: Difficulty,
    /// Помощник из бонуса «мама» (выбран в меню).
    pub helper: HelperChoice,
    /// Каким игроком играет ребёнок (0 — P1, 1 — P2).
    pub child: usize,
    /// Подсказка в примерах ракеты.
    pub hint: bool,
    /// Кто строит в бонусе «Стройка».
    pub builders: BuilderChoice,
    /// Кто бежит в бонусе «Бегун».
    pub runner: RunnerChoice,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GameState {
    Playing,
    Victory,
    Defeat,
}

pub struct Game {
    pub tile_size: f32,
    pub tank_size: f32,
    pub bullet_speed: f32,
    pub bullet_size: f32,
    pub tank_speed: f32,

    pub map: GameMap,
    /// Игроки (1 или 2). Индекс = номер игрока - 1.
    pub players: Vec<Player>,
    /// Общий запас жизней (не считая танков на поле).
    /// Гибель ничего не списывает — жизнь тратится в момент возрождения.
    pub lives: u32,

    pub enemies: Vec<Tank>,
    /// Враги, которые появляются: над точкой горит звезда (сколько прошло).
    pub pending: Vec<(Tank, f32)>,
    pub spawner: EnemySpawner,

    pub bullets: Vec<Bullet>,
    pub bonuses: Vec<Bonus>,
    /// Взрывы.
    pub effects: Vec<Effect>,
    /// Обезьянка бонуса «мама» (пока действует).
    pub monkey: Option<Monkey>,
    /// Облачки обезьянки в полёте.
    pub clouds: Vec<Cloud>,
    /// Копилка: примеры «5 + 1 = 6», показываются по очереди.
    pub wallet_fx: Vec<super::wallet::Change>,
    /// Кнопка родителя (system_keys.parent, по умолчанию «1»).
    pub parent_keys: Vec<KeyCode>,
    /// Какой бонус появился последним (чтобы не повторять подряд).
    pub last_bonus: Option<BonusKind>,
    /// И тот, что был перед ним.
    pub prev_bonus: Option<BonusKind>,
    /// Бонус «вертолёт»: летит и его ракеты.
    pub heli: Option<super::heli::Heli>,
    /// Сколько бонусных врагов сбили ракеты вертолёта (бонусы выпадут).
    pub heli_bonuses: u32,
    /// Звуковые события за кадр (main забирает и проигрывает).
    pub sfx: Vec<Sfx>,
    /// Взрыв штаба уже показан.
    base_exploded: bool,

    pub freeze_timer: f32,
    pub shovel_timer: f32,
    pub shovel_tiles: Vec<IVec2>,

    pub state: GameState,
    /// Пауза (только в состоянии Playing).
    pub paused: bool,
    /// Обратный отсчёт до экрана победы; None — враги ещё есть.
    pub victory_timer: Option<f32>,
    pub picked_bonuses: u32,
    /// Текущий уровень (1-based). При победе увеличивается.
    pub current_level: u32,
    /// Карты уровней (из папки levels).
    pub levels: Rc<LevelSet>,
    /// Рекорд (обновляется сразу, как только кто-то его побил).
    pub hiscore: u32,
    /// Настройки игрового процесса из config.ron.
    pub tuning: Gameplay,
    /// Сложность.
    pub difficulty: Difficulty,
    /// Кто прилетает по бонусу «мама» (выбор в меню; Random — каждый раз случайно).
    pub helper: HelperChoice,
    /// Каким игроком играет ребёнок (0 — P1, 1 — P2): ему помогает лёгкий режим.
    pub child: usize,
    /// Подсказка в примерах ракеты (пункт меню HINT).
    pub hint: bool,
    /// Кто строит в бонусе «Стройка» (выбор в меню).
    pub builders: BuilderChoice,
    /// Кто бежит в бонусе «Бегун» (выбор в меню).
    pub runner: RunnerChoice,
    /// Идущее «представление» (Стройка): игра затихает (см. show.rs).
    pub show: Option<super::show::Show>,
    /// Сколько ещё секунд после конца «представления» новые «Стройка» и
    /// «Бегун» не выпадают (`show_pause`).
    pub show_cooldown: f32,
    /// Ребёнок в ракете / на планете (основная игра стоит).
    pub trip: Option<super::rocket::Trip>,
    /// Осталось секунд разморозки после возвращения с планеты.
    pub thaw: f32,
    /// Ребёнок погиб с большим рангом: следующий бонус — «Ракета».
    pub rocket_owed: bool,
    /// «Чёрный ящик»: последние кадры для дампа по Ctrl+I (см. debug.rs).
    pub blackbox: super::debug::BlackBox,
    /// Идущий телепорт с порталами (игра в это время замедлена; см. portal.rs).
    pub portal: Vec<super::portal::PortalJump>,
    /// До следующей «звезды за броню» на максимальном ранге, секунд.
    armor_star_timer: f32,
}

impl Game {
    /// Родитель нажал свою кнопку (работает и в игре на одного).
    pub fn parent_pressed(&self) -> bool {
        crate::input::any_pressed(&self.parent_keys)
    }

    /// Новая игра с уровня `level` (пункт STAGE в меню); жизни, ранги
    /// и очки — как при старте с 1-го. Число игроков = длина `keys` (1 или 2).
    /// Клавиши разбираются один раз в main, чтобы предупреждения
    /// о кривых клавишах не повторялись каждый уровень.
    pub fn new_at(
        cfg: &Config,
        keys: Vec<KeyBindings>,
        levels: Rc<LevelSet>,
        hiscore: u32,
        settings: PlaySettings,
        level: u32,
    ) -> Self {
        let PlaySettings { difficulty, helper, builders, runner, child, hint } = settings;
        let n = keys.len();
        let progress = Progress {
            level: level.max(1),
            // Запас общий: при двух игроках на старте вдвое больше.
            lives: cfg.gameplay.start_lives_per_player * n as u32,
            ranks: vec![0; n],
            scores: vec![0; n],
            hiscore,
            difficulty,
            helper,
            child,
            hint,
            builders,
            runner,
        };
        Self::new_with_progress(cfg, keys, levels, progress)
    }

    /// Создаёт игру на уровне `progress.level` с сохранением прогресса:
    /// общий запас жизней, ранг и очки каждого игрока, рекорд.
    pub fn new_with_progress(
        cfg: &Config,
        keys: Vec<KeyBindings>,
        levels: Rc<LevelSet>,
        progress: Progress,
    ) -> Self {
        let Progress { level, lives, ranks, scores, hiscore, difficulty, helper, child, builders, runner, hint } = progress;
        let layout = levels.layout_for(level);
        let from_file = layout.is_some();
        let mut map = GameMap::with_layout(cfg.grid_width, cfg.grid_height, layout);
        let tank_size = cfg.tile_size * 2.0;
        // Скорости и размеры в конфиге — в тайлах; внутри игры — пиксели.
        let tank_speed_px = cfg.tank_speed * cfg.tile_size;
        let bullet_speed_px = cfg.bullet_speed * cfg.tile_size;
        let bullet_size_px = cfg.bullet_size * cfg.tile_size;

        let turn_assist = TurnAssist::parse(&cfg.turn_assist).unwrap_or_else(|| {
            eprintln!(
                "Неизвестный turn_assist '{}' (варианты: off, jump, smooth) — беру smooth.",
                cfg.turn_assist
            );
            TurnAssist::Smooth
        });

        // Точки появления игроков: как в оригинале — слева (P1)
        // и справа (P2) от штаба, через 2 тайла от стены.
        let spawn_tiles: Vec<IVec2> = match map.base_origin {
            Some(base) => vec![
                ivec2((base.x - 4).max(0), (base.y - 1).max(0)),
                ivec2((base.x + 4).min(cfg.grid_width - 2), (base.y - 1).max(0)),
            ],
            None => vec![
                ivec2(1, cfg.grid_height - 3),
                ivec2(cfg.grid_width - 3, cfg.grid_height - 3),
            ],
        };

        let players: Vec<Player> = keys
            .into_iter()
            .enumerate()
            .map(|(i, k)| {
                let tile = spawn_tiles[i.min(spawn_tiles.len() - 1)];
                let pos = vec2(tile.x as f32 * cfg.tile_size, tile.y as f32 * cfg.tile_size);
                let mut tank = Tank::new(pos, Direction::Up, tank_size, tank_speed_px);
                tank.id = PLAYER_ID_BASE + i as u32;
                tank.player_slot = i as u8;
                tank.turn_assist = turn_assist;
                tank.ice_slide_tiles = cfg.gameplay.ice_slide_tiles;
                tank.rank4_speed_mult = cfg.gameplay.rank4_speed_mult;
                tank.turn_slide_time = cfg.gameplay.turn_slide_time;
                tank.sand_speed_mult = cfg.gameplay.sand_speed_mult;
                tank.apply_rank(ranks.get(i).copied().unwrap_or(0));
                let mut p = Player::new(tank, k, tile, cfg.tile_size, &cfg.gameplay);
                p.score = scores.get(i).copied().unwrap_or(0);
                p
            })
            .collect();

        // В начале уровня игроки тоже появляются через звёздочку.
        let mut players = players;
        for p in players.iter_mut() {
            p.begin_spawn();
        }

        let level_cfg = LevelConfig::for_level(level);
        let spawner = EnemySpawner::new(level_cfg, cfg.grid_width);

        // Точки появления врагов и игроков должны быть свободны —
        // расчищаем, если на карте там что-то нарисовано.
        let mut spawn_areas: Vec<IVec2> = spawner.spawn_points().to_vec();
        spawn_areas.extend(players.iter().map(|p| p.spawn_tile));
        for t in spawn_areas {
            if map.clear_area(t.x, t.y, 2, 2) && from_file {
                eprintln!(
                    "Уровень {level}: точка появления (тайл {}, {}) была занята на карте — расчищена.",
                    t.x, t.y
                );
            }
        }

        Self {
            tile_size: cfg.tile_size,
            tank_size,
            bullet_speed: bullet_speed_px,
            bullet_size: bullet_size_px,
            tank_speed: tank_speed_px,
            map,
            players,
            lives,
            enemies: Vec::new(),
            pending: Vec::new(),
            spawner,
            bullets: Vec::new(),
            bonuses: Vec::new(),
            effects: Vec::new(),
            monkey: None,
            clouds: Vec::new(),
            wallet_fx: Vec::new(),
            parent_keys: crate::input::SystemBindings::from(&cfg.system_keys).parent,
            last_bonus: None,
            prev_bonus: None,
            heli: None,
            heli_bonuses: 0,
            sfx: vec![Sfx::LevelStart],
            base_exploded: false,
            freeze_timer: 0.0,
            shovel_timer: 0.0,
            shovel_tiles: Vec::new(),
            state: GameState::Playing,
            paused: false,
            victory_timer: None,
            picked_bonuses: 0,
            current_level: level,
            levels,
            hiscore,
            tuning: cfg.gameplay,
            difficulty,
            helper,
            child,
            hint,
            builders,
            runner,
            show: None,
            show_cooldown: 0.0,
            trip: None,
            thaw: 0.0,
            rocket_owed: false,
            blackbox: Default::default(),
            portal: Vec::new(),
            armor_star_timer: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.paused {
            return;
        }
        // Примеры копилки идут и во время поездки, и после неё.
        self.wallet_step(dt);
        // Ребёнок в ракете — вся игра стоит.
        if self.trip.is_some() {
            self.trip_update(dt);
            return;
        }
        // Вернулся — игра разгоняется от полной остановки.
        let dt = dt * self.thaw_tick(dt);
        // Во время телепорта всё, кроме самой анимации порталов, замедлено.
        // Во время «представления» (Стройка, Бегун) — тоже, и враги молчат.
        let dt = dt * self.portal_tick(dt).min(self.show_tick(dt));
        // Пока идёт «представление» и show_pause секунд после — новых нет.
        if self.show.is_some() {
            self.show_cooldown = self.tuning.show_pause;
        } else {
            self.show_cooldown = (self.show_cooldown - dt).max(0.0);
        }
        // Взрывы доигрываются и после GAME OVER / победы.
        self.effects.retain_mut(|e| e.update(dt));
        if self.state != GameState::Playing {
            return;
        }
        self.update_playing(dt);
    }

    fn explode(&mut self, center: Vec2, kind: EffectKind) {
        self.effects.push(Effect::new(center, kind, self.tank_size));
    }

    /// Включить/выключить паузу. Работает только во время игры.
    pub fn toggle_pause(&mut self) {
        if self.state == GameState::Playing {
            self.paused = !self.paused;
            if self.paused {
                self.sfx.push(Sfx::Pause);
            }
        }
    }

    /// Поставить на паузу (не снимает её). Работает только во время игры.
    pub fn pause(&mut self) {
        if self.state == GameState::Playing && !self.paused {
            self.paused = true;
            self.sfx.push(Sfx::Pause);
        }
    }

    /// Едет ли сейчас хоть один игрок (для гула мотора).
    pub fn player_moving(&self) -> bool {
        self.state == GameState::Playing
            && !self.paused
            && self.players.iter().any(|p| {
                p.tank.alive && (p.tank.pos - p.tank.prev_pos).length_squared() > 0.0001
            })
    }

    /// Занята ли точка появления игрока `idx` живым танком (врагом или напарником).
    fn spawn_occupied(&self, idx: usize) -> bool {
        let sp = self.players[idx].spawn;
        let near = |t: &Tank| {
            t.alive && (t.pos.x - sp.x).abs() < self.tank_size && (t.pos.y - sp.y).abs() < self.tank_size
        };
        self.enemies.iter().any(near)
            || self.players.iter().enumerate().any(|(j, p)| j != idx && near(&p.tank))
    }

    /// Все танки: сначала игроки (индексы 0..players.len()), затем враги.
    fn all_tanks(&self) -> Vec<Tank> {
        self.players
            .iter()
            .map(|p| p.tank.clone())
            .chain(self.enemies.iter().cloned())
            .collect()
    }

    /// Точки, где горит звёздочка появления, как танки-препятствия:
    /// пока звезда горит, в эту точку никто не въедет.
    /// (В пули не передаются — в звезду попасть нельзя.)
    fn star_obstacles(&self) -> Vec<Tank> {
        let mut v: Vec<Tank> = self.pending.iter().map(|(t, _)| t.clone()).collect();
        for p in self.players.iter().filter(|p| p.star.is_some()) {
            let mut t = p.tank.clone();
            t.pos = p.spawn;
            t.alive = true;
            v.push(t);
        }
        v
    }

    fn update_playing(&mut self, dt: f32) {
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

        // Снимок всех танков для проверок столкновений. После движения
        // каждого танка его позиция в снимке обновляется, чтобы следующие
        // танки видели актуальное положение и не въезжали друг в друга.
        // Догоревшие звёзды врагов — враг появляется.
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

        // Бонус «мама»: обезьянка и её облачка.
        self.monkey_step(dt);
        // Бонус «вертолёт»: летит, ракеты догоняют врагов.
        self.heli_step(dt);

        // Ранг 6: телепорт-защитник — до того, как пули полетят.
        self.guardian_step();
        self.armor_star_step(dt);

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
                        if let Some(i) = trip_index(bonus.kind) {
                            super::session::with(|s| s.trips.used(i));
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
                // Ракету и профессии («Скорая», «Пожарная», «Полиция») берёт только ребёнок.
                if matches!(b.kind, BonusKind::Rocket | BonusKind::Doctor | BonusKind::Fire | BonusKind::Police) && pi != self.child {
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

        // Поражение: штаб уничтожен, или все игроки погибли и жизней нет.
        // Игрок под звёздочкой — тоже «жив»: жизнь на него уже потрачена.
        let anyone_alive = self.players.iter().any(|p| p.in_game());
        if self.map.base_destroyed || (!anyone_alive && self.lives == 0) {
            self.state = GameState::Defeat;
            self.sfx.push(Sfx::GameOver);
        } else if self.spawner.remaining_to_spawn == 0 && self.enemies.is_empty() && self.pending.is_empty() {
            // Враги кончились — игра идёт ещё victory_delay секунд, потом победа.
            // Поражение в это время (штаб, последняя жизнь) всё ещё возможно —
            // оно проверяется выше и раньше.
            let t = self.victory_timer.get_or_insert(self.tuning.victory_delay);
            *t -= dt;
            if *t <= 0.0 {
                self.state = GameState::Victory;
            }
        }
    }

    /// Правила лёгкого режима — только когда играют вдвоём: всё помогает
    /// ребёнку (каким игроком он играет — пункт CHILD в меню).
    /// В игре на одного лёгкий режим = обычный.
    pub fn son_rules(&self) -> bool {
        self.difficulty == Difficulty::Easy && self.players.len() >= 2
    }

    /// Центр того, кого оберегает обезьянка: ребёнок, в игре на одного — P1.
    /// Пока игрок ждёт возрождения — его точка появления.
    pub(crate) fn guarded_center(&self) -> Option<Vec2> {
        let p = self.players.get(self.child).or(self.players.first())?;
        let half = vec2(self.tank_size, self.tank_size) / 2.0;
        Some(if p.tank.alive { p.tank.pos } else { p.spawn } + half)
    }

    /// Враги «умнее» со второго круга карт: уровень больше числа карт
    /// (без папки levels — после 15-го уровня).
    pub fn smart_ai(&self) -> bool {
        let maps = match self.levels.maps.len() { 0 => 15, n => n };
        self.current_level as usize > maps
    }

    /// Тайл, где сейчас ребёнок, или его точка появления.
    fn child_tile(&self) -> Option<IVec2> {
        let p = self.players.get(self.child)?;
        let pos = if p.tank.alive { p.tank.pos } else { p.spawn };
        Some(ivec2(
            (pos.x / self.tile_size).round() as i32,
            (pos.y / self.tile_size).round() as i32,
        ))
    }

    /// Лёгкий режим: какой бонус выпадет. Помогаем по обстановке:
    /// - стена штаба < 30% — только лопата;
    /// - жизней ≤ 1 — только жизнь;
    /// - иначе случайно, но с перевесом: стена ≤ 50% — сильно больше
    ///   лопат, ≤ 70% — больше; жизней < 3 — больше жизней; ранг ребёнка не
    ///   максимальный — больше звёзд, максимальный — звёзд нет совсем.
    ///   Порядок важности при всём сразу: штаб, потом жизни, потом звёзды.
    fn easy_bonus_kind(&self) -> BonusKind {
        let wall = self.map.base_wall_integrity();
        if self.lives <= 1 {
            return BonusKind::Life;
        }
        // Ребёнок погиб с большим рангом — ракета (важнее лопаты).
        if self.rocket_owed && self.trip.is_none() {
            return BonusKind::Rocket;
        }
        if wall < 0.3 {
            return BonusKind::Shovel;
        }
        // «Стройка» — когда хоть у кого-то есть нужные звёзды и не идёт
        // другое представление.
        // «Стройка» и «Бегун» — по одному: не идёт ни одно, не лежит на
        // карте ни одно и прошла пауза после прошлого.
        let show_lying = self.bonuses.iter().any(|b| matches!(b.kind, BonusKind::Build | BonusKind::Run));
        let build_ok = self.show.is_none()
            && !show_lying
            && self.show_cooldown <= 0.0
            && self.players.iter().any(|p| p.tank.rank >= self.tuning.show_min_stars);
        let p1_max = self.players.get(self.child).is_some_and(|p| p.tank.rank >= MAX_RANK);
        // Поездки (ракета, врач, пожарный, полицейский) — по кругу: в этот
        // раз может выпасть только следующая из колоды, и только если никто
        // не в пути и другая поездка не лежит на карте.
        let trip_lying = self.bonuses.iter().any(|b| trip_index(b.kind).is_some());
        // Профессия, у которой вопросы кончились, пропускается, пока у
        // ракеты вопросы ещё есть (когда кончатся и у ракеты — всё по новой,
        // см. rocket.rs).
        let math_max = self.tuning.math_max;
        let next_trip = TRIPS[super::session::with(|s| {
            for _ in 0..TRIPS.len() {
                let i = s.trips.peek();
                let seen = &s.quiz_seen;
                let empty = match TRIPS[i] {
                    BonusKind::Doctor => super::quiz::doctor_left(seen) == 0,
                    BonusKind::Fire => super::quiz::fire_left(seen) == 0,
                    BonusKind::Police => super::quiz::police_left(seen) == 0,
                    _ => false,
                };
                if !empty || super::quiz::rocket_left(math_max, seen) == 0 {
                    return i;
                }
                s.trips.take();
            }
            0
        })];
        let trip_w = if self.trip.is_none() && !trip_lying { 4 } else { 0 };
        let mut w: Vec<(BonusKind, u32)> = vec![
            (BonusKind::Star, if p1_max { 0 } else { 1 + 3 }),
            (BonusKind::Life, if self.lives >= self.tuning.max_lives { 0 } else if self.lives < 3 { 1 + 4 } else { 1 }),
            (BonusKind::Grenade, 1),
            (BonusKind::Timer, 1),
            (BonusKind::Shovel, if wall <= 0.5 { 1 + 8 } else if wall <= 0.7 { 1 + 2 } else { 1 }),
            (BonusKind::Helmet, 1),
            // «Вертолёт» — только когда врагов на поле много (и он ещё не
            // летит и не лежит на карте).
            (BonusKind::Heli, {
                let alive = self.enemies.iter().filter(|e| e.alive).count() as u32;
                let lying = self.bonuses.iter().any(|b| b.kind == BonusKind::Heli);
                if alive >= self.tuning.heli_min_enemies && self.heli.is_none() && !lying { 6 } else { 0 }
            }),
            (next_trip, trip_w),
            // «Стройка» и «Бегун» — с нужного числа звёзд, по одному за раз.
            (BonusKind::Build, if build_ok { 2 } else { 0 }),
            (BonusKind::Run, if build_ok { 2 } else { 0 }),
            // «Мама»: вместо звезды на максимальном ранге; чаще, когда
            // врагов на поле много или жизней мало.
            (BonusKind::Mama, {
                let many = self.enemies.iter().filter(|e| e.alive).count() >= 3;
                (if p1_max { 4 } else { 0 }) + if many { 2 } else { 0 } + if self.lives < 3 { 2 } else { 0 }
            }),
        ];
        // Один и тот же бонус подряд — нет (в том числе «мама»).
        // Щит, часы и лопата при повторе продлевают действие — им можно
        // дважды подряд, но не трижды. Жизнь и звезда — без ограничений.
        if let Some(last) = self.last_bonus {
            let extends = matches!(last, BonusKind::Helmet | BonusKind::Timer | BonusKind::Shovel);
            let free = matches!(last, BonusKind::Life | BonusKind::Star);
            if !free && (!extends || self.prev_bonus == Some(last)) {
                for (k, x) in w.iter_mut() {
                    if *k == last {
                        *x = 0;
                    }
                }
            }
        }
        w.retain(|(_, x)| *x > 0);
        if w.is_empty() {
            return BonusKind::Helmet;
        }
        let total: u32 = w.iter().map(|(_, x)| x).sum();
        let mut r = rand::gen_range(0, total);
        for (k, x) in w {
            if r < x {
                return k;
            }
            r -= x;
        }
        BonusKind::Helmet
    }

    /// Enter, пока идёт пауза после последнего врага: не ждать —
    /// сразу экран победы. Возвращает true, если так и сделали.
    pub fn skip_victory_wait(&mut self) -> bool {
        if self.state == GameState::Playing && !self.paused && self.victory_timer.is_some() {
            self.victory_timer = Some(0.0);
            return true;
        }
        false
    }

    /// Начислить очки игроку `pi`, показать их в точке `at`,
    /// выдать жизни за каждые 20 000 и обновить рекорд.
    pub(crate) fn award(&mut self, pi: usize, points: u32, at: Vec2) {
        let lives = self.players[pi].add_score(points);
        if lives > 0 {
            self.lives += lives;
            self.sfx.push(Sfx::LifeUp);
        }
        self.effects.push(Effect::new(at, EffectKind::Points(points), self.tank_size));
        self.hiscore = self.hiscore.max(self.players[pi].score);
    }

    /// Переход на следующий уровень: общий запас жизней, ранги и очки
    /// сохраняются. Все игроки выходят на новый уровень, даже если ждали
    /// возрождения.
    pub fn advance_level(&mut self, cfg: &Config) {
        let progress = Progress {
            level: self.current_level + 1,
            lives: self.lives,
            ranks: self.players.iter().map(|p| p.tank.rank).collect(),
            scores: self.players.iter().map(|p| p.score).collect(),
            hiscore: self.hiscore,
            difficulty: self.difficulty,
            helper: self.helper,
            child: self.child,
            builders: self.builders,
            runner: self.runner,
            hint: self.hint,
        };
        let keys: Vec<KeyBindings> = self.players.iter().map(|p| p.keys.clone()).collect();
        let levels = self.levels.clone();
        *self = Self::new_with_progress(cfg, keys, levels, progress);
    }

}

/// Бонусы-поездки по порядку колоды `session.trips`.
const TRIPS: [BonusKind; 4] = [BonusKind::Rocket, BonusKind::Doctor, BonusKind::Fire, BonusKind::Police];

fn trip_index(k: BonusKind) -> Option<usize> {
    TRIPS.iter().position(|t| *t == k)
}

/// Цвет игрока: P1 — жёлтый, P2 — зелёный. Только здесь — танки, значки
/// жизней, меню и экран клавиш берут цвет отсюда.
pub fn player_color(i: usize) -> Color {
    if i == 0 { YELLOW } else { GREEN }
}
