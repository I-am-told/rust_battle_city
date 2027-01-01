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
mod play;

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

/// Сколько секунд держать Ctrl + кнопку родителя.
pub const PARENT_HOLD: f32 = 2.0;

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
    /// Кнопка родителя (system_keys.parent, по умолчанию «1»): срабатывает,
    /// только если зажать Ctrl и держать её `PARENT_HOLD` секунд, — чтобы
    /// малыш не повторил, подсмотрев.
    pub parent_keys: Vec<KeyCode>,
    /// Сколько уже держат Ctrl + кнопку родителя.
    pub parent_hold: f32,
    /// Сработала в этом кадре.
    parent_now: bool,
    /// Уже сработала за это нажатие (ждём, пока отпустят).
    parent_latch: bool,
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
        self.parent_now
    }

    /// Кнопка родителя: Ctrl + «1», держать `PARENT_HOLD` секунд; срабатывает
    /// один раз за нажатие (в начале каждого кадра, до всего остального).
    fn parent_step(&mut self, dt: f32) {
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let held = ctrl && crate::input::any_down(&self.parent_keys);
        self.parent_now = false;
        if !held {
            self.parent_hold = 0.0;
            self.parent_latch = false;
            return;
        }
        self.parent_hold += dt;
        if self.parent_hold >= PARENT_HOLD && !self.parent_latch {
            self.parent_latch = true;
            self.parent_now = true;
        }
    }

    /// Сколько осталось держать кнопку родителя: 0..1 (колечко в углу), или
    /// `None`, если не держат (или уже сработала).
    pub fn parent_progress(&self) -> Option<f32> {
        (self.parent_hold > 0.0 && !self.parent_latch).then(|| (self.parent_hold / PARENT_HOLD).min(1.0))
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
            parent_hold: 0.0,
            parent_now: false,
            parent_latch: false,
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
        self.parent_step(dt);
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
        self.timers_step(dt);

        self.tanks_step(dt);

        self.spawn_step(dt);

        // Бонус «мама»: обезьянка и её облачка.
        self.monkey_step(dt);
        // Бонус «вертолёт»: летит, ракеты догоняют врагов.
        self.heli_step(dt);

        // Ранг 6: телепорт-защитник — до того, как пули полетят.
        self.guardian_step();
        self.armor_star_step(dt);

        let hit_ids = self.bullets_step(dt);

        self.hits_step(hit_ids);

        self.pickups_step(dt);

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
        // Поездки (ракета, врач, пожарный, полицейский, «Беда») — по кругу: в этот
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
const TRIPS: [BonusKind; 5] = [BonusKind::Rocket, BonusKind::Doctor, BonusKind::Fire, BonusKind::Police, BonusKind::Disaster];

fn trip_index(k: BonusKind) -> Option<usize> {
    TRIPS.iter().position(|t| *t == k)
}

/// Цвет игрока: P1 — жёлтый, P2 — зелёный. Только здесь — танки, значки
/// жизней, меню и экран клавиш берут цвет отсюда.
pub fn player_color(i: usize) -> Color {
    if i == 0 { YELLOW } else { GREEN }
}
