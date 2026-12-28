//! Машины на дорогах городка и светофоры (пожарный, полицейский, врач).
//!
//! - На четырёх перекрёстках вокруг площади — светофоры: 4 с зелёный по
//!   вертикали, 1 с жёлтый, потом так же по горизонтали.
//! - Машина ребёнка на красный и жёлтый на перекрёсток не въедет — стоит
//!   у зебры, над ней «Красный — стоим!». Уже въехал — спокойно проезжает.
//! - Маленькие машинки ездят по правой полосе прямо (уехала за край —
//!   появляется с другой стороны), на красный стоят, друг в друга и в
//!   машину ребёнка не въезжают. Машина ребёнка сквозь них тоже не едет.

use macroquad::prelude::*;
use crate::entities::direction::Direction;
use crate::entities::tank::Tank;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::town;

const GREEN: f32 = 4.0;
const YELLOW: f32 = 1.0;
/// Скорость машинок, клеток в секунду.
const SPEED: f32 = 2.4;
const CARS: usize = 8;
/// Сколько показываем «Красный — стоим!».
const WARN: f32 = 1.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Light {
    Green,
    Yellow,
    Red,
}

pub struct Car {
    /// Центр, пиксели.
    pub pos: Vec2,
    pub dir: Direction,
    pub color: Color,
    /// Сколько стоит (если долго — пропускает только светофор).
    wait: f32,
}

pub struct Traffic {
    pub cars: Vec<Car>,
    pub t: f32,
    /// «Красный — стоим!»: сколько ещё показывать.
    pub warn: f32,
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

/// Перекрёсток со светофором, пиксели.
fn crossings(ts: f32) -> Vec<Rect> {
    town::lit_crossings().into_iter().map(|c| Rect::new(c.x as f32 * ts, c.y as f32 * ts, ts * 2.0, ts * 2.0)).collect()
}

impl Car {
    fn size(&self, ts: f32) -> Vec2 {
        if vertical(self.dir) { vec2(ts * 0.8, ts * 1.5) } else { vec2(ts * 1.5, ts * 0.8) }
    }
    fn rect(&self, ts: f32) -> Rect {
        let s = self.size(ts);
        Rect::new(self.pos.x - s.x / 2.0, self.pos.y - s.y / 2.0, s.x, s.y)
    }
    /// Полоска перед машиной — там не должно быть никого.
    fn ahead(&self, ts: f32) -> Rect {
        let r = self.rect(ts);
        let d = self.dir.vector().as_vec2() * ts * 0.9;
        Rect::new(r.x + d.x, r.y + d.y, r.w, r.h)
    }
}

impl Traffic {
    /// Машинки по полосам, не друг на друге.
    pub fn new(ts: f32, w: i32) -> Self {
        let roads = town::road_lines();
        let cols = [
            Color::new(0.95, 0.85, 0.25, 1.0),
            Color::new(0.3, 0.75, 0.95, 1.0),
            Color::new(0.95, 0.5, 0.75, 1.0),
            Color::new(0.55, 0.85, 0.35, 1.0),
            Color::new(0.95, 0.6, 0.2, 1.0),
            Color::new(0.75, 0.55, 0.95, 1.0),
        ];
        let mut cars: Vec<Car> = Vec::new();
        let mut tries = 0;
        while cars.len() < CARS && tries < 400 {
            tries += 1;
            let k = roads[rand::gen_range(0, roads.len())] as f32;
            let along = rand::gen_range(1.0, w as f32 - 1.0) * ts;
            let dir = [Direction::Up, Direction::Down, Direction::Left, Direction::Right][rand::gen_range(0, 4)];
            // Правая полоса: вниз — левая клетка, вверх — правая; вправо —
            // нижняя, влево — верхняя.
            let lane = match dir {
                Direction::Down | Direction::Left => k + 0.5,
                Direction::Up | Direction::Right => k + 1.5,
            } * ts;
            let pos = if vertical(dir) { vec2(lane, along) } else { vec2(along, lane) };
            let car = Car { pos, dir, color: cols[cars.len() % cols.len()], wait: 0.0 };
            // Не на других и не на площади в середине (там машина ребёнка).
            let r = car.rect(ts);
            let mid = Rect::new(ts * 10.0, ts * 10.0, ts * 6.0, ts * 6.0);
            if cars.iter().any(|c| c.rect(ts).overlaps(&expand(r, ts * 0.8))) || mid.overlaps(&r) {
                continue;
            }
            cars.push(car);
        }
        Self { cars, t: 0.0, warn: 0.0 }
    }

    /// Шаг: свет, машинки, и не пустить машину ребёнка на красный или
    /// сквозь машинки (тогда она возвращается туда, где была до кадра).
    /// Возвращает true, если только что остановили на красный.
    pub fn step(&mut self, dt: f32, tank: &mut Tank, field: Vec2, ts: f32) -> bool {
        self.t += dt;
        self.warn = (self.warn - dt).max(0.0);
        let me = Rect::new(tank.pos.x, tank.pos.y, tank.size, tank.size);
        let was = Rect::new(tank.prev_pos.x, tank.prev_pos.y, tank.size, tank.size);
        let mut stopped_red = false;
        let mut blocked = false;
        if tank.pos != tank.prev_pos {
            let vert = (tank.pos.y - tank.prev_pos.y).abs() > (tank.pos.x - tank.prev_pos.x).abs();
            for c in crossings(ts) {
                if light(self.t, vert) != Light::Green && inner(c, ts).overlaps(&me) && !inner(c, ts).overlaps(&was) {
                    blocked = true;
                    stopped_red = true;
                }
            }
            if self.cars.iter().any(|c| shrink(c.rect(ts), ts * 0.1).overlaps(&me)) && !self.cars.iter().any(|c| shrink(c.rect(ts), ts * 0.1).overlaps(&was)) {
                blocked = true;
            }
        }
        if blocked {
            tank.pos = tank.prev_pos;
            tank.slide_target = None;
        }
        let first = stopped_red && self.warn <= 0.0;
        if stopped_red {
            self.warn = WARN;
        }
        // Машинки.
        let me = Rect::new(tank.pos.x, tank.pos.y, tank.size, tank.size);
        let lit = crossings(ts);
        for i in 0..self.cars.len() {
            let car = &self.cars[i];
            let ahead = car.ahead(ts);
            let red = light(self.t, vertical(car.dir)) != Light::Green && lit.iter().any(|c| inner(*c, ts).overlaps(&ahead) && !inner(*c, ts).overlaps(&car.rect(ts)));
            let someone = me.overlaps(&ahead) || (car.wait < 3.0 && self.cars.iter().enumerate().any(|(j, o)| j != i && o.rect(ts).overlaps(&ahead)));
            let car = &mut self.cars[i];
            if red || someone {
                car.wait += dt;
                continue;
            }
            car.wait = 0.0;
            car.pos += car.dir.vector().as_vec2() * SPEED * ts * dt;
            // За краем — с другой стороны.
            let m = ts * 1.5;
            if car.pos.x < -m {
                car.pos.x = field.x + m;
            } else if car.pos.x > field.x + m {
                car.pos.x = -m;
            }
            if car.pos.y < -m {
                car.pos.y = field.y + m;
            } else if car.pos.y > field.y + m {
                car.pos.y = -m;
            }
        }
        first
    }

    /// Светофоры (на каждом углу — для едущих к нему), машинки и надпись
    /// над машиной ребёнка, если она стоит на красный.
    pub fn draw(&self, tank_center: Vec2, ts: f32) {
        for c in crossings(ts) {
            let (x, y, w) = (c.x, c.y, c.w);
            // Угол у въезда: сверху и снизу — вертикальный свет, слева и
            // справа — горизонтальный.
            draw_light(vec2(x - ts * 0.4, y - ts * 0.5), ts, light(self.t, true));
            draw_light(vec2(x + w + ts * 0.4, y + w + ts * 0.5), ts, light(self.t, true));
            draw_light(vec2(x - ts * 0.4, y + w + ts * 0.5), ts, light(self.t, false));
            draw_light(vec2(x + w + ts * 0.4, y - ts * 0.5), ts, light(self.t, false));
        }
        for car in &self.cars {
            draw_car(car, ts);
        }
        if self.warn > 0.0 {
            let msg = "Красный — стоим!";
            let d = measure_text_nice(msg, None, 36, 1.0);
            let p = tank_center - vec2(d.width / 2.0, ts * 1.6);
            draw_rectangle(p.x - ts * 0.2, p.y - d.offset_y - ts * 0.15, d.width + ts * 0.4, d.height + ts * 0.3, Color::new(0.0, 0.0, 0.0, 0.6));
            draw_text_nice(msg, p.x, p.y, 36.0, Color::new(1.0, 0.4, 0.35, 1.0));
        }
    }
}

/// Перекрёсток чуть меньше (чтобы стоящий у зебры не считался въехавшим).
fn inner(r: Rect, ts: f32) -> Rect {
    shrink(r, ts * 0.05)
}

fn shrink(r: Rect, k: f32) -> Rect {
    Rect::new(r.x + k, r.y + k, r.w - 2.0 * k, r.h - 2.0 * k)
}

fn expand(r: Rect, k: f32) -> Rect {
    shrink(r, -k)
}

fn draw_light(p: Vec2, ts: f32, l: Light) {
    draw_rectangle(p.x - ts * 0.2, p.y - ts * 0.5, ts * 0.4, ts * 1.0, Color::new(0.1, 0.1, 0.1, 1.0));
    let dim = |r: f32, g: f32, b: f32| Color::new(r * 0.3, g * 0.3, b * 0.3, 1.0);
    let on = |r: f32, g: f32, b: f32| Color::new(r, g, b, 1.0);
    let (red, yel, grn) = ((1.0, 0.2, 0.15), (1.0, 0.85, 0.1), (0.2, 1.0, 0.35));
    let pick = |c: (f32, f32, f32), lit: bool| if lit { on(c.0, c.1, c.2) } else { dim(c.0, c.1, c.2) };
    draw_circle(p.x, p.y - ts * 0.3, ts * 0.12, pick(red, l == Light::Red));
    draw_circle(p.x, p.y, ts * 0.12, pick(yel, l == Light::Yellow));
    draw_circle(p.x, p.y + ts * 0.3, ts * 0.12, pick(grn, l == Light::Green));
}

/// Машинка сверху: кузов, крыша, стёкла, фары.
fn draw_car(car: &Car, ts: f32) {
    let r = car.rect(ts);
    draw_rectangle(r.x + ts * 0.1, r.y + ts * 0.12, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.3));
    draw_rectangle(r.x, r.y, r.w, r.h, car.color);
    let c = car.color;
    let roof = Color::new(c.r * 0.75, c.g * 0.75, c.b * 0.75, 1.0);
    let glass = Color::new(0.6, 0.85, 1.0, 1.0);
    let d = car.dir.vector().as_vec2();
    let center = r.center();
    let long = r.w.max(r.h);
    let short = r.w.min(r.h);
    // Крыша посередине, лобовое стекло — по ходу.
    let rs = if vertical(car.dir) { vec2(short * 0.8, long * 0.4) } else { vec2(long * 0.4, short * 0.8) };
    draw_rectangle(center.x - rs.x / 2.0, center.y - rs.y / 2.0, rs.x, rs.y, roof);
    let g = center + d * long * 0.25;
    let gs = if vertical(car.dir) { vec2(short * 0.75, long * 0.1) } else { vec2(long * 0.1, short * 0.75) };
    draw_rectangle(g.x - gs.x / 2.0, g.y - gs.y / 2.0, gs.x, gs.y, glass);
    let side = vec2(-d.y, d.x) * short * 0.3;
    for k in [-1.0f32, 1.0] {
        let f = center + d * long * 0.47 + side * k;
        draw_circle(f.x, f.y, ts * 0.08, Color::new(1.0, 1.0, 0.8, 1.0));
    }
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
}
