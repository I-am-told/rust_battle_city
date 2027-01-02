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
//!    ответа-пузыря; ещё чтение (засчитывает родитель своей кнопкой Ctrl+«1»),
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
use super::disaster::{self, Disaster};
use super::doctor;
use super::geometry;
use super::fire::{self, Town};
use super::police::{self, Chase};
use super::story;
use super::traffic::Traffic;
use super::wallet;
use super::state::{player_color, Game};

mod draw;
mod phases;
mod planet;
mod wheel;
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
    /// «Беда»: все три профессии по очереди (disaster.rs).
    Disaster,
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
    /// «Беда»: какая (выбирается при выезде).
    disaster: Option<Disaster>,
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

    /// Полоска «Едем к больному!» сверху; если цель в верхнем ряду —
    /// снизу, чтобы её не закрывать.
    fn hud_on_top(&self, ts: f32) -> bool {
        self.target_rect(ts).y > ts * 4.0
    }
}

enum Phase {
    /// «Спасатели»: колесо выбирает профессию (rocket/wheel.rs).
    Wheel(Box<wheel::JobWheel>),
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

/// Общее для кадра поездки: время, размеры, ввод ребёнка и родителя — и
/// что шаг фазы решил дальше (следующая фаза, на планету, скорая доехала).
struct Step {
    dt: f32,
    ts: f32,
    field: Vec2,
    child: usize,
    desired: Option<Direction>,
    fire: bool,
    fire_held: bool,
    parent_fire: bool,
    next: Option<Phase>,
    to_planet: bool,
    call_done: bool,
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
            Some(Phase::Wheel(_)) => "wheel",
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

    /// Ребёнок взял «Спасателей»: сначала колесо выбирает профессию
    /// (пожарный, врач, полиция или «Беда» — все три по очереди).
    pub(crate) fn start_rescue(&mut self, pi: usize) {
        if self.trip.is_some() {
            return;
        }
        self.start_trip_as(pi, Job::Fire);
        if let Some(trip) = self.trip.as_mut() {
            trip.phase = Phase::Wheel(Box::new(wheel::JobWheel::new()));
            // Сирена — когда колесо выберет (гул сейчас не нужен).
            self.sfx.pop();
        }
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
            disaster: None,
        });
        // Ракета — гул взлёта, профессии — своя сирена.
        self.sfx.push(match job {
            Job::Rocket => Sfx::RocketLaunch,
            Job::Doctor => Sfx::SirenAmbulance,
            Job::Fire | Job::Disaster => Sfx::SirenFire,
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
        // Кнопка родителя (Ctrl+«1», держать): «прочитано» в задании на чтение; в городке
        // — пропуск («как будто справились»), если что-то пошло не так.
        let parent_fire = self.parent_pressed();
        if let Some((_, t)) = &mut trip.belt_msg {
            *t += dt;
            if *t > BELT_MSG {
                trip.belt_msg = None;
            }
        }
        // Фазу вынимаем, чтобы её шаг мог менять и её, и остальную поездку.
        let mut st = Step { dt, ts, field, child, desired, fire, fire_held, parent_fire, next: None, to_planet: false, call_done: false };
        let mut phase = std::mem::replace(&mut trip.phase, Phase::Land);
        match &mut phase {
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
            Phase::Wheel(w) => {
                let want = wheel::next_job(self.tuning.math_max);
                let (stopped, go) = w.tick(dt, fire, want);
                if stopped.is_some() {
                    super::session::with(|s| s.jobs.take());
                    self.sfx.push(Sfx::LifeUp);
                }
                if let Some(j) = go {
                    trip.job = j;
                    self.sfx.push(match j {
                        Job::Doctor => Sfx::SirenAmbulance,
                        Job::Police => Sfx::SirenPolice,
                        _ => Sfx::SirenFire,
                    });
                    st.next = Some(Phase::Launch);
                }
            }
            Phase::Launch => {
                self.launch_step(&mut trip, &mut st);
            }
            Phase::Task(task) => {
                self.task_step(&mut trip, task, &mut st);
            }
            Phase::Planet(pl) => {
                self.planet_step(&mut trip, pl, &mut st);
            }
            Phase::Fire(town) => {
                self.fire_step(&mut trip, town, &mut st);
            }
            Phase::Call(call) => {
                self.call_step(&mut trip, call, &mut st);
            }
            Phase::Police(ch) => {
                self.police_step(&mut trip, ch, &mut st);
            }
            Phase::Land => {
                if trip.t >= LAND {
                    // Дома: игра разгоняется из полной остановки.
                    self.thaw = self.tuning.rocket_thaw_time;
                    return;
                }
            }
        }
        trip.phase = phase;
        let Step { mut next, to_planet, call_done, .. } = st;
        // Городок: светофоры и машинки (машине ребёнка уступают дорогу).
        if matches!(trip.phase, Phase::Fire(_) | Phase::Police(_) | Phase::Call(_)) {
            if let Some(tr) = &mut trip.traffic {
                tr.step(dt, &trip.tank, ts);
            }
        }
        if call_done && trip.job == Job::Disaster {
            // «Беда»: у дома — забрали пострадавшего, везём в больницу; в
            // больнице — монетка, и теперь ты полицейский.
            if let Phase::Call(mut call) = std::mem::replace(&mut trip.phase, Phase::Land) {
                if !call.to_hospital {
                    call.go_hospital();
                    next = Some(Phase::Call(call));
                } else {
                    self.wallet_fx.push(wallet::change(1));
                    let near = disaster::fire_center(&call.town);
                    let (w, h) = (self.map.width, self.map.height);
                    let map = &trip.map;
                    let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && map.get_tile(t.x, t.y) == Tile::Empty;
                    let car = ((trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0) / ts).floor().as_ivec2();
                    let time = self.tuning.police_time;
                    let ch = match trip.disaster.map(|d| d.police()) {
                        Some(disaster::PoliceJob::Lost) => Chase::new(w, h, car, time, call.town, &free, police::Crime::Lost),
                        Some(disaster::PoliceJob::Controller) => {
                            // Ураган выключил светофор: машинки стоят у
                            // перекрёстка, остальные светофоры горят.
                            let ch = Chase::new(w, h, car, time, call.town, &free, police::Crime::Controller);
                            if ch.ctrl.is_some() {
                                trip.traffic = Some(Traffic::lights_only(&ch.town.layout));
                            }
                            ch
                        }
                        Some(disaster::PoliceJob::Roof) => match police::Lost::place_roof(w, h, car, &call.town, &free) {
                            Some(l) => {
                                let mut ch = Chase::with_thieves(w, h, car, time * 2.0, 0, call.town, &free);
                                ch.left = time * 2.0;
                                ch.time = time * 2.0;
                                ch.crime = police::Crime::Lost;
                                ch.lost = Some(l);
                                ch
                            }
                            None => Chase::new(w, h, car, time, call.town, &free, police::Crime::Lost),
                        },
                        _ => Chase::cones_at(w, h, car, time, call.town, &free, near),
                    };
                    next = Some(Phase::Police(Box::new(ch)));
                }
            }
        } else if call_done {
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
        if to_planet && matches!(trip.job, Job::Fire | Job::Police | Job::Disaster) {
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
            } else if matches!(trip.phase, Phase::Task(Task { question: Question::Doctor { .. }, .. }))
                && super::session::with(|s| !s.quiz_seen.iter().any(|k| k == "amb112"))
            {
                // Раз за круг вопросов — ещё «Какой номер у скорой?» (112).
                super::session::with(|s| s.quiz_seen.push(quiz::key(&Question::Ambulance112)));
                let (question, options) = quiz::ambulance_quiz();
                next = Some(Phase::Task(self.task_from(question, options, field)));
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
        self.new_task_with(field, job, None)
    }

    /// То же, но `forced` — свой вопрос сюжета (вида пожара у пожарного,
    /// сюжета у полицейского).
    fn new_task_with(&mut self, field: Vec2, job: Job, forced: Option<usize>) -> Task {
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
                Job::Fire | Job::Disaster => quiz::fire_quiz(seen, forced),
                Job::Police => quiz::police_quiz(seen, forced),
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
