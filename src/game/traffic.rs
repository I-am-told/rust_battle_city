//! Машинки на улицах городка и светофоры (пожарный, полицейский, врач).
//!
//! - На нескольких перекрёстках — светофоры: 4 с зелёный по вертикали,
//!   1 с жёлтый, потом так же по горизонтали. Машинки на красный стоят.
//! - Машина ребёнка — пожарная, полиция или скорая: ей можно на красный, и
//!   её все пропускают. Машинка рядом с ней («Пропускаю!») уезжает прочь:
//!   если та впереди — разворачивается, на перекрёстке сворачивает подальше
//!   от неё, едет быстрее и светофоры не ждёт. Помешать машине ребёнка
//!   машинки не могут — она едет сквозь них.
//! - Несколько машинок спокойных цветов ездят по правой полосе: на
//!   перекрёстке выбирают, куда свернуть, друг в друга не въезжают.

use macroquad::prelude::*;
use crate::entities::direction::Direction;
use crate::entities::tank::Tank;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::town::{self, Layout, CELL};

const GREEN: f32 = 4.0;
const YELLOW: f32 = 1.0;
/// Скорость машинок, клеток (обычных) в секунду.
const SPEED: f32 = 2.4;
const CARS: usize = 5;
/// Ближе стольких клеток к машине ребёнка — уступаем ей дорогу.
const YIELD_NEAR: f32 = 3.2;
/// Уступая, едем быстрее во столько раз.
const YIELD_SPEED: f32 = 1.8;
/// Сколько видно «Пропускаю!» над машинкой.
const SAY: f32 = 1.2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Light {
    Green,
    Yellow,
    Red,
}

/// Машинка едет из крупной клетки `from` в соседнюю `to`.
pub struct Car {
    pub from: IVec2,
    pub to: IVec2,
    /// Пройдено, 0..1.
    pub u: f32,
    pub dir: Direction,
    /// Сдвиг к правой полосе (плавно меняется на поворотах), клетки.
    pub off: Vec2,
    pub color: Color,
    /// Сколько стоит (если долго — пропускает только светофор).
    wait: f32,
    /// Уступает дорогу машине ребёнка.
    pub yielding: bool,
    /// «Пропускаю!»: сколько ещё показывать.
    say: f32,
}

pub struct Traffic {
    pub cars: Vec<Car>,
    pub t: f32,
    /// Улицы и светофоры этого городка.
    layout: Layout,
}

fn vertical(d: Direction) -> bool {
    matches!(d, Direction::Up | Direction::Down)
}

/// Свет для едущих по вертикали (`vert`) или по горизонтали в момент `t`.
pub fn light(t: f32, vert: bool) -> Light {
    let cycle = 2.0 * (GREEN + YELLOW);
    let u = t.rem_euclid(cycle);
    let u = if vert { u } else { (u + GREEN + YELLOW) % cycle };
    if u < GREEN {
        Light::Green
    } else if u < GREEN + YELLOW {
        Light::Yellow
    } else {
        Light::Red
    }
}

/// Центр крупной клетки, пиксели.
fn center(c: IVec2, ts: f32) -> Vec2 {
    ((c * CELL).as_vec2() + vec2(1.0, 1.0)) * ts
}

/// Правая полоса: сдвиг от середины дороги (клетки).
fn lane(d: Direction) -> Vec2 {
    let v = d.vector().as_vec2();
    vec2(-v.y, v.x) * 0.5
}

impl Car {
    pub fn pos(&self, ts: f32) -> Vec2 {
        center(self.from, ts).lerp(center(self.to, ts), self.u) + self.off * ts
    }
    fn size(&self, ts: f32) -> Vec2 {
        if vertical(self.dir) { vec2(ts * 0.8, ts * 1.5) } else { vec2(ts * 1.5, ts * 0.8) }
    }
    fn rect(&self, ts: f32) -> Rect {
        let s = self.size(ts);
        let p = self.pos(ts);
        Rect::new(p.x - s.x / 2.0, p.y - s.y / 2.0, s.x, s.y)
    }
    /// Полоска перед машиной — там не должно быть никого.
    fn ahead(&self, ts: f32) -> Rect {
        let r = self.rect(ts);
        let d = self.dir.vector().as_vec2() * ts * 0.9;
        Rect::new(r.x + d.x, r.y + d.y, r.w, r.h)
    }
}

impl Traffic {
    /// Машинки на улицах, подальше от середины (там машина ребёнка).
    pub fn new(layout: &Layout) -> Self {
        let cols = [
            Color::new(0.72, 0.7, 0.62, 1.0),
            Color::new(0.5, 0.58, 0.68, 1.0),
            Color::new(0.66, 0.52, 0.48, 1.0),
            Color::new(0.56, 0.62, 0.52, 1.0),
            Color::new(0.8, 0.8, 0.78, 1.0),
        ];
        let mut spots: Vec<IVec2> = (0..town::GRID * town::GRID)
            .map(|i| ivec2(i % town::GRID, i / town::GRID))
            .filter(|c| layout.road(*c) && (*c - town::START).abs().element_sum() > 2 && !layout.lights.contains(c))
            .collect();
        for i in (1..spots.len()).rev() {
            spots.swap(i, rand::gen_range(0, i + 1));
        }
        let mut cars: Vec<Car> = Vec::new();
        for c in spots {
            if cars.len() == CARS {
                break;
            }
            if cars.iter().any(|o| (o.from - c).abs().element_sum() < 3) {
                continue;
            }
            let dirs = layout.road_dirs(c);
            let Some(&dir) = dirs.get(rand::gen_range(0, dirs.len().max(1))) else { continue };
            cars.push(Car { from: c, to: c + dir.vector(), u: 0.0, dir, off: lane(dir), color: cols[cars.len() % cols.len()], wait: 0.0, yielding: false, say: 0.0 });
        }
        Self { cars, t: 0.0, layout: layout.clone() }
    }

    /// Только светофоры, машинок нет (все стоят у сломанного светофора —
    /// сюжет «Регулировщик»).
    pub fn lights_only(layout: &Layout) -> Self {
        Self { cars: Vec::new(), t: 0.0, layout: layout.clone() }
    }

    /// Перекрёстки со светофорами, пиксели.
    fn crossings(&self, ts: f32) -> Vec<Rect> {
        let s = CELL as f32 * ts;
        self.layout.lights.iter().map(|c| Rect::new((c.x * CELL) as f32 * ts, (c.y * CELL) as f32 * ts, s, s)).collect()
    }

    /// Шаг: свет и машинки. Машину ребёнка (`tank`) никто не держит: ей
    /// можно на красный, машинки ей уступают.
    pub fn step(&mut self, dt: f32, tank: &Tank, ts: f32) {
        self.t += dt;
        let me = Rect::new(tank.pos.x, tank.pos.y, tank.size, tank.size);
        let mc = me.center();
        for i in 0..self.cars.len() {
            let car = &self.cars[i];
            let pos = car.pos(ts);
            let near = (pos - mc).length() < YIELD_NEAR * ts;
            let ahead = car.ahead(ts);
            // Перед перекрёстком со светофором (ещё не въехала) — на
            // красный и жёлтый ждёт (если не уступает дорогу).
            let red = !near && car.u < 0.1 && self.layout.lights.contains(&car.to) && !self.layout.lights.contains(&car.from) && light(self.t, vertical(car.dir)) != Light::Green;
            let someone = !near && car.wait < 3.0 && self.cars.iter().enumerate().any(|(j, o)| j != i && o.rect(ts).overlaps(&ahead));
            let car = &mut self.cars[i];
            car.say = (car.say - dt).max(0.0);
            if near && !car.yielding {
                car.say = SAY;
            }
            car.yielding = near;
            // Машина ребёнка впереди — разворачиваемся.
            if near && (mc - pos).dot(car.dir.vector().as_vec2()) > 0.0 {
                std::mem::swap(&mut car.from, &mut car.to);
                car.u = 1.0 - car.u;
                car.dir = car.dir.opposite();
            }
            let k = (dt * 5.0).min(1.0);
            car.off += (lane(car.dir) - car.off) * k;
            if red || someone {
                car.wait += dt;
                continue;
            }
            car.wait = 0.0;
            let speed = if near { SPEED * YIELD_SPEED } else { SPEED };
            car.u += speed / CELL as f32 * dt;
            if car.u >= 1.0 {
                // Приехала в клетку: куда дальше (назад — только если
                // некуда); уступая — туда, где дальше от машины ребёнка.
                car.u -= 1.0;
                car.from = car.to;
                let dirs = self.layout.road_dirs(car.from);
                let fwd: Vec<Direction> = dirs.iter().copied().filter(|d| *d != car.dir.opposite()).collect();
                let pick = if fwd.is_empty() { dirs } else { fwd };
                let chosen = if near {
                    pick.iter().copied().max_by(|a, b| {
                        let da = (center(car.from + a.vector(), ts) - mc).length();
                        let db = (center(car.from + b.vector(), ts) - mc).length();
                        da.total_cmp(&db)
                    })
                } else {
                    pick.get(rand::gen_range(0, pick.len().max(1))).copied()
                };
                if let Some(d) = chosen {
                    car.dir = d;
                    car.to = car.from + d.vector();
                } else {
                    car.to = car.from;
                }
            }
        }
    }

    /// Светофоры (маленькие, в углах перекрёстка) и машинки; над
    /// уступающей — «Пропускаю!».
    pub fn draw(&self, ts: f32) {
        for c in self.crossings(ts) {
            let (x, y, w) = (c.x, c.y, c.w);
            let m = ts * 0.3;
            // Два светофора: для едущих по вертикали и по горизонтали.
            draw_light(vec2(x + m, y + m), ts, light(self.t, true));
            draw_light(vec2(x + w - m, y + w - m), ts, light(self.t, false));
        }
        for car in &self.cars {
            draw_car(car, ts);
        }
        for car in self.cars.iter().filter(|c| c.say > 0.0) {
            let msg = "Пропускаю!";
            let d = measure_text_nice(msg, None, 26, 1.0);
            // Над машинкой, не за краем поля.
            let fw = (town::GRID * CELL) as f32 * ts;
            let mut p = car.pos(ts) - vec2(d.width / 2.0, ts * 1.3);
            p.x = p.x.clamp(ts * 0.3, fw - d.width - ts * 0.3);
            p.y = p.y.max(d.height + ts * 0.3);
            let a = (car.say / 0.3).min(1.0);
            draw_rectangle(p.x - ts * 0.15, p.y - d.offset_y - ts * 0.1, d.width + ts * 0.3, d.height + ts * 0.2, Color::new(1.0, 1.0, 1.0, 0.85 * a));
            draw_text_nice(msg, p.x, p.y, 26.0, Color::new(0.2, 0.3, 0.2, a));
        }
    }
}

/// Светофор: тёмная коробочка и одна горящая лампа (остальные тусклые).
fn draw_light(p: Vec2, ts: f32, l: Light) {
    draw_rectangle(p.x - ts * 0.14, p.y - ts * 0.34, ts * 0.28, ts * 0.68, Color::new(0.15, 0.15, 0.15, 1.0));
    let dim = Color::new(0.3, 0.3, 0.3, 1.0);
    let lamp = |k: f32, on: bool, c: Color| draw_circle(p.x, p.y + k * ts * 0.2, ts * 0.08, if on { c } else { dim });
    lamp(-1.0, l == Light::Red, Color::new(0.95, 0.25, 0.2, 1.0));
    lamp(0.0, l == Light::Yellow, Color::new(0.95, 0.8, 0.2, 1.0));
    lamp(1.0, l == Light::Green, Color::new(0.3, 0.85, 0.4, 1.0));
}

/// Машинка сверху: кузов, крыша, лобовое стекло.
fn draw_car(car: &Car, ts: f32) {
    let r = car.rect(ts);
    draw_rectangle(r.x + ts * 0.08, r.y + ts * 0.1, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.18));
    draw_rectangle(r.x, r.y, r.w, r.h, car.color);
    let c = car.color;
    let roof = Color::new(c.r * 0.85, c.g * 0.85, c.b * 0.85, 1.0);
    let d = car.dir.vector().as_vec2();
    let center = r.center();
    let long = r.w.max(r.h);
    let short = r.w.min(r.h);
    let rs = if vertical(car.dir) { vec2(short * 0.8, long * 0.4) } else { vec2(long * 0.4, short * 0.8) };
    draw_rectangle(center.x - rs.x / 2.0, center.y - rs.y / 2.0, rs.x, rs.y, roof);
    let g = center + d * long * 0.25;
    let gs = if vertical(car.dir) { vec2(short * 0.75, long * 0.1) } else { vec2(long * 0.1, short * 0.75) };
    draw_rectangle(g.x - gs.x / 2.0, g.y - gs.y / 2.0, gs.x, gs.y, Color::new(0.55, 0.65, 0.72, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lights_never_green_both_ways() {
        let mut t = 0.0;
        let mut saw = [false; 2];
        while t < 30.0 {
            let (v, h) = (light(t, true), light(t, false));
            assert!(!(v != Light::Red && h != Light::Red), "t={t}: {v:?} и {h:?}");
            saw[0] |= v == Light::Green;
            saw[1] |= h == Light::Green;
            t += 0.05;
        }
        assert!(saw[0] && saw[1]);
    }

    /// Машинки едут только по улицам и не стоят вечно.
    #[test]
    fn cars_stay_on_roads_and_move() {
        let ts = 32.0;
        for _ in 0..20 {
            let l = Layout::generate();
            let mut tr = Traffic::new(&l);
            // Машина ребёнка далеко (стоящая на дороге честно задерживает машинки).
            let tank = Tank::new(vec2(-100.0, -100.0) * ts, Direction::Up, 2.0 * ts, 0.0);
            let start: Vec<Vec2> = tr.cars.iter().map(|c| c.pos(ts)).collect();
            let mut moved = vec![0.0f32; tr.cars.len()];
            for _ in 0..(30 * 30) {
                let before: Vec<Vec2> = tr.cars.iter().map(|c| c.pos(ts)).collect();
                tr.step(1.0 / 30.0, &tank, ts);
                for (i, c) in tr.cars.iter().enumerate() {
                    assert!(l.road(c.from) && l.road(c.to), "машинка съехала с дороги");
                    moved[i] += (c.pos(ts) - before[i]).length();
                }
            }
            assert!(!start.is_empty());
            for m in moved {
                assert!(m > ts * 4.0, "машинка почти не ехала: {m}");
            }
        }
    }

    /// Машинки не стоят перед машиной ребёнка: стоит она посреди дороги —
    /// машинки рядом уезжают, а не упираются в неё.
    #[test]
    fn cars_give_way() {
        let ts = 32.0;
        for _ in 0..20 {
            let l = Layout::generate();
            let mut tr = Traffic::new(&l);
            // Машина ребёнка стоит на площади в середине.
            let tank = Tank::new((town::START * CELL).as_vec2() * ts, Direction::Up, 2.0 * ts, 0.0);
            let mc = tank.pos + vec2(ts, ts);
            let mut close = 0;
            for _ in 0..(60 * 30) {
                tr.step(1.0 / 30.0, &tank, ts);
                close += tr.cars.iter().filter(|c| (c.pos(ts) - mc).length() < ts * 1.6).count();
            }
            // Почти никогда не стоят вплотную (только проезжая мимо).
            assert!(close < 60 * 30 / 10, "машинки толпятся у машины ребёнка: {close}");
        }
    }
}
