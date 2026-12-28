//! Бонус «Ракета» — только для ребёнка (лёгкий режим, двое игроков).
//!
//! Выпадает случайно, как остальные бонусы, и ещё — первым бонусом после
//! гибели ребёнка, если у него было больше `rocket_rank` звёзд.
//!
//! Что происходит, когда ребёнок берёт ракету:
//! 1. Взлёт: карта темнеет, ракета с ребёнком улетает за край поля по
//!    случайной дуге. Вся игра стоит.
//! 2. Полёт в космосе и задача (см. quiz.rs): пример (`a + b = ?`, все
//!    числа не больше 10, с точками для счёта) или английский (цвета,
//!    животные, глаголы: картинка → слово или слово → картинка) и 4
//!    ответа-пузыря; ещё чтение (засчитывает родитель выстрелом),
//!    «хищник или травоядное», «фрукт или овощ»;
//!    звёзды летят навстречу. Ребёнок заезжает танком в ответ и стреляет
//!    (просто наехать мало — вдруг случайно). Время не ограничено; неверный
//!    ответ лопается, верный становится чёрной дырой и затягивает ракету.
//! 3. Планета: всё поле — одна планета Солнечной системы целиком (случайная,
//!    без подписи). На ней танк ребёнка и `planet_aliens` инопланетян —
//!    бродят и никому не вредят. Ребёнок в них стреляет; попал — на месте
//!    инопланетянина выпадает бонус и прилетает новый инопланетянин.
//!    Бонусов со старта нет. Какие выпадают (см. `planet_drop`): граната,
//!    лопата, часы и щит — по одному разу за полёт; звезда — пока у ребёнка
//!    не максимум звёзд; жизнь — пока жизней меньше `planet_max_lives`.
//!    Кончились — инопланетяне просто для стрельбы. На каменистых планетах
//!    кратеры, на газовых — ураганы (только для красоты: движению не
//!    мешают — ребёнок торопится и не должен упираться). Бонусы действуют
//!    как обычно (звезда — +1 звезда ребёнку).
//!    Через `planet_time` секунд — домой.
//!    Вместо планеты ракета может привезти в небо (танк — самолёт, внизу
//!    кроны деревьев, облака и ветер; обитатели — птички) или под воду
//!    (танк — батискаф; водоросли, рачки, осьминог, скаты, вдалеке акула
//!    или кит; обитатели — рыбки) или под землю (танк — бур, роет тоннель,
//!    который в 10 тайлах позади обваливается; корни, камни, червячки —
//!    их не сбить; обитатели — кроты). Правила бонусов те же. См. worlds.rs.
//! 4. Посадка: ракета прилетает на то же место, затемнение уходит.
//! 5. Разморозка: игра плавно разгоняется от полной остановки до обычной
//!    скорости за `rocket_thaw_time` секунд — чтобы ребёнок успел найти
//!    себя на карте и увидеть, кто рядом.

use macroquad::prelude::*;
use crate::entities::bonus::{draw_bonus_icon, BonusKind};
use crate::entities::direction::Direction;
use crate::entities::tank::{Tank, MAX_RANK};
use crate::map::{GameMap, Tile};
use crate::sound::Sfx;
use super::quiz::{self, Question, View};
use super::worlds::{self, Decor, Place};
use super::doctor;
use super::geometry;
use super::fire::{self, Town};
use super::police::{self, Chase};
use super::story;
use super::traffic::Traffic;
use super::wallet;
use super::state::{player_color, Game};

/// Взлёт и посадка, секунд.
const LAUNCH: f32 = 2.0;
/// Сколько тайлов тоннеля за буром держится, прежде чем обвалиться.
const TUNNEL: usize = 10;
const LAND: f32 = 1.6;
/// После верного ответа: чёрная дыра затягивает танк (вытягивая его в
/// «спагетти»), потом растёт на весь экран — и планета.
const SOLVED_PAUSE: f32 = 3.4;
/// Врач: сколько показываем «Молодец!» после верного ответа.
const DOCTOR_PAUSE: f32 = 2.2;
/// За сколько секунд танк затягивает в дыру.
const SUCK: f32 = 1.8;
/// «Проведи танком»: сколько секунд показываем готовый рисунок.
const DRAW_ADMIRE: f32 = 2.5;
/// К этому времени дыра закрывает весь экран.
const FILL: f32 = 3.0;
/// Радиус пузыря-ответа, тайлов.
const BUBBLE: f32 = 2.7;
/// Насколько темнеет основная карта при взлёте.
const DARK: f32 = 0.85;

/// Кто едет: ракета (планета), врач (скорая, больница, два вопроса) или
/// пожарный (пожарная, тушим городок, вопрос).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Job {
    Rocket,
    Doctor,
    Fire,
    Police,
}

/// Путешествие на планету (пока оно идёт, основная игра стоит).
/// Или выезд скорой / пожарной (бонусы-профессии, см. `Job`).
pub struct Trip {
    phase: Phase,
    job: Job,
    /// Время с начала фазы, секунд.
    t: f32,
    /// Дуга взлёта: старт, «тянущая» точка, точка за краем поля.
    up: [Vec2; 3],
    /// Дуга посадки.
    down: [Vec2; 3],
    /// Копия танка ребёнка для космоса и планеты.
    tank: Tank,
    /// Карта текущей сцены (для движения танка), не рисуется.
    map: GameMap,
    /// Звёзды фона на планете: позиция (доли поля), яркость, размер.
    sky: Vec<(Vec2, f32, f32)>,
    /// Звёзды в полёте — летят навстречу: (x, y) от −1 до 1, z — даль.
    warp: Vec<Vec3>,
    /// Пролетающая мимо планета: место (x, y, даль), радиус, цвет.
    flyby: (Vec3, f32, Color),
    /// Врач: вызов на время вопроса «Что болит?» (потом везём в больницу).
    stash: Option<Box<Call>>,
    /// Городок: машинки и светофоры.
    traffic: Option<Traffic>,
    /// Ремень пристёгнут (в начале выезда в городок — «Пристегнись!»).
    belt: bool,
    /// Что случилось с ремнём: пристегнулся (true) или штраф, и сколько
    /// показываем.
    belt_msg: Option<(bool, f32)>,
}

/// Врач едет по городку: к дому больного или (с больным) в больницу.
struct Call {
    town: Town,
    /// Куда едем — номер здания в `town.houses`.
    target: usize,
    to_hospital: bool,
    /// Сердечко срочности: осталось секунд (кончилось — просто не
    /// успели к сроку, ехать всё равно надо).
    left: f32,
    /// Приехали: сколько прошло.
    arrived: Option<f32>,
    /// Вопрос, который будет на месте.
    pending: Option<Task>,
    girl: bool,
    /// Где стояла скорая (вернуться туда после вопроса).
    car: Vec2,
}

/// Сколько показываем «Клац! Пристегнулся» или «Штраф».
const BELT_MSG: f32 = 2.2;

/// Врач: секунд на дорогу (сердечко) в каждую сторону.
const CALL_TIME: f32 = 25.0;
/// Врач: сколько показываем «Приехали!» перед вопросом.
const CALL_ARRIVE: f32 = 1.5;

impl Call {
    /// Теперь — в больницу.
    fn go_hospital(&mut self) {
        self.target = self.town.houses.iter().position(|h| h.lot() == super::town::Lot::Hospital).unwrap_or(0);
        self.to_hospital = true;
        self.left = CALL_TIME;
        self.arrived = None;
    }

    /// Левый верхний угол и сторона цели, пиксели.
    fn target_rect(&self, ts: f32) -> Rect {
        self.town.houses[self.target].rect(ts)
    }
}

enum Phase {
    Launch,
    Task(Task),
    Planet(Box<Planet>),
    /// Пожарный тушит городок.
    Fire(Box<Town>),
    /// Полицейский ловит воришку.
    Police(Box<Chase>),
    /// Скорая едет по городку.
    Call(Box<Call>),
    Land,
}

/// Задание и ответы.
struct Task {
    question: Question,
    answers: Vec<Answer>,
    /// Сколько прошло после верного ответа.
    solved: Option<f32>,
    /// Чёрная дыра (на месте верного ответа) и откуда в неё затянуло танк.
    hole: Vec2,
    from: Vec2,
    /// На каком пузыре стоит танк (подсветка: «теперь стреляй»).
    over: Option<usize>,
    /// «Проведи танком»: сколько точек маршрута пройдено, след танка и
    /// сколько любуемся готовым рисунком.
    done: usize,
    trail: Vec<Vec2>,
    admire: Option<f32>,
    /// Врач: сначала история (номер, кадр, сколько идёт кадр).
    story: Option<(usize, usize, f32)>,
}

struct Answer {
    view: View,
    correct: bool,
    /// Центр пузыря, пиксели.
    pos: Vec2,
    /// Неверный: сколько прошло, как лопнул.
    popped: Option<f32>,
}

/// Сколько видов планет (для колоды в session.rs).
pub const PLANET_KINDS: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PlanetKind {
    Mercury,
    Venus,
    Earth,
    Mars,
    Jupiter,
    Saturn,
    Uranus,
    Neptune,
}

impl PlanetKind {
    pub const ALL: [PlanetKind; PLANET_KINDS] = [
        PlanetKind::Mercury,
        PlanetKind::Venus,
        PlanetKind::Earth,
        PlanetKind::Mars,
        PlanetKind::Jupiter,
        PlanetKind::Saturn,
        PlanetKind::Uranus,
        PlanetKind::Neptune,
    ];

    /// Газовый гигант (ураганы) или каменистая (кратеры).
    pub fn gas(self) -> bool {
        matches!(self, PlanetKind::Jupiter | PlanetKind::Saturn | PlanetKind::Uranus | PlanetKind::Neptune)
    }

    /// Основной цвет.
    fn color(self) -> Color {
        match self {
            PlanetKind::Mercury => Color::new(0.62, 0.6, 0.58, 1.0),
            PlanetKind::Venus => Color::new(0.93, 0.8, 0.52, 1.0),
            PlanetKind::Earth => Color::new(0.15, 0.4, 0.85, 1.0),
            PlanetKind::Mars => Color::new(0.8, 0.36, 0.2, 1.0),
            PlanetKind::Jupiter => Color::new(0.86, 0.7, 0.52, 1.0),
            PlanetKind::Saturn => Color::new(0.9, 0.8, 0.55, 1.0),
            PlanetKind::Uranus => Color::new(0.6, 0.85, 0.9, 1.0),
            PlanetKind::Neptune => Color::new(0.22, 0.38, 0.88, 1.0),
        }
    }
}

/// Сцена на планете.
struct Planet {
    kind: PlanetKind,
    /// Планета, небо или море.
    place: Place,
    /// Размер поля, пиксели.
    field: Vec2,
    /// Облака, ветер, пузыри, рачки… (только для красоты).
    decor: Vec<Decor>,
    /// Под землёй: путь бура — точки через тайл (длина тоннеля — `TUNNEL`).
    tunnel: Vec<Vec2>,
    /// Под землёй: обвалы — место, сколько прошло.
    crumbs: Vec<(Vec2, f32)>,
    /// Центр и радиус планеты, пиксели (по ней можно ездить).
    c: Vec2,
    r: f32,
    /// Осталось секунд.
    left: f32,
    /// Кратеры: центр, радиус (пиксели).
    craters: Vec<(Vec2, f32)>,
    storms: Vec<Storm>,
    /// Бонусы на планете: вид и левый верхний угол (пиксели).
    bonuses: Vec<(BonusKind, Vec2)>,
    /// Какие одноразовые бонусы уже выпадали (граната, лопата, часы, щит).
    dropped: Vec<BonusKind>,
    /// Монетки (центр): выпадают вместо бонуса, когда бонусов уже не
    /// положено (всё выдано, звёзды и жизни на максимуме).
    coins: Vec<Vec2>,
    /// Инопланетяне.
    aliens: Vec<Alien>,
    /// Пули ребёнка: место, скорость (пиксели).
    shots: Vec<(Vec2, Vec2)>,
    /// Хлопки от попаданий: место, сколько прошло.
    pops: Vec<(Vec2, f32)>,
    /// Узор поверхности (пятна, материки, облака): центр, радиус, цвет.
    spots: Vec<(Vec2, f32, Color)>,
}

/// Инопланетянин: бродит по планете, никому не вредит.
struct Alien {
    pos: Vec2,
    vel: Vec2,
    /// Когда сменить направление, секунд.
    turn: f32,
    /// Для покачивания и цвета.
    seed: f32,
}

/// Ураган на газовой планете: дрейфует (для красоты).
struct Storm {
    pos: Vec2,
    vel: Vec2,
    r: f32,
}

impl Game {
    /// Что сейчас с ракетой (для отладки): none, launch, task, planet, land.
    /// Какая сирена должна звучать: машина экстренной службы едет по
    /// городку (пока задание не сделано). 0 — скорая, 1 — пожарная,
    /// 2 — полиция (как `sound::siren_loop_samples`).
    pub fn siren(&self) -> Option<usize> {
        let trip = self.trip.as_ref()?;
        let moving = trip.tank.pos != trip.tank.prev_pos;
        if !moving || self.paused {
            return None;
        }
        match &trip.phase {
            Phase::Call(c) if c.arrived.is_none() => Some(0),
            Phase::Fire(t) if t.done.is_none() => Some(1),
            Phase::Police(ch) if ch.caught.is_none() => Some(2),
            _ => None,
        }
    }

    pub fn trip_phase(&self) -> &'static str {
        match self.trip.as_ref().map(|t| &t.phase) {
            None => "none",
            Some(Phase::Launch) => "launch",
            Some(Phase::Task(_)) => "task",
            Some(Phase::Planet(_)) => "planet",
            Some(Phase::Fire(_)) => "fire",
            Some(Phase::Police(_)) => "police",
            Some(Phase::Call(_)) => "call",
            Some(Phase::Land) => "land",
        }
    }

    /// Танк игрока `i` сейчас в ракете (на карте его не рисуем).
    pub(crate) fn hidden_in_rocket(&self, i: usize) -> bool {
        self.trip.is_some() && i == self.child
    }

    /// Ребёнок взял ракету: взлёт.
    pub(crate) fn start_trip(&mut self, pi: usize) {
        self.start_trip_as(pi, Job::Rocket);
    }

    /// Ребёнок взял «Скорую»: выезд к больному.
    pub(crate) fn start_doctor(&mut self, pi: usize) {
        self.start_trip_as(pi, Job::Doctor);
    }

    /// Ребёнок взял «Пожарную»: выезд на пожар.
    pub(crate) fn start_fire(&mut self, pi: usize) {
        self.start_trip_as(pi, Job::Fire);
    }

    /// Ребёнок взял «Полицию»: погоня за воришкой.
    pub(crate) fn start_police(&mut self, pi: usize) {
        self.start_trip_as(pi, Job::Police);
    }

    fn start_trip_as(&mut self, pi: usize, job: Job) {
        if self.trip.is_some() {
            return;
        }
        let Some(p) = self.players.get(pi) else { return };
        if !p.tank.alive {
            return;
        }
        let ts = self.tile_size;
        let field = vec2(self.map.width as f32, self.map.height as f32) * ts;
        let home = p.tank.pos + vec2(p.tank.size, p.tank.size) / 2.0;
        let up = [home, random_inside(field), random_outside(field, ts)];
        let down = [random_outside(field, ts), random_inside(field), home];
        let sky = (0..140)
            .map(|_| (vec2(rand::gen_range(0.0, 1.0), rand::gen_range(0.0, 1.0)), rand::gen_range(0.15, 1.0), rand::gen_range(1.0, 2.5)))
            .collect();
        let mut tank = p.tank.clone();
        tank.slide_target = None;
        tank.direction = Direction::Up;
        self.trip = Some(Trip {
            phase: Phase::Launch,
            job,
            t: 0.0,
            up,
            down,
            tank,
            map: open_map(self.map.width, self.map.height),
            sky,
            warp: (0..160).map(|_| new_warp_star(rand::gen_range(0.05, 1.0))).collect(),
            flyby: new_flyby(),
            stash: None,
            traffic: None,
            belt: false,
            belt_msg: None,
        });
        // Ракета — гул взлёта, профессии — своя сирена.
        self.sfx.push(match job {
            Job::Rocket => Sfx::RocketLaunch,
            Job::Doctor => Sfx::SirenAmbulance,
            Job::Fire => Sfx::SirenFire,
            Job::Police => Sfx::SirenPolice,
        });
    }

    /// Разморозка после возвращения: множитель скорости игры (0 → 1).
    pub(crate) fn thaw_tick(&mut self, real_dt: f32) -> f32 {
        if self.thaw <= 0.0 {
            return 1.0;
        }
        self.thaw = (self.thaw - real_dt).max(0.0);
        let total = self.tuning.rocket_thaw_time.max(0.01);
        let u = (1.0 - self.thaw / total).clamp(0.0, 1.0);
        // Плавно: медленно трогается и мягко выходит на обычную скорость.
        u * u * (3.0 - 2.0 * u)
    }

    /// Кадр путешествия (основная игра в это время не обновляется).
    pub(crate) fn trip_update(&mut self, dt: f32) {
        let Some(mut trip) = self.trip.take() else { return };
        trip.t += dt;
        let ts = self.tile_size;
        let field = vec2(self.map.width as f32, self.map.height as f32) * ts;
        // Звёзды летят навстречу (на планете стоят).
        let flying = matches!(trip.phase, Phase::Task(_)) && trip.job == Job::Rocket;
        if flying {
            for s in trip.warp.iter_mut() {
                s.z -= dt * 0.45;
                let p = warp_project(*s, field);
                if s.z < 0.04 || p.x < -20.0 || p.y < -20.0 || p.x > field.x + 20.0 || p.y > field.y + 20.0 {
                    *s = new_warp_star(1.0);
                }
            }
            trip.flyby.0.z -= dt * 0.22;
            if trip.flyby.0.z < 0.12 {
                trip.flyby = new_flyby();
            }
        }
        let child = self.child;
        let (desired, fire, fire_held) = match self.players.get_mut(child) {
            Some(p) => (p.dir_input.update(&p.keys), p.keys.fire_pressed(), p.keys.fire_down()),
            None => (None, false, false),
        };
        // Выстрел родителя (второй игрок): «прочитано» в задании на чтение;
        // в городке — пропуск («как будто справились»), если что-то пошло
        // не так.
        let parent_fire = match self.players.get(1 - child.min(1)) {
            Some(p) if self.players.len() > 1 => p.keys.fire_pressed(),
            _ => false,
        };
        let mut next: Option<Phase> = None;
        let mut to_planet = false;
        let mut call_done = false;
        if let Some((_, t)) = &mut trip.belt_msg {
            *t += dt;
            if *t > BELT_MSG {
                trip.belt_msg = None;
            }
        }
        match &mut trip.phase {
            // История у врача: кадр 3,5 с или выстрел — следующий; потом вопрос.
            Phase::Task(task) if task.story.is_some() => {
                if let Some((_, k, t)) = &mut task.story {
                    *t += dt;
                    if (fire && *t > 0.4) || *t >= story::FRAME {
                        if *k == 0 {
                            *k = 1;
                            *t = 0.0;
                        } else {
                            task.story = None;
                        }
                    }
                }
            }
            // В городке сначала ремень: выстрел — «Клац!» (+1 монетка);
            // поехал не пристегнувшись — штраф (−1 монетка), ремень сам.
            Phase::Fire(_) | Phase::Police(_) | Phase::Call(_) if !trip.belt => {
                if fire {
                    trip.belt = true;
                    trip.belt_msg = Some((true, 0.0));
                    self.sfx.push(Sfx::Buckle);
                    self.wallet_fx.push(wallet::change(wallet::Kind::Coin, 1));
                } else if desired.is_some() {
                    trip.belt = true;
                    trip.belt_msg = Some((false, 0.0));
                    self.sfx.push(Sfx::Caught);
                    self.wallet_fx.push(wallet::change(wallet::Kind::Coin, -1));
                }
            }
            Phase::Launch => {
                if trip.t >= LAUNCH {
                    trip.map = open_map(self.map.width, self.map.height);
                    place_tank_center(&mut trip.tank, field);
                    // Городок (каждый выезд новый): здания — препятствия
                    // для машины (и воришки); на улицах машинки.
                    let town = match trip.job {
                        Job::Fire => Some(Town::new(self.tuning.fire_time)),
                        Job::Police | Job::Doctor => Some(Town::quiet()),
                        Job::Rocket => None,
                    };
                    if let Some(town) = &town {
                        trip.map = self.town_map(&town.layout);
                        trip.traffic = Some(Traffic::new(&town.layout));
                    }
                    match (trip.job, town) {
                        (Job::Doctor, Some(town)) => {
                            // Скорая: к дому больного (вопрос выбран сразу —
                            // мальчик или девочка лежит у дома).
                            let homes: Vec<usize> = (0..town.houses.len()).filter(|&i| town.houses[i].lot() == super::town::Lot::Home).collect();
                            let target = homes[rand::gen_range(0, homes.len())];
                            let mut task = self.new_task(field, Job::Doctor);
                        // Есть история про этот случай — сначала она.
                        if let Question::Doctor { case, .. } = task.question {
                            task.story = story::for_case(case).map(|i| (i, 0, 0.0));
                        }
                            let girl = match task.question {
                                Question::Doctor { case, .. } => doctor::CASES[case].girl,
                                _ => false,
                            };
                            next = Some(Phase::Call(Box::new(Call { town, target, to_hospital: false, left: CALL_TIME, arrived: None, pending: Some(task), girl, car: trip.tank.pos })));
                        }
                        (_, Some(town)) => {
                            if trip.job == Job::Fire {
                                next = Some(Phase::Fire(Box::new(town)));
                            } else {
                                let (w, h) = (self.map.width, self.map.height);
                                let map = &trip.map;
                                let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && map.get_tile(t.x, t.y) == Tile::Empty;
                                let car = ((trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0) / ts).floor().as_ivec2();
                                next = Some(Phase::Police(Box::new(Chase::new(w, h, car, self.tuning.police_time, town, &free))));
                            }
                        }
                        (_, None) => next = Some(Phase::Task(self.new_task(field, trip.job))),
                    }
                }
            }
            Phase::Task(task) => {
                for ans in task.answers.iter_mut() {
                    if let Some(p) = &mut ans.popped {
                        *p += dt;
                    }
                }
                if let Some(s) = &mut task.solved {
                    // Танк затягивает в чёрную дыру — он больше не едет.
                    *s += dt;
                    let pause = if trip.job == Job::Rocket { SOLVED_PAUSE } else { DOCTOR_PAUSE };
                    if *s >= pause {
                        to_planet = true;
                    }
                } else {
                    trip.tank.update(dt, desired, &trip.map, &[], ts);
                    let tc = trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0;
                    let bubble = ts * BUBBLE;
                    task.over = task
                        .answers
                        .iter()
                        .position(|a| a.popped.is_none() && (a.pos - tc).length() < bubble + trip.tank.size * 0.3);
                    // Ответ — только выстрелом, стоя на пузыре.
                    if let (Some(i), true) = (task.over, fire) {
                        let ans = &mut task.answers[i];
                        if ans.correct {
                            task.solved = Some(0.0);
                            task.hole = ans.pos;
                            task.from = tc;
                            self.sfx.push(Sfx::LifeUp);
                            // С первой попытки — золотая медалька.
                            if tries(task) == 1 {
                                self.medal_fx.push((vec2(field.x / 2.0, field.y * 0.55), 0.0));
                            }
                            // Верно — плюс монетка (неверно было минус:
                            // ошибся и исправился — в итоге ноль).
                            self.wallet_fx.push(wallet::change(wallet::Kind::Coin, 1));
                        } else {
                            ans.popped = Some(0.0);
                            self.sfx.push(Sfx::HitArmor);
                            // Неверно — минус монетка: торопиться не стоит,
                            // сначала прочитай вопрос.
                            self.wallet_fx.push(wallet::change(wallet::Kind::Coin, -1));
                        }
                        task.over = None;
                    }
                    // «Проведи танком»: доехал до следующей точки — отрезок
                    // готов; всё — 2 с любуемся рисунком, потом дыра.
                    if let Question::Draw(i) = task.question {
                        if task.trail.last().is_none_or(|p| (*p - tc).length() > ts * 0.3) && task.trail.len() < 2000 {
                            task.trail.push(tc);
                        }
                        let route = geometry::DRAWINGS[i].route(ts);
                        if task.done < route.len() && (route[task.done] - tc).length() < ts * 1.1 {
                            task.done += 1;
                            self.sfx.push(if task.done == route.len() { Sfx::LifeUp } else { Sfx::BonusPickup });
                            if task.done == route.len() {
                                task.admire = Some(0.0);
                                self.medal_fx.push((vec2(field.x / 2.0, field.y * 0.55), 0.0));
                            }
                        }
                        if let Some(a) = &mut task.admire {
                            *a += dt;
                            if *a >= DRAW_ADMIRE {
                                task.solved = Some(0.0);
                                task.hole = route[route.len() - 1];
                                task.from = tc;
                            }
                        }
                    }
                    // Чтение: засчитывает родитель своим выстрелом.
                    if matches!(task.question, Question::Read(_)) && parent_fire {
                        task.solved = Some(0.0);
                        task.hole = field / 2.0;
                        task.from = tc;
                        self.sfx.push(Sfx::LifeUp);
                        self.medal_fx.push((vec2(field.x / 2.0, field.y * 0.55), 0.0));
                    }
                }
            }
            Phase::Planet(pl) => {
                pl.left -= dt;
                worlds::move_decor(&mut pl.decor, field, ts, dt);
                trip.tank.update(dt, desired, &trip.map, &[], ts);
                if pl.place == Place::Underground {
                    // Бур роет тоннель; в TUNNEL тайлах позади земля обваливается.
                    let head = trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0;
                    if pl.tunnel.last().is_none_or(|p| (*p - head).length() >= ts) {
                        pl.tunnel.push(head);
                        if pl.tunnel.len() > TUNNEL {
                            let old = pl.tunnel.remove(0);
                            pl.crumbs.push((old, 0.0));
                        }
                    }
                    for c in pl.crumbs.iter_mut() {
                        c.1 += dt;
                    }
                    pl.crumbs.retain(|c| c.1 < 0.6);
                }
                // Ураганы дрейфуют (просто для красоты — танку не мешают).
                for s in pl.storms.iter_mut() {
                    s.pos += s.vel * dt;
                    let off = s.pos - pl.c;
                    if off.length() > pl.r - s.r * 0.6 {
                        let n = off.normalize_or_zero();
                        s.vel -= 2.0 * s.vel.dot(n) * n;
                        s.pos = pl.c + n * (pl.r - s.r * 0.6);
                    }
                }
                // Выстрел ребёнка (не больше двух пуль сразу).
                if fire && pl.shots.len() < 2 {
                    let d = trip.tank.direction.vector().as_vec2();
                    let c = trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0;
                    pl.shots.push((c + d * trip.tank.size * 0.55, d * ts * 12.0));
                    self.sfx.push(Sfx::Shot);
                }
                for sh in pl.shots.iter_mut() {
                    sh.0 += sh.1 * dt;
                }
                pl.shots.retain(|(p, _)| p.x > -ts && p.y > -ts && p.x < field.x + ts && p.y < field.y + ts);
                // Инопланетяне бродят по планете.
                for a in pl.aliens.iter_mut() {
                    a.turn -= dt;
                    if a.turn <= 0.0 {
                        let ang = rand::gen_range(0.0, std::f32::consts::TAU);
                        a.vel = vec2(ang.cos(), ang.sin()) * ts * rand::gen_range(1.2, 2.6);
                        a.turn = rand::gen_range(0.8, 2.2);
                    }
                    a.pos += a.vel * dt;
                    keep_inside(pl.place, pl.c, pl.r, pl.field, a, ts);
                }
                // Попадания: инопланетянин хлопает, на его месте — бонус
                // (если ещё есть что дать), прилетает новый.
                let hit_r = ts * 1.1;
                let mut hits: Vec<Vec2> = Vec::new();
                pl.shots.retain(|(p, _)| {
                    if let Some(i) = pl.aliens.iter().position(|a| (a.pos - *p).length() < hit_r) {
                        hits.push(pl.aliens[i].pos);
                        pl.aliens.swap_remove(i);
                        false
                    } else {
                        true
                    }
                });
                for at in hits {
                    pl.pops.push((at, 0.0));
                    self.sfx.push(Sfx::EnemyBoom);
                    if let Some(k) = self.planet_drop(pl) {
                        let size = self.tank_size;
                        let p = (at - vec2(size, size) / 2.0).clamp(vec2(0.0, 0.0), field - vec2(size, size));
                        pl.bonuses.push((k, p));
                    } else {
                        // Бонусов больше не положено — монетка с очками.
                        pl.coins.push(at.clamp(vec2(ts, ts), field - vec2(ts, ts)));
                    }
                    let a = new_alien(pl, trip.tank.pos, ts);
                    pl.aliens.push(a);
                }
                for pop in pl.pops.iter_mut() {
                    pop.1 += dt;
                }
                pl.pops.retain(|p| p.1 < 0.6);
                // Бонусы: взял — действует.
                let (tp, tsz) = (trip.tank.pos, trip.tank.size);
                let mut got: Vec<BonusKind> = Vec::new();
                pl.bonuses.retain(|(k, p)| {
                    let hit = tp.x < p.x + tsz && tp.x + tsz > p.x && tp.y < p.y + tsz && tp.y + tsz > p.y;
                    if hit {
                        got.push(*k);
                    }
                    !hit
                });
                for k in got {
                    self.sfx.push(if k == BonusKind::Life { Sfx::LifeUp } else { Sfx::BonusPickup });
                    self.apply_bonus(child, k);
                }
                // Монетки: наехал — очки.
                let tc = tp + vec2(tsz, tsz) / 2.0;
                let mut coins_got: Vec<Vec2> = Vec::new();
                pl.coins.retain(|c| {
                    let hit = (*c - tc).length() < tsz * 0.75;
                    if hit {
                        coins_got.push(*c);
                    }
                    !hit
                });
                for c in coins_got {
                    self.sfx.push(Sfx::BonusPickup);
                    self.award(child, COIN_POINTS, c);
                    // Монетка — в копилку.
                    self.wallet_fx.push(wallet::change(wallet::Kind::Coin, 1));
                }
                if pl.left <= 0.0 {
                    next = Some(Phase::Land);
                }
            }
            Phase::Fire(town) => {
                trip.tank.update(dt, desired, &trip.map, &[], ts);
                let c = trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0;
                let was_full = town.water >= 1.0;
                // Бак: льём, пока есть вода; у гидранта — заправка.
                if town.tank(c, fire_held && town.done.is_none(), dt, ts) {
                    let d = trip.tank.direction.vector().as_vec2();
                    town.spray(c + d * trip.tank.size * 0.6, d, dt, ts);
                }
                if !was_full && town.water >= 1.0 {
                    self.sfx.push(Sfx::BonusPickup);
                }
                let saved = town.houses.iter().filter(|h| h.out.is_some()).count();
                if town.step(dt, ts) {
                    // Новый пожар.
                    self.sfx.push(Sfx::HitSteel);
                }
                if town.houses.iter().filter(|h| h.out.is_some()).count() > saved {
                    self.sfx.push(Sfx::Extinguish);
                }
                town.left -= dt;
                // Родитель выстрелил — как будто всё потушили сами.
                if parent_fire && town.done.is_none() {
                    town.finish();
                }
                // Время вышло — приехала подмога, всё гаснет.
                if town.left <= 0.0 && town.done.is_none() {
                    town.help();
                }
                // Всё потушили (полюбовались) — вопрос.
                if town.done.is_some_and(|d| d > 1.8) {
                    next = Some(Phase::Task(self.new_task(field, Job::Fire)));
                    trip.map = open_map(self.map.width, self.map.height);
                    place_tank_center(&mut trip.tank, field);
                }
            }
            Phase::Call(call) => {
                trip.tank.update(dt, desired, &trip.map, &[], ts);
                let tk = &trip.tank;
                let goal = call.target_rect(ts);
                // Зазор между машиной и зданием (0 — вплотную).
                let gap_x = (goal.x - (tk.pos.x + tk.size)).max(tk.pos.x - (goal.x + goal.w));
                let gap_y = (goal.y - (tk.pos.y + tk.size)).max(tk.pos.y - (goal.y + goal.h));
                match &mut call.arrived {
                    None => {
                        call.left -= dt;
                        // Родитель выстрелил — как будто доехали сами.
                        if gap_x.max(gap_y) <= ts * 0.3 || parent_fire {
                            call.arrived = Some(0.0);
                            self.sfx.push(Sfx::LifeUp);
                            // Успели, пока бьётся сердечко, — очки.
                            if call.left > 0.0 && child < self.players.len() {
                                let at = tk.pos;
                                self.award(child, COIN_POINTS, at);
                            }
                        }
                    }
                    Some(a) => {
                        *a += dt;
                        if *a >= CALL_ARRIVE {
                            call_done = true;
                        }
                    }
                }
            }
            Phase::Police(ch) => {
                trip.tank.update(dt, desired, &trip.map, &[], ts);
                let (w, h) = (self.map.width, self.map.height);
                let map = &trip.map;
                let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && map.get_tile(t.x, t.y) == Tile::Empty;
                let cc = trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0;
                // Родитель выстрелил — как будто поймали всех сами.
                if parent_fire && ch.caught.is_none() {
                    for th in ch.thieves.iter_mut().filter(|t| t.caught.is_none()) {
                        th.caught = Some(0.0);
                    }
                    self.sfx.push(Sfx::Caught);
                }
                if ch.caught.is_none() {
                    let car = (cc / ts).floor().as_ivec2();
                    let speed = self.tuning.thief_speed;
                    for k in 0..ch.thieves.len() {
                        if ch.thieves[k].caught.is_some() {
                            continue;
                        }
                        let want = ch.want(k, w, h, car, &free);
                        ch.thieves[k].m.step(want, speed, dt, false, &free);
                    }
                    // Сетка: одна за раз, летит недалеко.
                    if fire && ch.nets.is_empty() {
                        let d = trip.tank.direction.vector().as_vec2();
                        ch.nets.push((cc + d * trip.tank.size * 0.6, d * ts * 12.0, 0.7));
                        self.sfx.push(Sfx::Shot);
                    }
                    for n in ch.nets.iter_mut() {
                        n.0 += n.1 * dt;
                        n.2 -= dt;
                    }
                    for th in ch.thieves.iter_mut().filter(|t| t.caught.is_none()) {
                        let tp = th.m.pos(ts);
                        let mut hit = (tp - cc).length() < ts * 1.5;
                        for n in ch.nets.iter_mut() {
                            if n.2 > 0.0 && (n.0 - tp).length() < ts * 1.1 {
                                hit = true;
                                n.2 = 0.0;
                            }
                        }
                        if hit {
                            th.caught = Some(0.0);
                            self.sfx.push(Sfx::Caught);
                        }
                    }
                    ch.nets.retain(|n| n.2 > 0.0);
                    for th in ch.thieves.iter_mut() {
                        if let Some(c) = &mut th.caught {
                            *c += dt;
                        }
                    }
                    if ch.thieves.iter().all(|t| t.caught.is_some()) {
                        ch.caught = Some(0.0);
                        ch.nets.clear();
                    }
                } else if let Some(c) = &mut ch.caught {
                    *c += dt;
                }
                ch.left -= dt;
                if ch.caught.is_some_and(|c| c > 1.8) || (ch.caught.is_none() && ch.left <= 0.0) {
                    next = Some(Phase::Task(self.new_task(field, Job::Police)));
                    trip.map = open_map(self.map.width, self.map.height);
                    place_tank_center(&mut trip.tank, field);
                }
            }
            Phase::Land => {
                if trip.t >= LAND {
                    // Дома: игра разгоняется из полной остановки.
                    self.thaw = self.tuning.rocket_thaw_time;
                    return;
                }
            }
        }
        // Городок: светофоры и машинки (машине ребёнка уступают дорогу).
        if matches!(trip.phase, Phase::Fire(_) | Phase::Police(_) | Phase::Call(_)) {
            if let Some(tr) = &mut trip.traffic {
                tr.step(dt, &trip.tank, ts);
            }
        }
        if call_done {
            // Приехали: у дома — «Что болит?» (если больной может сказать,
            // иначе сразу везём в больницу); в больнице — «Что делать?».
            if let Phase::Call(mut call) = std::mem::replace(&mut trip.phase, Phase::Land) {
                let task = call.pending.take().expect("вопрос врача");
                let step0 = matches!(task.question, Question::Doctor { step: 0, .. });
                if !call.to_hospital && !step0 {
                    call.pending = Some(task);
                    call.go_hospital();
                    next = Some(Phase::Call(call));
                } else {
                    call.car = trip.tank.pos;
                    if !call.to_hospital {
                        trip.stash = Some(call);
                    }
                    trip.map = open_map(self.map.width, self.map.height);
                    place_tank_center(&mut trip.tank, field);
                    next = Some(Phase::Task(task));
                }
            }
        }
        if to_planet && matches!(trip.job, Job::Fire | Job::Police) {
            self.doctor_reward();
            next = Some(Phase::Land);
        } else if to_planet && trip.job == Job::Doctor {
            // Врач: после «Где болит?» — «Что делать?»; после него — больной
            // здоров, награда и домой.
            if let Phase::Task(Task { question: Question::Doctor { case, step: 0 }, .. }) = trip.phase {
                let (question, options) = quiz::doctor_step(case, 1);
                let task = self.task_from(question, options, field);
                if let Some(mut call) = trip.stash.take() {
                    // Больного — в скорую, и в больницу.
                    call.pending = Some(task);
                    call.go_hospital();
                    trip.map = self.town_map(&call.town.layout);
                    trip.tank.pos = call.car;
                    trip.tank.prev_pos = call.car;
                    trip.tank.slide_target = None;
                    next = Some(Phase::Call(call));
                } else {
                    next = Some(Phase::Task(task));
                    place_tank_center(&mut trip.tank, field);
                }
            } else {
                self.doctor_reward();
                next = Some(Phase::Land);
            }
        } else if to_planet {
            let planet = self.new_planet(&mut trip, field);
            next = Some(Phase::Planet(Box::new(planet)));
        }
        if let Some(p) = next {
            trip.phase = p;
            trip.t = 0.0;
        }
        self.trip = Some(trip);
    }

    /// Карта городка: всё, кроме улиц и скверов, — сталь.
    fn town_map(&self, layout: &super::town::Layout) -> GameMap {
        let mut m = open_map(self.map.width, self.map.height);
        for c in layout.solid_tiles() {
            m.set_tile(c.x, c.y, Tile::Steel);
        }
        m
    }

    /// Новое задание (математика, английский… или врача) и 4 ответа по углам.
    fn new_task(&mut self, field: Vec2, job: Job) -> Task {
        // Вопросы за одну игру не повторяются.
        // (пока игра запущена — и в новой игре тоже; см. session.rs).
        let math_max = self.tuning.math_max;
        let (question, options) = super::session::with(|s| {
            // Вопросы ракеты кончились — круг замыкается: всё по новой
            // (и у профессий тоже).
            if job == Job::Rocket && quiz::rocket_left(math_max, &s.quiz_seen) == 0 {
                s.quiz_seen.clear();
            }
            let seen = &s.quiz_seen;
            let (q, o) = match job {
                Job::Doctor => quiz::doctor_quiz(seen),
                Job::Fire => quiz::fire_quiz(seen),
                Job::Police => quiz::police_quiz(seen),
                Job::Rocket => quiz::new_quiz(math_max, seen),
            };
            s.quiz_seen.push(quiz::key(&q));
            (q, o)
        });
        self.task_from(question, options, field)
    }

    /// Врач вылечил больного (пожарный ответил): щит, +1 жизнь (пока их меньше
    /// `planet_max_lives`) и очки.
    fn doctor_reward(&mut self) {
        let child = self.child;
        self.apply_bonus(child, BonusKind::Helmet);
        if self.lives < self.tuning.planet_max_lives {
            self.apply_bonus(child, BonusKind::Life);
        }
        self.sfx.push(Sfx::LifeUp);
        if child < self.players.len() {
            let at = self.players[child].tank.pos;
            let points = self.tuning.bonus_points;
            self.award(child, points, at);
        }
    }

    /// Задание с ответами в пузырях по углам.
    fn task_from(&self, question: Question, options: Vec<(View, bool)>, field: Vec2) -> Task {
        let ts = self.tile_size;
        let spots = [vec2(4.5, 11.0), vec2(field.x / ts - 4.5, 11.0), vec2(4.5, 21.0), vec2(field.x / ts - 4.5, 21.0)];
        let answers = options
            .into_iter()
            .zip(spots)
            .map(|((view, correct), s)| Answer { view, correct, pos: s * ts, popped: None })
            .collect();
        Task { question, answers, solved: None, hole: Vec2::ZERO, from: Vec2::ZERO, over: None, done: 0, trail: Vec::new(), admire: None, story: None }
    }

    /// Новая планета: вид, кратеры/ураганы, узор, бонусы.
    fn new_planet(&self, trip: &mut Trip, field: Vec2) -> Planet {
        let ts = self.tile_size;
        // Миры и планеты — по кругу, без повторов подряд.
        let (kind, place) = super::session::with(|s| {
            (PlanetKind::ALL[s.planets.take()], [Place::Space, Place::Sky, Place::Sea, Place::Underground][s.places.take()])
        });
        let c = field / 2.0;
        // Сатурн поменьше — вокруг кольца.
        let r = if kind == PlanetKind::Saturn { field.x * 0.36 } else { field.x * 0.48 };
        let mut craters: Vec<(Vec2, f32)> = Vec::new();
        let mut storms: Vec<Storm> = Vec::new();
        if place != Place::Space {
            // Небо и море: ни кратеров, ни ураганов.
        } else if kind.gas() {
            for _ in 0..4 {
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                let d = rand::gen_range(0.35, 0.75) * r;
                let va = rand::gen_range(0.0, std::f32::consts::TAU);
                storms.push(Storm {
                    pos: c + vec2(a.cos(), a.sin()) * d,
                    vel: vec2(va.cos(), va.sin()) * ts * rand::gen_range(1.2, 2.2),
                    r: ts * rand::gen_range(1.4, 2.0),
                });
            }
        } else {
            let mut tries = 0;
            while craters.len() < 7 && tries < 400 {
                tries += 1;
                let cr = ts * rand::gen_range(1.1, 2.0);
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                let d = rand::gen_range(0.0, r - cr - ts * 0.5);
                let p = c + vec2(a.cos(), a.sin()) * d;
                // Не в центре (там танк) и не друг на друге.
                if (p - c).length() < cr + ts * 2.5 || craters.iter().any(|(q, qr)| (*q - p).length() < cr + qr + ts * 1.2) {
                    continue;
                }
                craters.push((p, cr));
            }
        }
        // Карта для движения: за краем планеты и в кратерах — не проехать.
        let (w, h) = (self.map.width, self.map.height);
        let mut map = open_map(w, h);
        for y in 0..h {
            for x in 0..w {
                let p = (vec2(x as f32, y as f32) + vec2(0.5, 0.5)) * ts;
                let outside = (p - c).length() > r - ts * 0.3;
                // Кратеры — только рисунок: ребёнок торопится, и упираться
                // в них обидно. Не проехать только за край планеты.
                if outside && place == Place::Space {
                    map.set_tile(x, y, Tile::Water);
                }
            }
        }
        trip.map = map;
        place_tank_center(&mut trip.tank, field);
        let spots = surface(kind, c, r, ts);
        // Бонусов со старта нет — только инопланетяне.
        let mut pl = Planet {
            kind,
            place,
            field,
            decor: worlds::make_decor(place, field, ts),
            tunnel: Vec::new(),
            crumbs: Vec::new(),
            c,
            r,
            left: self.tuning.planet_time,
            craters,
            storms,
            bonuses: Vec::new(),
            coins: Vec::new(),
            dropped: Vec::new(),
            aliens: Vec::new(),
            shots: Vec::new(),
            pops: Vec::new(),
            spots,
        };
        let tp = trip.tank.pos;
        for _ in 0..self.tuning.planet_aliens.max(1) {
            let a = new_alien(&pl, tp, ts);
            pl.aliens.push(a);
        }
        pl
    }

    /// Какой бонус выпадет из сбитого инопланетянина (None — нечего дать):
    /// граната, лопата, часы и щит — по одному разу за полёт; звезда — пока
    /// у ребёнка (с учётом лежащих звёзд) не максимум; жизнь — пока жизней
    /// (с лежащими) меньше `planet_max_lives`.
    fn planet_drop(&self, pl: &mut Planet) -> Option<BonusKind> {
        let lying = |k: BonusKind| pl.bonuses.iter().filter(|(b, _)| *b == k).count() as u32;
        let mut can: Vec<BonusKind> = [BonusKind::Grenade, BonusKind::Shovel, BonusKind::Timer, BonusKind::Helmet]
            .into_iter()
            .filter(|k| !pl.dropped.contains(k))
            .collect();
        let rank = self.players.get(self.child).map(|p| p.tank.rank as u32).unwrap_or(MAX_RANK as u32);
        if rank + lying(BonusKind::Star) < MAX_RANK as u32 {
            can.push(BonusKind::Star);
            can.push(BonusKind::Star);
        }
        if self.lives + lying(BonusKind::Life) < self.tuning.planet_max_lives {
            can.push(BonusKind::Life);
        }
        if can.is_empty() {
            return None;
        }
        let k = can[rand::gen_range(0, can.len())];
        if !matches!(k, BonusKind::Star | BonusKind::Life) {
            pl.dropped.push(k);
        }
        Some(k)
    }

    /// Нарисовать сцену космоса или планеты вместо карты. true — нарисовали
    /// (основную карту и панель тогда не рисуем).
    pub(crate) fn draw_trip_scene(&self) -> bool {
        let Some(trip) = &self.trip else { return false };
        let ts = self.tile_size;
        let field = vec2(self.map.width as f32, self.map.height as f32) * ts;
        let drawn = match &trip.phase {
            Phase::Task(task) if task.story.is_some() => {
                if let Some((i, k, t)) = task.story {
                    story::draw(i, k, t, field, ts);
                }
                true
            }
            Phase::Fire(town) => {
                let now = get_time() as f32;
                let cam = super::hud::game_camera(ts, self.map.width, self.map.height);
                worlds::clip_to_field(&cam, field);
                fire::draw_town(town, field, ts, now);
                let tank = &trip.tank;
                let c = tank.pos + vec2(tank.size, tank.size) / 2.0;
                if let Some(tr) = &trip.traffic {
                    tr.draw(ts);
                }
                fire::draw_firetruck(c, tank.size * 1.1, dir_angle(tank.direction), now);
                fire::draw_hint_arrow(town, c, ts, now);
                if town.done.is_none() {
                    fire::draw_water(town, c, ts, now);
                }
                worlds::unclip();
                let k = (town.left / self.tuning.fire_time.max(0.01)).clamp(0.0, 1.0);
                draw_rectangle(ts, ts * 0.2, (field.x - 2.0 * ts) * k, ts * 0.3, Color::new(1.0, 0.6, 0.2, 0.9));
                true
            }
            Phase::Call(call) => {
                let now = get_time() as f32;
                let cam = super::hud::game_camera(ts, self.map.width, self.map.height);
                worlds::clip_to_field(&cam, field);
                fire::draw_town(&call.town, field, ts, now);
                if let Some(tr) = &trip.traffic {
                    tr.draw(ts);
                }
                // Куда ехать: мигающая рамка; у дома — больной.
                let g = call.target_rect(ts);
                let pulse = 0.5 + 0.5 * (now * 5.0).sin();
                let col = if call.to_hospital { Color::new(0.3, 1.0, 0.4, 0.5 + 0.4 * pulse) } else { Color::new(1.0, 0.9, 0.2, 0.5 + 0.4 * pulse) };
                draw_rectangle_lines(g.x - ts * 0.35, g.y - ts * 0.35, g.w + ts * 0.7, g.h + ts * 0.7, ts * (0.15 + 0.1 * pulse), col);
                if !call.to_hospital && call.arrived.is_none() {
                    // Больной лежит на коврике, над ним мигает красный крест.
                    let m = g.center() + vec2(0.0, ts * 0.35);
                    draw_rectangle(m.x - ts * 1.2, m.y - ts * 0.55, ts * 2.4, ts * 1.1, Color::new(0.95, 0.95, 1.0, 0.95));
                    doctor::draw_kid(m, ts * 2.2, call.girl, -1, std::f32::consts::FRAC_PI_2, false, Color::new(0.95, 0.5, 0.2, 1.0), Color::new(0.98, 0.8, 0.65, 1.0));
                    let q = g.center() - vec2(0.0, ts * (0.9 + 0.15 * pulse));
                    let red = Color::new(0.95, 0.15, 0.15, 1.0);
                    draw_circle(q.x, q.y, ts * 0.55, WHITE);
                    draw_rectangle(q.x - ts * 0.12, q.y - ts * 0.38, ts * 0.24, ts * 0.76, red);
                    draw_rectangle(q.x - ts * 0.38, q.y - ts * 0.12, ts * 0.76, ts * 0.24, red);
                }
                let tank = &trip.tank;
                let c = tank.pos + vec2(tank.size, tank.size) / 2.0;
                doctor::draw_ambulance(c, tank.size * 1.1, dir_angle(tank.direction), now);
                if call.arrived.is_none() {
                    fire::draw_arrow(c, g.center(), ts, now);
                }
                worlds::unclip();
                draw_call_hud(call, field, ts, now);
                true
            }
            Phase::Police(ch) => {
                let now = get_time() as f32;
                let cam = super::hud::game_camera(ts, self.map.width, self.map.height);
                worlds::clip_to_field(&cam, field);
                fire::draw_town(&ch.town, field, ts, now);
                if let Some(tr) = &trip.traffic {
                    tr.draw(ts);
                }
                let tank = &trip.tank;
                let c = tank.pos + vec2(tank.size, tank.size) / 2.0;
                for (k, th) in ch.thieves.iter().enumerate() {
                    if ch.hidden(k, c, ts) {
                        police::draw_bush(th.m.pos(ts), ts, now + k as f32);
                    } else {
                        police::draw_thief(th.m.pos(ts), ts * 2.6, now, th.caught.is_some());
                    }
                }
                for n in &ch.nets {
                    police::draw_net(n.0, ts);
                }
                police::draw_police_car(c, tank.size * 1.1, dir_angle(tank.direction), now);
                worlds::unclip();
                police::draw_minimap(ch, c, field, ts, now);
                if ch.caught.is_some() {
                    police::banner(if ch.thieves.len() > 1 { "Поймал обоих!" } else { "Поймал!" }, field, ts, Color::new(0.5, 0.8, 1.0, 1.0));
                } else {
                    let k = (ch.left / ch.time.max(0.01)).clamp(0.0, 1.0);
                    draw_rectangle(ts, ts * 0.4, (field.x - 2.0 * ts) * k, ts * 0.35, Color::new(0.4, 0.6, 1.0, 0.9));
                }
                true
            }
            Phase::Task(task) if trip.job != Job::Rocket => {
                // Больница (врач) или пожарная часть: вопрос, ответы, машина
                // (верный ответ светится зелёным).
                match trip.job {
                    Job::Fire => fire::draw_station(field, ts),
                    Job::Police => police::draw_station(field, ts),
                    _ => doctor::draw_hospital(field, ts),
                }
                draw_task(task, trip.t, field, ts, self.hint, true);
                let tank = &trip.tank;
                let c = tank.pos + vec2(tank.size, tank.size) / 2.0;
                let angle = dir_angle(tank.direction);
                match trip.job {
                    Job::Fire => fire::draw_firetruck(c, tank.size * 1.1, angle, get_time() as f32),
                    Job::Police => police::draw_police_car(c, tank.size * 1.1, angle, get_time() as f32),
                    _ => doctor::draw_ambulance(c, tank.size * 1.1, angle, get_time() as f32),
                }
                if let Some(s) = task.solved {
                    draw_grade(task, s, field, ts);
                }
                true
            }
            Phase::Task(task) => {
                draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.02, 0.02, 0.08, 1.0));
                // Планета вдали растёт и уходит в сторону — пролетаем мимо.
                let (fp, fr, fc) = trip.flyby;
                if fp.z < 1.6 {
                    let c = warp_project(fp, field);
                    let rr = fr / fp.z * field.x * 0.15;
                    let a = ((1.6 - fp.z) / 0.4).min(1.0);
                    draw_circle(c.x, c.y, rr, Color::new(fc.r, fc.g, fc.b, a));
                    draw_circle(c.x - rr * 0.3, c.y - rr * 0.3, rr * 0.6, Color::new(1.0, 1.0, 1.0, 0.12 * a));
                }
                // Звёзды летят навстречу: из глубины к краям, ближе — крупнее.
                for st in &trip.warp {
                    let p = warp_project(*st, field);
                    let tail = warp_project(vec3(st.x, st.y, st.z + 0.06), field);
                    let b = (1.2 - st.z).clamp(0.0, 1.0);
                    let sz = (1.0 / st.z).clamp(0.8, 4.0);
                    draw_line(tail.x, tail.y, p.x, p.y, sz * 0.8, Color::new(0.8, 0.88, 1.0, 0.5 * b));
                    draw_circle(p.x, p.y, sz * 0.6, Color::new(1.0, 1.0, 1.0, b));
                }
                draw_task(task, trip.t, field, ts, self.hint, false);
                if let Question::Draw(i) = task.question {
                    geometry::draw_drawing(i, task.done, &task.trail, task.admire.is_some(), field, ts, trip.t);
                }
                match task.solved {
                    None => trip.tank.draw(),
                    Some(s) => {
                        draw_black_hole(task, &trip.tank, s, field, ts);
                        if s < SUCK {
                            draw_grade(task, s, field, ts);
                        }
                    }
                }
                true
            }
            Phase::Planet(pl) => {
                let now = get_time() as f32;
                let cam = super::hud::game_camera(ts, self.map.width, self.map.height);
                worlds::clip_to_field(&cam, field);
                match pl.place {
                    Place::Space => {
                        draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.01, 0.01, 0.04, 1.0));
                        for (p, sp, sz) in &trip.sky {
                            let q = *p * field;
                            draw_circle(q.x, q.y, sz * 0.6, Color::new(1.0, 1.0, 1.0, 0.3 + sp * 0.5));
                        }
                        draw_planet(pl, ts);
                    }
                    Place::Sky => worlds::draw_sky(&pl.decor, field, ts, now),
                    Place::Sea => worlds::draw_sea(&pl.decor, field, ts, now),
                    Place::Underground => {
                        let t = &trip.tank;
                        let head = t.pos + vec2(t.size, t.size) / 2.0;
                        worlds::draw_underground(&pl.decor, &pl.tunnel, head, t.size * 1.05, field, ts, now);
                    }
                }
                for c in &pl.coins {
                    draw_coin(*c, ts * 1.8, now);
                }
                for (k, p) in &pl.bonuses {
                    let s = self.tank_size;
                    let blink = 0.75 + 0.25 * (get_time() as f32 * 6.0).sin();
                    draw_rectangle(p.x, p.y, s, s, Color::new(0.05, 0.05, 0.1, 0.85));
                    let ac = k.accent_color();
                    draw_rectangle_lines(p.x + 1.0, p.y + 1.0, s - 2.0, s - 2.0, s * 0.05, Color::new(ac.r, ac.g, ac.b, blink));
                    draw_bonus_icon(*k, p.x + s * 0.12, p.y + s * 0.12, s * 0.76);
                }
                let tank = &trip.tank;
                let tc = tank.pos + vec2(tank.size, tank.size) / 2.0;
                let body = player_color(tank.player_slot as usize);
                for a in &pl.aliens {
                    let left = a.vel.x < 0.0;
                    match pl.place {
                        Place::Space => draw_alien(a, ts, now),
                        Place::Sky => worlds::draw_bird(a.pos, ts * 2.0, a.seed, now, left),
                        Place::Sea => worlds::draw_fish(a.pos, ts * 2.0, a.seed, now, left),
                        Place::Underground => worlds::draw_mole(a.pos, ts * 2.0, a.seed, now, left),
                    }
                }
                match pl.place {
                    Place::Space => tank.draw(),
                    Place::Sky => worlds::draw_plane(tc, tank.size * 1.15, tank.direction, body, now),
                    Place::Sea => worlds::draw_sub(tc, tank.size * 1.1, tank.direction, body, now),
                    Place::Underground => {
                        let moving = (tank.pos - tank.prev_pos).length_squared() > 0.0001;
                        worlds::draw_drill(tc, tank.size * 1.05, tank.direction, body, now, moving);
                    }
                }
                worlds::draw_crumbs(&pl.crumbs, ts);
                for (p, _) in &pl.shots {
                    draw_circle(p.x, p.y, ts * 0.16, Color::new(1.0, 1.0, 0.6, 1.0));
                }
                // Хлопок: зелёные искры, белые пёрышки или пузыри.
                let pop = match pl.place {
                    Place::Space => Color::new(0.6, 1.0, 0.4, 1.0),
                    Place::Sky => Color::new(1.0, 1.0, 1.0, 1.0),
                    Place::Sea => Color::new(0.7, 0.9, 1.0, 1.0),
                    Place::Underground => Color::new(0.5, 0.33, 0.2, 1.0),
                };
                for (p, t) in &pl.pops {
                    let k = t / 0.6;
                    for j in 0..8 {
                        let ang = j as f32 / 8.0 * std::f32::consts::TAU;
                        let q = *p + vec2(ang.cos(), ang.sin()) * ts * 1.5 * k;
                        let c = Color::new(pop.r, pop.g, pop.b, 1.0 - k);
                        if pl.place == Place::Sea {
                            draw_circle_lines(q.x, q.y, ts * 0.25 * (0.5 + k), 2.0, c);
                        } else {
                            draw_circle(q.x, q.y, ts * 0.18 * (1.0 - k), c);
                        }
                    }
                }
                for s in &pl.storms {
                    draw_storm(s, now);
                }
                worlds::unclip();
                // Сколько времени осталось — полоска сверху (без цифр).
                let k = (pl.left / self.tuning.planet_time.max(0.01)).clamp(0.0, 1.0);
                let col = if k > 0.3 { Color::new(0.4, 0.9, 1.0, 0.9) } else { Color::new(1.0, 0.4, 0.3, 0.9) };
                draw_rectangle(ts, ts * 0.4, (field.x - 2.0 * ts) * k, ts * 0.35, col);
                true
            }
            Phase::Launch | Phase::Land => false,
        };
        if matches!(trip.phase, Phase::Fire(_) | Phase::Police(_) | Phase::Call(_)) {
            draw_belt(trip, field, ts, get_time() as f32);
        }
        drawn
    }

    /// Взлёт и посадка: поверх основной карты — затемнение и ракета.
    pub(crate) fn draw_trip_overlay(&self) {
        let Some(trip) = &self.trip else { return };
        let field = vec2(self.map.width as f32, self.map.height as f32) * self.tile_size;
        let (dark, path, u) = match trip.phase {
            Phase::Launch => {
                let u = (trip.t / LAUNCH).clamp(0.0, 1.0);
                // Сначала карта темнеет, ракета разгоняется.
                ((trip.t / 0.8).min(1.0) * DARK, trip.up, u * u)
            }
            Phase::Land => {
                let u = (trip.t / LAND).clamp(0.0, 1.0);
                ((1.0 - u) * DARK, trip.down, 1.0 - (1.0 - u) * (1.0 - u))
            }
            _ => return,
        };
        draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.0, 0.0, 0.03, dark));
        let p = bezier(path, u);
        let ahead = bezier(path, (u + 0.02).min(1.0)) - bezier(path, (u - 0.02).max(0.0));
        let angle = ahead.y.atan2(ahead.x) + std::f32::consts::FRAC_PI_2;
        match trip.job {
            Job::Doctor => doctor::draw_ambulance(p, self.tank_size * 1.3, angle, trip.t),
            Job::Fire => fire::draw_firetruck(p, self.tank_size * 1.3, angle, trip.t),
            Job::Police => police::draw_police_car(p, self.tank_size * 1.3, angle, trip.t),
            Job::Rocket => draw_rocket(p, self.tank_size * 1.4, angle, player_color(self.child), trip.t),
        }
    }
}

/// Очки за монетку на планете.
const COIN_POINTS: u32 = 100;

/// Золотая монетка со звездой, крутится (`d` — диаметр).
fn draw_coin(c: Vec2, d: f32, t: f32) {
    let w = (t * 4.0 + c.x * 0.01).cos().abs().max(0.15);
    let r = d / 2.0;
    draw_ellipse(c.x, c.y, r * w, r, 0.0, Color::new(0.8, 0.55, 0.05, 1.0));
    draw_ellipse(c.x, c.y, r * w * 0.82, r * 0.82, 0.0, Color::new(1.0, 0.82, 0.2, 1.0));
    if w > 0.4 {
        let k = r * 0.45;
        for i in 0..5 {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 / 5.0 * std::f32::consts::TAU;
            let tip = c + vec2(a.cos() * w, a.sin()) * k;
            let l = c + vec2((a - 0.63).cos() * w, (a - 0.63).sin()) * k * 0.4;
            let rr = c + vec2((a + 0.63).cos() * w, (a + 0.63).sin()) * k * 0.4;
            draw_triangle(tip, l, rr, Color::new(0.85, 0.6, 0.1, 1.0));
        }
    }
    draw_circle(c.x - r * 0.3 * w, c.y - r * 0.35, r * 0.12, Color::new(1.0, 1.0, 0.85, 0.8));
}

/// Поворот машины по направлению (0 — носом вверх).
fn dir_angle(d: Direction) -> f32 {
    match d {
        Direction::Up => 0.0,
        Direction::Right => std::f32::consts::FRAC_PI_2,
        Direction::Down => std::f32::consts::PI,
        Direction::Left => -std::f32::consts::FRAC_PI_2,
    }
}

/// Карта без препятствий (штаб, который `with_layout` ставит всегда, убираем).
fn open_map(w: i32, h: i32) -> GameMap {
    let mut m = GameMap::with_layout(w, h, Some(&vec![Tile::Empty; (w * h) as usize]));
    for y in 0..h {
        for x in 0..w {
            m.set_tile(x, y, Tile::Empty);
        }
    }
    m.base_origin = None;
    m
}

/// Танк — в центр поля, носом вверх.
fn place_tank_center(tank: &mut Tank, field: Vec2) {
    tank.pos = field / 2.0 - vec2(tank.size, tank.size) / 2.0;
    tank.prev_pos = tank.pos;
    tank.slide_target = None;
    tank.direction = Direction::Up;
}

fn random_inside(field: Vec2) -> Vec2 {
    vec2(rand::gen_range(0.2, 0.8) * field.x, rand::gen_range(0.15, 0.6) * field.y)
}

/// Точка за краем поля: сверху, слева или справа.
fn random_outside(field: Vec2, ts: f32) -> Vec2 {
    match rand::gen_range(0, 3) {
        0 => vec2(rand::gen_range(0.1, 0.9) * field.x, -ts * 4.0),
        1 => vec2(-ts * 4.0, rand::gen_range(0.1, 0.6) * field.y),
        _ => vec2(field.x + ts * 4.0, rand::gen_range(0.1, 0.6) * field.y),
    }
}

fn bezier(p: [Vec2; 3], u: f32) -> Vec2 {
    let a = p[0].lerp(p[1], u);
    let b = p[1].lerp(p[2], u);
    a.lerp(b, u)
}

/// Звезда полёта: случайное направление, даль `z`.
fn new_warp_star(z: f32) -> Vec3 {
    vec3(rand::gen_range(-1.0, 1.0), rand::gen_range(-1.0, 1.0), z)
}

/// Перспектива: из центра поля, чем ближе (меньше z), тем дальше от центра.
fn warp_project(p: Vec3, field: Vec2) -> Vec2 {
    field / 2.0 + vec2(p.x, p.y) / p.z.max(0.01) * field.x * 0.15
}

/// Планета, мимо которой пролетаем: сбоку от курса, далеко впереди.
fn new_flyby() -> (Vec3, f32, Color) {
    let colors = [
        Color::new(0.8, 0.4, 0.3, 1.0),
        Color::new(0.4, 0.6, 0.9, 1.0),
        Color::new(0.85, 0.75, 0.5, 1.0),
        Color::new(0.5, 0.8, 0.6, 1.0),
    ];
    let side = if rand::gen_range(0, 2) == 0 { -1.0 } else { 1.0 };
    let pos = vec3(side * rand::gen_range(0.5, 0.9), rand::gen_range(-0.6, 0.6), rand::gen_range(1.8, 3.0));
    (pos, rand::gen_range(0.12, 0.25), colors[rand::gen_range(0, colors.len())])
}

/// Чёрная дыра на месте верного ответа: растёт, вокруг крутится светящийся
/// диск, танк по спирали уменьшается и исчезает в ней, потом всё темнеет.
/// С какой попытки ответили (1 — с первой): лопнувшие неверные + 1.
/// Ремень безопасности: пока не пристегнулся — «Пристегни ремень!» с
/// картинкой (ремень и пряжка мигают); потом — «Клац! Молодец» или
/// «Штраф: не пристегнулся».
fn draw_belt(trip: &Trip, field: Vec2, ts: f32, t: f32) {
    let text = |m: &str, y: f32, fs: f32, col: Color| {
        let d = crate::ui_text::measure_text_nice(m, None, fs as u16, 1.0);
        crate::ui_text::draw_text_nice(m, field.x / 2.0 - d.width / 2.0, y, fs, col);
    };
    if !trip.belt {
        draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.0, 0.0, 0.0, 0.55));
        // Сиденье и ремень через грудь, пряжка мигает.
        let c = vec2(field.x / 2.0, field.y * 0.42);
        draw_rectangle(c.x - ts * 3.0, c.y - ts * 4.0, ts * 6.0, ts * 8.0, Color::new(0.35, 0.35, 0.4, 1.0));
        draw_circle(c.x, c.y - ts * 2.6, ts * 1.2, Color::new(0.98, 0.8, 0.65, 1.0));
        draw_rectangle(c.x - ts * 1.8, c.y - ts * 1.3, ts * 3.6, ts * 4.0, Color::new(0.35, 0.55, 0.95, 1.0));
        let blink = (t * 3.0).fract() < 0.6;
        let belt = if blink { Color::new(1.0, 0.85, 0.2, 1.0) } else { Color::new(0.2, 0.2, 0.2, 1.0) };
        draw_line(c.x - ts * 2.6, c.y - ts * 2.0, c.x + ts * 2.0, c.y + ts * 2.6, ts * 0.5, belt);
        draw_rectangle(c.x + ts * 1.6, c.y + ts * 2.2, ts * 1.0, ts * 0.8, Color::new(0.7, 0.7, 0.75, 1.0));
        text("Пристегни ремень!", field.y * 0.76, ts * 1.6, YELLOW);
        text("Нажми выстрел", field.y * 0.84, ts * 1.1, WHITE);
        return;
    }
    if let Some((good, s)) = trip.belt_msg {
        let a = (1.0 - (s - BELT_MSG + 0.4).max(0.0) / 0.4).clamp(0.0, 1.0);
        let (m, col) = if good { ("Клац! Пристегнулся — молодец!", Color::new(0.5, 1.0, 0.55, a)) } else { ("Штраф: не пристегнулся!", Color::new(1.0, 0.5, 0.45, a)) };
        let fs = ts * 1.2;
        let d = crate::ui_text::measure_text_nice(m, None, fs as u16, 1.0);
        draw_rectangle(field.x / 2.0 - d.width / 2.0 - ts * 0.5, field.y * 0.5 - ts * 1.4, d.width + ts, ts * 2.0, Color::new(0.0, 0.0, 0.0, 0.6 * a));
        text(m, field.y * 0.5, fs, col);
    }
}

/// Сердечко срочности и куда едем — сверху; «Приехали!» на месте.
fn draw_call_hud(call: &Call, field: Vec2, ts: f32, t: f32) {
    let k = (call.left / CALL_TIME).clamp(0.0, 1.0);
    let text = if call.to_hospital { "Везём в больницу!" } else { "Едем к больному!" };
    let d = crate::ui_text::measure_text_nice(text, None, 40, 1.0);
    let w = d.width + ts * 3.2;
    // Сверху; если цель в верхнем ряду — снизу, чтобы её не закрывать.
    let top = call.target_rect(ts).y > ts * 4.0;
    let (x0, y0) = (field.x / 2.0 - w / 2.0, if top { ts * 0.15 } else { field.y - ts * 1.85 });
    draw_rectangle(x0, y0, w, ts * 1.7, Color::new(0.0, 0.0, 0.0, 0.55));
    // Сердечко: меньше и чаще бьётся, когда время на исходе; кончилось —
    // серое.
    let beat = 1.0 + 0.15 * (t * (5.0 + 9.0 * (1.0 - k))).sin().max(0.0);
    let size = ts * (0.35 + 0.35 * k) * beat;
    let hc = vec2(x0 + ts * 1.3, y0 + ts * 0.85);
    let col = if call.left > 0.0 { Color::new(0.95, 0.15, 0.25, 1.0) } else { Color::new(0.55, 0.55, 0.6, 1.0) };
    draw_circle(hc.x - size * 0.5, hc.y - size * 0.25, size * 0.55, col);
    draw_circle(hc.x + size * 0.5, hc.y - size * 0.25, size * 0.55, col);
    draw_triangle(hc + vec2(-size * 1.02, -size * 0.05), hc + vec2(size * 1.02, -size * 0.05), hc + vec2(0.0, size * 1.1), col);
    crate::ui_text::draw_text_nice(text, x0 + ts * 2.6, y0 + ts * 0.85 + d.height / 2.0 - ts * 0.1, 40.0, WHITE);
    if call.arrived.is_some() {
        let msg = if call.to_hospital { "В больнице!" } else if call.left > 0.0 { "Успели!" } else { "Приехали!" };
        police::banner(msg, field, ts, Color::new(0.5, 1.0, 0.6, 1.0));
    }
}

fn tries(task: &Task) -> usize {
    task.answers.iter().filter(|a| !a.correct && a.popped.is_some()).count() + 1
}

/// Похвала по попытке: с первой — «Молодец!», со второй — «Хорошо!», с
/// третьей — «Можешь лучше!», дальше — «В следующий раз получится с
/// первого раза!».
fn draw_grade(task: &Task, s: f32, field: Vec2, ts: f32) {
    let (msg, col) = match tries(task) {
        1 => ("Молодец!", Color::new(0.4, 1.0, 0.5, 1.0)),
        2 => ("Хорошо!", Color::new(0.6, 0.9, 1.0, 1.0)),
        3 => ("Можешь лучше!", Color::new(1.0, 0.85, 0.3, 1.0)),
        _ => ("В следующий раз получится с первого раза!", Color::new(1.0, 0.75, 0.4, 1.0)),
    };
    let a = (s / 0.4).min(1.0);
    let room = field.x - ts * 2.0;
    // Длинная — в две строки.
    let w = |t: &str, f: f32| crate::ui_text::measure_text_nice(t, None, f as u16, 1.0).width;
    let lines: Vec<&str> = if w(msg, 90.0) > room && msg.contains(' ') {
        let spaces: Vec<usize> = msg.char_indices().filter(|(_, c)| *c == ' ').map(|(i, _)| i).collect();
        let cut = *spaces.iter().min_by(|x, y| w(&msg[..**x], 80.0).max(w(&msg[**x + 1..], 80.0)).total_cmp(&w(&msg[..**y], 80.0).max(w(&msg[**y + 1..], 80.0)))).unwrap_or(&spaces[0]);
        vec![&msg[..cut], &msg[cut + 1..]]
    } else {
        vec![msg]
    };
    let widest = lines.iter().map(|l| w(l, 90.0)).fold(0.0, f32::max);
    let fs = 90.0 * (room / widest).min(1.0);
    let n = lines.len() as f32;
    let y0 = field.y * 0.62 - (n - 1.0) * fs * 0.55;
    let bw = widest * fs / 90.0;
    draw_rectangle(field.x / 2.0 - bw / 2.0 - ts * 0.5, y0 - fs * 0.85, bw + ts, fs * (n * 1.1) + ts * 0.3, Color::new(0.0, 0.0, 0.0, 0.45 * a));
    for (i, l) in lines.iter().enumerate() {
        let lw = w(l, fs);
        crate::ui_text::draw_text_nice(l, field.x / 2.0 - lw / 2.0, y0 + i as f32 * fs * 1.1, fs, Color::new(col.r, col.g, col.b, a));
    }
}

/// Медалька: 0.8 с крутится над полем, потом за 1 с летит на рамку.
const MEDAL_SHOW: f32 = 0.8;
const MEDAL_FLY: f32 = 1.0;

impl Game {
    /// Медальки в полёте; долетела — +1 на рамке.
    pub(crate) fn medal_step(&mut self, dt: f32) {
        let mut landed = 0;
        for m in self.medal_fx.iter_mut() {
            m.1 += dt;
            if m.1 >= MEDAL_SHOW + MEDAL_FLY {
                landed += 1;
            }
        }
        self.medal_fx.retain(|m| m.1 < MEDAL_SHOW + MEDAL_FLY);
        for _ in 0..landed {
            self.wallet_fx.push(wallet::change(wallet::Kind::Medal, 1));
            self.sfx.push(Sfx::BonusPickup);
        }
        // Примеры копилки — по одному.
        if let Some(c) = self.wallet_fx.first_mut() {
            c.t += dt;
            if c.t >= wallet::SHOW {
                self.wallet_fx.remove(0);
            }
        }
    }

    /// Копилка на рамке и текущий пример над полем.
    pub(crate) fn draw_wallet(&self) {
        let ts = self.tile_size;
        wallet::draw(ts, self.wallet_fx.first());
        if let Some(c) = self.wallet_fx.first() {
            let field = vec2(self.map.width as f32, self.map.height as f32) * ts;
            wallet::draw_example(c, field, ts);
        }
    }

    pub(crate) fn draw_medal_fx(&self) {
        let ts = self.tile_size;
        let to = wallet::spot(wallet::Kind::Medal, ts);
        for (from, t) in &self.medal_fx {
            let (p, s) = if *t < MEDAL_SHOW {
                let k = (*t / 0.3).min(1.0);
                (*from, ts * 4.0 * k)
            } else {
                let u = ((t - MEDAL_SHOW) / MEDAL_FLY).min(1.0);
                let e = u * u * (3.0 - 2.0 * u);
                let arc = vec2(0.0, -ts * 6.0 * (u * (1.0 - u)) * 4.0);
                (from.lerp(to, e) + arc, ts * (4.0 - 2.7 * e))
            };
            // Блеск вокруг.
            for k in 0..8 {
                let a = k as f32 / 8.0 * std::f32::consts::TAU + t * 3.0;
                let q = p + Vec2::from_angle(a) * s * 0.75;
                draw_circle(q.x, q.y, s * 0.05, Color::new(1.0, 1.0, 0.6, 0.8));
            }
            super::hud::draw_medal(p, s);
        }
    }
}

fn draw_black_hole(task: &Task, tank: &Tank, s: f32, field: Vec2, ts: f32) {
    let appear = (s / 0.5).min(1.0);
    // Дыра сползает к середине.
    let h = task.hole.lerp(field / 2.0, (s / SUCK).min(1.0));
    // Сначала небольшая, после того как танк затянуло — растёт, пока не
    // закроет всё окно игры (с рамкой).
    let cover = field.length() * 1.2;
    let g = ((s - SUCK) / (FILL - SUCK)).clamp(0.0, 1.0);
    let r = ts * 2.2 * appear + (cover - ts * 2.2) * g * g;
    // Светящийся диск — кольца из точек, крутятся быстрее к центру.
    for ring in 0..5 {
        let rr = r * (1.3 + ring as f32 * 0.25);
        let n = 36;
        for j in 0..n {
            let a = j as f32 / n as f32 * std::f32::consts::TAU + s * (6.0 - ring as f32);
            let p = h + vec2(a.cos(), a.sin() * 0.45) * rr;
            let col = if ring % 2 == 0 { Color::new(1.0, 0.6, 0.2, 0.7) } else { Color::new(0.8, 0.4, 1.0, 0.6) };
            draw_circle(p.x, p.y, ts * 0.12 * (1.0 + ring as f32 * 0.2) * (1.0 + g * 3.0), col);
        }
    }
    draw_circle(h.x, h.y, r * 1.12, Color::new(1.0, 0.75, 0.4, 0.5));
    draw_circle(h.x, h.y, r, BLACK);
    // Спагеттификация: танк по спирали летит в дыру, вытягиваясь вдоль
    // направления на неё и становясь всё тоньше; за ним — «макаронины».
    let u = (s / SUCK).min(1.0);
    if u < 1.0 {
        let off = task.from - h;
        let a0 = off.y.atan2(off.x);
        let pos_at = |u: f32| {
            let d = off.length().max(ts * 2.5) * (1.0 - u).powf(1.4);
            let a = a0 + u * 6.0;
            h + vec2(a.cos(), a.sin()) * d
        };
        let c = pos_at(u);
        // Нити из танка: по его следу к дыре.
        let body = player_color(tank.player_slot as usize);
        for (k, col) in [(-0.25f32, Color::new(0.2, 0.2, 0.2, 0.9)), (0.0, body), (0.25, Color::new(0.2, 0.2, 0.2, 0.9))] {
            let n = 24;
            let mut prev = c;
            for i in 1..=n {
                let v = (u + (1.0 - u) * i as f32 / n as f32).min(1.0);
                let p = pos_at(v);
                let dir = (p - prev).normalize_or_zero();
                let side = vec2(-dir.y, dir.x) * k * tank.size * (1.0 - v) * 0.5;
                let w = tank.size * 0.12 * (1.0 - v) * (1.0 - u * 0.5);
                draw_line(prev.x + side.x, prev.y + side.y, p.x + side.x, p.y + side.y, w.max(0.5), col);
                prev = p;
            }
        }
        let to_hole = (h - c).normalize_or(vec2(1.0, 0.0));
        let stretch = 1.0 + u * 3.0;
        let thin = (1.0 - u * 0.85).max(0.1);
        draw_stretched_tank(tank, c, tank.size * stretch, tank.size * thin, to_hole.y.atan2(to_hole.x), field, ts);
    }
    // В самом конце — полная темнота (и сразу планета).
    let dark = ((s - FILL) / (SOLVED_PAUSE - FILL)).clamp(0.0, 1.0);
    if dark > 0.0 {
        draw_rectangle(-field.x, -field.y, field.x * 3.0, field.y * 3.0, Color::new(0.0, 0.0, 0.0, dark));
    }
}

/// Нарисовать танк вытянутым: длина `len` вдоль угла `angle`, толщина
/// `width`. Танк рисуется в маленькую текстуру, а она — растянутой.
fn draw_stretched_tank(tank: &Tank, c: Vec2, len: f32, width: f32, angle: f32, field: Vec2, ts: f32) {
    let px = 64.0;
    let rt = render_target(px as u32, px as u32);
    rt.texture.set_filter(FilterMode::Nearest);
    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, px, px));
    cam.render_target = Some(rt.clone());
    set_camera(&cam);
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    let mut t = tank.clone();
    t.pos = vec2(0.0, 0.0);
    t.size = px;
    t.invulnerable = false;
    t.draw();
    // Обратно в камеру игры.
    let (w, h) = ((field.x / ts).round() as i32, (field.y / ts).round() as i32);
    set_camera(&super::hud::game_camera(ts, w, h));
    draw_texture_ex(
        &rt.texture,
        c.x - len / 2.0,
        c.y - width / 2.0,
        WHITE,
        DrawTextureParams { dest_size: Some(vec2(len, width)), rotation: angle, ..Default::default() },
    );
}

/// Новый инопланетянин: в случайном месте планеты, не рядом с танком.
fn new_alien(pl: &Planet, tank: Vec2, ts: f32) -> Alien {
    let tc = tank + vec2(ts, ts);
    let mut pos = pl.c;
    let (lo, hi) = area(pl.place, pl.field, ts);
    for _ in 0..50 {
        pos = if pl.place == Place::Space {
            let ang = rand::gen_range(0.0, std::f32::consts::TAU);
            let d = rand::gen_range(0.2, 1.0) * (pl.r - ts * 1.5);
            pl.c + vec2(ang.cos(), ang.sin()) * d
        } else {
            vec2(rand::gen_range(lo.x, hi.x), rand::gen_range(lo.y, hi.y))
        };
        if (pos - tc).length() > ts * 4.0 {
            break;
        }
    }
    Alien { pos, vel: Vec2::ZERO, turn: 0.0, seed: rand::gen_range(0.0, 100.0) }
}

/// Где летают птички и плавают рыбки: не у самого края, птички — над
/// кронами, рыбки — над песком.
fn area(place: Place, field: Vec2, ts: f32) -> (Vec2, Vec2) {
    let bottom = match place {
        Place::Sky => ts * 3.0,
        Place::Sea => ts * 2.5,
        Place::Space | Place::Underground => ts * 1.2,
    };
    // Кроты — под травой.
    let top = if place == Place::Underground { ts * 3.2 } else { ts * 1.6 };
    (vec2(ts * 1.2, top), vec2(field.x - ts * 1.2, field.y - bottom))
}

/// Обитатель не уходит с планеты (с поля) — отскакивает от края.
fn keep_inside(place: Place, c: Vec2, r: f32, field: Vec2, a: &mut Alien, ts: f32) {
    if place == Place::Space {
        let off = a.pos - c;
        if off.length() > r - ts * 1.2 {
            let n = off.normalize_or_zero();
            a.vel -= 2.0 * a.vel.dot(n).max(0.0) * n;
            a.pos = c + n * (r - ts * 1.2);
        }
        return;
    }
    let (lo, hi) = area(place, field, ts);
    if (a.pos.x < lo.x && a.vel.x < 0.0) || (a.pos.x > hi.x && a.vel.x > 0.0) {
        a.vel.x = -a.vel.x;
    }
    if (a.pos.y < lo.y && a.vel.y < 0.0) || (a.pos.y > hi.y && a.vel.y > 0.0) {
        a.vel.y = -a.vel.y;
    }
    a.pos = a.pos.clamp(lo, hi);
}

/// Инопланетянин: зелёный (или сиреневый) малыш с антеннами и большими
/// глазами, подпрыгивает.
fn draw_alien(a: &Alien, ts: f32, t: f32) {
    let s = ts * 2.0;
    let bob = (t * 6.0 + a.seed).sin().abs() * s * 0.08;
    let c = a.pos - vec2(0.0, bob);
    let body = if a.seed % 2.0 < 1.0 { Color::new(0.45, 0.9, 0.35, 1.0) } else { Color::new(0.75, 0.5, 1.0, 1.0) };
    // Тень.
    draw_ellipse(a.pos.x, a.pos.y + s * 0.4, s * 0.28, s * 0.07, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
    // Антенны.
    for k in [-1.0f32, 1.0] {
        let tip = c + vec2(k * s * 0.2, -s * 0.45);
        draw_line(c.x + k * s * 0.08, c.y - s * 0.2, tip.x, tip.y, s * 0.03, body);
        draw_circle(tip.x, tip.y, s * 0.06, Color::new(1.0, 0.9, 0.3, 1.0));
    }
    // Ножки и тело.
    for k in [-1.0f32, 1.0] {
        draw_line(c.x + k * s * 0.1, c.y + s * 0.15, c.x + k * s * 0.16, c.y + s * 0.38, s * 0.06, body);
    }
    draw_ellipse(c.x, c.y, s * 0.26, s * 0.3, 0.0, body);
    // Большие глаза.
    for k in [-1.0f32, 1.0] {
        let e = c + vec2(k * s * 0.1, -s * 0.05);
        draw_circle(e.x, e.y, s * 0.09, WHITE);
        draw_circle(e.x + s * 0.02, e.y + s * 0.01, s * 0.05, BLACK);
    }
    draw_line(c.x - s * 0.06, c.y + s * 0.13, c.x + s * 0.06, c.y + s * 0.13, s * 0.025, Color::new(0.1, 0.3, 0.1, 1.0));
}


/// Узор поверхности: пятна, материки, облака — для каждой планеты свой.
fn surface(kind: PlanetKind, c: Vec2, r: f32, ts: f32) -> Vec<(Vec2, f32, Color)> {
    let mut v = Vec::new();
    let blob = |n: usize, rmin: f32, rmax: f32, col: Color, v: &mut Vec<(Vec2, f32, Color)>| {
        for _ in 0..n {
            let rr = ts * rand::gen_range(rmin, rmax);
            let a = rand::gen_range(0.0, std::f32::consts::TAU);
            let d = rand::gen_range(0.0, (r - rr).max(0.0));
            v.push((c + vec2(a.cos(), a.sin()) * d, rr, col));
        }
    };
    match kind {
        PlanetKind::Mercury => blob(18, 0.6, 2.2, Color::new(0.5, 0.48, 0.46, 0.6), &mut v),
        PlanetKind::Venus => blob(14, 1.5, 3.5, Color::new(1.0, 0.92, 0.7, 0.35), &mut v),
        PlanetKind::Mars => blob(12, 1.0, 3.0, Color::new(0.6, 0.25, 0.15, 0.5), &mut v),
        PlanetKind::Earth => {
            // Материки — кучки зелёных и коричневых кругов, сверху облака.
            for _ in 0..4 {
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                let d = rand::gen_range(0.0, r * 0.6);
                let center = c + vec2(a.cos(), a.sin()) * d;
                for _ in 0..7 {
                    let rr = ts * rand::gen_range(1.0, 2.4);
                    let off = vec2(rand::gen_range(-2.5, 2.5), rand::gen_range(-2.5, 2.5)) * ts;
                    let col = if rand::gen_range(0, 4) == 0 { Color::new(0.55, 0.45, 0.25, 1.0) } else { Color::new(0.2, 0.6, 0.25, 1.0) };
                    v.push((center + off, rr, col));
                }
            }
            blob(8, 0.8, 1.8, Color::new(1.0, 1.0, 1.0, 0.45), &mut v);
        }
        PlanetKind::Jupiter | PlanetKind::Saturn | PlanetKind::Uranus | PlanetKind::Neptune => {}
    }
    // Пятна не должны вылезать за край.
    v.retain(|(p, rr, _)| (*p - c).length() + rr <= r);
    v
}

/// Горизонтальная полоса внутри круга (для полос газовых гигантов).
fn band(c: Vec2, r: f32, y0: f32, y1: f32, col: Color) {
    let steps = ((y1 - y0) / 2.0).ceil().max(1.0) as i32;
    let h = (y1 - y0) / steps as f32;
    for i in 0..steps {
        let y = y0 + i as f32 * h;
        let mid = y + h / 2.0 - c.y;
        if mid.abs() >= r {
            continue;
        }
        let half = (r * r - mid * mid).sqrt();
        draw_rectangle(c.x - half, y, half * 2.0, h + 0.5, col);
    }
}

/// Эллипс (кольцо Сатурна) — только ближняя (нижняя) или дальняя половина.
fn ring_half(c: Vec2, rx: f32, ry: f32, width: f32, col: Color, front: bool) {
    let n = 64;
    for i in 0..n {
        let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
        let (p0, p1) = (c + vec2(a0.cos() * rx, a0.sin() * ry), c + vec2(a1.cos() * rx, a1.sin() * ry));
        let is_front = (p0.y + p1.y) / 2.0 > c.y;
        if is_front == front {
            draw_line(p0.x, p0.y, p1.x, p1.y, width, col);
        }
    }
}

fn draw_planet(pl: &Planet, ts: f32) {
    let (c, r) = (pl.c, pl.r);
    let base = pl.kind.color();
    // Сияние атмосферы.
    for i in 0..4 {
        let k = i as f32;
        draw_circle(c.x, c.y, r + ts * (0.25 + k * 0.2), Color::new(base.r, base.g, base.b, 0.06));
    }
    if pl.kind == PlanetKind::Saturn {
        for (k, a) in [(1.25, 0.55), (1.45, 0.45), (1.62, 0.35)] {
            ring_half(c, r * k * 1.25, r * k * 0.32, ts * 0.45, Color::new(0.85, 0.75, 0.55, a), false);
        }
    }
    draw_circle(c.x, c.y, r, base);
    match pl.kind {
        PlanetKind::Jupiter => {
            let cols = [Color::new(0.75, 0.5, 0.32, 1.0), Color::new(0.95, 0.88, 0.75, 1.0)];
            let n = 12;
            for i in 0..n {
                let y0 = c.y - r + 2.0 * r * i as f32 / n as f32;
                band(c, r, y0, y0 + 2.0 * r / n as f32, cols[i % 2]);
            }
            // Большое красное пятно.
            draw_ellipse(c.x + r * 0.3, c.y + r * 0.3, r * 0.2, r * 0.11, 0.0, Color::new(0.8, 0.35, 0.25, 1.0));
        }
        PlanetKind::Saturn => {
            let cols = [Color::new(0.85, 0.74, 0.5, 1.0), Color::new(0.95, 0.87, 0.65, 1.0)];
            let n = 10;
            for i in 0..n {
                let y0 = c.y - r + 2.0 * r * i as f32 / n as f32;
                band(c, r, y0, y0 + 2.0 * r / n as f32, cols[i % 2]);
            }
        }
        PlanetKind::Uranus => {
            band(c, r, c.y - r * 0.2, c.y + r * 0.2, Color::new(0.68, 0.9, 0.93, 1.0));
        }
        PlanetKind::Neptune => {
            let cols = [Color::new(0.2, 0.34, 0.8, 1.0), Color::new(0.28, 0.45, 0.92, 1.0)];
            let n = 8;
            for i in 0..n {
                let y0 = c.y - r + 2.0 * r * i as f32 / n as f32;
                band(c, r, y0, y0 + 2.0 * r / n as f32, cols[i % 2]);
            }
            draw_ellipse(c.x - r * 0.3, c.y - r * 0.2, r * 0.16, r * 0.09, 0.0, Color::new(0.1, 0.18, 0.5, 1.0));
        }
        PlanetKind::Mars => {
            // Полярная шапка.
            band(c, r, c.y - r, c.y - r * 0.82, Color::new(0.95, 0.95, 0.95, 1.0));
        }
        PlanetKind::Earth => {
            band(c, r, c.y - r, c.y - r * 0.86, WHITE);
            band(c, r, c.y + r * 0.88, c.y + r, WHITE);
        }
        PlanetKind::Mercury | PlanetKind::Venus => {}
    }
    for (p, rr, col) in &pl.spots {
        draw_circle(p.x, p.y, *rr, *col);
    }
    // Кратеры: светлый край, тёмная чаша, блик.
    for (p, cr) in &pl.craters {
        let d = Color::new(base.r * 0.45, base.g * 0.45, base.b * 0.45, 1.0);
        let l = Color::new((base.r * 1.25).min(1.0), (base.g * 1.25).min(1.0), (base.b * 1.25).min(1.0), 1.0);
        draw_circle(p.x, p.y, *cr, l);
        draw_circle(p.x + cr * 0.06, p.y + cr * 0.06, cr * 0.82, d);
        draw_circle(p.x + cr * 0.2, p.y + cr * 0.2, cr * 0.45, Color::new(d.r * 0.8, d.g * 0.8, d.b * 0.8, 1.0));
    }
    // Свет солнца слева сверху, тень справа снизу.
    for i in 0..6 {
        let k = i as f32 / 6.0;
        draw_circle(c.x - r * 0.25 * k, c.y - r * 0.25 * k, r * (1.0 - k * 0.8), Color::new(1.0, 1.0, 1.0, 0.025));
    }
    // Край темнее середины — планета выглядит шаром.
    for i in 0..8 {
        let w = ts * 0.2;
        let rr = r - w * (i as f32 + 0.5);
        draw_circle_lines(c.x, c.y, rr, w, Color::new(0.0, 0.0, 0.05, 0.05 * (8 - i) as f32 / 8.0));
    }
    if pl.kind == PlanetKind::Saturn {
        for (k, a) in [(1.25, 0.75), (1.45, 0.6), (1.62, 0.45)] {
            ring_half(c, r * k * 1.25, r * k * 0.32, ts * 0.45, Color::new(0.85, 0.75, 0.55, a), true);
        }
    }
}

/// Ураган: вращающаяся спираль из облачков.
fn draw_storm(s: &Storm, t: f32) {
    draw_circle(s.pos.x, s.pos.y, s.r, Color::new(1.0, 1.0, 1.0, 0.12));
    for arm in 0..3 {
        for i in 0..14 {
            let k = i as f32 / 14.0;
            let a = t * 4.0 + arm as f32 * std::f32::consts::TAU / 3.0 + k * 4.0;
            let p = s.pos + vec2(a.cos(), a.sin()) * s.r * k;
            draw_circle(p.x, p.y, s.r * (0.08 + 0.1 * k), Color::new(1.0, 1.0, 1.0, 0.55 * (1.0 - k * 0.6)));
        }
    }
    draw_circle(s.pos.x, s.pos.y, s.r * 0.12, Color::new(0.9, 0.95, 1.0, 0.9));
}

/// Задание сверху и пузыри-ответы.
fn draw_task(task: &Task, t: f32, field: Vec2, ts: f32, hint: bool, doctor: bool) {
    quiz::draw_question(&task.question, task.solved.is_some(), hint, field, ts, t);
    let r = ts * BUBBLE;
    for ans in &task.answers {
        let (scale, alpha, col) = match (ans.popped, task.solved) {
            (Some(p), _) => {
                let k = (p / 0.4).min(1.0);
                (1.0 + k * 0.4, 1.0 - k, Color::new(0.9, 0.2, 0.2, 1.0))
            }
            // Верный стал чёрной дырой (у врача — светится зелёным),
            // остальные тают.
            (None, Some(_)) if ans.correct && doctor => (1.0, 1.0, Color::new(0.15, 0.6, 0.25, 1.0)),
            (None, Some(_)) if ans.correct => (1.0, 0.0, WHITE),
            (None, Some(s)) => (1.0, 1.0 - (s / 0.4).min(1.0), quiz::bubble_color(&ans.view)),
            _ => (1.0 + 0.04 * (t * 3.0 + ans.pos.x).sin(), 1.0, quiz::bubble_color(&ans.view)),
        };
        if alpha <= 0.0 {
            continue;
        }
        let rr = r * scale;
        // Танк на пузыре — пузырь светится ярче: «теперь стреляй».
        let i = task.answers.iter().position(|a| std::ptr::eq(a, ans));
        if i.is_some() && i == task.over {
            let pulse = 0.5 + 0.5 * (t * 8.0).sin();
            draw_circle(ans.pos.x, ans.pos.y, rr + ts * (0.35 + 0.15 * pulse), Color::new(1.0, 1.0, 0.6, 0.55));
        }
        draw_circle(ans.pos.x, ans.pos.y, rr + ts * 0.15, Color::new(0.6, 0.8, 1.0, 0.35 * alpha));
        draw_circle(ans.pos.x, ans.pos.y, rr, Color::new(col.r, col.g, col.b, 0.9 * alpha));
        draw_circle(ans.pos.x - rr * 0.55, ans.pos.y - rr * 0.5, rr * 0.16, Color::new(1.0, 1.0, 1.0, 0.25 * alpha));
        quiz::draw_view(&ans.view, ans.pos, rr, alpha, ts, t);
    }
}

/// Ракета: `c` — центр, `len` — длина, `angle` — поворот (0 — носом вверх).
pub fn draw_rocket(c: Vec2, len: f32, angle: f32, window: Color, t: f32) {
    let (s, co) = angle.sin_cos();
    let p = |x: f32, y: f32| c + vec2(x * co - y * s, x * s + y * co) * len;
    let body = Color::new(0.93, 0.93, 0.96, 1.0);
    let red = Color::new(0.9, 0.2, 0.2, 1.0);
    // Пламя.
    let fl = 0.25 + 0.08 * (t * 40.0).sin().abs();
    draw_triangle(p(-0.12, 0.3), p(0.12, 0.3), p(0.0, 0.3 + fl), ORANGE);
    draw_triangle(p(-0.07, 0.3), p(0.07, 0.3), p(0.0, 0.3 + fl * 0.6), YELLOW);
    // Крылья.
    draw_triangle(p(-0.13, 0.05), p(-0.13, 0.3), p(-0.3, 0.34), red);
    draw_triangle(p(0.13, 0.05), p(0.13, 0.3), p(0.3, 0.34), red);
    // Корпус.
    draw_triangle(p(-0.14, -0.25), p(0.14, -0.25), p(0.14, 0.3), body);
    draw_triangle(p(-0.14, -0.25), p(0.14, 0.3), p(-0.14, 0.3), body);
    // Нос.
    draw_triangle(p(-0.14, -0.25), p(0.14, -0.25), p(0.0, -0.5), red);
    // Иллюминатор — цвета танка ребёнка.
    let w = p(0.0, -0.08);
    draw_circle(w.x, w.y, len * 0.09, Color::new(0.3, 0.35, 0.45, 1.0));
    draw_circle(w.x, w.y, len * 0.065, window);
}
