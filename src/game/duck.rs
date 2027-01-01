//! «Утёнок догоняет маму» — зверёк с колеса «Зверята» (runner_show.rs).
//!
//! Утка с утятами уже перешла две дороги и ждёт у пруда, ребёнок —
//! отставший утёнок внизу. Через каждую дорогу — зебра. Утёнок на зебре
//! или у неё — машины останавливаются и пропускают («Машины пропускают
//! утёнка!»). Полез через дорогу не по зебре — машина бибикает и сбивает
//! утёнка (он кувыркается, над ним звёздочки; игра кончилась, награды
//! нет). Дошёл до мамы — «Утёнок с мамой!», награда и монетка.
//!
//! Пара к экстренным машинам в городке: там пропускают ребёнка за рулём,
//! здесь — маленького на зебре.
//!
//! У каждой зебры — светофор для пешеходов (красный человечек сверху,
//! зелёный снизу; перед красным зелёный мигает). Зелёный — машины стоят
//! у зебры, утёнок переходит. Красный — машины едут; утёнок на зебру не
//! заходит: шагнул — отступает назад, машина бибикает, «Жди зелёный!».
//! Уже на зебре, а загорелся красный — машины всё равно ждут, пока
//! дойдёт.

use macroquad::prelude::*;
use crate::entities::direction::Direction;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::runner_show::Mover;

/// Поле — клеток.
const N: i32 = 26;
/// Утёнок ходит клеток в секунду.
const SPEED: f32 = 3.0;
/// Машины — клеток в секунду.
const CAR_SPEED: f32 = 3.0;
/// Пруд — верхние ряды (туда нельзя).
const POND: i32 = 3;
/// Где мама (ряд).
const MOM_ROW: i32 = 4;
/// Дороги: верхний ряд каждой (дорога — 2 ряда).
const ROADS: [i32; 2] = [8, 15];
/// Утёнок начинает в этом ряду.
const START_ROW: i32 = 22;
/// Ширина зебры, клетки.
const ZEBRA: i32 = 3;
/// Сколько видно подсказку.
const SAY: f32 = 1.8;
/// Светофор у зебры: сколько горит зелёный и красный (секунды).
const GREEN: f32 = 4.5;
const RED: f32 = 4.0;
/// Последние столько секунд зелёного — мигает.
const BLINK: f32 = 1.2;

/// Машина: ряд-полоса, центр по x (клетки), куда едет (+1 вправо).
struct Car {
    row: i32,
    x: f32,
    dir: f32,
    color: Color,
    stopped: bool,
}

pub struct Duck {
    pub me: Mover,
    pub mom: IVec2,
    /// Зебры: левый край по x для каждой дороги.
    zebras: [i32; 2],
    /// Светофоры у зебр: где в цикле (секунды, 0..GREEN+RED; сначала
    /// зелёный).
    lights: [f32; 2],
    /// Отступает от зебры (красный): стрелки не слушаем, пока не дойдёт.
    backing: bool,
    cars: Vec<Car>,
    pub t: f32,
    /// Сбила машина (переходил не по зебре): сколько прошло.
    pub lost: Option<f32>,
    /// Подсказка и сколько ещё её показывать.
    say: (&'static str, f32),
    /// Хоть раз машины остановились перед утёнком.
    yielded: bool,
    /// Дошёл: сколько прошло.
    pub home_t: Option<f32>,
    /// Только что бибикнули (звук играет runner_show).
    pub honked: bool,
}

impl Duck {
    pub fn new() -> Self {
        let mom = ivec2(rand::gen_range(5, 21), MOM_ROW);
        let zebras = [rand::gen_range(4, 20), rand::gen_range(4, 20)];
        let lights = [rand::gen_range(0.0, GREEN + RED), rand::gen_range(0.0, GREEN + RED)];
        let cols = [Color::new(0.72, 0.7, 0.62, 1.0), Color::new(0.5, 0.58, 0.68, 1.0), Color::new(0.66, 0.52, 0.48, 1.0), Color::new(0.56, 0.62, 0.52, 1.0)];
        let mut cars = Vec::new();
        for (k, r) in ROADS.iter().enumerate() {
            // Верхняя полоса — влево, нижняя — вправо (едем по правой).
            for (row, dir) in [(*r, -1.0f32), (*r + 1, 1.0)] {
                let off = rand::gen_range(0.0, 9.0);
                for j in 0..3 {
                    cars.push(Car { row, x: off + j as f32 * 9.0, dir, color: cols[(k * 2 + j) % cols.len()], stopped: false });
                }
            }
        }
        let start = ivec2(rand::gen_range(4, 22), START_ROW);
        let mut me = Mover::new(start);
        me.left = mom.x < start.x;
        Self { me, mom, zebras, lights, backing: false, cars, t: 0.0, lost: None, say: ("", 0.0), yielded: false, home_t: None, honked: false }
    }

    fn free(c: IVec2) -> bool {
        c.x >= 0 && c.x < N && c.y >= POND && c.y < N
    }

    /// Какая дорога в ряду `row` (номер), если ряд — дорога.
    fn road_of(row: i32) -> Option<usize> {
        ROADS.iter().position(|r| row == *r || row == *r + 1)
    }

    /// Клетка, где сейчас утёнок.
    fn cell(&self) -> IVec2 {
        if self.me.u < 0.5 { self.me.from } else { self.me.to }
    }

    fn on_zebra(&self, road: usize, c: IVec2) -> bool {
        (self.zebras[road]..self.zebras[road] + ZEBRA).contains(&c.x)
    }

    /// У зебры дороги `road` горит зелёный (пешеходам можно).
    pub fn green(&self, road: usize) -> bool {
        self.lights[road] < GREEN
    }

    /// Зелёный мигает (скоро красный).
    fn blinking(&self, road: usize) -> bool {
        self.lights[road] < GREEN && self.lights[road] > GREEN - BLINK
    }

    /// Кадр: `want` — стрелки ребёнка, `skip` — родитель нажал свою кнопку (как
    /// будто дошёл). Вернуть true, когда утёнок только что пришёл к маме.
    pub fn tick(&mut self, dt: f32, want: Option<Direction>, skip: bool, ready: bool) -> bool {
        self.t += dt;
        self.say.1 = (self.say.1 - dt).max(0.0);
        if let Some(h) = &mut self.home_t {
            *h += dt;
            return false;
        }
        if let Some(l) = &mut self.lost {
            *l += dt;
            return false;
        }
        if skip {
            self.home_t = Some(0.0);
            return true;
        }
        for l in self.lights.iter_mut() {
            *l = (*l + dt) % (GREEN + RED);
        }
        if !ready {
            let mut me = self.me;
            if self.backing && !me.moving() {
                self.backing = false;
            }
            let want = if self.backing { None } else { want };
            me.step(want, SPEED, dt, true, &Self::free);
            // Шагнул с тротуара на зебру на красный — отступает назад
            // (разворачивается на полпути), машина бибикает.
            if let Some(road) = Self::road_of(me.to.y) {
                if Self::road_of(me.from.y).is_none() && me.from != me.to && self.on_zebra(road, me.to) && !self.green(road) {
                    std::mem::swap(&mut me.from, &mut me.to);
                    me.u = 1.0 - me.u;
                    me.dir = me.dir.opposite();
                    self.backing = true;
                    if self.say.1 <= 0.0 || self.say.0 != "Жди зелёный!" {
                        self.honked = true;
                    }
                    self.say = ("Жди зелёный!", SAY);
                }
            }
            self.me = me;
        }
        let duck = self.me.pos(1.0) - vec2(0.5, 0.5);
        let cell = self.cell();
        // Машины.
        let n = self.cars.len();
        for i in 0..n {
            let (row, x, dir) = (self.cars[i].row, self.cars[i].x, self.cars[i].dir);
            let road = Self::road_of(row).unwrap_or(0);
            let r0 = ROADS[road];
            // Пешеходам зелёный или утёнок уже на зебре — стоим перед
            // зеброй (на красный у тротуара — едем).
            let on_it = self.on_zebra(road, cell) && (r0..=r0 + 1).contains(&cell.y);
            let zc = self.zebras[road] as f32 + ZEBRA as f32 / 2.0;
            let to_zebra = (zc - x) * dir;
            // (на зелёный встают те, кто до зебры ещё не доехал; кто уже
            // въехал — проезжает)
            let mut stop = (self.green(road) && to_zebra > 2.3 && to_zebra < 4.5) || (on_it && to_zebra > 0.0 && to_zebra < 4.0);
            // Утёнок на полосе прямо перед машиной.
            let ahead = (duck.x - x) * dir;
            if cell.y == row && ahead > 0.0 && ahead < 2.2 {
                if self.on_zebra(road, cell) {
                    stop = true;
                } else {
                    // Не по зебре: «Би-би!» — машина сбила утёнка.
                    self.lost = Some(0.0);
                    self.honked = true;
                    self.cars[i].stopped = true;
                    return false;
                }
            }
            // Не въезжать в машину впереди.
            let blocked = self.cars.iter().enumerate().any(|(j, o)| j != i && o.row == row && {
                let d = (o.x - x) * dir;
                d > 0.0 && d < 3.0
            });
            let near_zebra = self.on_zebra(road, cell) && (r0 - 1..=r0 + 2).contains(&cell.y);
            if stop && near_zebra && !self.cars[i].stopped && !self.yielded {
                self.yielded = true;
                self.say = ("Машины пропускают утёнка!", SAY);
            }
            let car = &mut self.cars[i];
            car.stopped = stop || blocked;
            if !car.stopped {
                car.x += car.dir * CAR_SPEED * dt;
                if car.x > N as f32 + 2.0 {
                    car.x -= N as f32 + 4.0;
                } else if car.x < -2.0 {
                    car.x += N as f32 + 4.0;
                }
            }
        }
        if (self.me.pos(1.0) - (self.mom.as_vec2() + 0.5)).length() < 1.3 {
            self.home_t = Some(0.0);
            return true;
        }
        false
    }

    /// Пруд, травка, дороги с зебрами, машины, мама с утятами, наш утёнок
    /// и подсказка.
    pub fn draw(&self, ts: f32) {
        let field = N as f32 * ts;
        draw_rectangle(0.0, 0.0, field, field, Color::new(0.55, 0.7, 0.45, 1.0));
        // Пруд с камышами.
        draw_rectangle(0.0, 0.0, field, POND as f32 * ts, Color::new(0.4, 0.6, 0.78, 1.0));
        for k in 0..9 {
            let x = (k as f32 * 3.1 + 1.0) * ts;
            draw_line(x, POND as f32 * ts, x - ts * 0.15, (POND as f32 - 0.9) * ts, 3.0, Color::new(0.35, 0.5, 0.3, 1.0));
        }
        for (k, r) in ROADS.iter().enumerate() {
            let y = *r as f32 * ts;
            draw_rectangle(0.0, y, field, ts * 2.0, Color::new(0.47, 0.47, 0.5, 1.0));
            let mut x = 0.3 * ts;
            while x < field {
                draw_rectangle(x, y + ts - 1.5, ts * 0.6, 3.0, Color::new(0.85, 0.85, 0.8, 0.7));
                x += ts * 1.5;
            }
            let zx = self.zebras[k] as f32 * ts;
            draw_rectangle(zx, y, ZEBRA as f32 * ts, ts * 2.0, Color::new(0.47, 0.47, 0.5, 1.0));
            for j in 0..(ZEBRA * 2) {
                draw_rectangle(zx + j as f32 * ts * 0.5 + ts * 0.08, y + ts * 0.1, ts * 0.32, ts * 1.8, Color::new(0.95, 0.95, 0.93, 1.0));
            }
        }
        // Светофоры для пешеходов — на тротуаре под каждой зеброй, справа.
        for (k, r) in ROADS.iter().enumerate() {
            let p = vec2((self.zebras[k] + ZEBRA) as f32 * ts + ts * 0.6, (*r as f32 + 2.0) * ts + ts * 1.5);
            let green = self.green(k) && !(self.blinking(k) && (self.t * 6.0).fract() < 0.5);
            draw_ped_light(p, ts, self.green(k), green);
        }
        for car in &self.cars {
            let (w, h) = (ts * 2.0, ts * 0.85);
            let c = vec2(car.x * ts, (car.row as f32 + 0.5) * ts);
            draw_rectangle(c.x - w / 2.0 + ts * 0.08, c.y - h / 2.0 + ts * 0.1, w, h, Color::new(0.0, 0.0, 0.0, 0.18));
            draw_rectangle(c.x - w / 2.0, c.y - h / 2.0, w, h, car.color);
            let roof = Color::new(car.color.r * 0.85, car.color.g * 0.85, car.color.b * 0.85, 1.0);
            draw_rectangle(c.x - w * 0.2, c.y - h * 0.4, w * 0.4, h * 0.8, roof);
            draw_rectangle(c.x + car.dir * w * 0.25 - w * 0.04, c.y - h * 0.38, w * 0.08, h * 0.76, Color::new(0.55, 0.65, 0.72, 1.0));
        }
        // Мама и братики-утята рядом.
        let m = (self.mom.as_vec2() + 0.5) * ts;
        draw_duck(m, ts * 2.4, true, self.t, false);
        for k in 0..3 {
            draw_duck(m + vec2((k as f32 - 1.0) * ts * 1.0 + ts * 1.6, ts * 0.6), ts * 1.1, false, self.t + k as f32, false);
        }
        let p = self.me.pos(ts);
        draw_circle(p.x, p.y, ts * 1.0, Color::new(1.0, 1.0, 0.8, 0.2));
        let left = self.me.left;
        if let Some(l) = self.lost {
            // Сбили: утёнок лежит, над ним кружатся звёздочки.
            draw_duck(p + vec2(0.0, ts * 0.3), ts * 1.7, false, 0.0, left);
            for k in 0..4 {
                let a = l * 4.0 + k as f32 * 1.57;
                let q = p + vec2(a.cos() * ts * 0.9, -ts * 0.9 + a.sin() * ts * 0.3);
                draw_circle(q.x, q.y, ts * 0.18, Color::new(1.0, 0.85, 0.2, 1.0));
            }
        } else {
            draw_duck(p, ts * 1.7, false, self.t, left);
        }
        if self.say.1 > 0.0 {
            let fs = ts * 1.0;
            let d = measure_text_nice(self.say.0, None, fs as u16, 1.0);
            // Под утёнком (не закрывая его), в пределах поля.
            let x = (p.x - d.width / 2.0).clamp(ts * 0.5, field - d.width - ts * 0.5);
            let y = if p.y < field - ts * 3.0 { p.y + ts * 2.2 } else { p.y - ts * 1.6 };
            draw_rectangle(x - ts * 0.4, y - d.offset_y - ts * 0.25, d.width + ts * 0.8, d.height + ts * 0.5, Color::new(0.0, 0.0, 0.0, 0.55));
            draw_text_nice(self.say.0, x, y, fs, WHITE);
        }
    }
}

/// Светофор для пешеходов на столбике (`p` — верх столбика): сверху
/// красный человечек (стоит), снизу зелёный (идёт). `go` — зелёная фаза,
/// `lit` — зелёный сейчас горит (мигает перед красным).
fn draw_ped_light(p: Vec2, ts: f32, go: bool, lit: bool) {
    draw_line(p.x, p.y, p.x, p.y + ts * 1.2, ts * 0.12, Color::new(0.35, 0.35, 0.38, 1.0));
    let b = Rect::new(p.x - ts * 0.4, p.y - ts * 1.3, ts * 0.8, ts * 1.5);
    draw_rectangle(b.x, b.y, b.w, b.h, Color::new(0.12, 0.12, 0.14, 1.0));
    let dim = Color::new(0.25, 0.25, 0.28, 1.0);
    let red = if go { dim } else { Color::new(0.95, 0.2, 0.15, 1.0) };
    let green = if lit { Color::new(0.25, 0.9, 0.35, 1.0) } else { dim };
    // Красный: человечек стоит.
    let r = vec2(p.x, b.y + ts * 0.38);
    draw_circle(r.x, r.y - ts * 0.18, ts * 0.07, red);
    draw_line(r.x, r.y - ts * 0.1, r.x, r.y + ts * 0.08, ts * 0.09, red);
    draw_line(r.x, r.y + ts * 0.08, r.x - ts * 0.06, r.y + ts * 0.22, ts * 0.07, red);
    draw_line(r.x, r.y + ts * 0.08, r.x + ts * 0.06, r.y + ts * 0.22, ts * 0.07, red);
    // Зелёный: человечек шагает.
    let g = vec2(p.x, b.y + ts * 1.08);
    draw_circle(g.x + ts * 0.03, g.y - ts * 0.18, ts * 0.07, green);
    draw_line(g.x + ts * 0.02, g.y - ts * 0.1, g.x, g.y + ts * 0.06, ts * 0.09, green);
    draw_line(g.x, g.y + ts * 0.06, g.x - ts * 0.13, g.y + ts * 0.2, ts * 0.07, green);
    draw_line(g.x, g.y + ts * 0.06, g.x + ts * 0.12, g.y + ts * 0.2, ts * 0.07, green);
    draw_line(g.x + ts * 0.01, g.y - ts * 0.06, g.x + ts * 0.13, g.y + ts * 0.02, ts * 0.06, green);
}

/// Утка сбоку: тело, голова, клюв; мама — белая, утёнок — жёлтый.
pub fn draw_duck(c: Vec2, s: f32, mom: bool, t: f32, left: bool) {
    let k = if left { -1.0 } else { 1.0 };
    let body = if mom { Color::new(0.95, 0.94, 0.9, 1.0) } else { Color::new(1.0, 0.85, 0.3, 1.0) };
    let bob = (t * 4.0).sin() * s * 0.02;
    draw_ellipse(c.x, c.y + s * 0.08 + bob, s * 0.36, s * 0.22, 0.0, body);
    draw_triangle(c + vec2(-k * s * 0.3, bob), c + vec2(-k * s * 0.48, -s * 0.12 + bob), c + vec2(-k * s * 0.3, s * 0.12 + bob), body);
    let h = c + vec2(k * s * 0.22, -s * 0.18 + bob);
    draw_circle(h.x, h.y, s * 0.16, body);
    draw_triangle(h + vec2(k * s * 0.12, -s * 0.03), h + vec2(k * s * 0.12, s * 0.06), h + vec2(k * s * 0.3, s * 0.03), Color::new(1.0, 0.6, 0.15, 1.0));
    draw_circle(h.x + k * s * 0.05, h.y - s * 0.04, s * 0.03, Color::new(0.1, 0.08, 0.05, 1.0));
    if mom {
        draw_ellipse(c.x - k * s * 0.05, c.y + s * 0.02 + bob, s * 0.18, s * 0.1, 0.0, Color::new(0.82, 0.8, 0.76, 1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Утёнок, который идёт к зебре и по ней — доходит до мамы и ни разу не
    /// отпрыгивает; машины перед ним останавливаются. Утёнок, который идёт
    /// прямо через дорогу не по зебре, — отпрыгивает.
    #[test]
    fn zebra_is_safe_and_cars_yield() {
        for _ in 0..40 {
            let mut d = Duck::new();
            let dt = 1.0 / 30.0;
            let mut t = 0.0;
            while d.home_t.is_none() && t < 90.0 {
                let c = d.cell();
                // Цель: ближайшая зебра впереди (по x — середина зебры), иначе мама.
                let road = ROADS.iter().rposition(|r| c.y > *r - 2);
                let goal_x = match road {
                    Some(k) if c.y >= ROADS[k] - 1 => d.zebras[k] + 1,
                    _ => d.mom.x,
                };
                let want = if c.x != goal_x && Duck::road_of(c.y).is_none() {
                    Some(if goal_x > c.x { Direction::Right } else { Direction::Left })
                } else {
                    Some(Direction::Up)
                };
                d.tick(dt, want, false, false);
                t += dt;
            }
            assert!(d.home_t.is_some() && d.lost.is_none(), "утёнок по зебре всегда доходит");
        }
        let mut bounced = 0;
        for _ in 0..20 {
            let mut d = Duck::new();
            let mut t = 0.0;
            // Подальше от зебр — прямо вверх.
            let x = (0..N).find(|x| d.zebras.iter().all(|z| (*x - *z).abs() > 4)).unwrap();
            d.me = Mover::new(ivec2(x, START_ROW));
            while t < 20.0 && d.lost.is_none() && d.home_t.is_none() {
                d.tick(1.0 / 30.0, Some(Direction::Up), false, false);
                t += 1.0 / 30.0;
            }
            bounced += d.lost.is_some() as i32;
        }
        // Иногда утёнок проскакивает между машинами — но чаще его сбивают.
        assert!(bounced >= 8, "не по зебре обычно сбивают: {bounced}/20");
    }

    /// На красный утёнок на зебру не заходит (отступает, машина
    /// бибикает, «Жди зелёный!»); загорелся зелёный — переходит.
    #[test]
    fn red_light_duck_waits() {
        for _ in 0..20 {
            let mut d = Duck::new();
            let r = ROADS[1];
            d.me = Mover::new(ivec2(d.zebras[1] + 1, r + 2));
            d.lights[1] = GREEN + 0.05;
            let dt = 1.0 / 30.0;
            let mut t = 0.0;
            let mut honks = 0;
            let mut told = false;
            while !d.green(1) {
                d.tick(dt, Some(Direction::Up), false, false);
                honks += std::mem::take(&mut d.honked) as i32;
                told |= d.say.0 == "Жди зелёный!";
                assert!(Duck::road_of(d.cell().y).is_none(), "на красный зашёл на зебру");
                assert!(d.lost.is_none());
                t += dt;
                assert!(t < RED + 1.0);
            }
            assert!(honks >= 1, "машина бибикнула");
            assert!(told, "«Жди зелёный!»");
            // Зелёный — идёт через дорогу.
            let mut crossed = false;
            for _ in 0..90 {
                d.tick(dt, Some(Direction::Up), false, false);
                if d.cell().y < r {
                    crossed = true;
                    break;
                }
            }
            assert!(crossed && d.lost.is_none(), "на зелёный перешёл");
        }
    }
}
