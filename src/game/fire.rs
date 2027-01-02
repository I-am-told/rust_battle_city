//! Профессия «Пожарный» (бонус «Спасатели», лёгкий режим): танк ребёнка
//! становится пожарной машиной и едет в городок, где горят домики.
//! Выстрел (можно держать) — струя воды. Чтобы ребёнок видел, что
//! справляется:
//! - огонь от воды только уменьшается и сам не разгорается обратно;
//! - потушенный домик больше никогда не загорается;
//! - пожаров всего `FIRES`, загораются по одному (не все сразу): сначала
//!   один, потом ещё по одному, но только пока горит меньше `MAX_BURNING`;
//! - над горящим домиком шкала: сколько он ещё простоит. Горит долго —
//!   постепенно темнеет, трескается, проваливается крыша; за `BURN_TIME`
//!   секунд сгорает совсем (остаются развалины);
//! - сверху ряд значков: потушенные — зелёные, сгоревшие — чёрные,
//!   горящие — красные, ещё не начавшиеся — серые; от машины стрелка к
//!   ближайшему пожару.
//!
//! За каждый не потушенный домик (сгорел или потушила подмога) — штраф
//! монетками (десятая часть копилки, как за ошибку).
//!
//! Вода в баке кончается (полного бака хватает на `TANK` секунд струи):
//! пустой — «Вода кончилась — к гидранту!», стрелка ведёт к ближайшему
//! гидранту; встал рядом — шланг, бак наполняется за `REFILL` секунд.
//!
//! Потушил всё сам — «Потушил все 5 домиков! Молодец!»; сгорело что-то —
//! «Сгорело домиков: N»; пропустил родитель — просто «Потушили!»;
//! вышло время — «Приехала подмога!» и огонь гаснет. Потом вопрос пожарного (читает родитель), верно — награда и домой.
//!
//! Виды пожара (`Scene`, по очереди): горят домики (выше), горит машина
//! (fire/car.rs: тушат пеной, не водой), высокий дом (fire/tower.rs: нужна
//! лестница), спасти ребёнка из окна (fire/rescue.rs), горит трава
//! (fire/field.rs: огонь ползёт к домам), котёнок на дереве (без огня,
//! fire/rescue.rs), дым в доме (fire/smoke.rs: вывести людей), горят
//! мусорные баки (fire/car.rs: маленькие, вода сразу гасит), горит лес
//! (fire/field.rs: помогает вертолёт). После каждого — свой вопрос.
//!
//! Городок (улицы, дома, районы) — в town.rs, сама поездка — в rocket.rs.

use macroquad::prelude::*;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::doctor::{caption, draw_kid};
use super::town::{self, Lot};

mod car;
mod draw;
mod field;
mod flood;
mod icons;
mod rescue;
mod smoke;
mod tower;
pub use car::*;
pub use draw::*;
pub use field::*;
pub use flood::*;
pub use icons::*;
pub use rescue::*;
pub use smoke::*;
pub use tower::*;

/// Вид пожара (по очереди, см. session.rs).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    /// Загораются домики по одному.
    Houses,
    /// Горит машина на улице — тушат пеной.
    Car,
    /// Горит верхний этаж высокого дома — нужна лестница.
    Tower,
    /// В окне горящего высокого дома ребёнок — спасти и отвезти к маме.
    Rescue,
    /// Горит сухая трава, огонь ползёт к домам.
    Grass,
    /// Котёнок на дереве — снять лестницей и отвезти хозяйке (огня нет).
    Kitten,
    /// Дым в доме — вывести людей (ползком в дыму).
    Smoke,
    /// Горят мусорные баки во дворах.
    Bins,
    /// Горит лес — помогает вертолёт.
    Forest,
}

impl Scene {
    pub const ALL: [Scene; 9] = [Scene::Houses, Scene::Car, Scene::Tower, Scene::Rescue, Scene::Grass, Scene::Kitten, Scene::Smoke, Scene::Bins, Scene::Forest];

    /// Вопрос после этого пожара (номер в `QUESTIONS`) — если он свой;
    /// `None` — любой из общих.
    pub fn question(self) -> Option<usize> {
        match self {
            Scene::Houses => None,
            Scene::Car => Some(CAR_QUESTION),
            Scene::Tower => Some(LADDER_QUESTION),
            Scene::Rescue => Some(SMOKE_QUESTION),
            Scene::Grass => Some(MATCHES_QUESTION),
            Scene::Kitten => Some(LADDER_QUESTION),
            Scene::Smoke => Some(CRAWL_QUESTION),
            Scene::Bins => Some(WHO_QUESTION),
            Scene::Forest => Some(WATER_QUESTION),
        }
    }
}

/// Сколько видов пожара.
pub const SCENES: usize = Scene::ALL.len();
/// Общих вопросов (выпадают после любого пожара); дальше — свои у видов.
pub const GENERIC_QUESTIONS: usize = 18;
/// Вопрос после «Горит машина».
const CAR_QUESTION: usize = 18;
/// Вопрос после «Высокий дом» — общий «На чём пожарный забирается высоко?».
const LADDER_QUESTION: usize = 12;
/// Вопрос после «Спасти ребёнка» — общий «В доме дым. Что делать?».
const SMOKE_QUESTION: usize = 1;
/// Вопрос после «Горит трава» — общий «Что нельзя брать детям?» (спички).
const MATCHES_QUESTION: usize = 2;
/// Вопрос после «Дым в доме» — общий «В комнате дым. Как идти?» (ползком).
const CRAWL_QUESTION: usize = 16;
/// Вопрос после «Горят баки» — общий «Кто тушит пожар?».
const WHO_QUESTION: usize = 17;
/// Вопрос после «Горит лес» — общий «Откуда пожарные берут воду?».
const WATER_QUESTION: usize = 14;

/// Картинки-ответы на вопросы пожарного.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    // Новые (вторая девятка вопросов).
    RollKid,
    RunKid,
    SmokeAlarm,
    Station,
    Hospital,
    Shop,
    Ladder,
    Umbrella,
    Rope,
    Stove,
    Hydrant,
    Cup,
    Puddle,
    Swatch(u8),
    Crawl,
    Jump,
    Stand,
    Fireman,
    Cook,
    Clown,
    Extinguisher,
    /// Пена (горящую машину тушат пеной).
    Foam,
    Gas,
    Paper,
    Ball,
    Door,
    Bed,
    Wardrobe,
    Matches,
    Book,
    ToyCar,
    Lid,
    Bucket,
    Blow,
    N112,
    N5,
    N33,
    N777,
    Helmet,
    Crown,
    Bow,
    Panama,
    Socket,
    Soap,
    Towel,
    FireTruck,
    Ambulance,
    Bus,
    Police,
    Iron,
    Pillow,
    Apple,
}

impl Icon {
    pub fn word(self) -> &'static str {
        match self {
            Icon::RollKid => "лечь и кататься",
            Icon::RunKid => "бежать",
            Icon::SmokeAlarm => "датчик дыма",
            Icon::Station => "пожарная часть",
            Icon::Hospital => "больница",
            Icon::Shop => "магазин",
            Icon::Ladder => "лестница",
            Icon::Umbrella => "зонтик",
            Icon::Rope => "скакалка",
            Icon::Stove => "плиту",
            Icon::Hydrant => "гидрант",
            Icon::Cup => "чашка",
            Icon::Puddle => "лужа",
            Icon::Swatch(i) => SWATCHES[i as usize].3,
            Icon::Crawl => "пригнувшись",
            Icon::Jump => "прыгать",
            Icon::Stand => "во весь рост",
            Icon::Fireman => "пожарный",
            Icon::Cook => "повар",
            Icon::Clown => "клоун",
            Icon::Extinguisher => "огнетушитель",
            Icon::Foam => "пена",
            Icon::Gas => "бензин",
            Icon::Paper => "бумага",
            Icon::Ball => "мяч",
            Icon::Door => "выйти на улицу",
            Icon::Bed => "под кровать",
            Icon::Wardrobe => "в шкаф",
            Icon::Matches => "спички",
            Icon::Book => "книжка",
            Icon::ToyCar => "машинка",
            Icon::Lid => "накрыть крышкой",
            Icon::Bucket => "залить водой",
            Icon::Blow => "подуть",
            Icon::N112 => "112",
            Icon::N5 => "5",
            Icon::N33 => "33",
            Icon::N777 => "777",
            Icon::Helmet => "каска",
            Icon::Crown => "корона",
            Icon::Bow => "бантик",
            Icon::Panama => "панамка",
            Icon::Socket => "розетка",
            Icon::Soap => "мыло",
            Icon::Towel => "полотенце",
            Icon::FireTruck => "пожарная",
            Icon::Ambulance => "скорая",
            Icon::Bus => "автобус",
            Icon::Police => "полиция",
            Icon::Iron => "утюг",
            Icon::Pillow => "подушка",
            Icon::Apple => "яблоко",
        }
    }
}

/// Вопросы пожарного: текст и ответы (первый — верный).
/// Цвета для вопроса «Какого цвета пожарная машина?».
const SWATCHES: [(f32, f32, f32, &str); 4] = [(0.9, 0.12, 0.1, "красная"), (0.25, 0.45, 1.0, "синяя"), (0.3, 0.75, 0.35, "зелёная"), (0.95, 0.85, 0.2, "жёлтая")];

pub const QUESTIONS: [(&str, [Icon; 4]); 19] = [
    ("Чем тушат огонь?", [Icon::Extinguisher, Icon::Gas, Icon::Paper, Icon::Ball]),
    ("В доме дым. Что делать?", [Icon::Door, Icon::Bed, Icon::Wardrobe, Icon::Ball]),
    ("Что нельзя брать детям?", [Icon::Matches, Icon::Ball, Icon::Book, Icon::ToyCar]),
    ("Горит масло на сковородке. Что делать?", [Icon::Lid, Icon::Bucket, Icon::Blow, Icon::Paper]),
    ("Какой номер у пожарных?", [Icon::N112, Icon::N5, Icon::N33, Icon::N777]),
    ("Что надевает пожарный?", [Icon::Helmet, Icon::Crown, Icon::Bow, Icon::Panama]),
    ("Что нельзя трогать мокрыми руками?", [Icon::Socket, Icon::Soap, Icon::Towel, Icon::Ball]),
    ("Какая машина едет на пожар?", [Icon::FireTruck, Icon::Ambulance, Icon::Bus, Icon::Police]),
    ("Что горячее — не трогай!", [Icon::Iron, Icon::Pillow, Icon::Apple, Icon::Ball]),
    ("Загорелась одежда. Что делать?", [Icon::RollKid, Icon::RunKid, Icon::Blow, Icon::Ball]),
    ("Что пищит, если в доме дым?", [Icon::SmokeAlarm, Icon::Book, Icon::ToyCar, Icon::Pillow]),
    ("Где пожарные ждут вызова?", [Icon::Station, Icon::Hospital, Icon::Shop, Icon::Bed]),
    ("На чём пожарный забирается высоко?", [Icon::Ladder, Icon::Umbrella, Icon::Rope, Icon::Ball]),
    ("Что выключить, уходя из кухни?", [Icon::Stove, Icon::Book, Icon::Apple, Icon::Pillow]),
    ("Откуда пожарные берут воду?", [Icon::Hydrant, Icon::Cup, Icon::Puddle, Icon::Towel]),
    ("Какого цвета пожарная машина?", [Icon::Swatch(0), Icon::Swatch(1), Icon::Swatch(2), Icon::Swatch(3)]),
    ("В комнате дым. Как идти?", [Icon::Crawl, Icon::Jump, Icon::Stand, Icon::RunKid]),
    ("Кто тушит пожар?", [Icon::Fireman, Icon::Cook, Icon::Clown, Icon::Crown]),
    // Свои вопросы видов пожара (после `GENERIC_QUESTIONS`).
    ("Чем тушат горящую машину?", [Icon::Foam, Icon::Gas, Icon::Paper, Icon::Ball]),
];

// ---------- Сцена: городок с пожаром ----------

/// Домик: левый верхний угол в тайлах (домик — 4×4 тайла), огонь 0..1.
pub struct House {
    /// Здание городка: где, какого размера, что за здание (горят только
    /// домики и магазины).
    pub b: town::Building,
    pub fire: f32,
    /// Потушили: сколько прошло (искорки). Потушенный больше не горит.
    pub out: Option<f32>,
    /// Сколько ещё простоит, пока горит: 1 — целый, 0 — сгорел.
    pub hp: f32,
    /// Сгорел совсем: сколько прошло (дымок над развалинами).
    pub burnt: Option<f32>,
    /// Потушил не ребёнок, а подмога (время вышло).
    pub missed: bool,
}

/// Сколько всего пожаров за выезд и сколько могут гореть сразу.
pub const FIRES: u32 = 5;
const MAX_BURNING: usize = 2;
/// Новый пожар — не раньше, чем через столько секунд после прошлого.
const NEW_FIRE_EVERY: f32 = 8.0;
/// Горящий домик сгорает совсем за столько секунд.
pub const BURN_TIME: f32 = 30.0;

/// Полного бака хватает на столько секунд струи.
pub const TANK: f32 = 6.0;
/// За столько секунд гидрант наполняет пустой бак.
pub const REFILL: f32 = 2.0;
/// Гидрант заправляет, если центр машины ближе стольких клеток.
const HYDRANT_REACH: f32 = 1.8;

/// Капля воды: где, скорость, сколько ещё летит.
pub struct Drop {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    /// Пена, а не вода.
    pub foam: bool,
}

pub struct Town {
    /// Какой пожар.
    pub scene: Scene,
    /// Улицы, дворы, гидранты (каждый выезд — новый городок).
    pub layout: town::Layout,
    /// «Горит машина»: машина и бочка с пеной (клетки).
    pub car: Option<CarFire>,
    /// «Горят баки»: мусорные баки.
    pub bins: Vec<CarFire>,
    pub barrel: Option<Vec2>,
    /// В баке пена (а не вода).
    pub foam: bool,
    /// «Водой машину не потушить!»: сколько ещё показывать.
    pub wrong: f32,
    /// «Высокий дом»: какой из `houses`; лестница 0…1; льют с лестницы;
    /// «Не достать — нужна лестница!» — сколько ещё показывать.
    pub tower: Option<usize>,
    pub ladder: f32,
    pub hosing: bool,
    pub high: f32,
    /// «Спасти ребёнка»: где ребёнок, где мама.
    pub rescue: Option<Rescue>,
    /// «Горит трава»: клетки травы.
    pub field: Option<Field>,
    /// «Дым в доме»: дом, люди, безопасное место.
    pub smoke: Option<Smoke>,
    pub houses: Vec<House>,
    pub drops: Vec<Drop>,
    /// Пар там, куда попала вода.
    pub steam: Vec<(Vec2, f32)>,
    /// Сколько осталось секунд.
    pub left: f32,
    /// Сколько домиков не потушил ребёнок (сгорели или потушила подмога) —
    /// за каждый штраф.
    pub missed: u32,
    /// Пропустил родитель (кнопкой) — без похвалы «Молодец!».
    pub skipped: bool,
    /// Пожар позади («Беда»: в этом городке теперь врач и полиция) — без
    /// ряда значков пожаров и итоговой надписи.
    pub after: bool,
    /// Домики с трещинами (землетрясение в «Беде»): номера в `houses`.
    pub cracks: Vec<usize>,
    /// Наводнение («Беда»): лужи на улицах, их откачивают.
    pub flood: Option<Flood>,
    /// Всё потушено: сколько прошло.
    pub done: Option<f32>,
    /// Капли выпускаются чаще, чем кадры — копим время.
    pub spray: f32,
    /// Сколько пожаров ещё начнётся.
    pub pending: u32,
    /// Через сколько секунд можно начать новый.
    pub next_fire: f32,
    /// Время вышло — приехала подмога.
    pub helped: bool,
    /// Вода в баке, 0…1.
    pub water: f32,
    /// Машина стоит у гидранта и заправляется.
    pub refilling: bool,
    /// «Вода кончилась»: сколько ещё показывать.
    pub dry: f32,
}

impl House {
    /// Прямоугольник здания, пиксели.
    pub fn rect(&self, ts: f32) -> Rect {
        Rect::new(self.b.tile.x as f32 * ts, self.b.tile.y as f32 * ts, self.b.size.x as f32 * ts, self.b.size.y as f32 * ts)
    }
    pub fn lot(&self) -> Lot {
        self.b.lot
    }
}

impl Town {
    /// Новый городок (town.rs). Домики: сначала горит один домик или
    /// магазин. Машина: горит машина на улице, домики не горят.
    pub fn new(time: f32, scene: Scene) -> Self {
        let layout = town::Layout::generate();
        let mut houses: Vec<House> = layout.buildings.iter().map(|b| House { b: b.clone(), fire: 0.0, out: None, hp: 1.0, burnt: None, missed: false }).collect();
        let (mut car, mut barrel, mut pending, mut tower, mut rescue, mut field, mut smoke) = (None, None, FIRES - 1, None, None, None, None);
        let mut bins = Vec::new();
        if scene == Scene::Car {
            let (c, b) = place(&layout);
            car = Some(c);
            barrel = Some(b);
            pending = 0;
        } else if scene == Scene::Bins {
            bins = place_bins(&layout);
            pending = 0;
        } else if scene == Scene::Smoke {
            smoke = place_smoke(&layout, &houses);
            pending = 0;
        } else if scene == Scene::Kitten {
            let tree = place_tree(&layout);
            let mom = place_mom(&layout, Rect::new(tree.x - 1.0, tree.y - 1.0, 2.0, 2.0), 1.0);
            rescue = Some(Rescue { kid: Kid::Window, mom, tree: Some(tree) });
            pending = 0;
        } else if scene == Scene::Forest {
            field = Some(Field::forest(&layout, &houses));
            pending = 0;
        } else if scene == Scene::Grass {
            field = Some(Field::new(&layout, &houses));
            pending = 0;
        } else if scene == Scene::Tower || scene == Scene::Rescue {
            tower = pick_tower(&houses);
            if let Some(i) = tower {
                houses[i].fire = if scene == Scene::Rescue { 0.5 } else { 0.7 };
                if scene == Scene::Rescue {
                    rescue = Some(Rescue { kid: Kid::Window, mom: place_mom(&layout, houses[i].rect(1.0), 1.0), tree: None });
                }
            }
            pending = 0;
        } else {
            let idx: Vec<usize> = (0..houses.len()).filter(|&i| houses[i].lot().burns()).collect();
            if !idx.is_empty() {
                houses[idx[rand::gen_range(0, idx.len())]].fire = 0.6;
            }
        }
        Self {
            scene,
            car,
            bins,
            barrel,
            foam: false,
            wrong: 0.0,
            tower,
            ladder: 0.0,
            hosing: false,
            high: 0.0,
            rescue,
            field,
            smoke,
            layout,
            houses,
            drops: Vec::new(),
            steam: Vec::new(),
            left: time,
            missed: 0,
            skipped: false,
            after: false,
            cracks: Vec::new(),
            flood: None,
            done: None,
            spray: 0.0,
            pending,
            next_fire: NEW_FIRE_EVERY,
            helped: false,
            water: 1.0,
            refilling: false,
            dry: 0.0,
        }
    }

    /// Ближайший гидрант к точке `c` (пиксели) — центр, пиксели.
    pub fn nearest_hydrant(&self, c: Vec2, ts: f32) -> Vec2 {
        self.layout.hydrants.iter().map(|h| *h * ts).min_by(|a, b| (*a - c).length().total_cmp(&(*b - c).length())).unwrap_or(c)
    }

    /// Бак: струя тратит воду, у гидранта — заправка. `spraying` — держат
    /// выстрел. Возвращает, можно ли сейчас лить. Пена: у бочки бак
    /// наполняется пеной; гидрант пену не трогает, пока она есть.
    pub fn tank(&mut self, car: Vec2, spraying: bool, dt: f32, ts: f32) -> bool {
        self.dry = (self.dry - dt).max(0.0);
        self.wrong = (self.wrong - dt).max(0.0);
        let at_barrel = self.barrel.is_some_and(|b| (b * ts - car).length() < FOAM_REACH * ts);
        if at_barrel && (!self.foam || self.water < 1.0) {
            if !self.foam {
                self.foam = true;
                self.water = 0.0;
            }
            self.refilling = true;
            self.water = (self.water + dt / REFILL).min(1.0);
        } else {
            self.refilling = (self.nearest_hydrant(car, ts) - car).length() < HYDRANT_REACH * ts && self.water < 1.0 && !(self.foam && self.water > 0.0);
            if self.refilling {
                self.foam = false;
                self.water = (self.water + dt / REFILL).min(1.0);
            }
        }
        if !spraying {
            return false;
        }
        if self.water <= 0.0 {
            self.dry = 1.5;
            return false;
        }
        self.water = (self.water - dt / TANK).max(0.0);
        true
    }

    pub fn burning(&self) -> usize {
        self.houses.iter().filter(|h| h.fire > 0.0).count()
    }

    /// Горит машина («Горит машина») или бак.
    pub fn car_burning(&self) -> bool {
        self.car.iter().chain(self.bins.iter()).any(|c| c.fire > 0.0)
    }

    /// Время вышло: приехала подмога, всё гаснет (не потушенные ребёнком
    /// — в штраф).
    pub fn help(&mut self) {
        for h in self.houses.iter_mut() {
            if h.fire > 0.0 {
                h.fire = 0.0;
                h.out = Some(0.0);
                h.missed = true;
                self.missed += 1;
            }
        }
        for c in self.car.iter_mut().chain(self.bins.iter_mut()).filter(|c| c.fire > 0.0) {
            c.fire = 0.0;
            c.out = Some(0.0);
            c.missed = true;
            self.missed += 1;
        }
        self.rescue_now();
        self.smoke_now();
        if let Some(f) = self.field.as_mut() {
            f.put_out();
        }
        self.pending = 0;
        // Лужи откачивает подмога (без штрафа — это не пожар).
        if let Some(f) = self.flood.as_mut() {
            f.puddles.clear();
        }
        self.helped = true;
        if self.done.is_none() {
            self.done = Some(0.0);
        }
    }

    /// Родитель пропустил: всё гаснет, как будто потушили сами (без
    /// штрафа).
    pub fn finish(&mut self) {
        for h in self.houses.iter_mut().filter(|h| h.fire > 0.0) {
            h.fire = 0.0;
            h.out = Some(0.0);
        }
        for c in self.car.iter_mut().chain(self.bins.iter_mut()).filter(|c| c.fire > 0.0) {
            c.fire = 0.0;
            c.out = Some(0.0);
        }
        self.rescue_now();
        self.smoke_now();
        if let Some(f) = self.field.as_mut() {
            f.put_out();
        }
        self.pending = 0;
        if let Some(f) = self.flood.as_mut() {
            f.puddles.clear();
        }
        if self.done.is_none() {
            self.done = Some(0.0);
        }
        self.skipped = true;
    }

    /// Сколько сгорело совсем.
    pub fn burnt(&self) -> usize {
        self.houses.iter().filter(|h| h.burnt.is_some()).count()
    }

    /// Городок без пожара (для полицейского).
    pub fn quiet() -> Self {
        let mut t = Self::new(0.0, Scene::Houses);
        for h in t.houses.iter_mut() {
            h.fire = 0.0;
        }
        t.pending = 0;
        t
    }

    /// Шаг: капли летят и гасят; иногда начинается новый пожар.
    /// Возвращает, начался ли новый пожар.
    pub fn step(&mut self, dt: f32, ts: f32) -> bool {
        let rect = |h: &House| h.rect(ts);
        for d in self.drops.iter_mut() {
            d.pos += d.vel * dt;
            d.life -= dt;
            // Горящая трава.
            if let Some(f) = self.field.as_mut() {
                if f.douse(d.pos, ts) {
                    d.life = 0.0;
                    self.steam.push((d.pos, 0.0));
                    continue;
                }
            }
            // Мусорный бак: вода гасит.
            if let Some(b) = self.bins.iter_mut().find(|b| b.burnt.is_none() && b.rect(ts).contains(d.pos)) {
                d.life = 0.0;
                if b.fire > 0.0 {
                    b.fire = (b.fire - 0.05).max(0.0);
                    self.steam.push((d.pos, 0.0));
                    if b.fire <= 0.0 {
                        b.out = Some(0.0);
                    }
                }
                continue;
            }
            // Машина: пена гасит (и остаётся хлопьями), вода — раздувает.
            if let Some(c) = self.car.as_mut().filter(|c| c.burnt.is_none() && c.rect(ts).contains(d.pos)) {
                d.life = 0.0;
                if c.fire > 0.0 {
                    if d.foam {
                        c.fire = (c.fire - 0.02).max(0.0);
                        if c.foam.len() < 40 {
                            c.foam.push(d.pos);
                        }
                        if c.fire <= 0.0 {
                            c.out = Some(0.0);
                        }
                    } else {
                        c.fire = (c.fire + 0.004).min(1.0);
                        self.wrong = 2.0;
                    }
                    self.steam.push((d.pos, 0.0));
                }
                continue;
            }
            if let Some((i, h)) = self.houses.iter_mut().enumerate().find(|(_, h)| rect(h).contains(d.pos)) {
                d.life = 0.0;
                // Высокий дом: снизу до огня не достать.
                if Some(i) == self.tower {
                    if h.fire > 0.0 {
                        self.high = 2.0;
                    }
                    continue;
                }
                if h.fire > 0.0 {
                    h.fire = (h.fire - 0.02).max(0.0);
                    self.steam.push((d.pos, 0.0));
                    if h.fire <= 0.0 {
                        h.out = Some(0.0);
                    }
                }
            }
        }
        self.drops.retain(|d| d.life > 0.0);
        for s in self.steam.iter_mut() {
            s.1 += dt;
        }
        self.steam.retain(|s| s.1 < 0.6);
        // Трава: огонь ползёт; дошёл до домика — домик загорается.
        if let Some(f) = self.field.as_mut() {
            if self.done.is_none() {
                for k in f.step(dt, &self.houses) {
                    let h = &mut self.houses[k];
                    if h.fire <= 0.0 && h.out.is_none() && h.burnt.is_none() {
                        h.fire = 0.45;
                        f.reached = 2.5;
                    }
                }
            }
        }
        // Ребёнок ещё в доме — дом не сгорает совсем.
        let safe = self.kid_inside();
        for (i, h) in self.houses.iter_mut().enumerate() {
            let burn_time = if Some(i) == self.tower { TOWER_BURN } else { BURN_TIME };
            if let Some(o) = &mut h.out {
                *o += dt;
            }
            if let Some(b) = &mut h.burnt {
                *b += dt;
            }
            // Горит — домик понемногу разрушается; кончился — сгорел.
            // (Машина — ниже.)
            if h.fire > 0.0 && self.done.is_none() {
                h.hp -= dt / burn_time;
                if safe && Some(i) == self.tower {
                    h.hp = h.hp.max(SAFE_HP);
                }
                if h.hp <= 0.0 {
                    h.hp = 0.0;
                    h.fire = 0.0;
                    h.burnt = Some(0.0);
                    self.missed += 1;
                }
            }
        }
        for c in self.car.iter_mut().chain(self.bins.iter_mut()) {
            if let Some(o) = &mut c.out {
                *o += dt;
            }
            if let Some(b) = &mut c.burnt {
                *b += dt;
            }
            if c.fire > 0.0 && self.done.is_none() {
                c.hp -= dt / if c.bin { BIN_BURN } else { CAR_BURN };
                if c.hp <= 0.0 {
                    c.hp = 0.0;
                    c.fire = 0.0;
                    c.burnt = Some(0.0);
                    c.foam.clear();
                    self.missed += 1;
                }
            }
        }
        // Новый пожар — только в ещё не горевшем домике и только пока
        // горит меньше `MAX_BURNING`.
        let mut started = false;
        if self.done.is_none() {
            self.next_fire -= dt;
            // Всё горевшее потушено — следующий пожар не заставляет ждать.
            if self.burning() == 0 {
                self.next_fire = self.next_fire.min(1.5);
            }
            if self.pending > 0 && self.next_fire <= 0.0 && self.burning() < MAX_BURNING {
                let calm: Vec<usize> = (0..self.houses.len()).filter(|&i| self.houses[i].lot().burns() && self.houses[i].fire <= 0.0 && self.houses[i].out.is_none() && self.houses[i].burnt.is_none()).collect();
                if calm.is_empty() {
                    self.pending = 0;
                } else {
                    let i = calm[rand::gen_range(0, calm.len())];
                    self.houses[i].fire = 0.45;
                    self.pending -= 1;
                    self.next_fire = NEW_FIRE_EVERY;
                    started = true;
                }
            }
        }
        if self.done.is_none() && self.pending == 0 && self.burning() == 0 && !self.car_burning() && self.rescued() && self.field.as_ref().is_none_or(|f| f.burning() == 0) && self.smoke.as_ref().is_none_or(|s| s.all_safe()) && self.flood.as_ref().is_none_or(|f| f.dry()) {
            self.done = Some(0.0);
        } else if let Some(d) = &mut self.done {
            *d += dt;
        }
        started
    }

    /// Струя: капли из носа машины (`from`) по направлению `dir`.
    pub fn spray(&mut self, from: Vec2, dir: Vec2, dt: f32, ts: f32) {
        self.spray += dt;
        while self.spray > 0.03 {
            self.spray -= 0.03;
            let side = vec2(-dir.y, dir.x) * rand::gen_range(-1.0, 1.0) * ts * 0.8;
            self.drops.push(Drop { pos: from, vel: dir * ts * 11.0 + side, life: 0.6, foam: self.foam });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Гидранты — во дворе (не на дороге и не на здании), и с дороги рядом
    /// до них достаёт шланг.
    #[test]
    fn hydrants_reachable() {
        for _ in 0..100 {
            let l = town::Layout::generate();
            for hy in &l.hydrants {
                let cell = (*hy / town::CELL as f32).floor().as_ivec2();
                assert_eq!(l.at(cell), Some(town::Ground::Yard), "{hy}");
                let ok = (0..town::GRID * town::GRID).map(|i| ivec2(i % town::GRID, i / town::GRID)).filter(|c| l.road(*c)).any(|c| ((c * town::CELL).as_vec2() + vec2(1.0, 1.0) - *hy).length() < HYDRANT_REACH - 0.2);
                assert!(ok, "к гидранту {hy} не подъехать");
            }
        }
    }

    /// Полного бака хватает на `TANK` секунд струи, у гидранта бак
    /// наполняется, вдали — нет.
    #[test]
    fn tank_drains_and_refills() {
        let ts = 32.0;
        let mut town = Town::quiet();
        // Точка подальше от всех гидрантов.
        let far = (0..26 * 26)
            .map(|i| vec2((i % 26) as f32, (i / 26) as f32))
            .max_by(|a, b| {
                let d = |p: &Vec2| town.layout.hydrants.iter().map(|h| (*h - *p).length()).fold(f32::MAX, f32::min);
                d(a).total_cmp(&d(b))
            })
            .unwrap()
            * ts;
        let mut sprayed = 0.0;
        for _ in 0..600 {
            if town.tank(far, true, 0.02, ts) {
                sprayed += 0.02;
            }
        }
        assert!((sprayed - TANK).abs() < 0.1, "{sprayed}");
        assert!(town.water <= 0.0 && town.dry > 0.0);
        let near = town.layout.hydrants[0] * ts + vec2(ts * 0.5, 0.0);
        let mut t = 0.0;
        while town.water < 1.0 && t < 10.0 {
            town.tank(near, false, 0.02, ts);
            t += 0.02;
        }
        assert!((t - REFILL).abs() < 0.1, "{t}");
    }

    /// Никто не тушит: домики загораются по одному (не больше
    /// `MAX_BURNING` сразу), каждый сгорает, все пять — в штраф.
    #[test]
    fn unattended_houses_burn_down_one_by_one() {
        let mut t = Town::new(1000.0, Scene::Houses);
        assert_eq!(t.burning(), 1, "сначала горит один");
        let dt = 0.1;
        let mut time = 0.0;
        while t.done.is_none() && time < 400.0 {
            t.step(dt, 1.0);
            assert!(t.burning() <= MAX_BURNING);
            time += dt;
        }
        assert_eq!(t.burnt(), FIRES as usize);
        assert_eq!(t.missed, FIRES);
    }

    /// Родитель пропустил — без штрафа; время вышло — штраф за горящие.
    #[test]
    fn skip_has_no_fine_help_has() {
        let mut t = Town::new(1000.0, Scene::Houses);
        t.finish();
        assert_eq!(t.missed, 0);
        let mut t = Town::new(1000.0, Scene::Houses);
        t.help();
        assert_eq!(t.missed, 1);
    }

    /// «Горит машина»: машина и бочка — на улице, домики не горят; вода
    /// машину не тушит (только раздувает), пена — тушит; без тушения
    /// машина сгорает — штраф.
    #[test]
    fn car_fire_needs_foam() {
        let ts = 32.0;
        for _ in 0..30 {
            let mut t = Town::new(1000.0, Scene::Car);
            let (cell, barrel) = (t.car.as_ref().unwrap().at, t.barrel.unwrap());
            let road = |p: Vec2| t.layout.road((p / town::CELL as f32).floor().as_ivec2());
            assert!(road(cell) && road(barrel));
            assert_eq!(t.burning(), 0);
            assert_eq!(t.pending, 0);
            // Вода: огонь только растёт.
            // Льём вдоль улицы (с той стороны, куда машина смотрит).
            let dir = if t.car.as_ref().unwrap().size.x > t.car.as_ref().unwrap().size.y { vec2(1.0, 0.0) } else { vec2(0.0, 1.0) };
            let from = cell * ts - dir * ts * 2.5;
            let before = t.car.as_ref().unwrap().fire;
            for _ in 0..30 {
                t.spray(from, dir, 1.0 / 30.0, ts);
                t.step(1.0 / 30.0, ts);
            }
            assert!(t.car.as_ref().unwrap().fire > before && t.wrong > 0.0);
            // У бочки — пена; пеной гасится.
            t.water = 0.0;
            for _ in 0..90 {
                t.tank(barrel * ts, false, 1.0 / 30.0, ts);
            }
            assert!(t.foam && t.water >= 1.0);
            let mut k = 0;
            while t.done.is_none() && k < 900 {
                t.spray(from, dir, 1.0 / 30.0, ts);
                t.step(1.0 / 30.0, ts);
                k += 1;
            }
            assert!(t.car.as_ref().unwrap().out.is_some() && t.missed == 0, "пена не потушила");
        }
        // Никто не тушит — сгорает, штраф.
        let mut t = Town::new(1000.0, Scene::Car);
        let mut k = 0;
        while t.done.is_none() && k < 3000 {
            t.step(1.0 / 30.0, ts);
            k += 1;
        }
        assert!(t.car.as_ref().unwrap().burnt.is_some() && t.missed == 1);
    }

    /// «Высокий дом»: к нему можно подъехать на расстояние лестницы; снизу
    /// струя не тушит; у стены выстрел поднимает лестницу, с лестницы
    /// тушится; не тушить — сгорает за `TOWER_BURN`.
    #[test]
    fn tower_needs_ladder() {
        let ts = 32.0;
        let dt = 1.0 / 30.0;
        for _ in 0..40 {
            let mut t = Town::new(1000.0, Scene::Tower);
            let i = t.tower.expect("высокий дом");
            let r = t.houses[i].rect(ts);
            assert_eq!(t.burning(), 1);
            // Улица рядом со стеной — центр крупной клетки дороги.
            let spot = (0..town::GRID * town::GRID)
                .map(|k| ivec2(k % town::GRID, k / town::GRID))
                .filter(|c| t.layout.road(*c))
                .map(|c| ((c * town::CELL).as_vec2() + vec2(1.0, 1.0)) * ts)
                .find(|p| near_rect(r, *p, LADDER_REACH * ts))
                .expect("к высокому дому не подъехать");
            // Снизу: льём в стену — не гаснет.
            let before = t.houses[i].fire;
            let to = r.center() - spot;
            for _ in 0..30 {
                t.spray(spot, to.normalize(), dt, ts);
                t.step(dt, ts);
            }
            assert!(t.houses[i].fire >= before);
            // Лестница: держим выстрел у стены.
            let mut k = 0;
            while !t.ladder_up() && k < 200 {
                assert!(t.ladder_step(spot, true, dt, ts));
                k += 1;
            }
            assert!(t.ladder_up());
            let mut k = 0;
            while t.done.is_none() && k < 600 {
                t.ladder_step(spot, true, dt, ts);
                t.hose_top(dt, ts);
                t.step(dt, ts);
                k += 1;
            }
            assert!(t.houses[i].out.is_some() && t.missed == 0);
            // Отъехал — лестница складывается.
            for _ in 0..60 {
                t.ladder_step(spot + vec2(100.0, 100.0) * ts, false, dt, ts);
            }
            assert_eq!(t.ladder, 0.0);
        }
        let mut t = Town::new(1000.0, Scene::Tower);
        let mut k = 0;
        while t.done.is_none() && k < 3000 {
            t.step(dt, ts);
            k += 1;
        }
        assert!(t.burnt() == 1 && t.missed == 1);
    }

    /// «Спасти ребёнка»: пока ребёнок в доме, дом не сгорает; лестница —
    /// ребёнок спускается в машину; у мамы — выходит; потом потушили —
    /// конец без штрафа. Мама далеко от дома, на улице.
    #[test]
    fn rescue_kid_then_extinguish() {
        let ts = 32.0;
        let dt = 1.0 / 30.0;
        for _ in 0..30 {
            let mut t = Town::new(1000.0, Scene::Rescue);
            let i = t.tower.unwrap();
            let r = t.houses[i].rect(ts);
            let mom = t.rescue.as_ref().unwrap().mom;
            assert!(t.layout.road((mom / town::CELL as f32).floor().as_ivec2()));
            assert!(!near_rect(r, mom * ts, MOM_REACH * ts));
            // Долго ничего не делать — дом стоит, ребёнок в окне, конца нет.
            for _ in 0..(120 * 30) {
                t.step(dt, ts);
            }
            assert!(t.burnt() == 0 && t.done.is_none() && t.kid_inside());
            let spot = (0..town::GRID * town::GRID)
                .map(|k| ivec2(k % town::GRID, k / town::GRID))
                .filter(|c| t.layout.road(*c))
                .map(|c| ((c * town::CELL).as_vec2() + vec2(1.0, 1.0)) * ts)
                .find(|p| near_rect(r, *p, LADDER_REACH * ts))
                .unwrap();
            let mut k = 0;
            while t.rescue.as_ref().unwrap().kid != Kid::InCar && k < 400 {
                t.ladder_step(spot, true, dt, ts);
                t.rescue_step(spot, dt, ts);
                k += 1;
            }
            assert_eq!(t.rescue.as_ref().unwrap().kid, Kid::InCar);
            assert_eq!(t.rescue_step(mom * ts, dt, ts), Some(RescueEvent::Home));
            assert!(t.rescued() && !t.kid_inside());
            let mut k = 0;
            while t.done.is_none() && k < 900 {
                t.ladder_step(spot, true, dt, ts);
                t.hose_top(dt, ts);
                t.step(dt, ts);
                k += 1;
            }
            assert!(t.done.is_some() && t.missed == 0);
        }
        // Подмога: ребёнок у мамы, дом потушен — с штрафом за дом.
        let mut t = Town::new(1000.0, Scene::Rescue);
        t.help();
        assert!(t.rescued() && t.missed == 1);
    }

    /// «Горит трава»: огонь только на траве и не больше `MAX_TILES` клеток
    /// сразу; капли гасят клетку; без тушения огонь сам кончается (трава
    /// выгорает), иногда успев поджечь домик.
    #[test]
    fn grass_fire_spreads_and_ends() {
        let ts = 32.0;
        let dt = 1.0 / 30.0;
        let mut reached = 0;
        for _ in 0..30 {
            let mut t = Town::new(10000.0, Scene::Grass);
            let f = t.field.as_ref().unwrap();
            assert!(f.burning() >= 2, "огонь не начался");
            let mut k = 0;
            while t.done.is_none() && k < 30 * 1500 {
                t.step(dt, ts);
                let f = t.field.as_ref().unwrap();
                assert!(f.burning() <= MAX_TILES);
                for (i, g) in f.tiles.iter().enumerate() {
                    if matches!(g, Grass::Burning { .. }) {
                        let c = ivec2(i as i32 % FIELD_N, i as i32 / FIELD_N);
                        assert!(matches!(t.layout.at(c / town::CELL), Some(town::Ground::Park) | Some(town::Ground::Yard)));
                    }
                }
                k += 1;
            }
            assert!(t.done.is_some(), "огонь не кончился");
            reached += (t.missed > 0) as i32;
        }
        assert!(reached >= 3, "огонь почти не доходит до домов: {reached}/30");
        // Капли гасят горящую клетку.
        let mut t = Town::new(10000.0, Scene::Grass);
        let p = t.field.as_ref().unwrap().nearest(Vec2::ZERO, ts).unwrap();
        for _ in 0..12 {
            t.field.as_mut().unwrap().douse(p, ts);
        }
        let c = (p / ts).floor().as_ivec2();
        assert_eq!(t.field.as_ref().unwrap().tiles[(c.y * FIELD_N + c.x) as usize], Grass::Wet);
    }

    /// «Котёнок на дереве»: огня нет; к дереву можно подъехать на длину
    /// лестницы; лестница — котёнок в машине; у хозяйки — конец без штрафа.
    #[test]
    fn kitten_from_tree() {
        let ts = 32.0;
        let dt = 1.0 / 30.0;
        for _ in 0..40 {
            let mut t = Town::new(1000.0, Scene::Kitten);
            assert_eq!(t.burning(), 0);
            let (rect, _) = t.ladder_target(ts).expect("дерево");
            let mom = t.rescue.as_ref().unwrap().mom;
            assert!(t.layout.road((mom / town::CELL as f32).floor().as_ivec2()));
            let spot = (0..town::GRID * town::GRID)
                .map(|k| ivec2(k % town::GRID, k / town::GRID))
                .filter(|c| t.layout.road(*c))
                .map(|c| ((c * town::CELL).as_vec2() + vec2(1.0, 1.0)) * ts)
                .find(|p| near_rect(rect, *p, LADDER_REACH * ts))
                .expect("к дереву не подъехать");
            t.step(dt, ts);
            assert!(t.done.is_none());
            let mut k = 0;
            while t.rescue.as_ref().unwrap().kid != Kid::InCar && k < 400 {
                t.ladder_step(spot, true, dt, ts);
                t.rescue_step(spot, dt, ts);
                k += 1;
            }
            assert_eq!(t.rescue_step(mom * ts, dt, ts), Some(RescueEvent::Home));
            t.step(dt, ts);
            assert!(t.done.is_some() && t.missed == 0);
        }
    }

    /// «Дым в доме»: огня нет; к дому можно подъехать; держим выстрел — все
    /// трое выходят и доходят до флажка, конец без штрафа; без выстрела
    /// никто не выходит; подмога выводит всех.
    #[test]
    fn smoke_people_out() {
        let ts = 32.0;
        let dt = 1.0 / 30.0;
        for _ in 0..40 {
            let mut t = Town::new(1000.0, Scene::Smoke);
            assert_eq!(t.burning(), 0);
            let s = t.smoke.as_ref().expect("дом с дымом");
            let r = t.houses[s.house].rect(ts);
            let spot = (0..town::GRID * town::GRID)
                .map(|k| ivec2(k % town::GRID, k / town::GRID))
                .filter(|c| t.layout.road(*c))
                .map(|c| ((c * town::CELL).as_vec2() + vec2(1.0, 1.0)) * ts)
                .find(|p| near_rect(r, *p, LADDER_REACH * ts))
                .expect("к дому не подъехать");
            for _ in 0..90 {
                t.smoke_step(spot, false, dt, ts);
                t.step(dt, ts);
            }
            assert_eq!(t.smoke.as_ref().unwrap().inside, PEOPLE);
            let mut k = 0;
            while t.done.is_none() && k < 600 {
                t.smoke_step(spot, true, dt, ts);
                t.step(dt, ts);
                k += 1;
            }
            assert!(t.done.is_some() && t.missed == 0 && t.smoke.as_ref().unwrap().all_safe());
        }
        let mut t = Town::new(1000.0, Scene::Smoke);
        t.help();
        assert!(t.smoke.as_ref().unwrap().all_safe());
    }

    /// «Горят баки»: три бака во дворах у улицы; вода гасит; не тушить —
    /// сгорают, штраф за каждый.
    #[test]
    fn bins_put_out_with_water() {
        let ts = 32.0;
        let dt = 1.0 / 30.0;
        for _ in 0..40 {
            let mut t = Town::new(1000.0, Scene::Bins);
            assert_eq!(t.bins.len(), BINS);
            for b in &t.bins {
                let c = (b.at / town::CELL as f32).floor().as_ivec2();
                assert!([IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y].iter().any(|d| t.layout.road(c + *d)));
            }
            let targets: Vec<Vec2> = t.bins.iter().map(|b| b.at * ts).collect();
            for p in targets {
                for _ in 0..60 {
                    t.spray(p - vec2(ts * 0.5, 0.0), vec2(1.0, 0.0), dt, ts);
                    t.step(dt, ts);
                }
            }
            assert!(t.done.is_some() && t.missed == 0);
        }
        let mut t = Town::new(1000.0, Scene::Bins);
        let mut k = 0;
        while t.done.is_none() && k < 30 * 100 {
            t.step(dt, ts);
            k += 1;
        }
        assert_eq!(t.missed, BINS as u32);
    }

    /// «Горит лес»: огонь только в сквере-лесу; машина рядом с огнём —
    /// вертолёт прилетает и гасит круг клеток; далеко — не прилетает.
    #[test]
    fn forest_helicopter_helps() {
        let ts = 32.0;
        let dt = 1.0 / 30.0;
        let mut helped = 0;
        for _ in 0..30 {
            let mut t = Town::new(10000.0, Scene::Forest);
            let f = t.field.as_ref().unwrap();
            // Огонь всегда есть (леса нет — горит трава), и только на траве.
            assert!(f.heli.is_some() && f.burning() >= 1);
            for (i, g) in f.tiles.iter().enumerate() {
                if matches!(g, Grass::Burning { .. }) {
                    let c = ivec2(i as i32 % FIELD_N, i as i32 / FIELD_N);
                    assert!(matches!(t.layout.at(c / town::CELL), Some(town::Ground::Park) | Some(town::Ground::Yard)));
                }
            }
            // Машина далеко за полем — вертолёт не летит.
            let far = vec2(-100.0, -100.0) * ts;
            for _ in 0..(30 * 10) {
                assert!(!t.field.as_mut().unwrap().heli_step(far, dt, ts));
            }
            // Машина у огня — прилетает и гасит.
            let car = t.field.as_ref().unwrap().nearest(Vec2::ZERO, ts).unwrap();
            let before = t.field.as_ref().unwrap().burning();
            let mut splashed = false;
            for _ in 0..(30 * 10) {
                splashed |= t.field.as_mut().unwrap().heli_step(car, dt, ts);
            }
            assert!(splashed);
            helped += (t.field.as_ref().unwrap().burning() < before) as i32;
        }
        assert!(helped >= 25, "вертолёт гасит: {helped}/30");
    }

    /// Трава и лес: огонь есть всегда (иначе пожар «кончился» бы сразу).
    #[test]
    fn field_fire_always_starts() {
        for _ in 0..300 {
            for sc in [Scene::Grass, Scene::Forest] {
                let t = Town::new(1000.0, sc);
                assert!(t.field.as_ref().unwrap().burning() >= 1, "{sc:?}: огня нет");
            }
        }
    }

    /// Трава горит только там, куда достаёт струя: каждая клетка травы не
    /// дальше `REACH` от клетки, куда может заехать машина.
    #[test]
    fn grass_only_where_truck_reaches() {
        for _ in 0..60 {
            for sc in [Scene::Grass, Scene::Forest] {
                let t = Town::new(1000.0, sc);
                let solid: std::collections::HashSet<IVec2> = t.layout.solid_tiles().into_iter().collect();
                let f = t.field.as_ref().unwrap();
                for y in 0..FIELD_N {
                    for x in 0..FIELD_N {
                        let c = ivec2(x, y);
                        if !f.grass(c) {
                            continue;
                        }
                        let ok = (-REACH..=REACH).any(|dy| (-REACH..=REACH).any(|dx| {
                            let n = c + ivec2(dx, dy);
                            n.x >= 0 && n.y >= 0 && n.x < FIELD_N && n.y < FIELD_N && !solid.contains(&n)
                        }));
                        assert!(ok, "{sc:?}: трава {c} далеко от дороги");
                    }
                }
            }
        }
    }
}
