//! Профессия «Полицейский» (бонус «Полиция», лёгкий режим): танк ребёнка
//! становится полицейской машиной. В городке убегает воришка (бегает по
//! клеткам, как мышка в салках, но медленнее машины). Догнать и коснуться
//! или выстрелить сеткой — поймал. Воришка хитрый: пока машина далеко,
//! бежит прятаться в сквер (там видно только
//! шевелящийся куст), подъехала близко — выбегает. Иногда воришек двое.
//! Мини-карта в углу показывает, где машина и где воришки. Потом вопрос полицейского (читает
//! родитель), верно — награда и домой.
//!
//! Сюжеты (`Crime`, по очереди): воришка (выше), ограбили ювелирный
//! (police/jewelry.rs: грабитель выбегает, когда подъедешь), незнакомец у
//! детского сада (police/kindergarten.rs). После каждого — свой вопрос
//! (если он у сюжета свой).
//!
//! Сама поездка — в rocket.rs.

use std::collections::VecDeque;
use macroquad::prelude::*;
use crate::entities::direction::Direction;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::doctor::{caption, draw_kid};
use super::fire::{self, Icon};
use super::runner_show::Mover;
use super::town::{self, Ground, Lot};

mod cones;
mod controller;
mod dog;
mod findsign;
mod jewelry;
mod kindergarten;
mod lost;
mod roof;
mod shopbag;
pub mod signs;
mod speeder;
mod stolen;
pub use cones::*;
pub use controller::*;
pub use dog::*;
pub use findsign::*;
pub use jewelry::*;
pub use signs::draw_road_sign;
pub use kindergarten::*;
pub use lost::*;
pub use roof::*;
pub use shopbag::*;
pub use speeder::*;
pub use stolen::*;

/// Сюжет полицейского (по очереди, см. session.rs).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Crime {
    /// Воришка убегает и прячется (иногда двое).
    Thief,
    /// Ограбили ювелирный — грабитель выбегает, когда подъедешь.
    Jewelry,
    /// У детского сада незнакомец зовёт малыша.
    Kindergarten,
    /// Найти в городке знак, который назвали (police/findsign.rs).
    FindSign,
    /// Малыш потерялся в сквере — отвезти к маме (police/lost.rs).
    Lost,
    /// Угнали машину — догнать (police/stolen.rs).
    StolenCar,
    /// Сломался светофор — регулировщик (police/controller.rs).
    Controller,
    /// Машина едет слишком быстро — догнать (police/speeder.rs).
    Speeder,
    /// Собачка у рельсов — отвезти хозяйке (police/dog.rs).
    Dog,
    /// Воришка из магазина с сумкой, роняет вещи (police/shopbag.rs).
    ShopThief,
}

impl Crime {
    pub const ALL: [Crime; 10] = [Crime::Thief, Crime::Jewelry, Crime::Kindergarten, Crime::FindSign, Crime::Lost, Crime::StolenCar, Crime::Controller, Crime::Speeder, Crime::Dog, Crime::ShopThief];

    /// Свой вопрос после сюжета (номер в `QUESTIONS`) или `None` — любой.
    pub fn question(self) -> Option<usize> {
        match self {
            // «Найди знак» — вопрос про найденный знак (`Chase::question`).
            // «Какой номер у полиции?» (112)
            Crime::Thief => Some(NUMBER_QUESTION),
            Crime::FindSign => None,
            // «Кто поможет, если что-то украли?»
            Crime::Jewelry | Crime::StolenCar | Crime::ShopThief => Some(6),
            // «Незнакомец зовёт с собой. Что делать?»
            Crime::Kindergarten => Some(5),
            // «Потерялся в магазине. Что делать?»
            Crime::Lost => Some(4),
            // «Какой свет светофора — «стой»?»
            Crime::Controller => Some(0),
            // «Что может случиться, если ехать слишком быстро?» (авария)
            Crime::Speeder => Some(SPEED_QUESTION),
            // «Где можно играть в мяч?» (у рельсов — нельзя)
            Crime::Dog => Some(11),
        }
    }
}

/// Сколько сюжетов.
pub const CRIMES: usize = Crime::ALL.len();

/// Картинки-ответы полицейского.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pic {
    Light(u8),
    Zebra,
    Cars,
    Running,
    Seatbelt,
    Officer,
    StopHand,
    Candy,
    CarSit,
    Follow,
    Clown,
    Cook,
    SignCrossing,
    SignStop,
    SignHospital,
    SignNoEntry,
    SignChildren,
    SignBike,
    SignWalk,
    SignUnderpass,
    SignBus,
    SignMain,
    SignYield,
    SignNoTraffic,
    SignRail,
    Playground,
    RoadPlay,
    Rails,
    Parking,
    Reflector,
    HoldHand,
    Badge,
    /// Две машинки стукнулись бамперами, между ними звёздочка «бум»
    /// (людей нет — никто не пострадал).
    Crash,
    Rainbow,
    IceCream,
    Balloon,
    Fire(Icon),
}

/// Цвета огней: красный, зелёный, синий, фиолетовый, жёлтый.
const LIGHTS: [(f32, f32, f32, &str); 5] = [(0.95, 0.15, 0.1, "красный"), (0.2, 0.85, 0.3, "зелёный"), (0.25, 0.45, 1.0, "синий"), (0.7, 0.35, 0.9, "фиолетовый"), (1.0, 0.8, 0.1, "жёлтый")];

/// Какой огонь светофора горит для цвета `LIGHTS[i]`: 0 — верхний
/// (красный), 1 — средний (жёлтый), 2 — нижний (зелёный). Цветов, которых
/// у светофора нет (синий, фиолетовый — неправильные ответы), — средний.
pub fn lamp_of(i: u8) -> usize {
    match i {
        0 => 0,
        1 => 2,
        _ => 1,
    }
}

impl Pic {
    pub fn word(self) -> &'static str {
        match self {
            Pic::Light(i) => LIGHTS[i as usize].3,
            Pic::Zebra => "по зебре",
            Pic::Cars => "между машинами",
            Pic::Running => "бегом где хочешь",
            Pic::Seatbelt => "ремень",
            Pic::Officer => "полицейский",
            Pic::StopHand => "не идти",
            Pic::Candy => "взять конфету",
            Pic::CarSit => "сесть в машину",
            Pic::Follow => "пойти с ним",
            Pic::Clown => "клоун",
            Pic::Cook => "повар",
            Pic::SignCrossing => "переход",
            Pic::SignStop => "стоп",
            Pic::SignHospital => "больница",
            Pic::SignNoEntry => "въезд запрещён",
            Pic::SignChildren => "осторожно, дети",
            Pic::SignBike => "велодорожка",
            Pic::SignWalk => "пешеходная дорожка",
            Pic::SignUnderpass => "подземный переход",
            Pic::SignBus => "остановка",
            Pic::SignMain => "главная дорога",
            Pic::SignYield => "уступи дорогу",
            Pic::SignNoTraffic => "движение запрещено",
            Pic::SignRail => "переезд",
            Pic::Playground => "на площадке",
            Pic::RoadPlay => "на дороге",
            Pic::Rails => "у рельсов",
            Pic::Parking => "на стоянке",
            Pic::Reflector => "светоотражатель",
            Pic::HoldHand => "за руку со взрослым",
            Pic::Badge => "значок",
            Pic::Crash => "авария",
            Pic::Rainbow => "радуга",
            Pic::IceCream => "мороженое",
            Pic::Balloon => "шарик",
            Pic::Fire(i) => i.word(),
        }
    }
}

/// Вопросы полицейского: текст и ответы (первый — верный).
/// «Какой номер у полиции?» — номер в `QUESTIONS`.
pub const NUMBER_QUESTION: usize = 26;
/// «Что может случиться, если ехать слишком быстро?» — номер в `QUESTIONS`.
pub const SPEED_QUESTION: usize = 27;

pub const QUESTIONS: [(&str, [Pic; 4]); 28] = [
    ("Какой свет светофора — «стой»?", [Pic::Light(0), Pic::Light(1), Pic::Light(2), Pic::Light(3)]),
    ("Какой свет светофора — «иди»?", [Pic::Light(1), Pic::Light(0), Pic::Light(2), Pic::Light(3)]),
    ("Где переходить дорогу?", [Pic::Zebra, Pic::Cars, Pic::Running, Pic::Fire(Icon::Ball)]),
    ("Что надевают в машине?", [Pic::Seatbelt, Pic::Fire(Icon::Crown), Pic::Fire(Icon::Bow), Pic::Fire(Icon::Panama)]),
    ("Потерялся в магазине. Что делать?", [Pic::Officer, Pic::Fire(Icon::Door), Pic::Fire(Icon::Wardrobe), Pic::Fire(Icon::Ball)]),
    ("Незнакомец зовёт с собой. Что делать?", [Pic::StopHand, Pic::Candy, Pic::CarSit, Pic::Follow]),
    ("Кто поможет, если что-то украли?", [Pic::Officer, Pic::Clown, Pic::Cook, Pic::Fire(Icon::Crown)]),
    ("Где знак «Пешеходный переход»?", [Pic::SignCrossing, Pic::SignStop, Pic::SignHospital, Pic::SignNoEntry]),
    ("Где знак «Стоп»?", [Pic::SignStop, Pic::SignCrossing, Pic::SignHospital, Pic::SignNoEntry]),
    ("Где знак «Больница»?", [Pic::SignHospital, Pic::SignStop, Pic::SignCrossing, Pic::SignNoEntry]),
    ("Какой свет светофора — «приготовься»?", [Pic::Light(4), Pic::Light(2), Pic::Light(3), Pic::Light(1)]),
    ("Где можно играть в мяч?", [Pic::Playground, Pic::RoadPlay, Pic::Rails, Pic::Parking]),
    ("Что надеть, чтобы тебя видели ночью на дороге?", [Pic::Reflector, Pic::Fire(Icon::Crown), Pic::Fire(Icon::Bow), Pic::Fire(Icon::Panama)]),
    ("Как маленькому переходить дорогу?", [Pic::HoldHand, Pic::Running, Pic::Cars, Pic::Fire(Icon::Ball)]),
    ("Что есть у полицейского?", [Pic::Badge, Pic::Fire(Icon::Crown), Pic::Fire(Icon::Bow), Pic::Fire(Icon::Ball)]),
    ("Какая машина у полицейского?", [Pic::Fire(Icon::Police), Pic::Fire(Icon::Bus), Pic::Fire(Icon::Ambulance), Pic::Fire(Icon::FireTruck)]),
    // Ещё знаки (в одном вопросе — знаки разной формы, см. `Shape`).
    ("Где знак «Въезд запрещён»?", [Pic::SignNoEntry, Pic::SignMain, Pic::SignBus, Pic::SignChildren]),
    ("Где знак «Осторожно, дети»?", [Pic::SignChildren, Pic::SignBike, Pic::SignStop, Pic::SignHospital]),
    ("Где знак «Велосипедная дорожка»?", [Pic::SignBike, Pic::SignStop, Pic::SignMain, Pic::SignChildren]),
    ("Где знак «Пешеходная дорожка»?", [Pic::SignWalk, Pic::SignNoEntry, Pic::SignMain, Pic::SignRail]),
    ("Где знак «Подземный переход»?", [Pic::SignUnderpass, Pic::SignStop, Pic::SignBike, Pic::SignYield]),
    ("Где знак «Остановка автобуса»?", [Pic::SignBus, Pic::SignNoTraffic, Pic::SignChildren, Pic::SignMain]),
    ("Где знак «Главная дорога»?", [Pic::SignMain, Pic::SignStop, Pic::SignWalk, Pic::SignUnderpass]),
    ("Где знак «Уступи дорогу»?", [Pic::SignYield, Pic::SignHospital, Pic::SignBike, Pic::SignNoEntry]),
    ("Где знак «Движение запрещено»?", [Pic::SignNoTraffic, Pic::SignMain, Pic::SignCrossing, Pic::SignRail]),
    ("Где знак «Железнодорожный переезд»?", [Pic::SignRail, Pic::SignBus, Pic::SignWalk, Pic::SignStop]),
    // Номер один для всех служб.
    ("Какой номер у полиции?", [Pic::Fire(Icon::N112), Pic::Fire(Icon::N5), Pic::Fire(Icon::N33), Pic::Fire(Icon::N777)]),
    // После «Нарушителя скорости»: к чему приводит быстрая езда.
    ("Что может случиться, если ехать слишком быстро?", [Pic::Crash, Pic::Rainbow, Pic::IceCream, Pic::Balloon]),
];

// ---------- Погоня ----------

/// Воришка: бегун по клеткам и когда поймали.
pub struct Thief {
    pub m: Mover,
    pub caught: Option<f32>,
    /// Ещё внутри (грабитель в ювелирном): не бежит и не виден.
    pub waiting: bool,
}

pub struct Chase {
    /// Сюжет.
    pub crime: Crime,
    /// Ювелирный (и садик): номер здания в `town.layout.buildings`.
    pub shop: Option<usize>,
    /// «Грабитель убегает — догони!»: сколько ещё показывать.
    pub alarm: f32,
    /// Городок (как у пожарного, только без огня).
    pub town: fire::Town,
    /// Воришки: обычно один, иногда двое.
    pub thieves: Vec<Thief>,
    /// Сетка: где, скорость, сколько ещё летит.
    pub nets: Vec<(Vec2, Vec2, f32)>,
    pub left: f32,
    /// Сколько секунд было на погоню.
    pub time: f32,
    /// Поймали всех (или нашли знак): сколько прошло.
    pub caught: Option<f32>,
    /// «Найди знак»: что ищем.
    pub find: Option<Find>,
    /// «Потерялся»: малыш и мама.
    pub lost: Option<Lost>,
    /// «Угнали машину»: где стоит хозяин (центр, обычные клетки).
    pub owner: Option<Vec2>,
    /// «Регулировщик»: перекрёсток и машины.
    pub ctrl: Option<Control>,
    /// «Воришка из магазина»: сумка и выпавшие вещи.
    pub bag: Option<Bag>,
    /// «Беда»: перекрыть улицу конусами.
    pub cones: Option<Cones>,
}

/// Воришка прячется, если машина дальше стольких клеток (по дорогам).
const HIDE_FAR: i32 = 9;
/// Спрятавшийся выбегает, если машина ближе.
const HIDE_NEAR: i32 = 5;

/// Расстояния по клеткам от `from` (-1 — не дойти).
pub fn grid_dist(w: i32, h: i32, from: IVec2, free: &impl Fn(IVec2) -> bool) -> Vec<i32> {
    let idx = |t: IVec2| (t.x + t.y * w) as usize;
    let mut d = vec![-1; (w * h) as usize];
    if !free(from) {
        return d;
    }
    let mut q = VecDeque::new();
    d[idx(from)] = 0;
    q.push_back(from);
    while let Some(c) = q.pop_front() {
        for dir in Direction::all() {
            let n = c + dir.vector();
            if free(n) && d[idx(n)] < 0 {
                d[idx(n)] = d[idx(c)] + 1;
                q.push_back(n);
            }
        }
    }
    d
}

/// Расстояния по клеткам от ближайшей из `from` (-1 — не дойти).
fn multi_dist(w: i32, h: i32, from: &[IVec2], free: &impl Fn(IVec2) -> bool) -> Vec<i32> {
    let idx = |t: IVec2| (t.x + t.y * w) as usize;
    let mut d = vec![-1; (w * h) as usize];
    let mut q = VecDeque::new();
    for &f in from {
        if free(f) && d[idx(f)] < 0 {
            d[idx(f)] = 0;
            q.push_back(f);
        }
    }
    while let Some(c) = q.pop_front() {
        for dir in Direction::all() {
            let n = c + dir.vector();
            if free(n) && d[idx(n)] < 0 {
                d[idx(n)] = d[idx(c)] + 1;
                q.push_back(n);
            }
        }
    }
    d
}

impl Chase {
    /// Воришки — подальше от машины (`car` — клетка машины) и друг от
    /// друга; двое — в 4 случаях из 10, тогда и времени больше. `town` —
    /// городок этого выезда (по нему уже построена карта `free`).
    pub fn new(w: i32, h: i32, car: IVec2, time: f32, town: fire::Town, free: &impl Fn(IVec2) -> bool, crime: Crime) -> Self {
        // «Найди знак»: воришек нет, времени вдвое больше (знаков в
        // городке меньше двух — обычный воришка).
        if crime == Crime::FindSign {
            if let Some(kind) = pick_target(&town, car) {
                let mut ch = Self::with_thieves(w, h, car, time * 2.0, 0, town, free);
                ch.left = time * 2.0;
                ch.time = time * 2.0;
                ch.crime = crime;
                ch.find = Some(Find::new(kind));
                return ch;
            }
        }
        // «Угнали машину»: угонщик на улице подальше, хозяин — недалеко
        // от полиции; погоня чуть дольше обычной.
        if crime == Crime::StolenCar {
            if let (Some(at), Some(owner)) = (pick_road(w, h, car, &town, free, 10, 16), pick_road(w, h, car, &town, free, 5, 8)) {
                let mut ch = Self::with_thieves(w, h, car, time * 1.4, 0, town, free);
                ch.left = time * 1.4;
                ch.time = time * 1.4;
                ch.crime = crime;
                ch.alarm = ALARM;
                ch.thieves.push(Thief { m: Mover::new(at), caught: None, waiting: false });
                ch.owner = Some(owner.as_vec2() + vec2(0.5, 0.5));
                return ch;
            }
        }
        // «Воришка из магазина»: выбегает из магазина подальше сразу, с
        // сумкой; погоня чуть дольше.
        if crime == Crime::ShopThief {
            if let Some((shop, door)) = pick_shop(&town, car, free, Lot::Shop) {
                let mut ch = Self::with_thieves(w, h, car, time * 1.3, 0, town, free);
                ch.left = time * 1.3;
                ch.time = time * 1.3;
                ch.crime = crime;
                ch.alarm = ALARM;
                ch.shop = Some(shop);
                ch.thieves.push(Thief { m: Mover::new(door), caught: None, waiting: false });
                ch.bag = Some(Bag::new());
                return ch;
            }
        }
        // «Нарушитель скорости»: на улице подальше, погоня чуть дольше.
        if crime == Crime::Speeder {
            if let Some(at) = pick_road(w, h, car, &town, free, 8, 14) {
                let mut ch = Self::with_thieves(w, h, car, time * 1.4, 0, town, free);
                ch.left = time * 1.4;
                ch.time = time * 1.4;
                ch.crime = crime;
                ch.alarm = ALARM;
                ch.thieves.push(Thief { m: Mover::new(at), caught: None, waiting: false });
                return ch;
            }
        }
        // «Регулировщик»: воришек нет, времени вдвое больше; сломанный
        // светофор убирается из работающих (подходящего перекрёстка нет —
        // обычный воришка).
        if crime == Crime::Controller {
            if let Some(c) = Control::place(&town.layout, car) {
                let mut ch = Self::with_thieves(w, h, car, time * 2.0, 0, town, free);
                ch.left = time * 2.0;
                ch.time = time * 2.0;
                ch.crime = crime;
                ch.town.layout.lights.retain(|l| *l != c.at);
                ch.ctrl = Some(c);
                return ch;
            }
        }
        // «Потерялся» и «Собачка у рельсов»: воришек нет, времени вдвое
        // больше (места нет — обычный воришка).
        if crime == Crime::Lost || crime == Crime::Dog {
            let placed = if crime == Crime::Lost { Lost::place(w, h, car, &town, free) } else { Lost::place_dog(w, h, car, &town, free) };
            if let Some(l) = placed {
                let mut town = town;
                if let Some(r) = l.rails {
                    clear_rails(&mut town.layout, r);
                }
                let mut ch = Self::with_thieves(w, h, car, time * 2.0, 0, town, free);
                ch.left = time * 2.0;
                ch.time = time * 2.0;
                ch.crime = crime;
                ch.lost = Some(l);
                return ch;
            }
        }
        if crime == Crime::Jewelry || crime == Crime::Kindergarten {
            let lot = if crime == Crime::Jewelry { Lot::Shop } else { Lot::Home };
            if let Some((shop, door)) = pick_shop(&town, car, free, lot) {
                let mut ch = Self::with_thieves(w, h, car, time, 1, town, free);
                ch.crime = crime;
                ch.shop = Some(shop);
                ch.thieves[0] = Thief { m: Mover::new(door), caught: None, waiting: true };
                // У садика — знак «Осторожно, дети» (поближе к низу
                // здания: сверху вывеска садика).
                if crime == Crime::Kindergarten {
                    let b = &ch.town.layout.buildings[shop];
                    let m = b.tile.as_vec2() + vec2(b.size.x as f32 / 2.0, b.size.y as f32 + 1.0);
                    ch.town.layout.add_main_sign(Pic::SignChildren, m);
                }
                return ch;
            }
        }
        let n = if rand::gen_range(0, 10) < 4 { 2 } else { 1 };
        Self::with_thieves(w, h, car, time, n, town, free)
    }

    /// Сюжет без воришек («Найди знак», «Потерялся», «Регулировщик»,
    /// конусы в «Беде»).
    pub fn no_thieves(&self) -> bool {
        self.find.is_some() || self.lost.is_some() || self.ctrl.is_some() || self.cones.is_some()
    }

    /// «Беда»: перекрыть улицу конусами у `near` (клетки). Мест не нашлось
    /// — обычный воришка.
    pub fn cones_at(w: i32, h: i32, car: IVec2, time: f32, town: fire::Town, free: &impl Fn(IVec2) -> bool, near: Vec2) -> Self {
        match Cones::place(w, h, car, near, &town, free) {
            Some(c) => {
                let mut ch = Self::with_thieves(w, h, car, time * 2.0, 0, town, free);
                ch.left = time * 2.0;
                ch.time = time * 2.0;
                ch.cones = Some(c);
                ch
            }
            None => Self::with_thieves(w, h, car, time, 1, town, free),
        }
    }

    /// Грабитель внутри и машина подъехала (`car` — пиксели) — выбегает.
    /// Вернуть: кто-то выбежал.
    pub fn release(&mut self, car: Vec2, ts: f32) -> bool {
        let mut out = false;
        for th in self.thieves.iter_mut().filter(|t| t.waiting) {
            if (th.m.pos(ts) - car).length() < RELEASE * ts {
                th.waiting = false;
                out = true;
            }
        }
        if out {
            self.alarm = 2.5;
        }
        out
    }

    pub fn with_thieves(w: i32, h: i32, car: IVec2, time: f32, n: usize, town: fire::Town, free: &impl Fn(IVec2) -> bool) -> Self {
        let dist = grid_dist(w, h, car, free);
        let cells: Vec<(IVec2, i32)> = (0..w).flat_map(|x| (0..h).map(move |y| ivec2(x, y))).map(|t| (t, dist[(t.x + t.y * w) as usize])).filter(|(_, d)| *d > 0).collect();
        let mut thieves: Vec<Thief> = Vec::new();
        for _ in 0..n {
            let good: Vec<IVec2> = cells.iter().filter(|(t, d)| (10..=16).contains(d) && thieves.iter().all(|o| (o.m.to - *t).abs().element_sum() >= 8)).map(|(t, _)| *t).collect();
            let at = if good.is_empty() {
                cells.iter().max_by_key(|(_, d)| *d).map(|(t, _)| *t).unwrap_or(ivec2(1, 1))
            } else {
                good[rand::gen_range(0, good.len())]
            };
            thieves.push(Thief { m: Mover::new(at), caught: None, waiting: false });
        }
        let left = time * (1.0 + 0.6 * (n as f32 - 1.0));
        Self { crime: Crime::Thief, shop: None, alarm: 0.0, town, thieves, nets: Vec::new(), left, time: left, caught: None, find: None, lost: None, owner: None, ctrl: None, bag: None, cones: None }
    }

    /// Куда бежать воришке `k`: машина далеко — в парк или на площадку
    /// (там сидит тихо, пока машина не подъедет близко); близко — в
    /// соседнюю клетку подальше от машины (назад — только если некуда).
    pub fn want(&self, k: usize, w: i32, h: i32, car: IVec2, free: &impl Fn(IVec2) -> bool) -> Option<Direction> {
        if self.thieves[k].waiting {
            return None;
        }
        let m = &self.thieves[k].m;
        let dist = grid_dist(w, h, car, free);
        let at = m.to;
        let at_d = dist[(at.x + at.y * w) as usize];
        let car_d = if at_d < 0 { 99 } else { at_d };
        let hides = self.town.layout.hide_cells();
        if hides.contains(&at) && car_d > HIDE_NEAR {
            return None;
        }
        if car_d > HIDE_FAR {
            let hd = multi_dist(w, h, &hides, free);
            let here = hd[(at.x + at.y * w) as usize];
            if here > 0 {
                for d in Direction::all() {
                    let nb = at + d.vector();
                    if free(nb) && hd[(nb.x + nb.y * w) as usize] == here - 1 {
                        return Some(d);
                    }
                }
            }
        }
        let mut best: Vec<(Direction, i32)> = Vec::new();
        for d in Direction::all() {
            let nb = at + d.vector();
            if !free(nb) {
                continue;
            }
            let v = dist[(nb.x + nb.y * w) as usize];
            let v = if d == m.dir.opposite() && m.moving() { v - 2 } else { v };
            best.push((d, v));
        }
        let top = best.iter().map(|(_, v)| *v).max()?;
        let opts: Vec<Direction> = best.into_iter().filter(|(_, v)| *v == top).map(|(d, _)| d).collect();
        if opts.contains(&m.dir) {
            return Some(m.dir);
        }
        Some(opts[rand::gen_range(0, opts.len())])
    }

    /// Воришка `k` спрятался: сидит в парке или на площадке, машина далеко.
    pub fn hidden(&self, k: usize, car: Vec2, ts: f32) -> bool {
        let t = &self.thieves[k];
        t.caught.is_none() && !t.m.moving() && self.town.layout.hide_cells().contains(&t.m.to) && (t.m.pos(ts) - car).length() > HIDE_NEAR as f32 * ts
    }
}

/// Спрятавшийся воришка: куст шевелится, из него выглядывают глаза в маске.
pub fn draw_bush(c: Vec2, ts: f32, t: f32) {
    let sh = (t * 3.0).sin() * ts * 0.05;
    let dark = Color::new(0.12, 0.42, 0.16, 1.0);
    let light = Color::new(0.28, 0.62, 0.25, 1.0);
    draw_circle(c.x + sh, c.y, ts * 0.9, dark);
    for k in 0..5 {
        let a = k as f32 * 1.26 + 0.3;
        draw_circle(c.x + sh + a.cos() * ts * 0.45, c.y + a.sin() * ts * 0.4, ts * 0.45, light);
    }
    // Маска и глаза мигают.
    if (t * 1.3).fract() < 0.6 {
        draw_rectangle(c.x - ts * 0.32 + sh, c.y - ts * 0.12, ts * 0.64, ts * 0.22, Color::new(0.08, 0.08, 0.08, 1.0));
        for k in [-0.14f32, 0.14] {
            draw_circle(c.x + k * ts + sh, c.y - ts * 0.01, ts * 0.06, WHITE);
        }
    }
}

/// Мини-карта — в правой рамке (поле не закрывает): здания, парк и
/// площадка, машина (синяя) и воришки (красные, мигают — даже
/// спрятавшиеся). Под ней — по значку на воришку: пойманный — с галочкой.
pub fn draw_minimap(ch: &Chase, car: Vec2, field: Vec2, ts: f32, t: f32) {
    let size = ts * 3.6;
    let k = size / field.x;
    let o = vec2(field.x + ts * 0.2, ts * 0.4);
    draw_rectangle(o.x - 3.0, o.y - 3.0, size + 6.0, size + 6.0, Color::new(0.0, 0.0, 0.0, 0.85));
    draw_rectangle(o.x, o.y, size, size, Color::new(0.3, 0.3, 0.33, 1.0));
    let l = &ch.town.layout;
    let cs = town::CELL as f32 * ts * k;
    for y in 0..town::GRID {
        for x in 0..town::GRID {
            let c = ivec2(x, y);
            let col = match l.at(c) {
                Some(Ground::Road) => continue,
                Some(Ground::Park) => Color::new(0.35, 0.7, 0.35, 1.0),
                Some(Ground::Water) => Color::new(0.45, 0.62, 0.8, 1.0),
                Some(Ground::Building) => Color::new(0.75, 0.72, 0.66, 1.0),
                _ => Color::new(0.45, 0.58, 0.42, 1.0),
            };
            let p = o + (c * town::CELL).as_vec2() * ts * k;
            draw_rectangle(p.x, p.y, cs + 0.5, cs + 0.5, col);
        }
    }
    for b in l.buildings.iter().filter(|b| b.lot == Lot::Police) {
        let p = o + b.tile.as_vec2() * ts * k;
        draw_rectangle(p.x, p.y, b.size.x as f32 * ts * k, b.size.y as f32 * ts * k, Color::new(0.3, 0.45, 0.9, 1.0));
    }
    let c = o + car * k;
    draw_circle(c.x, c.y, ts * 0.22, Color::new(0.4, 0.7, 1.0, 1.0));
    draw_circle_lines(c.x, c.y, ts * 0.22, 1.5, WHITE);
    let blink = (t * 4.0).sin() > -0.3;
    for th in ch.thieves.iter().filter(|t| t.caught.is_none()) {
        let p = o + th.m.pos(ts) * k;
        if blink {
            draw_circle(p.x, p.y, ts * 0.2, Color::new(1.0, 0.2, 0.2, 1.0));
        }
    }
    let d = measure_text_nice("Карта", None, 22, 1.0);
    draw_text_nice("Карта", o.x + size / 2.0 - d.width / 2.0, o.y + size + ts * 0.65, 22.0, WHITE);
    // Воришки: сколько поймано.
    for (i, th) in ch.thieves.iter().enumerate() {
        let c = vec2(o.x + size / 2.0 + (i as f32 - (ch.thieves.len() as f32 - 1.0) / 2.0) * ts * 1.7, o.y + size + ts * 2.2);
        draw_rectangle(c.x - ts * 0.8, c.y - ts * 0.85, ts * 1.6, ts * 1.7, Color::new(0.0, 0.0, 0.0, 0.5));
        draw_thief(c, ts * 1.5, t, th.caught.is_some());
        if th.caught.is_some() {
            draw_line(c.x - ts * 0.45, c.y + ts * 0.3, c.x - ts * 0.15, c.y + ts * 0.6, ts * 0.15, Color::new(0.3, 1.0, 0.4, 1.0));
            draw_line(c.x - ts * 0.15, c.y + ts * 0.6, c.x + ts * 0.5, c.y - ts * 0.3, ts * 0.15, Color::new(0.3, 1.0, 0.4, 1.0));
        }
    }
}

/// Воришка: полосатая кофта, маска, мешок за спиной; пойман — в сетке.
pub fn draw_thief(c: Vec2, s: f32, t: f32, caught: bool) {
    let sack = c + vec2(-s * 0.2, -s * 0.05);
    draw_circle(sack.x, sack.y, s * 0.13, Color::new(0.75, 0.6, 0.35, 1.0));
    draw_kid(c, s, false, if caught { -1 } else { 0 }, 0.0, false, Color::new(0.15, 0.15, 0.18, 1.0), Color::new(0.98, 0.8, 0.65, 1.0));
    for k in 0..3 {
        let y = c.y - s * 0.07 + k as f32 * s * 0.07;
        draw_line(c.x - s * 0.12, y, c.x + s * 0.12, y, s * 0.025, WHITE);
    }
    // Маска на глаза.
    draw_rectangle(c.x - s * 0.13, c.y - s * 0.33, s * 0.26, s * 0.06, Color::new(0.1, 0.1, 0.1, 1.0));
    for k in [-0.05f32, 0.05] {
        draw_circle(c.x + k * s, c.y - s * 0.3, s * 0.018, WHITE);
    }
    if caught {
        // Сетка.
        let col = Color::new(0.85, 0.85, 0.85, 0.9);
        for k in -3..=3 {
            let o = k as f32 * s * 0.1;
            draw_line(c.x - s * 0.3 + o, c.y - s * 0.45, c.x + s * 0.3 + o, c.y + s * 0.4, s * 0.012, col);
            draw_line(c.x + s * 0.3 + o, c.y - s * 0.45, c.x - s * 0.3 + o, c.y + s * 0.4, s * 0.012, col);
        }
        for k in 0..3 {
            let a = t * 2.0 + k as f32 * 2.1;
            let q = c + vec2(a.cos() * s * 0.4, -s * 0.45 + a.sin() * s * 0.08);
            draw_circle(q.x, q.y, s * 0.03, YELLOW);
        }
    }
}

/// Полицейская машина сверху (`angle` 0 — носом вверх): белая с синей
/// полосой и мигалкой.
pub fn draw_police_car(c: Vec2, len: f32, angle: f32, t: f32) {
    let (sn, cs) = angle.sin_cos();
    let p = |x: f32, y: f32| c + vec2(x * cs - y * sn, x * sn + y * cs) * len;
    let quad = |a: (f32, f32), b: (f32, f32), col: Color| {
        draw_triangle(p(a.0, a.1), p(b.0, a.1), p(b.0, b.1), col);
        draw_triangle(p(a.0, a.1), p(a.0, b.1), p(b.0, b.1), col);
    };
    for (x, y) in [(-0.25, -0.28), (0.25, -0.28), (-0.25, 0.28), (0.25, 0.28)] {
        quad((x - 0.05, y - 0.08), (x + 0.05, y + 0.08), Color::new(0.15, 0.15, 0.15, 1.0));
    }
    quad((-0.23, -0.46), (0.23, 0.46), Color::new(0.95, 0.95, 0.98, 1.0));
    quad((-0.23, -0.05), (0.23, 0.05), Color::new(0.2, 0.35, 0.9, 1.0));
    quad((-0.19, -0.38), (0.19, -0.2), Color::new(0.5, 0.8, 1.0, 1.0));
    quad((-0.19, 0.22), (0.19, 0.34), Color::new(0.5, 0.8, 1.0, 1.0));
    let on = (t * 6.0) as i32 % 2 == 0;
    quad((-0.15, -0.14), (-0.01, -0.07), if on { Color::new(0.3, 0.5, 1.0, 1.0) } else { Color::new(0.1, 0.15, 0.4, 1.0) });
    quad((0.01, -0.14), (0.15, -0.07), if on { Color::new(0.4, 0.1, 0.1, 1.0) } else { Color::new(1.0, 0.2, 0.2, 1.0) });
}

/// Сетка в полёте.
pub fn draw_net(p: Vec2, ts: f32) {
    let col = Color::new(0.9, 0.9, 0.9, 1.0);
    draw_circle_lines(p.x, p.y, ts * 0.45, 2.0, col);
    draw_line(p.x - ts * 0.3, p.y, p.x + ts * 0.3, p.y, 1.5, col);
    draw_line(p.x, p.y - ts * 0.3, p.x, p.y + ts * 0.3, 1.5, col);
}

/// Надпись по центру (длинная — в две строки, за поле не вылезает).
pub fn banner(msg: &str, field: Vec2, ts: f32, col: Color) {
    crate::ui_text::draw_banner(msg, field.x, field.y * 0.45, 90.0, ts * 1.5, col, 0.5);
}

/// Полицейский (картинка вопроса и ответ «полицейский»).
pub fn draw_officer(c: Vec2, s: f32, happy: bool) {
    let blue = Color::new(0.2, 0.3, 0.7, 1.0);
    draw_kid(c, s, false, if happy { 1 } else { 0 }, 0.0, false, blue, Color::new(0.98, 0.8, 0.65, 1.0));
    let h = c + vec2(0.0, -s * 0.38);
    draw_rectangle(h.x - s * 0.14, h.y - s * 0.04, s * 0.28, s * 0.07, blue);
    draw_rectangle(h.x - s * 0.17, h.y + s * 0.02, s * 0.34, s * 0.03, Color::new(0.1, 0.1, 0.2, 1.0));
    draw_circle(h.x, h.y, s * 0.025, Color::new(1.0, 0.85, 0.2, 1.0));
    draw_circle(c.x + s * 0.07, c.y - s * 0.05, s * 0.025, Color::new(1.0, 0.85, 0.2, 1.0));
}

/// Ответ: картинка (центр `c`, размер `s`).
pub fn draw_pic(pic: Pic, c: Vec2, s: f32, t: f32) {
    if let Pic::Fire(ic) = pic {
        fire::draw_icon(ic, c, s, t);
        return;
    }
    let c = c - vec2(0.0, s * 0.1);
    let skin = Color::new(0.98, 0.8, 0.65, 1.0);
    match pic {
        Pic::Light(i) => {
            // Светофор: три огня, горит один — на своём месте (красный
            // сверху, жёлтый посередине, зелёный снизу).
            draw_rectangle(c.x - s * 0.1, c.y - s * 0.28, s * 0.2, s * 0.5, Color::new(0.15, 0.15, 0.18, 1.0));
            let (r, g, b, _) = LIGHTS[i as usize];
            let lit = lamp_of(i);
            for (k, y) in [-0.18f32, -0.03, 0.12].into_iter().enumerate() {
                if k == lit {
                    draw_circle(c.x, c.y + y * s, s * 0.065, Color::new(r, g, b, 1.0));
                    draw_circle(c.x, c.y + y * s, s * 0.1, Color::new(r, g, b, 0.25));
                } else {
                    draw_circle(c.x, c.y + y * s, s * 0.06, Color::new(0.3, 0.3, 0.32, 1.0));
                }
            }
        }
        Pic::Zebra => {
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.2, s * 0.6, s * 0.4, Color::new(0.35, 0.35, 0.38, 1.0));
            for k in 0..5 {
                draw_rectangle(c.x - s * 0.27 + k as f32 * s * 0.12, c.y - s * 0.2, s * 0.07, s * 0.4, WHITE);
            }
        }
        Pic::Cars => {
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.2, s * 0.6, s * 0.4, Color::new(0.35, 0.35, 0.38, 1.0));
            draw_rectangle(c.x - s * 0.25, c.y - s * 0.15, s * 0.2, s * 0.1, Color::new(0.9, 0.2, 0.2, 1.0));
            draw_rectangle(c.x + s * 0.05, c.y + s * 0.05, s * 0.2, s * 0.1, Color::new(0.2, 0.5, 0.95, 1.0));
            draw_circle(c.x, c.y, s * 0.04, skin);
        }
        Pic::Running => {
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.05, s * 0.6, s * 0.25, Color::new(0.35, 0.35, 0.38, 1.0));
            draw_kid(c - vec2(0.0, s * 0.05), s * 0.55, false, 0, 0.3, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
            for k in 0..3 {
                let y = c.y - s * 0.12 + k as f32 * s * 0.06;
                draw_line(c.x - s * 0.32, y, c.x - s * 0.2, y, s * 0.015, WHITE);
            }
        }
        Pic::Seatbelt => {
            draw_rectangle(c.x - s * 0.18, c.y - s * 0.25, s * 0.36, s * 0.48, Color::new(0.3, 0.3, 0.35, 1.0));
            draw_kid(c + vec2(0.0, s * 0.02), s * 0.5, false, 1, 0.0, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
            draw_line(c.x - s * 0.15, c.y - s * 0.12, c.x + s * 0.12, c.y + s * 0.12, s * 0.04, Color::new(0.9, 0.2, 0.2, 1.0));
        }
        Pic::Officer => draw_officer(c + vec2(0.0, s * 0.04), s * 0.7, true),
        Pic::StopHand => {
            let col = skin;
            draw_rectangle(c.x - s * 0.13, c.y - s * 0.05, s * 0.26, s * 0.25, col);
            for k in 0..4 {
                let x = c.x - s * 0.11 + k as f32 * s * 0.075;
                draw_rectangle(x, c.y - s * 0.25, s * 0.055, s * 0.22, col);
                draw_circle(x + s * 0.027, c.y - s * 0.25, s * 0.027, col);
            }
            draw_line(c.x - s * 0.13, c.y + s * 0.05, c.x - s * 0.26, c.y - s * 0.08, s * 0.06, col);
            draw_circle_lines(c.x, c.y, s * 0.34, 3.0, Color::new(0.9, 0.15, 0.1, 1.0));
        }
        Pic::Candy => {
            let col = Color::new(1.0, 0.4, 0.7, 1.0);
            draw_ellipse(c.x, c.y, s * 0.17, s * 0.11, 0.0, col);
            for k in [-1.0f32, 1.0] {
                draw_triangle(c + vec2(k * s * 0.15, 0.0), c + vec2(k * s * 0.32, -s * 0.12), c + vec2(k * s * 0.32, s * 0.12), col);
            }
        }
        Pic::CarSit => {
            draw_rectangle(c.x - s * 0.32, c.y - s * 0.08, s * 0.64, s * 0.2, Color::new(0.25, 0.25, 0.28, 1.0));
            draw_rectangle(c.x - s * 0.15, c.y - s * 0.22, s * 0.32, s * 0.15, Color::new(0.25, 0.25, 0.28, 1.0));
            draw_rectangle(c.x - s * 0.1, c.y - s * 0.19, s * 0.22, s * 0.1, Color::new(0.5, 0.7, 0.9, 1.0));
            for x in [-0.2f32, 0.2] {
                draw_circle(c.x + x * s, c.y + s * 0.12, s * 0.06, Color::new(0.1, 0.1, 0.1, 1.0));
            }
        }
        Pic::Follow => {
            draw_kid(c + vec2(-s * 0.12, -s * 0.02), s * 0.62, false, 0, 0.0, false, Color::new(0.3, 0.3, 0.3, 1.0), skin);
            draw_kid(c + vec2(s * 0.17, s * 0.09), s * 0.38, false, 0, 0.0, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
        }
        Pic::Clown => {
            draw_kid(c + vec2(0.0, s * 0.04), s * 0.7, false, 1, 0.0, false, Color::new(0.95, 0.75, 0.1, 1.0), skin);
            draw_circle(c.x, c.y - s * 0.15, s * 0.035, Color::new(0.95, 0.1, 0.1, 1.0));
            draw_triangle(vec2(c.x - s * 0.08, c.y - s * 0.3), vec2(c.x + s * 0.08, c.y - s * 0.3), vec2(c.x, c.y - s * 0.48), Color::new(0.3, 0.7, 1.0, 1.0));
        }
        Pic::Cook => {
            draw_kid(c + vec2(0.0, s * 0.04), s * 0.7, false, 1, 0.0, false, WHITE, skin);
            draw_rectangle(c.x - s * 0.08, c.y - s * 0.36, s * 0.16, s * 0.1, WHITE);
            draw_circle(c.x, c.y - s * 0.38, s * 0.1, WHITE);
        }
        Pic::SignCrossing | Pic::SignStop | Pic::SignHospital | Pic::SignNoEntry | Pic::SignChildren | Pic::SignBike | Pic::SignWalk | Pic::SignUnderpass | Pic::SignBus | Pic::SignMain | Pic::SignYield | Pic::SignNoTraffic | Pic::SignRail => signs::sign(c, s, pic),
        Pic::Playground => {
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.2, s * 0.6, s * 0.42, Color::new(0.45, 0.75, 0.4, 1.0));
            draw_triangle(c + vec2(-s * 0.25, s * 0.15), c + vec2(-s * 0.05, s * 0.15), c + vec2(-s * 0.05, -s * 0.12), Color::new(0.95, 0.4, 0.3, 1.0));
            draw_circle(c.x + s * 0.12, c.y + s * 0.05, s * 0.08, Color::new(1.0, 0.5, 0.2, 1.0));
        }
        Pic::RoadPlay | Pic::Parking => {
            draw_rectangle(c.x - s * 0.32, c.y - s * 0.18, s * 0.64, s * 0.38, Color::new(0.35, 0.35, 0.38, 1.0));
            if pic == Pic::RoadPlay {
                for k in 0..3 {
                    draw_rectangle(c.x - s * 0.28 + k as f32 * s * 0.22, c.y - s * 0.01, s * 0.12, s * 0.03, WHITE);
                }
                draw_rectangle(c.x + s * 0.05, c.y - s * 0.14, s * 0.22, s * 0.1, Color::new(0.9, 0.2, 0.2, 1.0));
            } else {
                for k in 0..4 {
                    draw_line(c.x - s * 0.3 + k as f32 * s * 0.2, c.y - s * 0.18, c.x - s * 0.3 + k as f32 * s * 0.2, c.y + s * 0.05, s * 0.02, WHITE);
                }
                draw_rectangle(c.x - s * 0.08, c.y - s * 0.14, s * 0.13, s * 0.17, Color::new(0.25, 0.5, 0.95, 1.0));
            }
            draw_circle(c.x - s * 0.15, c.y + s * 0.12, s * 0.06, Color::new(1.0, 0.5, 0.2, 1.0));
        }
        Pic::Rails => {
            for k in [-1.0f32, 1.0] {
                draw_line(c.x - s * 0.32, c.y + k * s * 0.08, c.x + s * 0.32, c.y + k * s * 0.08, s * 0.03, Color::new(0.6, 0.6, 0.65, 1.0));
            }
            for k in 0..6 {
                let x = c.x - s * 0.28 + k as f32 * s * 0.11;
                draw_rectangle(x, c.y - s * 0.12, s * 0.04, s * 0.24, Color::new(0.5, 0.35, 0.2, 1.0));
            }
        }
        Pic::Reflector => {
            // Жилет с блестящими полосками.
            let vest = Color::new(1.0, 0.6, 0.1, 1.0);
            draw_rectangle(c.x - s * 0.18, c.y - s * 0.18, s * 0.36, s * 0.4, vest);
            for y in [-0.05f32, 0.1] {
                draw_rectangle(c.x - s * 0.18, c.y + y * s, s * 0.36, s * 0.05, Color::new(0.85, 0.95, 1.0, 1.0));
            }
            for k in 0..3 {
                let a = t * 2.0 + k as f32 * 2.1;
                draw_circle(c.x + a.cos() * s * 0.25, c.y + a.sin() * s * 0.25, s * 0.02, WHITE);
            }
        }
        Pic::HoldHand => {
            draw_kid(c + vec2(-s * 0.1, -s * 0.02), s * 0.62, true, 1, 0.0, false, Color::new(0.85, 0.4, 0.5, 1.0), skin);
            draw_kid(c + vec2(s * 0.17, s * 0.09), s * 0.38, false, 1, 0.0, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
        }
        Pic::Badge => draw_badge(c, s * 0.7),
        Pic::Crash => {
            // Две машинки навстречу, бамперы сошлись; жёлтая звёздочка.
            for (k, col) in [(-1.0f32, Color::new(0.85, 0.25, 0.2, 1.0)), (1.0, Color::new(0.3, 0.5, 0.85, 1.0))] {
                let m = c + vec2(k * s * 0.19, s * 0.05);
                draw_rectangle(m.x - s * 0.16, m.y - s * 0.07, s * 0.32, s * 0.14, col);
                draw_rectangle(m.x - s * 0.08 - k * s * 0.02, m.y - s * 0.14, s * 0.14, s * 0.08, col);
                draw_rectangle(m.x - s * 0.06 - k * s * 0.02, m.y - s * 0.125, s * 0.1, s * 0.055, Color::new(0.7, 0.85, 1.0, 1.0));
                for w in [-0.09f32, 0.09] {
                    draw_circle(m.x + w * s, m.y + s * 0.08, s * 0.045, Color::new(0.15, 0.15, 0.15, 1.0));
                }
            }
            let b = c + vec2(0.0, -s * 0.12);
            // Звёздочка «бум»: 8 лучей.
            let pt = |i: i32| {
                let a = i as f32 * std::f32::consts::TAU / 16.0 - std::f32::consts::FRAC_PI_2;
                let r = if i % 2 == 0 { s * 0.17 } else { s * 0.08 };
                b + vec2(a.cos(), a.sin()) * r
            };
            for i in 0..16 {
                draw_triangle(b, pt(i), pt(i + 1), Color::new(1.0, 0.85, 0.15, 1.0));
            }
        }
        Pic::Rainbow => {
            // Дуги полукругом (отрезками), от красной снаружи до фиолетовой.
            let cols = [RED, ORANGE, YELLOW, GREEN, SKYBLUE, BLUE, VIOLET];
            let base = c + vec2(0.0, s * 0.15);
            for (i, col) in cols.iter().enumerate() {
                let r = s * (0.33 - i as f32 * 0.03);
                let n = 24;
                for k in 0..n {
                    let a0 = std::f32::consts::PI * (1.0 + k as f32 / n as f32);
                    let a1 = std::f32::consts::PI * (1.0 + (k + 1) as f32 / n as f32);
                    draw_line(base.x + a0.cos() * r, base.y + a0.sin() * r, base.x + a1.cos() * r, base.y + a1.sin() * r, s * 0.032, *col);
                }
            }
            // Облачка у концов.
            for x in [-0.3f32, 0.3] {
                draw_circle(base.x + x * s, base.y, s * 0.07, WHITE);
                draw_circle(base.x + x * s + s * 0.06, base.y + s * 0.02, s * 0.05, WHITE);
            }
        }
        Pic::IceCream => {
            draw_triangle(c + vec2(-s * 0.11, -s * 0.02), c + vec2(s * 0.11, -s * 0.02), c + vec2(0.0, s * 0.32), Color::new(0.85, 0.65, 0.35, 1.0));
            draw_circle(c.x, c.y - s * 0.1, s * 0.13, Color::new(1.0, 0.75, 0.85, 1.0));
            draw_circle(c.x - s * 0.04, c.y - s * 0.14, s * 0.03, WHITE);
            draw_circle(c.x + s * 0.02, c.y - s * 0.25, s * 0.035, RED);
        }
        Pic::Balloon => {
            draw_ellipse(c.x, c.y - s * 0.1, s * 0.15, s * 0.19, 0.0, Color::new(0.9, 0.25, 0.35, 1.0));
            draw_circle(c.x - s * 0.05, c.y - s * 0.17, s * 0.035, Color::new(1.0, 0.7, 0.75, 1.0));
            draw_triangle(c + vec2(-s * 0.03, s * 0.1), c + vec2(s * 0.03, s * 0.1), c + vec2(0.0, s * 0.07), Color::new(0.75, 0.15, 0.25, 1.0));
            draw_line(c.x, c.y + s * 0.1, c.x + s * 0.04, c.y + s * 0.35, s * 0.015, Color::new(0.4, 0.4, 0.4, 1.0));
        }
        Pic::Fire(_) => {}
    }
}

/// Подпись снизу в пузыре (у знаков подписи нет — иначе это подсказка).
pub fn pic_caption(pic: Pic, c: Vec2, width: f32, alpha: f32) {
    if pic.is_sign() {
        return;
    }
    caption(pic.word(), c, width, alpha);
}

/// Фон вопроса: полицейский участок — тёмно-синяя стена, плитка.
pub fn draw_station(field: Vec2, ts: f32) {
    draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.07, 0.1, 0.25, 1.0));
    let floor = field.y * 0.62;
    let cell = ts * 2.0;
    let mut y = floor;
    let mut j = 0;
    while y < field.y {
        let mut x = 0.0;
        let mut i = 0;
        while x < field.x {
            let col = if (i + j) % 2 == 0 { Color::new(0.11, 0.14, 0.32, 1.0) } else { Color::new(0.09, 0.12, 0.28, 1.0) };
            draw_rectangle(x, y, cell.min(field.x - x), cell.min(field.y - y), col);
            x += cell;
            i += 1;
        }
        y += cell;
        j += 1;
    }
    draw_rectangle(0.0, floor - ts * 0.15, field.x, ts * 0.15, Color::new(0.2, 0.25, 0.45, 1.0));
}

/// Значок бонуса «Полиция»: золотой значок-звезда на синем.
pub fn draw_badge(c: Vec2, s: f32) {
    draw_circle(c.x, c.y, s * 0.45, Color::new(0.15, 0.3, 0.8, 1.0));
    let gold = Color::new(1.0, 0.82, 0.2, 1.0);
    for k in 0..5 {
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 / 5.0 * std::f32::consts::TAU;
        let tip = c + Vec2::from_angle(a) * s * 0.36;
        let l = c + Vec2::from_angle(a - 0.63) * s * 0.15;
        let r = c + Vec2::from_angle(a + 0.63) * s * 0.15;
        draw_triangle(tip, l, r, gold);
    }
    draw_circle(c.x, c.y, s * 0.15, gold);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Машина (2×2, 4 клетки/с) едет к ближайшему воришке по дорогам;
    /// воришки (2.8 клетки/с) прячутся и убегают. Почти всегда ловит за
    /// отведённое время; когда машина далеко, воришка добегает до укрытия.
    #[test]
    fn chase_is_winnable_and_thieves_hide() {
        let (w, h) = (26, 26);
        let mut caught_runs = 0;
        let mut hid_runs = 0;
        let runs = 30;
        for run in 0..runs {
            let town = fire::Town::quiet();
            let solid = town.layout.solid_tiles();
            let hides = town.layout.hide_cells();
            let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && !solid.contains(&t);
            let fits = |t: IVec2| free(t) && free(t + ivec2(1, 0)) && free(t + ivec2(0, 1)) && free(t + ivec2(1, 1));
            let n = 1 + run % 2;
            let mut car = ivec2(12, 12);
            let mut ch = Chase::with_thieves(w, h, car + ivec2(1, 1), 25.0, n, town, &free);
            let dt = 1.0 / 30.0;
            let mut car_u = 0.0;
            let mut hid = false;
            // Первые 4 с машина стоит — воришки успевают спрятаться.
            let mut t = 0.0;
            while ch.left > 0.0 && ch.thieves.iter().any(|x| x.caught.is_none()) {
                let cc = car.as_vec2() + vec2(1.0, 1.0);
                for k in 0..ch.thieves.len() {
                    if ch.thieves[k].caught.is_some() {
                        continue;
                    }
                    let want = ch.want(k, w, h, car + ivec2(1, 1), &free);
                    ch.thieves[k].m.step(want, 2.8, dt, false, &free);
                    hid |= hides.contains(&ch.thieves[k].m.to);
                    if (ch.thieves[k].m.pos(1.0) - cc).length() < 1.5 {
                        ch.thieves[k].caught = Some(0.0);
                    }
                }
                if t > 4.0 {
                    car_u += 4.0 * dt;
                    while car_u >= 1.0 {
                        car_u -= 1.0;
                        // Шаг к ближайшему воришке по клеткам, где помещается машина.
                        let target = ch.thieves.iter().filter(|x| x.caught.is_none()).map(|x| x.m.to).min_by_key(|p| (*p - car).abs().element_sum());
                        if let Some(goal) = target {
                            let d = multi_dist(w, h, &[goal - ivec2(1, 1), goal - ivec2(0, 1), goal - ivec2(1, 0), goal], &fits);
                            let here = d[(car.x + car.y * w) as usize];
                            if let Some(nb) = Direction::all().iter().map(|dir| car + dir.vector()).filter(|nb| fits(*nb)).min_by_key(|nb| {
                                let v = d[(nb.x + nb.y * w) as usize];
                                if v < 0 { i32::MAX } else { v }
                            }) {
                                if here < 0 || d[(nb.x + nb.y * w) as usize] < here {
                                    car = nb;
                                }
                            }
                        }
                    }
                }
                ch.left -= dt;
                t += dt;
            }
            if ch.thieves.iter().all(|x| x.caught.is_some()) {
                caught_runs += 1;
            }
            if hid {
                hid_runs += 1;
            }
        }
        eprintln!("поймали {caught_runs}, прятались {hid_runs} из {runs}");
        assert!(caught_runs >= runs * 8 / 10, "поймали {caught_runs} из {runs}");
        assert!(hid_runs >= runs / 2, "прятались {hid_runs} из {runs}");
    }

    /// «Ограбили ювелирный» и «Детский сад»: грабитель (незнакомец) один,
    /// ждёт у здания далеко от машины и не бегает; машина далеко — не
    /// выбегает, рядом — выбегает.
    /// Огни светофора на своих местах: красный сверху, жёлтый посередине,
    /// зелёный снизу (как у светофоров в городке).
    #[test]
    fn traffic_light_lamps_in_place() {
        assert_eq!(LIGHTS[0].3, "красный");
        assert_eq!(lamp_of(0), 0);
        assert_eq!(LIGHTS[4].3, "жёлтый");
        assert_eq!(lamp_of(4), 1);
        assert_eq!(LIGHTS[1].3, "зелёный");
        assert_eq!(lamp_of(1), 2);
    }

    #[test]
    fn jewelry_robber_waits_then_runs() {
        let (w, h) = (26, 26);
        let ts = 32.0;
        for run in 0..60 {
            let crime = if run % 2 == 0 { Crime::Jewelry } else { Crime::Kindergarten };
            let town = fire::Town::quiet();
            let solid = town.layout.solid_tiles();
            let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && !solid.contains(&t);
            let car = ivec2(13, 13);
            let mut ch = Chase::new(w, h, car, 25.0, town, &free, crime);
            assert_eq!(ch.crime, crime);
            // Садик — жилой дом, ювелирный — магазин (если есть).
            let lot = ch.town.layout.buildings[ch.shop.unwrap()].lot;
            assert!(if crime == Crime::Kindergarten { lot == Lot::Home } else { lot.burns() });
            assert_eq!(ch.thieves.len(), 1);
            assert!(ch.thieves[0].waiting && ch.shop.is_some());
            let at = ch.thieves[0].m.to;
            assert!(free(at));
            assert_eq!(ch.want(0, w, h, car, &free), None);
            assert!(!ch.release(vec2(-50.0, -50.0) * ts, ts));
            assert!(ch.release(ch.thieves[0].m.pos(ts) + vec2(ts * 2.0, 0.0), ts));
            assert!(!ch.thieves[0].waiting && ch.alarm > 0.0);
        }
    }
}
