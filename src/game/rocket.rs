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
//!    ответа-пузыря; ещё чтение (засчитывает родитель своей кнопкой «1»),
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

mod draw;
mod planet;
use planet::*;
pub use draw::draw_rocket;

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
        // Кнопка родителя («1»): «прочитано» в задании на чтение; в городке
        // — пропуск («как будто справились»), если что-то пошло не так.
        let parent_fire = self.parent_pressed();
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
            // поехал не пристегнувшись — штраф (десятая часть копилки),
            // ремень сам.
            Phase::Fire(_) | Phase::Police(_) | Phase::Call(_) if !trip.belt => {
                if fire {
                    trip.belt = true;
                    trip.belt_msg = Some((true, 0.0));
                    self.sfx.push(Sfx::Buckle);
                    self.wallet_fx.push(wallet::change(1));
                } else if desired.is_some() {
                    trip.belt = true;
                    trip.belt_msg = Some((false, 0.0));
                    self.sfx.push(Sfx::Caught);
                    self.wallet_fx.push(wallet::fine());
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
                            // Верно — плюс монетка.
                            self.wallet_fx.push(wallet::change(1));
                        } else {
                            ans.popped = Some(0.0);
                            self.sfx.push(Sfx::HitArmor);
                            // Неверно — штраф (десятая часть копилки):
                            // торопиться не стоит, сначала прочитай вопрос.
                            self.wallet_fx.push(wallet::fine());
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
                                self.wallet_fx.push(wallet::change(1));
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
                    // Чтение и слоги: засчитывает родитель своей кнопкой.
                    if matches!(task.question, Question::Read(_) | Question::Syllable { .. }) && parent_fire {
                        task.solved = Some(0.0);
                        task.hole = field / 2.0;
                        task.from = tc;
                        self.sfx.push(Sfx::LifeUp);
                        self.wallet_fx.push(wallet::change(1));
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
                    self.wallet_fx.push(wallet::change(1));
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
                let missed = town.missed;
                if town.step(dt, ts) {
                    // Новый пожар.
                    self.sfx.push(Sfx::HitSteel);
                }
                if town.houses.iter().filter(|h| h.out.is_some()).count() > saved {
                    self.sfx.push(Sfx::Extinguish);
                }
                town.left -= dt;
                // Родитель нажал свою кнопку — как будто всё потушили сами.
                if parent_fire && town.done.is_none() {
                    town.finish();
                }
                // Время вышло — приехала подмога, всё гаснет.
                if town.left <= 0.0 && town.done.is_none() {
                    town.help();
                }
                // Домик сгорел или его потушила подмога — штраф за каждый.
                if town.missed > missed {
                    self.sfx.push(Sfx::HitArmor);
                    for _ in missed..town.missed {
                        self.wallet_fx.push(wallet::fine());
                    }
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
                        // Родитель нажал свою кнопку — как будто доехали сами.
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
                // Родитель нажал свою кнопку — как будто поймали всех сами.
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
        } else if let (true, Phase::Task(Task { question: q @ Question::Letter { .. }, .. })) = (to_planet, &trip.phase) {
            // Ракета: после «Выбери гласную / согласную» — слог с этой
            // буквой (не повторяется, пока есть новые).
            let q = *q;
            let syl = super::session::with(|s| {
                let syl = quiz::syllable_after(&q, &s.quiz_seen).expect("слог после буквы");
                s.quiz_seen.push(quiz::key(&syl));
                syl
            });
            next = Some(Phase::Task(self.task_from(syl, Vec::new(), field)));
            place_tank_center(&mut trip.tank, field);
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

}

/// Очки за монетку на планете.
const COIN_POINTS: u32 = 100;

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
