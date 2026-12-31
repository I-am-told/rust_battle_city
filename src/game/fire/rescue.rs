//! Пожарный: «Спасти ребёнка». Горит высокий дом (как fire/tower.rs), а в
//! окне верхнего этажа — ребёнок, зовёт: «Помогите!». Поставить лестницу —
//! ребёнок спускается в машину; отвезти его к маме (стрелка ведёт к ней);
//! потом потушить дом. Пока ребёнок в доме, дом не сгорает совсем — тут
//! никто не пострадает, это история про то, что пожарные спасают.
//!
//! «Котёнок на дереве» — то же без огня: котёнок сидит на дереве у
//! дороги и мяукает; лестница — спускается в машину; отвезти хозяйке.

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
    /// Котёнок на дереве (а не ребёнок в окне): где дерево, клетки.
    pub tree: Option<Vec2>,
}

/// Дерево для котёнка: во дворе или сквере вплотную к улице, подальше от
/// начала (центр крупной клетки, клетки).
pub fn place_tree(l: &town::Layout) -> Vec2 {
    let cells: Vec<IVec2> = (0..town::GRID * town::GRID).map(|i| ivec2(i % town::GRID, i / town::GRID)).collect();
    let ok = |c: &IVec2| {
        matches!(l.at(*c), Some(town::Ground::Park) | Some(town::Ground::Yard))
            && [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y].iter().any(|d| l.road(*c + *d))
            && (*c - town::START).abs().element_sum() >= 4
    };
    let good: Vec<IVec2> = cells.iter().copied().filter(ok).collect();
    let c = if good.is_empty() { town::START + IVec2::X } else { good[rand::gen_range(0, good.len())] };
    (c * town::CELL).as_vec2() + vec2(1.0, 1.0)
}

impl Town {
    /// Куда ставить лестницу: возле чего встать (прямоугольник, пиксели)
    /// и куда она тянется (пиксели) — высокий дом или дерево с котёнком.
    pub fn ladder_target(&self, ts: f32) -> Option<(Rect, Vec2)> {
        if let Some(i) = self.tower {
            let r = self.houses[i].rect(ts);
            return Some((r, top_of(r, ts)));
        }
        let t = self.rescue.as_ref()?.tree? * ts;
        Some((Rect::new(t.x - ts, t.y - ts, ts * 2.0, ts * 2.0), t - vec2(0.0, ts * 1.2)))
    }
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
    let (Some(r), Some((_, top))) = (&town.rescue, town.ladder_target(ts)) else { return };
    if let Some(tr) = r.tree {
        draw_big_tree(tr * ts, ts);
    }
    let mom = r.mom * ts;
    let wave = (t * 6.0).sin() * 0.15;
    match r.kid {
        Kid::Home(k) => {
            draw_kid(mom + vec2(-ts * 0.7, 0.0), ts * 2.6, true, 1, 0.0, false, MOM_SHIRT, SKIN);
            who(r, mom + vec2(ts * 0.8, ts * 0.4), ts * 1.7, 1, t);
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
            let p = top + vec2(0.0, if r.tree.is_some() { 0.0 } else { ts * 0.9 });
            who(r, p, ts * 1.8, -1, t);
            let m = if r.tree.is_some() { "Мяу!" } else { "Помогите!" };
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
            who(r, p, ts * 1.4, 0, t);
        }
        Kid::InCar => {
            who(r, car + vec2(0.0, -ts * 0.4), ts * 1.4, 1, t);
        }
        Kid::Home(_) => {}
    }
}

/// Кого спасаем: ребёнка или котёнка.
fn who(r: &Rescue, p: Vec2, s: f32, mood: i32, t: f32) {
    if r.tree.is_some() {
        crate::entities::runners::draw_cat(p, s * 1.1, t, false, Color::new(0.9, 0.2, 0.3, 1.0));
    } else {
        draw_kid(p, s, false, mood, (t * 6.0).sin() * 0.15 * (mood < 0) as i32 as f32, false, KID_SHIRT, SKIN);
    }
}

/// Большое дерево у дороги (на нём котёнок): ствол и пышная крона.
fn draw_big_tree(c: Vec2, ts: f32) {
    draw_circle(c.x + ts * 0.3, c.y + ts * 0.3, ts * 1.5, Color::new(0.0, 0.0, 0.0, 0.2));
    draw_rectangle(c.x - ts * 0.2, c.y - ts * 0.2, ts * 0.4, ts * 1.2, Color::new(0.45, 0.3, 0.18, 1.0));
    for (dx, dy, r) in [(0.0f32, -0.9f32, 1.1f32), (-0.7, -0.4, 0.8), (0.7, -0.4, 0.8), (0.0, -0.1, 0.9)] {
        draw_circle(c.x + dx * ts, c.y + dy * ts, r * ts, Color::new(0.25, 0.55, 0.25, 1.0));
    }
    draw_circle(c.x - ts * 0.3, c.y - ts * 1.2, ts * 0.4, Color::new(0.35, 0.65, 0.3, 1.0));
}
