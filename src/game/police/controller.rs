//! Полиция: «Регулировщик». На перекрёстке сломался светофор (мигает
//! жёлтым), машины стоят. Подъехал поближе — машина полиции
//! останавливается, полицейский выходит на середину перекрёстка с жезлом.
//! Дальше ребёнок жмёт «выстрел» — полицейский машет жезлом, и проезжает
//! одна машина (по очереди с разных сторон). Пропустил всех — «Молодец,
//! регулировщик!». После — вопрос «Какой свет светофора — «стой»?».
//!
//! Машинки на улицах в этом сюжете не ездят — все стоят у сломанного
//! светофора; остальные светофоры работают.

use super::*;

/// Ближе стольких клеток к середине перекрёстка — машина останавливается.
pub const STOP_NEAR: f32 = 6.0;
/// Перекрёсток не ближе стольких крупных клеток к машине (по прямым).
const FAR: i32 = 5;
/// Сколько полицейский идёт на середину перекрёстка.
pub const WALK: f32 = 1.2;
/// Сколько машет жезлом.
const WAVE: f32 = 0.6;
/// Скорость проезжающей машины, клеток в секунду.
const GO_SPEED: f32 = 6.0;
/// Где стоит первая машина в очереди (от середины, клеток) и шаг очереди.
const FIRST: f32 = 1.9;
const GAP: f32 = 1.9;
/// Сколько машин в одной очереди, не больше.
const PER_ARM: usize = 2;

const COLORS: [Color; 5] = [
    Color::new(0.85, 0.75, 0.3, 1.0),
    Color::new(0.35, 0.55, 0.85, 1.0),
    Color::new(0.55, 0.75, 0.4, 1.0),
    Color::new(0.85, 0.5, 0.3, 1.0),
    Color::new(0.65, 0.5, 0.8, 1.0),
];

/// Машина в очереди: с какой стороны (номер в `arms`) и где стоит.
pub struct Waiting {
    arm: usize,
    dist: f32,
    color: Color,
}

/// Проезжающая машина: откуда и сколько проехала.
pub struct Going {
    arm: Direction,
    from: f32,
    u: f32,
    color: Color,
}

pub struct Control {
    /// Перекрёсток (крупная клетка).
    pub at: IVec2,
    /// Откуда едут машины (там стоят очереди).
    pub arms: Vec<Direction>,
    pub waiting: Vec<Waiting>,
    pub going: Vec<Going>,
    /// Сколько машин всего.
    pub total: usize,
    /// Полицейский вышел из машины: откуда (клетки) и сколько идёт.
    pub out: Option<(Vec2, f32)>,
    /// Машет жезлом: сколько ещё.
    pub wave: f32,
    turn: usize,
}

/// Что случилось за кадр.
#[derive(PartialEq, Eq, Debug)]
pub enum CtrlEvent {
    Nothing,
    /// Машина полиции остановилась, полицейский пошёл.
    Stopped,
    /// Махнул — поехала машина.
    Wave,
    /// Все проехали.
    Done,
}

/// Направо от направления `v` (экран: y вниз) — там полоса.
fn right(v: Vec2) -> Vec2 {
    vec2(-v.y, v.x)
}

impl Control {
    /// Самый дальний от машины (`car` — обычная клетка) перекрёсток (лучше
    /// со светофором), где хотя бы с двух сторон есть очередь и проезд
    /// насквозь; нет такого (или все близко) — `None`.
    pub fn place(layout: &town::Layout, car: IVec2) -> Option<Self> {
        let carc = car / town::CELL;
        // Сначала — перекрёстки со светофорами; не подошёл ни один — любой
        // перекрёсток (светофор там «был», теперь сломан).
        let others: Vec<IVec2> = (0..town::GRID * town::GRID)
            .map(|i| ivec2(i % town::GRID, i / town::GRID))
            .filter(|c| layout.road(*c) && layout.road_dirs(*c).len() >= 3 && !layout.lights.contains(c))
            .collect();
        Self::place_among(layout, carc, &layout.lights).or_else(|| Self::place_among(layout, carc, &others))
    }

    fn place_among(layout: &town::Layout, carc: IVec2, cands: &[IVec2]) -> Option<Self> {
        let mut best: Option<(i32, Self)> = None;
        for &at in cands {
            let mut arms = Vec::new();
            let mut slots = Vec::new();
            for d in Direction::all() {
                let v = d.vector();
                // Насквозь: с той стороны тоже улица.
                if !layout.road(at + v) || !layout.road(at - v) {
                    continue;
                }
                let n = (1..=PER_ARM as i32).take_while(|k| layout.road(at + v * *k)).count();
                if n > 0 {
                    arms.push(d);
                    slots.push(n);
                }
            }
            if arms.len() < 2 || slots.iter().sum::<usize>() < 3 {
                continue;
            }
            let far = (at - carc).abs().element_sum();
            if far < FAR || best.as_ref().is_some_and(|(f, _)| *f >= far) {
                continue;
            }
            let mut waiting = Vec::new();
            for (i, n) in slots.iter().enumerate() {
                for k in 0..*n {
                    waiting.push(Waiting { arm: i, dist: FIRST + GAP * k as f32, color: COLORS[waiting.len() % COLORS.len()] });
                }
            }
            let total = waiting.len();
            best = Some((far, Self { at, arms, waiting, going: Vec::new(), total, out: None, wave: 0.0, turn: 0 }));
        }
        best.map(|(_, c)| c)
    }

    /// Середина перекрёстка (обычные клетки).
    pub fn mid(&self) -> Vec2 {
        (self.at * town::CELL).as_vec2() + vec2(1.0, 1.0)
    }

    /// Полицейский на месте (дошёл до середины).
    pub fn ready(&self) -> bool {
        self.out.is_some_and(|(_, t)| t >= WALK)
    }

    /// Все проехали.
    pub fn done(&self) -> bool {
        self.waiting.is_empty() && self.going.is_empty()
    }

    /// Шаг: `car` — центр машины полиции (клетки), `fire` — нажали
    /// «выстрел».
    pub fn step(&mut self, car: Vec2, dt: f32, fire: bool) -> CtrlEvent {
        self.wave = (self.wave - dt).max(0.0);
        let mut ev = CtrlEvent::Nothing;
        match &mut self.out {
            None => {
                if (car - self.mid()).length() < STOP_NEAR {
                    self.out = Some((car, 0.0));
                    return CtrlEvent::Stopped;
                }
                return CtrlEvent::Nothing;
            }
            Some((_, t)) => *t += dt,
        }
        // Проезжающие.
        for g in self.going.iter_mut() {
            g.u += GO_SPEED * dt;
        }
        // Проехала перекрёсток — тает (дальше может стоять машина полиции).
        self.going.retain(|g| g.u < g.from + 3.5);
        // Очереди подтягиваются.
        for a in 0..self.arms.len() {
            for (k, w) in self.waiting.iter_mut().filter(|w| w.arm == a).enumerate() {
                let want = FIRST + GAP * k as f32;
                w.dist = (w.dist - 3.0 * dt).max(want);
            }
        }
        // Махнул — едет первая машина следующей стороны (по кругу).
        if fire && self.ready() && self.going.is_empty() && !self.waiting.is_empty() {
            for k in 0..self.arms.len() {
                let a = (self.turn + k) % self.arms.len();
                if let Some(i) = self.waiting.iter().position(|w| w.arm == a) {
                    let w = self.waiting.remove(i);
                    self.going.push(Going { arm: self.arms[a], from: w.dist, u: 0.0, color: w.color });
                    self.turn = a + 1;
                    self.wave = WAVE;
                    ev = CtrlEvent::Wave;
                    break;
                }
            }
        }
        if ev == CtrlEvent::Nothing && self.done() {
            return CtrlEvent::Done;
        }
        ev
    }

    /// Где полицейский (клетки).
    pub fn officer(&self) -> Option<Vec2> {
        let (from, t) = self.out?;
        Some(from.lerp(self.mid(), (t / WALK).min(1.0)))
    }
}

/// Сломанный светофор (два в углах, мигает жёлтый), машины в очередях и
/// проезжающие, полицейский с жезлом.
pub fn draw_control(c: &Control, ts: f32, t: f32, happy: bool) {
    let m = c.mid() * ts;
    let corner = |k: f32| m + vec2(k, k) * (ts - ts * 0.3);
    for p in [corner(-1.0), corner(1.0)] {
        draw_rectangle(p.x - ts * 0.14, p.y - ts * 0.34, ts * 0.28, ts * 0.68, Color::new(0.15, 0.15, 0.15, 1.0));
        let dim = Color::new(0.3, 0.3, 0.3, 1.0);
        let blink = (t * 2.0).fract() < 0.5;
        draw_circle(p.x, p.y - ts * 0.2, ts * 0.08, dim);
        draw_circle(p.x, p.y, ts * 0.08, if blink { Color::new(0.95, 0.8, 0.2, 1.0) } else { dim });
        draw_circle(p.x, p.y + ts * 0.2, ts * 0.08, dim);
    }
    let dir_of = |d: Direction| d.opposite();
    for w in &c.waiting {
        let d = c.arms[w.arm];
        let v = -d.vector().as_vec2();
        draw_car_top(m + (-v * w.dist + right(v) * 0.5) * ts, dir_of(d), ts, w.color, 1.0);
    }
    for g in &c.going {
        let v = -g.arm.vector().as_vec2();
        let along = g.u - g.from;
        let a = (1.0 - (along - 1.5) / 2.0).clamp(0.0, 1.0);
        draw_car_top(m + (v * along + right(v) * 0.5) * ts, dir_of(g.arm), ts, g.color, a);
    }
    if let Some(o) = c.officer() {
        let p = o * ts;
        draw_officer(p, ts * 2.2, happy);
        // Жезл: полосатая палочка в руке; машет — поднимается.
        let k = if c.wave > 0.0 { (c.wave / WAVE * std::f32::consts::PI).sin() } else { 0.0 };
        let hand = p + vec2(ts * 0.35, -ts * 0.05);
        let ang = 0.6 - k * 1.8;
        let tip = hand + vec2(ang.sin(), -ang.cos()) * ts * 0.9;
        draw_line(hand.x, hand.y, tip.x, tip.y, ts * 0.14, WHITE);
        let mid = hand.lerp(tip, 0.5);
        draw_line(mid.x, mid.y, tip.x, tip.y, ts * 0.14, Color::new(0.1, 0.1, 0.1, 1.0));
        draw_circle(tip.x, tip.y, ts * 0.08, RED);
    }
}

/// Подсказка сверху.
pub fn control_hint(c: &Control, field: Vec2, ts: f32) {
    let passed = c.total - c.waiting.len() - c.going.len();
    if c.out.is_none() {
        hint("Сломался светофор! Едь на перекрёсток", field, ts);
    } else if c.ready() {
        hint(&format!("Пропускай машины: жми «выстрел». Проехали {passed} из {}", c.total), field, ts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// В двухстах городках перекрёсток почти всегда находится; машины не
    /// стоят на зданиях и друг на друге; пока полицейский не на месте —
    /// никто не едет; потом по нажатию — по одной, все проезжают.
    #[test]
    fn controller_lets_all_cars_through() {
        let mut placed = 0;
        for _ in 0..200 {
            let town = fire::Town::quiet();
            let l = &town.layout;
            let Some(mut c) = Control::place(l, ivec2(12, 12)) else { continue };
            placed += 1;
            assert!(c.total >= 3);
            let solid = l.solid_tiles();
            for w in &c.waiting {
                let v = -c.arms[w.arm].vector().as_vec2();
                let p = c.mid() - v * w.dist + right(v) * 0.5;
                assert!(!solid.contains(&p.floor().as_ivec2()), "машина на здании");
            }
            // Далеко — ничего, нажатия не считаются.
            assert_eq!(c.step(vec2(-50.0, -50.0), 0.1, true), CtrlEvent::Nothing);
            let near = c.mid() + vec2(STOP_NEAR - 0.5, 0.0);
            assert_eq!(c.step(near, 0.1, true), CtrlEvent::Stopped);
            assert_eq!(c.step(near, 0.1, true), CtrlEvent::Nothing);
            let mut t = 0.0;
            let mut waves = 0;
            let mut done = false;
            while t < 60.0 && !done {
                match c.step(near, 0.05, true) {
                    CtrlEvent::Wave => {
                        waves += 1;
                        assert!(c.going.len() == 1);
                    }
                    CtrlEvent::Done => done = true,
                    _ => {}
                }
                t += 0.05;
            }
            assert!(done);
            assert_eq!(waves, c.total);
        }
        assert!(placed >= 190, "перекрёсток нашёлся только в {placed} из 200");
    }
}
