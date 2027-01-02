//! Бонус «Спасатели»: один значок вместо четырёх профессий. Взял — на
//! карте крутится колесо (как у зверят): пожарный, врач, полиция и «Беда».
//! Выстрел — крутить, ещё раз — тормозить (или само через пару секунд).
//! Выпадают по очереди (колода `session.jobs`), без повторов; профессия, у
//! которой вопросы кончились, пропускается (пока у ракеты они есть). Потом
//! «Ты — пожарный!» — и машина выезжает.

use super::*;
use crate::ui_text::{draw_text_nice, measure_text_nice};

/// Секторов на колесе: каждая профессия дважды.
const SECTORS: usize = 8;
/// По очереди колоды `session.jobs`.
pub(super) const JOBS: [Job; 4] = [Job::Fire, Job::Doctor, Job::Police, Job::Disaster];
/// Само начинает крутиться через столько секунд.
const AUTO_SPIN: f32 = 1.5;
/// Само тормозит через столько секунд кручения.
const AUTO_STOP: f32 = 1.6;
/// Под конец доползает до нужного сектора с этой скоростью.
const CREEP: f32 = 1.2;
/// Сколько показываем «Ты — …!».
const RESULT: f32 = 1.8;

fn sector_job(k: usize) -> Job {
    JOBS[k % JOBS.len()]
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Stage {
    Wait,
    Spin(f32),
    Stop,
    Result(Job, f32),
}

pub(super) struct JobWheel {
    pub(super) angle: f32,
    speed: f32,
    brake: f32,
    pub(super) stage: Stage,
    pub(super) t: f32,
}

impl JobWheel {
    pub(super) fn new() -> Self {
        Self { angle: rand::gen_range(0.0, std::f32::consts::TAU), speed: 0.0, brake: 1.0, stage: Stage::Wait, t: 0.0 }
    }

    /// Сектор под стрелкой (стрелка сверху).
    fn under_pointer(&self) -> usize {
        let a = (-std::f32::consts::FRAC_PI_2 - self.angle).rem_euclid(std::f32::consts::TAU);
        ((a / (std::f32::consts::TAU / SECTORS as f32)) as usize).min(SECTORS - 1)
    }

    /// Торможение: как обычно, под конец доползает до сектора `want` и
    /// встаёт на нём. Вернуть: остановилось.
    fn brake_to(&mut self, want: Job, dt: f32) -> bool {
        let k = self.under_pointer();
        if self.speed > CREEP {
            self.speed = (self.speed * (-self.brake * dt).exp()).max(CREEP);
        } else if sector_job(k) != want {
            self.speed = CREEP;
        } else {
            let width = std::f32::consts::TAU / SECTORS as f32;
            let a = (-std::f32::consts::FRAC_PI_2 - self.angle).rem_euclid(std::f32::consts::TAU);
            let left = a - k as f32 * width - width * 0.2;
            self.speed = if left <= 0.01 { 0.0 } else { (self.speed - self.speed * self.speed / (2.0 * left) * dt).max(0.0) };
        }
        self.speed <= 0.0
    }

    /// Кадр: `fire` — выстрел ребёнка, `want` — кто по очереди. Вернуть
    /// (только что остановилось на ком, показали и пора ехать — кто).
    pub(super) fn tick(&mut self, dt: f32, fire: bool, want: Job) -> (Option<Job>, Option<Job>) {
        self.t += dt;
        self.angle += self.speed * dt;
        match self.stage {
            Stage::Wait => {
                if fire || self.t >= AUTO_SPIN {
                    self.stage = Stage::Spin(0.0);
                    self.speed = rand::gen_range(8.0, 11.0);
                }
            }
            Stage::Spin(s) => {
                let s = s + dt;
                self.stage = Stage::Spin(s);
                if (fire && s > 0.4) || s >= AUTO_STOP {
                    self.stage = Stage::Stop;
                    self.brake = rand::gen_range(0.9, 1.3);
                }
            }
            Stage::Stop => {
                if self.brake_to(want, dt) {
                    let j = sector_job(self.under_pointer());
                    self.stage = Stage::Result(j, 0.0);
                    return (Some(j), None);
                }
            }
            Stage::Result(j, s) => {
                self.stage = Stage::Result(j, s + dt);
                if s + dt >= RESULT {
                    return (None, Some(j));
                }
            }
        }
        (None, None)
    }
}

/// Кто по очереди на колесе: следующая из колоды; у кого вопросы
/// кончились — пропускаем (пока у ракеты они есть). «Беда» всегда есть.
pub(super) fn next_job(math_max: u32) -> Job {
    super::super::session::with(|s| {
        for _ in 0..JOBS.len() {
            let j = JOBS[s.jobs.peek()];
            let seen = &s.quiz_seen;
            let empty = match j {
                Job::Doctor => quiz::doctor_left(seen) == 0,
                Job::Fire => quiz::fire_left(seen) == 0,
                Job::Police => quiz::police_left(seen) == 0,
                _ => false,
            };
            if !empty || quiz::rocket_left(math_max, seen) == 0 {
                return j;
            }
            s.jobs.take();
        }
        JOBS[s.jobs.peek()]
    })
}

/// Машина профессии (и значок «Беды»).
fn draw_job(j: Job, c: Vec2, s: f32, t: f32) {
    match j {
        Job::Fire => fire::draw_firetruck(c, s, 0.0, t),
        Job::Doctor => doctor::draw_ambulance(c, s, 0.0, t),
        Job::Police => police::draw_police_car(c, s, 0.0, t),
        Job::Disaster => disaster::draw_icon(c, s * 1.1, t),
        Job::Rocket => {}
    }
}

/// Значок профессии на секторе (как на бонусах): огонёк, красный крест,
/// значок полиции, «Беда».
fn draw_sign(j: Job, c: Vec2, s: f32, t: f32) {
    match j {
        Job::Fire => fire::draw_fire_icon(c, s * 0.9, t),
        Job::Doctor => doctor::draw_red_cross(c, s * 0.9),
        Job::Police => police::draw_badge(c, s),
        Job::Disaster => disaster::draw_icon(c, s * 1.1, t),
        Job::Rocket => {}
    }
}

fn tint(j: Job) -> Color {
    match j {
        Job::Fire => Color::new(0.98, 0.78, 0.72, 1.0),
        Job::Doctor => Color::new(0.95, 0.95, 0.95, 1.0),
        Job::Police => Color::new(0.75, 0.82, 0.98, 1.0),
        Job::Disaster => Color::new(0.98, 0.88, 0.62, 1.0),
        Job::Rocket => WHITE,
    }
}

/// Колесо поверх затемнённой карты; остановилось — «Ты — …!» крупно.
pub(super) fn draw_wheel(w: &JobWheel, field: Vec2, ts: f32) {
    draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.1, 0.12, 0.18, 0.85));
    let c = vec2(field.x / 2.0, field.y * 0.46);
    let rad = ts * 8.0;
    let title = |text: &str, y: f32, size: f32, col: Color| {
        let fs = ts * size;
        let d = measure_text_nice(text, None, fs as u16, 1.0);
        draw_text_nice(text, field.x / 2.0 - d.width / 2.0, y, fs, col);
    };
    if let Stage::Result(j, _) = w.stage {
        draw_circle(c.x, c.y, rad * 0.75, tint(j));
        draw_job(j, c, ts * 6.0, w.t);
        let (who, task) = match j {
            Job::Fire => ("Ты — пожарный!", "Туши пожар!"),
            Job::Doctor => ("Ты — врач!", "Помоги больному!"),
            Job::Police => ("Ты — полицейский!", "Наведи порядок!"),
            _ => ("Беда! Ты — спасатель!", "Пожарный, врач и полицейский!"),
        };
        title(who, c.y + rad * 0.85 + ts * 1.2, 1.8, YELLOW);
        title(task, c.y + rad * 0.85 + ts * 3.2, 1.3, WHITE);
        return;
    }
    let step = std::f32::consts::TAU / SECTORS as f32;
    for k in 0..SECTORS {
        let a0 = w.angle + k as f32 * step;
        let col = tint(sector_job(k));
        let n = 16;
        for j in 0..n {
            let t0 = a0 + step * j as f32 / n as f32;
            let t1 = a0 + step * (j + 1) as f32 / n as f32;
            draw_triangle(c, c + Vec2::from_angle(t0) * rad, c + Vec2::from_angle(t1) * rad, col);
        }
        let e = c + Vec2::from_angle(a0) * rad;
        draw_line(c.x, c.y, e.x, e.y, 3.0, Color::new(0.35, 0.35, 0.4, 1.0));
        let m = c + Vec2::from_angle(a0 + step / 2.0) * rad * 0.62;
        draw_sign(sector_job(k), m, ts * 3.0, w.t);
    }
    draw_circle_lines(c.x, c.y, rad, 5.0, Color::new(0.35, 0.35, 0.4, 1.0));
    draw_circle(c.x, c.y, ts * 0.8, Color::new(0.35, 0.35, 0.4, 1.0));
    // Стрелка сверху.
    let top = c - vec2(0.0, rad + ts * 0.2);
    draw_triangle(top + vec2(-ts * 0.7, -ts * 1.2), top + vec2(ts * 0.7, -ts * 1.2), top + vec2(0.0, ts * 0.4), RED);
    let hint = match w.stage {
        Stage::Wait => "Спасатели! Нажми выстрел — крути колесо",
        Stage::Spin(_) => "Ещё раз выстрел — стоп!",
        _ => "",
    };
    if !hint.is_empty() {
        title(hint, c.y + rad + ts * 2.0, 1.1, WHITE);
    }
    title("Спасатели", ts * 2.4, 1.6, YELLOW);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Колесо всегда встаёт на той профессии, что по очереди, и потом
    /// говорит «пора ехать» ей же.
    #[test]
    fn job_wheel_stops_on_wanted() {
        for k in 0..200 {
            let want = JOBS[k % JOBS.len()];
            let mut w = JobWheel::new();
            let dt = 1.0 / 60.0;
            let mut stopped = None;
            let mut go = None;
            for _ in 0..2000 {
                let (s, g) = w.tick(dt, false, want);
                stopped = stopped.or(s);
                if g.is_some() {
                    go = g;
                    break;
                }
            }
            assert_eq!(stopped, Some(want));
            assert_eq!(go, Some(want));
        }
    }
}
