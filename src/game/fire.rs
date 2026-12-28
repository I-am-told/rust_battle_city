//! Профессия «Пожарный» (бонус «Пожарная», лёгкий режим): танк ребёнка
//! становится пожарной машиной и едет в городок, где горят домики.
//! Выстрел (можно держать) — струя воды. Чтобы ребёнок видел, что
//! справляется:
//! - огонь от воды только уменьшается и сам не разгорается обратно;
//! - потушенный домик больше никогда не загорается;
//! - пожаров всего `FIRES`: сначала три, потом ещё по одному, но только
//!   пока горит меньше трёх;
//! - сверху ряд значков: потушенные — зелёные, горящие — красные, ещё
//!   не начавшиеся — серые; от машины стрелка к ближайшему пожару.
//!
//! Потушили всё — «Потушили!»; вышло время — «Приехала подмога!» и огонь
//! гаснет. Потом вопрос пожарного (читает родитель), верно — награда и домой.
//!
//! Сама поездка — в rocket.rs.

use macroquad::prelude::*;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::doctor::{caption, draw_kid};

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
    ("Чем пожарный забирается высоко?", [Icon::Ladder, Icon::Umbrella, Icon::Rope, Icon::Ball]),
    ("Что выключить, уходя из кухни?", [Icon::Stove, Icon::Book, Icon::Apple, Icon::Pillow]),
    ("Откуда пожарные берут воду?", [Icon::Hydrant, Icon::Cup, Icon::Puddle, Icon::Towel]),
    ("Какого цвета пожарная машина?", [Icon::Swatch(0), Icon::Swatch(1), Icon::Swatch(2), Icon::Swatch(3)]),
    ("В комнате дым. Как идти?", [Icon::Crawl, Icon::Jump, Icon::Stand, Icon::RunKid]),
    ("Кто тушит пожар?", [Icon::Fireman, Icon::Cook, Icon::Clown, Icon::Crown]),
];

// ---------- Сцена: городок с пожаром ----------

/// Домик: левый верхний угол в тайлах (домик — 4×4 тайла), огонь 0..1.
pub struct House {
    pub tile: IVec2,
    pub fire: f32,
    pub color: Color,
    /// Потушили: сколько прошло (искорки). Потушенный больше не горит.
    pub out: Option<f32>,
}

/// Сколько всего пожаров за выезд и сколько горят сразу.
pub const FIRES: u32 = 5;
const START_FIRES: usize = 3;
/// Новый пожар — не раньше, чем через столько секунд после прошлого.
const NEW_FIRE_EVERY: f32 = 5.0;

pub const HOUSE: i32 = 4;

/// Капля воды: где, скорость, сколько ещё летит.
pub struct Drop {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
}

pub struct Town {
    pub houses: Vec<House>,
    pub drops: Vec<Drop>,
    /// Пар там, куда попала вода.
    pub steam: Vec<(Vec2, f32)>,
    /// Сколько осталось секунд.
    pub left: f32,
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
}

impl Town {
    /// Домики по сетке 3×3 (средний ряд — без центра, там машина),
    /// сначала горят три.
    pub fn new(time: f32) -> Self {
        let cols = [Color::new(0.95, 0.85, 0.55, 1.0), Color::new(0.7, 0.85, 1.0, 1.0), Color::new(1.0, 0.75, 0.75, 1.0), Color::new(0.8, 1.0, 0.75, 1.0)];
        let mut houses = Vec::new();
        for (k, (x, y)) in [(3, 3), (11, 3), (19, 3), (3, 11), (19, 11), (3, 19), (11, 19), (19, 19)].into_iter().enumerate() {
            houses.push(House { tile: ivec2(x, y), fire: 0.0, color: cols[k % cols.len()], out: None });
        }
        let mut idx: Vec<usize> = (0..houses.len()).collect();
        for i in (1..idx.len()).rev() {
            idx.swap(i, rand::gen_range(0, i + 1));
        }
        for &i in idx.iter().take(START_FIRES) {
            houses[i].fire = 0.6;
        }
        Self {
            houses,
            drops: Vec::new(),
            steam: Vec::new(),
            left: time,
            done: None,
            spray: 0.0,
            pending: FIRES - START_FIRES as u32,
            next_fire: NEW_FIRE_EVERY,
            helped: false,
        }
    }

    pub fn burning(&self) -> usize {
        self.houses.iter().filter(|h| h.fire > 0.0).count()
    }

    /// Время вышло: приехала подмога, всё гаснет.
    pub fn help(&mut self) {
        for h in self.houses.iter_mut() {
            if h.fire > 0.0 {
                h.fire = 0.0;
                h.out = Some(0.0);
            }
        }
        self.pending = 0;
        self.helped = true;
        if self.done.is_none() {
            self.done = Some(0.0);
        }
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
        let rect = |h: &House| Rect::new(h.tile.x as f32 * ts, h.tile.y as f32 * ts, HOUSE as f32 * ts, HOUSE as f32 * ts);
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
        }
        // Новый пожар — только в ещё не горевшем домике и только пока
        // горит меньше трёх.
        let mut started = false;
        if self.done.is_none() {
            self.next_fire -= dt;
            // Всё горевшее потушено — следующий пожар не заставляет ждать.
            if self.burning() == 0 {
                self.next_fire = self.next_fire.min(1.5);
            }
            if self.pending > 0 && self.next_fire <= 0.0 && self.burning() < START_FIRES {
                let calm: Vec<usize> = (0..self.houses.len()).filter(|&i| self.houses[i].fire <= 0.0 && self.houses[i].out.is_none()).collect();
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

/// Городок: трава, дорожки, домики с огнём и дымом, капли, пар.
pub fn draw_town(town: &Town, field: Vec2, ts: f32, t: f32) {
    draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.35, 0.62, 0.3, 1.0));
    // Дорожки между домиками.
    let road = Color::new(0.55, 0.55, 0.58, 1.0);
    for k in [8.0f32, 16.0] {
        draw_rectangle(0.0, k * ts, field.x, ts * 2.5, road);
        draw_rectangle(k * ts, 0.0, ts * 2.5, field.y, road);
    }
    for h in &town.houses {
        let (x, y, s) = (h.tile.x as f32 * ts, h.tile.y as f32 * ts, HOUSE as f32 * ts);
        // Дом: стены, крыша, окна, дверь.
        draw_rectangle(x + s * 0.1, y + s * 0.4, s * 0.8, s * 0.6, h.color);
        draw_triangle(vec2(x, y + s * 0.42), vec2(x + s, y + s * 0.42), vec2(x + s * 0.5, y + s * 0.02), Color::new(0.75, 0.25, 0.2, 1.0));
        let glow = if h.fire > 0.0 { Color::new(1.0, 0.6, 0.2, 1.0) } else { Color::new(0.6, 0.85, 1.0, 1.0) };
        draw_rectangle(x + s * 0.2, y + s * 0.52, s * 0.2, s * 0.18, glow);
        draw_rectangle(x + s * 0.6, y + s * 0.52, s * 0.2, s * 0.18, glow);
        draw_rectangle(x + s * 0.42, y + s * 0.72, s * 0.16, s * 0.28, Color::new(0.45, 0.28, 0.15, 1.0));
        if h.fire > 0.0 {
            draw_fire(vec2(x + s * 0.5, y + s * 0.45), s * (0.5 + 0.6 * h.fire), h.fire, t + x * 0.01);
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
    for d in &town.drops {
        draw_circle(d.pos.x, d.pos.y, ts * 0.18, Color::new(0.45, 0.75, 1.0, 0.9));
    }
    for (p, a) in &town.steam {
        draw_circle(p.x, p.y - a * ts, ts * 0.3 * (1.0 + a * 2.0), Color::new(1.0, 1.0, 1.0, 0.5 * (1.0 - a / 0.6)));
    }
    // Ряд значков пожаров сверху.
    draw_fire_row(town, field, ts, t);
    if town.done.is_some() {
        let msg = if town.helped { "Приехала подмога!" } else { "Потушили!" };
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
    let saved = town.houses.iter().filter(|h| h.out.is_some()).count();
    let burning = town.burning();
    let total = saved + burning + town.pending as usize;
    if total == 0 {
        return;
    }
    let step = ts * 2.2;
    let x0 = field.x / 2.0 - step * (total as f32 - 1.0) / 2.0;
    let y = ts * 1.6;
    draw_rectangle(x0 - step * 0.6, y - ts * 1.0, step * total as f32 + step * 0.2, ts * 2.0, Color::new(0.0, 0.0, 0.0, 0.45));
    for i in 0..total {
        let c = vec2(x0 + i as f32 * step, y);
        let (body, roof) = if i < saved {
            (Color::new(0.4, 0.85, 0.4, 1.0), Color::new(0.2, 0.6, 0.25, 1.0))
        } else if i < saved + burning {
            (Color::new(1.0, 0.45, 0.3, 1.0), Color::new(0.8, 0.15, 0.1, 1.0))
        } else {
            (Color::new(0.55, 0.55, 0.55, 1.0), Color::new(0.4, 0.4, 0.4, 1.0))
        };
        draw_rectangle(c.x - ts * 0.5, c.y - ts * 0.1, ts, ts * 0.7, body);
        draw_triangle(c + vec2(-ts * 0.7, -ts * 0.05), c + vec2(ts * 0.7, -ts * 0.05), c + vec2(0.0, -ts * 0.7), roof);
        if i < saved {
            draw_line(c.x - ts * 0.3, c.y + ts * 0.2, c.x - ts * 0.05, c.y + ts * 0.45, ts * 0.15, WHITE);
            draw_line(c.x - ts * 0.05, c.y + ts * 0.45, c.x + ts * 0.35, c.y - ts * 0.05, ts * 0.15, WHITE);
        } else if i < saved + burning {
            draw_fire(c + vec2(0.0, ts * 0.5), ts * 0.9, 1.0, t + i as f32);
        }
    }
}

/// Стрелка у машины (`from`) к ближайшему горящему домику.
pub fn draw_hint_arrow(town: &Town, from: Vec2, ts: f32, t: f32) {
    if town.done.is_some() {
        return;
    }
    let centre = |h: &House| (h.tile.as_vec2() + HOUSE as f32 / 2.0) * ts;
    let Some(h) = town.houses.iter().filter(|h| h.fire > 0.0).min_by(|a, b| (centre(a) - from).length().total_cmp(&(centre(b) - from).length())) else { return };
    let d = centre(h) - from;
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
