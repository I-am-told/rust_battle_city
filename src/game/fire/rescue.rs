//! Пожарный: «Спасти ребёнка». Горит высокий дом (как fire/tower.rs), а в
//! окне верхнего этажа — ребёнок, зовёт: «Помогите!». Поставить лестницу —
//! ребёнок спускается в машину; отвезти его к маме (стрелка ведёт к ней);
//! потом потушить дом. Пока ребёнок в доме, дом не сгорает совсем — тут
//! никто не пострадает, это история про то, что пожарные спасают.

use super::*;

/// Ребёнок спускается по лестнице за столько секунд.
pub const CLIMB: f32 = 2.0;
/// Маме отдаём ребёнка, если центр машины ближе стольких клеток.
pub const MOM_REACH: f32 = 2.0;
/// Пока ребёнок в доме, дом не сгорает ниже этого.
pub const SAFE_HP: f32 = 0.15;

/// Где ребёнок.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kid {
    /// В окне, зовёт на помощь.
    Window,
    /// Спускается по лестнице: сколько прошло.
    Climbing(f32),
    /// В машине.
    InCar,
    /// С мамой: сколько прошло.
    Home(f32),
}

pub struct Rescue {
    pub kid: Kid,
    /// Где мама ждёт (центр клетки улицы, клетки).
    pub mom: Vec2,
}

/// Что случилось за кадр (для звука).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RescueEvent {
    InCar,
    Home,
}

/// Мама — на улице подальше от высокого дома (надо довезти).
pub fn place_mom(l: &town::Layout, tower: Rect, ts: f32) -> Vec2 {
    let center = |c: IVec2| (c * town::CELL).as_vec2() + vec2(1.0, 1.0);
    let t = tower.center() / ts;
    let roads: Vec<Vec2> = (0..town::GRID * town::GRID).map(|i| ivec2(i % town::GRID, i / town::GRID)).filter(|c| l.road(*c)).map(center).collect();
    let far: Vec<Vec2> = roads.iter().copied().filter(|p| (*p - t).abs().element_sum() >= 10.0).collect();
    let pool = if far.is_empty() { &roads } else { &far };
    pool[rand::gen_range(0, pool.len())]
}

impl Town {
    /// Ребёнок: лестница поднята — спускается; в машине — у мамы
    /// выходит.
    pub fn rescue_step(&mut self, car: Vec2, dt: f32, ts: f32) -> Option<RescueEvent> {
        let up = self.ladder_up();
        let r = self.rescue.as_mut()?;
        match &mut r.kid {
            Kid::Window if up => r.kid = Kid::Climbing(0.0),
            Kid::Climbing(t) => {
                *t += dt;
                if *t >= CLIMB {
                    r.kid = Kid::InCar;
                    return Some(RescueEvent::InCar);
                }
            }
            Kid::InCar if (r.mom * ts - car).length() < MOM_REACH * ts => {
                r.kid = Kid::Home(0.0);
                return Some(RescueEvent::Home);
            }
            Kid::Home(t) => *t += dt,
            _ => {}
        }
        None
    }

    /// Ребёнок уже у мамы (или спасать некого).
    pub fn rescued(&self) -> bool {
        self.rescue.as_ref().is_none_or(|r| matches!(r.kid, Kid::Home(_)))
    }

    /// Ребёнок ещё в доме (дому нельзя сгореть совсем).
    pub fn kid_inside(&self) -> bool {
        self.rescue.as_ref().is_some_and(|r| matches!(r.kid, Kid::Window | Kid::Climbing(_)))
    }

    /// Подмога / родитель: ребёнок сразу у мамы.
    pub fn rescue_now(&mut self) {
        if let Some(r) = self.rescue.as_mut() {
            if !matches!(r.kid, Kid::Home(_)) {
                r.kid = Kid::Home(0.0);
            }
        }
    }
}

const KID_SHIRT: Color = Color::new(0.95, 0.75, 0.2, 1.0);
const MOM_SHIRT: Color = Color::new(0.85, 0.35, 0.55, 1.0);
const SKIN: Color = Color::new(0.98, 0.8, 0.65, 1.0);

/// Мама на улице (машет), ребёнок в окне («Помогите!»), на лестнице, в
/// машине или с мамой (сердечко). `car` — центр машины.
pub fn draw_rescue(town: &Town, car: Vec2, ts: f32, t: f32) {
    let (Some(r), Some(i)) = (&town.rescue, town.tower) else { return };
    let top = top_of(town.houses[i].rect(ts), ts);
    let mom = r.mom * ts;
    let wave = (t * 6.0).sin() * 0.15;
    match r.kid {
        Kid::Home(k) => {
            draw_kid(mom + vec2(-ts * 0.7, 0.0), ts * 2.6, true, 1, 0.0, false, MOM_SHIRT, SKIN);
            draw_kid(mom + vec2(ts * 0.8, ts * 0.4), ts * 1.7, false, 1, 0.0, false, KID_SHIRT, SKIN);
            let h = mom + vec2(0.0, -ts * (1.6 + (k * 2.0).min(1.0) * 0.6));
            draw_circle(h.x - ts * 0.18, h.y, ts * 0.22, RED);
            draw_circle(h.x + ts * 0.18, h.y, ts * 0.22, RED);
            draw_triangle(h + vec2(-ts * 0.4, ts * 0.06), h + vec2(ts * 0.4, ts * 0.06), h + vec2(0.0, ts * 0.5), RED);
        }
        _ => {
            // Мама ждёт и машет.
            draw_circle(mom.x, mom.y, ts * 1.6, Color::new(1.0, 1.0, 0.7, 0.18 + 0.08 * (t * 3.0).sin()));
            draw_kid(mom, ts * 2.6, true, 0, wave, false, MOM_SHIRT, SKIN);
        }
    }
    match r.kid {
        Kid::Window => {
            let p = top + vec2(0.0, ts * 0.9);
            draw_kid(p, ts * 1.8, false, -1, wave, false, KID_SHIRT, SKIN);
            let m = "Помогите!";
            let d = measure_text_nice(m, None, (ts * 0.7) as u16, 1.0);
            // Надпись — справа от окна, а у правого края поля — слева.
            let edge = (town::GRID * town::CELL) as f32 * ts;
            let mut q = p + vec2(ts * 1.0, -ts * 1.2);
            if q.x + d.width + ts * 0.4 > edge {
                q.x = p.x - ts * 1.0 - d.width;
            }
            draw_rectangle(q.x - ts * 0.15, q.y - d.offset_y - ts * 0.1, d.width + ts * 0.3, d.height + ts * 0.2, WHITE);
            draw_text_nice(m, q.x, q.y, ts * 0.7, Color::new(0.8, 0.1, 0.1, 1.0));
        }
        Kid::Climbing(k) => {
            let u = (k / CLIMB).clamp(0.0, 1.0);
            let p = top.lerp(car, u);
            draw_kid(p, ts * 1.4, false, 0, 0.0, false, KID_SHIRT, SKIN);
        }
        Kid::InCar => {
            draw_kid(car + vec2(0.0, -ts * 0.4), ts * 1.4, false, 1, 0.0, false, KID_SHIRT, SKIN);
        }
        Kid::Home(_) => {}
    }
}
