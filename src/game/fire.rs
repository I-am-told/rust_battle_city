//! Профессия «Пожарный» (бонус «Пожарная», лёгкий режим): танк ребёнка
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
//! Городок (улицы, дома, районы) — в town.rs, сама поездка — в rocket.rs.

use macroquad::prelude::*;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::doctor::{caption, draw_kid};
use super::town::{self, Lot};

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

pub const QUESTIONS: [(&str, [Icon; 4]); 18] = [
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
}

pub struct Town {
    /// Улицы, дворы, гидранты (каждый выезд — новый городок).
    pub layout: town::Layout,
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
    /// Новый городок (town.rs); сначала горит один домик или магазин.
    pub fn new(time: f32) -> Self {
        let layout = town::Layout::generate();
        let mut houses: Vec<House> = layout.buildings.iter().map(|b| House { b: b.clone(), fire: 0.0, out: None, hp: 1.0, burnt: None, missed: false }).collect();
        let idx: Vec<usize> = (0..houses.len()).filter(|&i| houses[i].lot().burns()).collect();
        if !idx.is_empty() {
            houses[idx[rand::gen_range(0, idx.len())]].fire = 0.6;
        }
        Self {
            layout,
            houses,
            drops: Vec::new(),
            steam: Vec::new(),
            left: time,
            missed: 0,
            skipped: false,
            done: None,
            spray: 0.0,
            pending: FIRES - 1,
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
    /// выстрел. Возвращает, можно ли сейчас лить.
    pub fn tank(&mut self, car: Vec2, spraying: bool, dt: f32, ts: f32) -> bool {
        self.dry = (self.dry - dt).max(0.0);
        self.refilling = (self.nearest_hydrant(car, ts) - car).length() < HYDRANT_REACH * ts && self.water < 1.0;
        if self.refilling {
            self.water = (self.water + dt / REFILL).min(1.0);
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
        self.pending = 0;
        self.helped = true;
        if self.done.is_none() {
            self.done = Some(0.0);
        }
    }

    /// Родитель пропустил: всё гаснет, как будто потушили сами (без
    /// штрафа).
    pub fn finish(&mut self) {
        let (missed, marks): (u32, Vec<bool>) = (self.missed, self.houses.iter().map(|h| h.missed).collect());
        self.help();
        self.missed = missed;
        for (h, m) in self.houses.iter_mut().zip(marks) {
            h.missed = m;
        }
        self.helped = false;
        self.skipped = true;
    }

    /// Сколько сгорело совсем.
    pub fn burnt(&self) -> usize {
        self.houses.iter().filter(|h| h.burnt.is_some()).count()
    }

    /// Городок без пожара (для полицейского).
    pub fn quiet() -> Self {
        let mut t = Self::new(0.0);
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
            if let Some(h) = self.houses.iter_mut().find(|h| rect(h).contains(d.pos)) {
                d.life = 0.0;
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
        for h in self.houses.iter_mut() {
            if let Some(o) = &mut h.out {
                *o += dt;
            }
            if let Some(b) = &mut h.burnt {
                *b += dt;
            }
            // Горит — домик понемногу разрушается; кончился — сгорел.
            if h.fire > 0.0 && self.done.is_none() {
                h.hp -= dt / BURN_TIME;
                if h.hp <= 0.0 {
                    h.hp = 0.0;
                    h.fire = 0.0;
                    h.burnt = Some(0.0);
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
        if self.done.is_none() && self.pending == 0 && self.burning() == 0 {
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
            self.drops.push(Drop { pos: from, vel: dir * ts * 11.0 + side, life: 0.6 });
        }
    }
}

/// Городок: улицы и здания (town.rs), огонь и дым, капли, пар.
pub fn draw_town(town: &Town, field: Vec2, ts: f32, t: f32) {
    town::draw_ground(&town.layout, field, ts);
    for h in &town.houses {
        let r = h.rect(ts);
        // Огонь и дымок — по меньшей стороне здания.
        let (x, y, s) = (r.x + (r.w - r.w.min(r.h)) / 2.0, r.y + (r.h - r.w.min(r.h)) / 2.0, r.w.min(r.h));
        if let Some(b) = h.burnt {
            draw_ruins(h, r, ts, b);
            continue;
        }
        town::draw_building(&h.b, r, ts);
        draw_damage(h, r, ts);
        if h.fire > 0.0 {
            // Крыша в саже, сверху огонь.
            draw_rectangle(r.x + ts * 0.25, r.y + ts * 0.25, r.w - ts * 0.5, r.h - ts * 0.5, Color::new(0.15, 0.1, 0.08, 0.45 * h.fire.min(1.0) + 0.2));
            draw_fire(vec2(x + s * 0.5, y + s * 0.7), s * (0.6 + 0.6 * h.fire), h.fire, t + x * 0.01);
        } else if let Some(o) = h.out {
            // Потушили: белый дымок вверх и звёздочки.
            if o < 1.5 {
                for k in 0..3 {
                    let u = (o + k as f32 * 0.3) / 1.5;
                    draw_circle(x + s * (0.4 + 0.1 * k as f32), y - u * s * 0.5, s * 0.08 * (1.0 + u), Color::new(0.9, 0.9, 0.9, 0.6 * (1.0 - u)));
                }
                for k in 0..5 {
                    let a = k as f32 * 1.26 + o * 2.0;
                    let q = vec2(x + s * 0.5, y + s * 0.5) + vec2(a.cos(), a.sin()) * s * (0.3 + o * 0.3);
                    draw_circle(q.x, q.y, s * 0.03 * (1.5 - o), YELLOW);
                }
            }
        }
    }
    // Гидранты — только у пожарного (полицейскому и врачу они ни к чему).
    if town.left > 0.0 || town.done.is_some() {
        for h in &town.layout.hydrants {
            draw_hydrant(*h * ts, ts);
        }
    }
    for d in &town.drops {
        draw_circle(d.pos.x, d.pos.y, ts * 0.18, Color::new(0.45, 0.75, 1.0, 0.9));
    }
    for (p, a) in &town.steam {
        draw_circle(p.x, p.y - a * ts, ts * 0.3 * (1.0 + a * 2.0), Color::new(1.0, 1.0, 1.0, 0.5 * (1.0 - a / 0.6)));
    }
    // Шкалы «сколько ещё простоит» — над горящими, поверх огня.
    for h in town.houses.iter().filter(|h| h.fire > 0.0) {
        draw_hp_bar(h, h.rect(ts), ts);
    }
    // Ряд значков пожаров сверху.
    draw_fire_row(town, field, ts, t);
    if town.done.is_some() {
        let lost = town.burnt();
        let msg = if town.helped {
            "Приехала подмога!".to_string()
        } else if lost > 0 {
            format!("Сгорело домиков: {lost}")
        } else if town.skipped {
            "Потушили!".to_string()
        } else {
            format!("Потушил все {FIRES} домиков! Молодец!")
        };
        let msg = msg.as_str();
        let full = measure_text_nice(msg, None, 90, 1.0).width;
        let fs = 90.0 * ((field.x - ts * 4.0) / full).min(1.0);
        let d = measure_text_nice(msg, None, fs as u16, 1.0);
        draw_rectangle(field.x / 2.0 - d.width / 2.0 - ts, field.y * 0.45 - d.offset_y - ts * 0.4, d.width + ts * 2.0, d.height + ts * 0.8, Color::new(0.0, 0.0, 0.0, 0.5));
        draw_text_nice(msg, field.x / 2.0 - d.width / 2.0, field.y * 0.45, fs, Color::new(0.5, 0.9, 1.0, 1.0));
    }
}

/// Сверху по центру: значок на каждый пожар — потушенный (зелёный домик
/// с галочкой), горящий (красный домик с огоньком), ещё не начавшийся
/// (серый домик).
fn draw_fire_row(town: &Town, field: Vec2, ts: f32, t: f32) {
    let saved = town.houses.iter().filter(|h| h.out.is_some() && !h.missed).count();
    // Не потушенные ребёнком: сгоревшие и потушенные подмогой.
    let lost = town.missed as usize;
    let burning = town.burning();
    let total = saved + lost + burning + town.pending as usize;
    if total == 0 {
        return;
    }
    let step = ts * 2.2;
    let x0 = field.x / 2.0 - step * (total as f32 - 1.0) / 2.0;
    let y = ts * 1.6;
    draw_rectangle(x0 - step * 0.6, y - ts * 1.0, step * total as f32 + step * 0.2, ts * 2.0, Color::new(0.0, 0.0, 0.0, 0.45));
    for i in 0..total {
        let c = vec2(x0 + i as f32 * step, y);
        let burning_from = saved + lost;
        if (saved..burning_from).contains(&i) {
            // Сгоревший: чёрные развалины.
            let dark = Color::new(0.2, 0.2, 0.22, 1.0);
            draw_rectangle(c.x - ts * 0.55, c.y + ts * 0.3, ts * 1.1, ts * 0.3, dark);
            draw_rectangle(c.x - ts * 0.5, c.y - ts * 0.1, ts * 0.3, ts * 0.45, dark);
            draw_rectangle(c.x + ts * 0.15, c.y + ts * 0.05, ts * 0.35, ts * 0.3, dark);
            continue;
        }
        let (body, roof) = if i < saved {
            (Color::new(0.4, 0.85, 0.4, 1.0), Color::new(0.2, 0.6, 0.25, 1.0))
        } else if i < burning_from + burning {
            (Color::new(1.0, 0.45, 0.3, 1.0), Color::new(0.8, 0.15, 0.1, 1.0))
        } else {
            (Color::new(0.55, 0.55, 0.55, 1.0), Color::new(0.4, 0.4, 0.4, 1.0))
        };
        draw_rectangle(c.x - ts * 0.5, c.y - ts * 0.1, ts, ts * 0.7, body);
        draw_triangle(c + vec2(-ts * 0.7, -ts * 0.05), c + vec2(ts * 0.7, -ts * 0.05), c + vec2(0.0, -ts * 0.7), roof);
        if i < saved {
            draw_line(c.x - ts * 0.3, c.y + ts * 0.2, c.x - ts * 0.05, c.y + ts * 0.45, ts * 0.15, WHITE);
            draw_line(c.x - ts * 0.05, c.y + ts * 0.45, c.x + ts * 0.35, c.y - ts * 0.05, ts * 0.15, WHITE);
        } else if i < burning_from + burning {
            draw_fire(c + vec2(0.0, ts * 0.5), ts * 0.9, 1.0, t + i as f32);
        }
    }
}

/// Шкала над горящим домиком: сколько он ещё простоит (зелёная → красная).
fn draw_hp_bar(h: &House, r: Rect, ts: f32) {
    let (w, hh) = ((r.w * 0.8).max(ts * 2.6), ts * 0.45);
    let (x, y) = (r.x + (r.w - w) / 2.0, r.y - hh - ts * 0.15);
    draw_rectangle(x - 2.0, y - 2.0, w + 4.0, hh + 4.0, Color::new(0.0, 0.0, 0.0, 0.75));
    let k = h.hp.clamp(0.0, 1.0);
    let col = Color::new(1.0 - k * 0.7, 0.25 + k * 0.6, 0.2, 1.0);
    draw_rectangle(x, y, w * k, hh, col);
}

/// Следы огня на доме: чем меньше осталось, тем темнее; потом трещины и
/// провалы в крыше. Потушенный так и остаётся «подпорченным».
fn draw_damage(h: &House, r: Rect, ts: f32) {
    let k = 1.0 - h.hp.clamp(0.0, 1.0);
    if k <= 0.0 {
        return;
    }
    let inner = Rect::new(r.x + ts * 0.25, r.y + ts * 0.25, r.w - ts * 0.5, r.h - ts * 0.5);
    draw_rectangle(inner.x, inner.y, inner.w, inner.h, Color::new(0.1, 0.07, 0.05, 0.5 * k));
    let crack = Color::new(0.08, 0.05, 0.04, 1.0);
    if k > 0.35 {
        let c = inner.center();
        draw_line(inner.x + inner.w * 0.2, inner.y + inner.h * 0.3, c.x, c.y, ts * 0.1, crack);
        draw_line(c.x, c.y, inner.x + inner.w * 0.35, inner.y + inner.h * 0.8, ts * 0.1, crack);
        draw_line(c.x, c.y, inner.x + inner.w * 0.8, inner.y + inner.h * 0.45, ts * 0.08, crack);
    }
    if k > 0.65 {
        // Провалы крыши.
        draw_rectangle(inner.x + inner.w * 0.55, inner.y + inner.h * 0.15, inner.w * 0.25, inner.h * 0.3, Color::new(0.05, 0.03, 0.02, 1.0));
        draw_rectangle(inner.x + inner.w * 0.15, inner.y + inner.h * 0.55, inner.w * 0.2, inner.h * 0.25, Color::new(0.05, 0.03, 0.02, 1.0));
    }
}

/// Сгоревший домик: чёрное пятно, обломки, первые секунды — дымок.
fn draw_ruins(h: &House, r: Rect, ts: f32, since: f32) {
    let inner = Rect::new(r.x + ts * 0.2, r.y + ts * 0.2, r.w - ts * 0.4, r.h - ts * 0.4);
    draw_rectangle(inner.x, inner.y, inner.w, inner.h, Color::new(0.22, 0.2, 0.19, 1.0));
    // Обломки — всегда одни и те же для этого дома.
    let seed = (h.b.tile.x * 31 + h.b.tile.y * 17) as f32;
    for k in 0..7 {
        let u = ((seed + k as f32 * 3.7).sin() * 0.5 + 0.5) * 0.8 + 0.05;
        let v = ((seed * 1.3 + k as f32 * 2.3).cos() * 0.5 + 0.5) * 0.8 + 0.05;
        let (w, hh) = (ts * (0.5 + 0.4 * ((k % 3) as f32)), ts * (0.3 + 0.2 * ((k % 2) as f32)));
        let col = if k % 2 == 0 { Color::new(0.1, 0.09, 0.09, 1.0) } else { Color::new(0.4, 0.33, 0.28, 1.0) };
        draw_rectangle(inner.x + inner.w * u - w / 2.0, inner.y + inner.h * v - hh / 2.0, w, hh, col);
    }
    if since < 4.0 {
        let c = inner.center();
        for k in 0..3 {
            let u = ((since + k as f32 * 0.5) % 1.5) / 1.5;
            draw_circle(c.x + ts * 0.3 * k as f32 - ts * 0.3, c.y - u * ts * 2.0, ts * (0.3 + 0.4 * u), Color::new(0.4, 0.4, 0.42, 0.5 * (1.0 - u) * (1.0 - since / 4.0)));
        }
    }
}

/// Гидрант сверху: красная тумба с крышкой и двумя патрубками.
fn draw_hydrant(c: Vec2, ts: f32) {
    let red = Color::new(0.9, 0.15, 0.12, 1.0);
    draw_circle(c.x + ts * 0.08, c.y + ts * 0.1, ts * 0.32, Color::new(0.0, 0.0, 0.0, 0.3));
    draw_rectangle(c.x - ts * 0.42, c.y - ts * 0.1, ts * 0.84, ts * 0.2, Color::new(0.7, 0.1, 0.08, 1.0));
    draw_circle(c.x, c.y, ts * 0.3, red);
    draw_circle(c.x, c.y, ts * 0.17, Color::new(1.0, 0.45, 0.4, 1.0));
    draw_circle(c.x, c.y, ts * 0.07, Color::new(0.5, 0.05, 0.05, 1.0));
}

/// Бак у машины: шланг к гидранту при заправке, полоска воды над машиной
/// и «Вода кончилась — к гидранту!».
pub fn draw_water(town: &Town, car: Vec2, ts: f32, t: f32) {
    if town.refilling {
        let h = town.nearest_hydrant(car, ts);
        draw_line(h.x, h.y, car.x, car.y, ts * 0.16, Color::new(0.85, 0.85, 0.2, 1.0));
        for k in 0..4 {
            let u = (t * 2.0 + k as f32 / 4.0) % 1.0;
            let p = h.lerp(car, u);
            draw_circle(p.x, p.y, ts * 0.1, Color::new(0.45, 0.75, 1.0, 1.0));
        }
    }
    // Полоска над машиной.
    let (w, hh) = (ts * 1.8, ts * 0.28);
    let p = car - vec2(w / 2.0, ts * 1.55);
    draw_rectangle(p.x - 2.0, p.y - 2.0, w + 4.0, hh + 4.0, Color::new(0.0, 0.0, 0.0, 0.6));
    let col = if town.water < 0.25 { Color::new(1.0, 0.45, 0.3, 1.0) } else { Color::new(0.35, 0.7, 1.0, 1.0) };
    draw_rectangle(p.x, p.y, w * town.water, hh, col);
    let msg = if town.refilling {
        Some(("Заправка водой…", Color::new(0.6, 0.85, 1.0, 1.0)))
    } else if town.dry > 0.0 || (town.water <= 0.0 && town.done.is_none()) {
        Some(("Вода кончилась — к гидранту!", Color::new(1.0, 0.6, 0.4, 1.0)))
    } else {
        None
    };
    if let Some((m, c)) = msg {
        let d = measure_text_nice(m, None, 32, 1.0);
        let q = vec2(car.x - d.width / 2.0, p.y - ts * 0.55);
        draw_rectangle(q.x - ts * 0.2, q.y - d.offset_y - ts * 0.12, d.width + ts * 0.4, d.height + ts * 0.24, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_text_nice(m, q.x, q.y, 32.0, c);
    }
}

/// Стрелка у машины (`from`) к ближайшему горящему домику.
pub fn draw_hint_arrow(town: &Town, from: Vec2, ts: f32, t: f32) {
    if town.done.is_some() {
        return;
    }
    // Воды нет — к гидранту.
    if town.water <= 0.02 && !town.refilling {
        draw_arrow(from, town.nearest_hydrant(from, ts), ts, t);
        return;
    }
    let centre = |h: &House| h.rect(ts).center();
    let Some(h) = town.houses.iter().filter(|h| h.fire > 0.0).min_by(|a, b| (centre(a) - from).length().total_cmp(&(centre(b) - from).length())) else { return };
    draw_arrow(from, centre(h), ts, t);
}

/// Стрелка у машины (`from`) в сторону `to` (если цель близко — нет).
pub fn draw_arrow(from: Vec2, to: Vec2, ts: f32, t: f32) {
    let d = to - from;
    if d.length() < ts * 5.0 {
        return;
    }
    let dir = d.normalize();
    let n = vec2(-dir.y, dir.x);
    let bob = (t * 6.0).sin() * ts * 0.3;
    let tip = from + dir * (ts * 3.2 + bob);
    let col = Color::new(1.0, 0.9, 0.2, 0.95);
    let base = tip - dir * ts * 1.6;
    let neck = tip - dir * ts * 0.4;
    draw_line(base.x, base.y, neck.x, neck.y, ts * 0.35, col);
    draw_triangle(tip, tip - dir * ts * 0.8 + n * ts * 0.6, tip - dir * ts * 0.8 - n * ts * 0.6, col);
}

/// Язычки пламени (`c` — низ огня, `s` — высота).
fn draw_fire(c: Vec2, s: f32, k: f32, t: f32) {
    // Дым сверху.
    for i in 0..3 {
        let u = (t * 0.6 + i as f32 / 3.0) % 1.0;
        draw_circle(c.x + (t * 2.0 + i as f32).sin() * s * 0.1, c.y - s * (0.6 + u * 0.6), s * (0.12 + u * 0.15), Color::new(0.3, 0.3, 0.3, 0.45 * (1.0 - u) * k));
    }
    for (col, w) in [(Color::new(1.0, 0.3, 0.1, 0.95), 1.0f32), (Color::new(1.0, 0.65, 0.1, 0.95), 0.7), (Color::new(1.0, 0.95, 0.4, 0.95), 0.4)] {
        for j in 0..3 {
            let x = (j as f32 - 1.0) * s * 0.18 * w;
            let h = s * w * (0.5 + 0.15 * (t * 9.0 + j as f32 * 2.0).sin());
            draw_triangle(vec2(c.x + x - s * 0.15 * w, c.y), vec2(c.x + x + s * 0.15 * w, c.y), vec2(c.x + x + (t * 7.0 + j as f32).sin() * s * 0.05, c.y - h), col);
        }
    }
}

/// Пожарная машина сверху (`angle` 0 — носом вверх): красная, с
/// лестницей и мигалкой.
pub fn draw_firetruck(c: Vec2, len: f32, angle: f32, t: f32) {
    let (sn, cs) = angle.sin_cos();
    let p = |x: f32, y: f32| c + vec2(x * cs - y * sn, x * sn + y * cs) * len;
    let quad = |a: (f32, f32), b: (f32, f32), col: Color| {
        draw_triangle(p(a.0, a.1), p(b.0, a.1), p(b.0, b.1), col);
        draw_triangle(p(a.0, a.1), p(a.0, b.1), p(b.0, b.1), col);
    };
    for (x, y) in [(-0.27, -0.3), (0.27, -0.3), (-0.27, 0.15), (0.27, 0.15), (-0.27, 0.35), (0.27, 0.35)] {
        quad((x - 0.05, y - 0.07), (x + 0.05, y + 0.07), Color::new(0.15, 0.15, 0.15, 1.0));
    }
    quad((-0.25, -0.5), (0.25, 0.5), Color::new(0.9, 0.12, 0.1, 1.0));
    quad((-0.21, -0.44), (0.21, -0.3), Color::new(0.5, 0.8, 1.0, 1.0));
    // Лестница.
    let grey = Color::new(0.85, 0.85, 0.85, 1.0);
    quad((-0.12, -0.15), (-0.08, 0.45), grey);
    quad((0.08, -0.15), (0.12, 0.45), grey);
    for k in 0..6 {
        let y = -0.12 + k as f32 * 0.1;
        quad((-0.1, y), (0.1, y + 0.025), grey);
    }
    let on = (t * 6.0) as i32 % 2 == 0;
    quad((-0.16, -0.27), (-0.02, -0.2), if on { Color::new(0.3, 0.5, 1.0, 1.0) } else { Color::new(0.1, 0.15, 0.4, 1.0) });
    quad((0.02, -0.27), (0.16, -0.2), if on { Color::new(0.1, 0.15, 0.4, 1.0) } else { Color::new(0.3, 0.5, 1.0, 1.0) });
}

/// Значок бонуса: красная каска пожарного.
pub fn draw_fire_icon(c: Vec2, s: f32, t: f32) {
    draw_fire(c + vec2(0.0, s * 0.42), s * 0.75, 1.0, t);
    let red = Color::new(0.9, 0.12, 0.1, 1.0);
    draw_circle(c.x, c.y + s * 0.08, s * 0.24, red);
    draw_rectangle(c.x - s * 0.36, c.y + s * 0.08, s * 0.72, s * 0.08, red);
    draw_rectangle(c.x - s * 0.04, c.y - s * 0.17, s * 0.08, s * 0.25, Color::new(1.0, 0.85, 0.2, 1.0));
}

/// Машина сбоку (для вопроса «Какая машина едет на пожар?»).
fn side_car(c: Vec2, s: f32, body: Color, long: bool) {
    let w = if long { 0.42 } else { 0.34 };
    draw_rectangle(c.x - s * w, c.y - s * 0.12, s * w * 2.0, s * 0.22, body);
    draw_rectangle(c.x + s * (w - 0.18), c.y - s * 0.24, s * 0.18, s * 0.14, body);
    draw_rectangle(c.x + s * (w - 0.15), c.y - s * 0.21, s * 0.11, s * 0.08, Color::new(0.6, 0.85, 1.0, 1.0));
    for x in [-w + 0.1, w - 0.1] {
        draw_circle(c.x + x * s, c.y + s * 0.11, s * 0.07, Color::new(0.15, 0.15, 0.15, 1.0));
        draw_circle(c.x + x * s, c.y + s * 0.11, s * 0.03, GRAY);
    }
}

fn number(text: &str, c: Vec2, s: f32) {
    let fs = s * 0.42;
    let d = measure_text_nice(text, None, fs as u16, 1.0);
    draw_text_nice(text, c.x - d.width / 2.0, c.y + d.height * 0.35, fs, WHITE);
}

/// Ответ: картинка (центр `c`, размер `s`).
pub fn draw_icon(icon: Icon, c: Vec2, s: f32, t: f32) {
    let c = c - vec2(0.0, s * 0.1);
    let red = Color::new(0.9, 0.15, 0.12, 1.0);
    let grey = Color::new(0.7, 0.7, 0.75, 1.0);
    let wood = Color::new(0.6, 0.4, 0.22, 1.0);
    let skin = Color::new(0.98, 0.8, 0.65, 1.0);
    match icon {
        Icon::Extinguisher => {
            draw_rectangle(c.x - s * 0.09, c.y - s * 0.15, s * 0.18, s * 0.38, red);
            draw_circle(c.x, c.y - s * 0.15, s * 0.09, red);
            draw_rectangle(c.x - s * 0.03, c.y - s * 0.3, s * 0.06, s * 0.08, Color::new(0.2, 0.2, 0.2, 1.0));
            draw_line(c.x + s * 0.03, c.y - s * 0.27, c.x + s * 0.2, c.y - s * 0.12, s * 0.03, Color::new(0.2, 0.2, 0.2, 1.0));
            draw_rectangle(c.x - s * 0.06, c.y - s * 0.02, s * 0.12, s * 0.1, WHITE);
        }
        Icon::Gas => {
            draw_rectangle(c.x - s * 0.17, c.y - s * 0.15, s * 0.34, s * 0.38, Color::new(0.2, 0.55, 0.25, 1.0));
            draw_rectangle(c.x + s * 0.06, c.y - s * 0.24, s * 0.08, s * 0.1, Color::new(0.2, 0.2, 0.2, 1.0));
            draw_line(c.x - s * 0.1, c.y - s * 0.07, c.x + s * 0.1, c.y + s * 0.15, s * 0.025, Color::new(0.1, 0.35, 0.15, 1.0));
            draw_line(c.x + s * 0.1, c.y - s * 0.07, c.x - s * 0.1, c.y + s * 0.15, s * 0.025, Color::new(0.1, 0.35, 0.15, 1.0));
        }
        Icon::Paper => {
            draw_rectangle(c.x - s * 0.16, c.y - s * 0.22, s * 0.32, s * 0.42, WHITE);
            for k in 0..4 {
                let y = c.y - s * 0.12 + k as f32 * s * 0.08;
                draw_line(c.x - s * 0.1, y, c.x + s * 0.1, y, s * 0.015, grey);
            }
        }
        Icon::Ball => {
            draw_circle(c.x, c.y, s * 0.22, Color::new(1.0, 0.5, 0.2, 1.0));
            draw_line(c.x - s * 0.22, c.y, c.x + s * 0.22, c.y, s * 0.025, WHITE);
            draw_line(c.x, c.y - s * 0.22, c.x, c.y + s * 0.22, s * 0.025, WHITE);
        }
        Icon::Door => {
            draw_rectangle(c.x - s * 0.2, c.y - s * 0.28, s * 0.24, s * 0.5, wood);
            draw_circle(c.x - s * 0.0, c.y, s * 0.02, YELLOW);
            let g = Color::new(0.3, 0.9, 0.4, 1.0);
            draw_line(c.x + s * 0.06, c.y, c.x + s * 0.26, c.y, s * 0.04, g);
            draw_triangle(vec2(c.x + s * 0.32, c.y), vec2(c.x + s * 0.22, c.y - s * 0.07), vec2(c.x + s * 0.22, c.y + s * 0.07), g);
        }
        Icon::Bed => {
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.02, s * 0.6, s * 0.1, wood);
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.14, s * 0.05, s * 0.3, wood);
            draw_rectangle(c.x + s * 0.25, c.y - s * 0.06, s * 0.05, s * 0.22, wood);
            draw_rectangle(c.x - s * 0.24, c.y - s * 0.07, s * 0.5, s * 0.06, Color::new(0.8, 0.9, 1.0, 1.0));
            draw_circle(c.x, c.y + s * 0.15, s * 0.05, Color::new(0.98, 0.8, 0.65, 1.0));
        }
        Icon::Wardrobe => {
            draw_rectangle(c.x - s * 0.2, c.y - s * 0.28, s * 0.4, s * 0.52, wood);
            draw_line(c.x, c.y - s * 0.26, c.x, c.y + s * 0.22, s * 0.015, Color::new(0.35, 0.22, 0.1, 1.0));
            for k in [-1.0f32, 1.0] {
                draw_circle(c.x + k * s * 0.04, c.y, s * 0.015, YELLOW);
            }
        }
        Icon::Matches => {
            draw_rectangle(c.x - s * 0.2, c.y - s * 0.02, s * 0.4, s * 0.2, Color::new(0.95, 0.8, 0.3, 1.0));
            for k in 0..3 {
                let x = c.x - s * 0.1 + k as f32 * s * 0.1;
                draw_line(x, c.y - s * 0.02, x + s * 0.03, c.y - s * 0.25, s * 0.025, Color::new(0.9, 0.85, 0.7, 1.0));
                draw_circle(x + s * 0.03, c.y - s * 0.26, s * 0.03, red);
            }
        }
        Icon::Book => {
            draw_rectangle(c.x - s * 0.22, c.y - s * 0.18, s * 0.21, s * 0.36, Color::new(0.3, 0.5, 0.9, 1.0));
            draw_rectangle(c.x + s * 0.01, c.y - s * 0.18, s * 0.21, s * 0.36, Color::new(0.3, 0.5, 0.9, 1.0));
            draw_rectangle(c.x - s * 0.19, c.y - s * 0.15, s * 0.17, s * 0.3, WHITE);
            draw_rectangle(c.x + s * 0.02, c.y - s * 0.15, s * 0.17, s * 0.3, WHITE);
        }
        Icon::ToyCar => side_car(c, s * 0.8, Color::new(0.3, 0.6, 1.0, 1.0), false),
        Icon::Lid => {
            // Сковорода с крышкой.
            draw_ellipse(c.x - s * 0.04, c.y + s * 0.08, s * 0.24, s * 0.08, 0.0, Color::new(0.25, 0.25, 0.28, 1.0));
            draw_line(c.x + s * 0.18, c.y + s * 0.08, c.x + s * 0.38, c.y + s * 0.04, s * 0.04, Color::new(0.25, 0.25, 0.28, 1.0));
            draw_ellipse(c.x - s * 0.04, c.y + s * 0.02, s * 0.25, s * 0.1, 0.0, grey);
            draw_circle(c.x - s * 0.04, c.y - s * 0.08, s * 0.04, Color::new(0.3, 0.3, 0.3, 1.0));
        }
        Icon::Bucket => {
            draw_triangle(vec2(c.x - s * 0.2, c.y - s * 0.15), vec2(c.x + s * 0.2, c.y - s * 0.15), vec2(c.x + s * 0.15, c.y + s * 0.2), Color::new(0.3, 0.6, 0.95, 1.0));
            draw_triangle(vec2(c.x - s * 0.2, c.y - s * 0.15), vec2(c.x - s * 0.15, c.y + s * 0.2), vec2(c.x + s * 0.15, c.y + s * 0.2), Color::new(0.3, 0.6, 0.95, 1.0));
            for k in 0..3 {
                let y = ((t * 1.5 + k as f32 / 3.0) % 1.0) * s * 0.15;
                draw_circle(c.x + s * 0.25, c.y - s * 0.12 + y, s * 0.03, Color::new(0.5, 0.8, 1.0, 1.0));
            }
        }
        Icon::Blow => {
            draw_circle(c.x - s * 0.08, c.y, s * 0.18, Color::new(0.98, 0.8, 0.65, 1.0));
            draw_circle(c.x + s * 0.08, c.y + s * 0.02, s * 0.04, Color::new(0.8, 0.4, 0.4, 1.0));
            for k in 0..3 {
                let y = c.y - s * 0.06 + k as f32 * s * 0.06;
                draw_line(c.x + s * 0.15, y, c.x + s * 0.32, y, s * 0.02, Color::new(0.8, 0.9, 1.0, 1.0));
            }
        }
        Icon::N112 => number("112", c, s),
        Icon::N5 => number("5", c, s),
        Icon::N33 => number("33", c, s),
        Icon::N777 => number("777", c, s),
        Icon::Helmet => {
            draw_circle(c.x, c.y + s * 0.06, s * 0.22, Color::new(0.9, 0.12, 0.1, 1.0));
            draw_rectangle(c.x - s * 0.32, c.y + s * 0.06, s * 0.64, s * 0.07, Color::new(0.9, 0.12, 0.1, 1.0));
            draw_rectangle(c.x - s * 0.04, c.y - s * 0.16, s * 0.08, s * 0.22, Color::new(1.0, 0.85, 0.2, 1.0));
        }
        Icon::Crown => {
            let gold = Color::new(1.0, 0.82, 0.2, 1.0);
            draw_rectangle(c.x - s * 0.22, c.y, s * 0.44, s * 0.12, gold);
            for k in 0..3 {
                let x = c.x - s * 0.22 + k as f32 * s * 0.22;
                draw_triangle(vec2(x, c.y), vec2(x + s * 0.22, c.y), vec2(x + s * 0.11, c.y - s * 0.2), gold);
            }
            draw_circle(c.x, c.y + s * 0.06, s * 0.03, red);
        }
        Icon::Bow => {
            let pink = Color::new(1.0, 0.45, 0.7, 1.0);
            draw_triangle(c, vec2(c.x - s * 0.25, c.y - s * 0.15), vec2(c.x - s * 0.25, c.y + s * 0.15), pink);
            draw_triangle(c, vec2(c.x + s * 0.25, c.y - s * 0.15), vec2(c.x + s * 0.25, c.y + s * 0.15), pink);
            draw_circle(c.x, c.y, s * 0.05, pink);
        }
        Icon::Panama => {
            let col = Color::new(0.95, 0.9, 0.6, 1.0);
            draw_ellipse(c.x, c.y + s * 0.06, s * 0.3, s * 0.07, 0.0, col);
            draw_circle(c.x, c.y + s * 0.02, s * 0.16, col);
            draw_rectangle(c.x - s * 0.16, c.y - s * 0.01, s * 0.32, s * 0.04, Color::new(0.3, 0.6, 1.0, 1.0));
        }
        Icon::Socket => {
            draw_rectangle(c.x - s * 0.2, c.y - s * 0.2, s * 0.4, s * 0.4, WHITE);
            draw_circle(c.x, c.y, s * 0.14, Color::new(0.88, 0.88, 0.9, 1.0));
            for k in [-1.0f32, 1.0] {
                draw_circle(c.x + k * s * 0.06, c.y, s * 0.025, Color::new(0.2, 0.2, 0.2, 1.0));
            }
            draw_triangle(vec2(c.x + s * 0.25, c.y - s * 0.3), vec2(c.x + s * 0.18, c.y - s * 0.12), vec2(c.x + s * 0.3, c.y - s * 0.16), YELLOW);
        }
        Icon::Soap => {
            draw_ellipse(c.x, c.y + s * 0.05, s * 0.22, s * 0.12, 0.0, Color::new(1.0, 0.75, 0.85, 1.0));
            for k in 0..3 {
                draw_circle_lines(c.x - s * 0.1 + k as f32 * s * 0.1, c.y - s * 0.12 - k as f32 * s * 0.04, s * 0.05, 2.0, Color::new(0.8, 0.9, 1.0, 1.0));
            }
        }
        Icon::Towel => {
            draw_rectangle(c.x - s * 0.18, c.y - s * 0.22, s * 0.36, s * 0.44, Color::new(0.4, 0.75, 0.9, 1.0));
            for k in [-0.15f32, 0.15] {
                draw_rectangle(c.x - s * 0.18, c.y + k * s, s * 0.36, s * 0.03, WHITE);
            }
        }
        Icon::FireTruck => {
            side_car(c, s, Color::new(0.9, 0.12, 0.1, 1.0), true);
            draw_line(c.x - s * 0.38, c.y - s * 0.18, c.x + s * 0.15, c.y - s * 0.26, s * 0.03, grey);
            draw_line(c.x - s * 0.38, c.y - s * 0.14, c.x + s * 0.15, c.y - s * 0.22, s * 0.03, grey);
        }
        Icon::Ambulance => {
            side_car(c, s, WHITE, true);
            draw_rectangle(c.x - s * 0.12, c.y - s * 0.07, s * 0.05, s * 0.15, red);
            draw_rectangle(c.x - s * 0.17, c.y - s * 0.02, s * 0.15, s * 0.05, red);
        }
        Icon::Bus => {
            draw_rectangle(c.x - s * 0.4, c.y - s * 0.22, s * 0.8, s * 0.32, Color::new(1.0, 0.8, 0.15, 1.0));
            for k in 0..4 {
                draw_rectangle(c.x - s * 0.35 + k as f32 * s * 0.18, c.y - s * 0.17, s * 0.13, s * 0.1, Color::new(0.6, 0.85, 1.0, 1.0));
            }
            for x in [-0.28f32, 0.28] {
                draw_circle(c.x + x * s, c.y + s * 0.11, s * 0.07, Color::new(0.15, 0.15, 0.15, 1.0));
            }
        }
        Icon::Police => {
            side_car(c, s, Color::new(0.95, 0.95, 0.98, 1.0), false);
            draw_rectangle(c.x - s * 0.34, c.y - s * 0.02, s * 0.68, s * 0.06, Color::new(0.2, 0.35, 0.9, 1.0));
            draw_rectangle(c.x - s * 0.04, c.y - s * 0.2, s * 0.08, s * 0.06, Color::new(0.2, 0.35, 0.9, 1.0));
        }
        Icon::Iron => {
            draw_triangle(vec2(c.x - s * 0.25, c.y + s * 0.12), vec2(c.x + s * 0.25, c.y + s * 0.12), vec2(c.x + s * 0.2, c.y - s * 0.05), grey);
            draw_triangle(vec2(c.x - s * 0.25, c.y + s * 0.12), vec2(c.x - s * 0.15, c.y - s * 0.05), vec2(c.x + s * 0.2, c.y - s * 0.05), grey);
            draw_line(c.x - s * 0.1, c.y - s * 0.05, c.x - s * 0.05, c.y - s * 0.18, s * 0.04, Color::new(0.3, 0.3, 0.35, 1.0));
            draw_line(c.x - s * 0.05, c.y - s * 0.18, c.x + s * 0.15, c.y - s * 0.18, s * 0.04, Color::new(0.3, 0.3, 0.35, 1.0));
            for k in 0..3 {
                let x = c.x - s * 0.15 + k as f32 * s * 0.15;
                let y = (t * 1.5 + k as f32 * 0.3) % 1.0;
                draw_circle(x, c.y - s * 0.25 - y * s * 0.1, s * 0.025, Color::new(1.0, 0.5, 0.3, 1.0 - y));
            }
        }
        Icon::Pillow => draw_ellipse(c.x, c.y, s * 0.28, s * 0.16, 0.0, Color::new(0.9, 0.9, 1.0, 1.0)),
        Icon::Apple => {
            draw_circle(c.x, c.y + s * 0.02, s * 0.18, Color::new(0.9, 0.2, 0.15, 1.0));
            draw_line(c.x, c.y - s * 0.14, c.x + s * 0.03, c.y - s * 0.24, s * 0.025, wood);
            draw_ellipse(c.x + s * 0.08, c.y - s * 0.2, s * 0.06, s * 0.03, 0.0, Color::new(0.3, 0.7, 0.3, 1.0));
        }
        Icon::RollKid => {
            // Лежит на боку, вокруг стрелки «катается».
            draw_kid(c + vec2(0.0, s * 0.08), s * 0.55, false, 0, std::f32::consts::FRAC_PI_2, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
            draw_circle_lines(c.x, c.y + s * 0.08, s * 0.32, 2.0, Color::new(1.0, 1.0, 1.0, 0.7));
            draw_line(c.x - s * 0.3, c.y + s * 0.3, c.x + s * 0.3, c.y + s * 0.3, s * 0.03, Color::new(0.4, 0.7, 0.3, 1.0));
        }
        Icon::RunKid => {
            draw_kid(c, s * 0.6, false, 0, 0.3, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
            for k in 0..3 {
                let y = c.y - s * 0.1 + k as f32 * s * 0.07;
                draw_line(c.x - s * 0.35, y, c.x - s * 0.2, y, s * 0.02, WHITE);
            }
        }
        Icon::SmokeAlarm => {
            draw_circle(c.x, c.y, s * 0.22, Color::new(0.92, 0.92, 0.9, 1.0));
            draw_circle_lines(c.x, c.y, s * 0.15, 2.0, grey);
            draw_circle(c.x + s * 0.08, c.y - s * 0.08, s * 0.03, if (t * 3.0) as i32 % 2 == 0 { red } else { Color::new(0.4, 0.1, 0.1, 1.0) });
            for k in 1..3 {
                draw_circle_lines(c.x, c.y, s * (0.22 + k as f32 * 0.07), 1.5, Color::new(1.0, 1.0, 1.0, 0.4));
            }
        }
        Icon::Station | Icon::Hospital | Icon::Shop => {
            let wall = match icon {
                Icon::Station => Color::new(0.85, 0.25, 0.2, 1.0),
                Icon::Hospital => Color::new(0.92, 0.92, 0.95, 1.0),
                _ => Color::new(0.95, 0.8, 0.45, 1.0),
            };
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.15, s * 0.6, s * 0.38, wall);
            draw_triangle(c + vec2(-s * 0.34, -s * 0.15), c + vec2(s * 0.34, -s * 0.15), c + vec2(0.0, -s * 0.32), Color::new(0.4, 0.4, 0.45, 1.0));
            match icon {
                Icon::Station => {
                    for k in [-1.0f32, 1.0] {
                        draw_rectangle(c.x + k * s * 0.14 - s * 0.11, c.y, s * 0.22, s * 0.23, Color::new(0.3, 0.3, 0.32, 1.0));
                    }
                }
                Icon::Hospital => {
                    draw_rectangle(c.x - s * 0.03, c.y - s * 0.1, s * 0.06, s * 0.18, red);
                    draw_rectangle(c.x - s * 0.09, c.y - s * 0.04, s * 0.18, s * 0.06, red);
                }
                _ => {
                    for k in 0..6 {
                        let col = if k % 2 == 0 { Color::new(0.2, 0.5, 0.9, 1.0) } else { WHITE };
                        draw_rectangle(c.x - s * 0.3 + k as f32 * s * 0.1, c.y - s * 0.1, s * 0.1, s * 0.07, col);
                    }
                    draw_rectangle(c.x - s * 0.06, c.y + s * 0.05, s * 0.12, s * 0.18, wood);
                }
            }
        }
        Icon::Ladder => {
            for k in [-1.0f32, 1.0] {
                draw_line(c.x + k * s * 0.1, c.y - s * 0.3, c.x + k * s * 0.1, c.y + s * 0.25, s * 0.04, grey);
            }
            for k in 0..5 {
                let y = c.y - s * 0.22 + k as f32 * s * 0.11;
                draw_line(c.x - s * 0.1, y, c.x + s * 0.1, y, s * 0.03, grey);
            }
        }
        Icon::Umbrella => {
            draw_triangle(c + vec2(-s * 0.28, -s * 0.02), c + vec2(s * 0.28, -s * 0.02), c + vec2(0.0, -s * 0.26), Color::new(0.3, 0.5, 0.95, 1.0));
            draw_line(c.x, c.y - s * 0.02, c.x, c.y + s * 0.22, s * 0.025, grey);
            draw_circle_lines(c.x - s * 0.04, c.y + s * 0.22, s * 0.04, 2.0, grey);
        }
        Icon::Rope => {
            let col = Color::new(0.9, 0.5, 0.2, 1.0);
            let mut prev = c + vec2(-s * 0.25, -s * 0.1);
            for k in 1..=12 {
                let u = k as f32 / 12.0;
                let p = c + vec2(-s * 0.25 + u * s * 0.5, -s * 0.1 + (u * std::f32::consts::PI).sin() * s * 0.25);
                draw_line(prev.x, prev.y, p.x, p.y, s * 0.02, col);
                prev = p;
            }
            for k in [-1.0f32, 1.0] {
                draw_rectangle(c.x + k * s * 0.25 - s * 0.03, c.y - s * 0.22, s * 0.06, s * 0.14, Color::new(0.3, 0.6, 0.9, 1.0));
            }
        }
        Icon::Stove => {
            draw_rectangle(c.x - s * 0.25, c.y - s * 0.2, s * 0.5, s * 0.42, Color::new(0.9, 0.9, 0.92, 1.0));
            for (x, y) in [(-0.12f32, -0.1f32), (0.12, -0.1), (-0.12, 0.08), (0.12, 0.08)] {
                draw_circle_lines(c.x + x * s, c.y + y * s, s * 0.06, 2.0, Color::new(0.3, 0.3, 0.32, 1.0));
            }
            draw_circle(c.x - s * 0.12, c.y - s * 0.1, s * 0.04, Color::new(1.0, 0.4, 0.1, 0.9));
        }
        Icon::Hydrant => {
            draw_rectangle(c.x - s * 0.08, c.y - s * 0.15, s * 0.16, s * 0.36, red);
            draw_circle(c.x, c.y - s * 0.15, s * 0.08, red);
            draw_rectangle(c.x - s * 0.16, c.y - s * 0.03, s * 0.32, s * 0.07, red);
            draw_rectangle(c.x - s * 0.13, c.y + s * 0.2, s * 0.26, s * 0.04, Color::new(0.5, 0.5, 0.5, 1.0));
        }
        Icon::Cup => {
            draw_rectangle(c.x - s * 0.1, c.y - s * 0.1, s * 0.2, s * 0.22, Color::new(0.95, 0.6, 0.7, 1.0));
            draw_circle_lines(c.x + s * 0.13, c.y, s * 0.05, 3.0, Color::new(0.95, 0.6, 0.7, 1.0));
        }
        Icon::Puddle => {
            draw_ellipse(c.x, c.y + s * 0.1, s * 0.28, s * 0.1, 0.0, Color::new(0.35, 0.55, 0.8, 0.9));
            draw_ellipse(c.x - s * 0.08, c.y + s * 0.08, s * 0.08, s * 0.02, 0.0, Color::new(0.8, 0.9, 1.0, 0.8));
        }
        Icon::Swatch(i) => {
            let (r, g, b, _) = SWATCHES[i as usize];
            draw_circle(c.x, c.y, s * 0.24, Color::new(r, g, b, 1.0));
            draw_circle(c.x - s * 0.08, c.y - s * 0.08, s * 0.05, Color::new(1.0, 1.0, 1.0, 0.4));
        }
        Icon::Crawl => {
            draw_kid(c + vec2(0.0, s * 0.12), s * 0.55, false, 0, 1.2, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
            draw_rectangle(c.x - s * 0.35, c.y - s * 0.3, s * 0.7, s * 0.14, Color::new(0.5, 0.5, 0.5, 0.6));
        }
        Icon::Jump => {
            let up = (t * 4.0).sin().abs() * s * 0.08;
            draw_kid(c - vec2(0.0, up), s * 0.6, false, 1, 0.0, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
        }
        Icon::Stand => draw_kid(c, s * 0.65, false, 0, 0.0, false, Color::new(0.35, 0.55, 0.95, 1.0), skin),
        Icon::Fireman => draw_fireman(c + vec2(0.0, s * 0.05), s * 0.7, true),
        Icon::Cook => super::police::draw_pic(super::police::Pic::Cook, c + vec2(0.0, s * 0.1), s, t),
        Icon::Clown => super::police::draw_pic(super::police::Pic::Clown, c + vec2(0.0, s * 0.1), s, t),
    }
}

/// Фон вопроса: пожарная часть — тёмно-красная стена, плитка на полу.
pub fn draw_station(field: Vec2, ts: f32) {
    draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.24, 0.08, 0.07, 1.0));
    let floor = field.y * 0.62;
    let cell = ts * 2.0;
    let mut y = floor;
    let mut j = 0;
    while y < field.y {
        let mut x = 0.0;
        let mut i = 0;
        while x < field.x {
            let col = if (i + j) % 2 == 0 { Color::new(0.3, 0.12, 0.1, 1.0) } else { Color::new(0.26, 0.1, 0.08, 1.0) };
            draw_rectangle(x, y, cell.min(field.x - x), cell.min(field.y - y), col);
            x += cell;
            i += 1;
        }
        y += cell;
        j += 1;
    }
    draw_rectangle(0.0, floor - ts * 0.15, field.x, ts * 0.15, Color::new(0.45, 0.2, 0.15, 1.0));
}

/// Картинка к вопросу (вверху): пожарный в каске.
pub fn draw_fireman(c: Vec2, s: f32, happy: bool) {
    draw_kid(c, s, false, if happy { 1 } else { 0 }, 0.0, false, Color::new(0.25, 0.25, 0.3, 1.0), Color::new(0.98, 0.8, 0.65, 1.0));
    let h = c + vec2(0.0, -s * 0.36);
    let red = Color::new(0.9, 0.12, 0.1, 1.0);
    draw_circle(h.x, h.y, s * 0.11, red);
    draw_rectangle(h.x - s * 0.17, h.y, s * 0.34, s * 0.04, red);
    draw_rectangle(h.x - s * 0.02, h.y - s * 0.1, s * 0.04, s * 0.1, Color::new(1.0, 0.85, 0.2, 1.0));
    for k in [-0.1f32, 0.0, 0.1] {
        draw_rectangle(c.x + k * s - s * 0.03, c.y + s * 0.02, s * 0.06, s * 0.02, Color::new(1.0, 0.9, 0.2, 1.0));
    }
}

/// Подпись снизу в пузыре (общая с врачом).
pub fn icon_caption(icon: Icon, c: Vec2, width: f32, alpha: f32) {
    // Числа и так видно крупно — подпись не нужна.
    if matches!(icon, Icon::N112 | Icon::N5 | Icon::N33 | Icon::N777) {
        return;
    }
    caption(icon.word(), c, width, alpha);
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
        let mut t = Town::new(1000.0);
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
        let mut t = Town::new(1000.0);
        t.finish();
        assert_eq!(t.missed, 0);
        let mut t = Town::new(1000.0);
        t.help();
        assert_eq!(t.missed, 1);
    }
}
