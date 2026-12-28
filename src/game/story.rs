//! Истории у врача: перед вопросом «Что болит?» — короткая история в два
//! кадра, что случилось (причина → следствие). Так понятно, откуда беда и
//! что так делать нельзя: мокрая рука в розетке, не пристегнулся, бежал не
//! по зебре, горячий чайник, незнакомые ягоды…
//!
//! Кадр — 3,5 секунды (или выстрел ребёнка — следующий). Потом обычный
//! вопрос врача про этот же случай (`doctor::CASES`).

use macroquad::prelude::*;
use super::doctor::{caption, draw_kid};

/// Картинка кадра.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    /// Мокрые руки (капли).
    WetHands,
    /// Рука у розетки, молния.
    Socket,
    /// В машине без ремня.
    NoBelt,
    /// Машина резко тормозит, ребёнок ударился.
    Brake,
    /// Бежит через дорогу не по зебре, машина.
    RunRoad,
    /// Упал, коленка.
    Fall,
    /// Тянется к чайнику.
    Kettle,
    /// Ожог: рука красная, пар.
    Burn,
    /// Незнакомые ягоды на кусте.
    Berries,
    /// Болит живот.
    Belly,
    /// Солнце, без панамки.
    Sun,
    /// Кружится голова.
    Dizzy,
    /// Планшет.
    Tablet,
    /// Глаза болят.
    Eyes,
    /// Чужая собака.
    Dog,
    /// Укус.
    Bite,
    /// Много мороженого.
    IceCream,
    /// Горло.
    Throat,
}

/// История: номер случая врача и два кадра (подпись, картинка).
pub struct Story {
    pub case: usize,
    pub frames: [(&'static str, Scene); 2],
}

/// Номера `doctor::CASES`: 30 — розетка, 31 — ремень (добавлены для
/// историй), остальные — старые случаи.
pub const STORIES: [Story; 9] = [
    Story { case: 30, frames: [("Мальчик помыл руки и не вытер их", Scene::WetHands), ("Сунул мокрую руку в розетку — его ударило током!", Scene::Socket)] },
    Story { case: 31, frames: [("Мальчик сел в машину и не пристегнулся", Scene::NoBelt), ("Машина резко затормозила — он ударился лбом", Scene::Brake)] },
    Story { case: 9, frames: [("Девочка побежала через дорогу не по зебре", Scene::RunRoad), ("Машина бибикнула, девочка упала и разбила коленку", Scene::Fall)] },
    Story { case: 2, frames: [("Мальчик потянулся к горячему чайнику", Scene::Kettle), ("И обжёг руку", Scene::Burn)] },
    Story { case: 8, frames: [("Мальчик нашёл в лесу незнакомые ягоды", Scene::Berries), ("Съел их — заболел живот", Scene::Belly)] },
    Story { case: 11, frames: [("Мальчик долго играл на солнце без панамки", Scene::Sun), ("Закружилась голова", Scene::Dizzy)] },
    Story { case: 22, frames: [("Мальчик весь день смотрел в планшет", Scene::Tablet), ("Заболели глаза", Scene::Eyes)] },
    Story { case: 18, frames: [("Девочка погладила чужую собаку без спроса", Scene::Dog), ("Собака испугалась и укусила", Scene::Bite)] },
    Story { case: 17, frames: [("Мальчик съел много мороженого", Scene::IceCream), ("Заболело горло", Scene::Throat)] },
];

/// История для случая, если есть.
pub fn for_case(case: usize) -> Option<usize> {
    STORIES.iter().position(|s| s.case == case)
}

/// Сколько секунд кадр.
pub const FRAME: f32 = 3.5;

/// Нарисовать кадр `k` истории `i` на всё поле (`t` — сколько идёт кадр).
pub fn draw(i: usize, k: usize, t: f32, field: Vec2, ts: f32) {
    let st = &STORIES[i];
    let girl = super::doctor::CASES[st.case].girl;
    draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.93, 0.9, 0.84, 1.0));
    // Рамка-картинка.
    let pic = Rect::new(ts * 3.0, ts * 3.0, field.x - ts * 6.0, field.y * 0.6);
    draw_rectangle(pic.x - 6.0, pic.y - 6.0, pic.w + 12.0, pic.h + 12.0, Color::new(0.45, 0.38, 0.3, 1.0));
    draw_rectangle(pic.x, pic.y, pic.w, pic.h, Color::new(0.82, 0.9, 0.96, 1.0));
    let (text, scene) = st.frames[k];
    draw_scene(scene, pic, girl, t, ts);
    // Номер кадра: кружочки.
    for j in 0..2 {
        let c = vec2(field.x / 2.0 + (j as f32 - 0.5) * ts * 1.2, pic.y - ts * 1.2);
        draw_circle(c.x, c.y, ts * 0.3, if j == k { Color::new(0.85, 0.3, 0.25, 1.0) } else { Color::new(0.7, 0.65, 0.6, 1.0) });
    }
    draw_rectangle(ts * 2.0, pic.y + pic.h + ts * 0.8, field.x - ts * 4.0, ts * 4.2, Color::new(0.2, 0.22, 0.3, 0.9));
    caption(text, vec2(field.x / 2.0, pic.y + pic.h + ts * 2.9), field.x - ts * 6.0, 1.0);
    if k == 1 {
        caption("Что теперь делать?", vec2(field.x / 2.0, field.y - ts * 1.6), field.x - ts * 6.0, (t / 1.0).min(1.0));
    }
}

const SKIN: Color = Color::new(0.98, 0.8, 0.65, 1.0);

fn draw_scene(sc: Scene, r: Rect, girl: bool, t: f32, ts: f32) {
    let at = |x: f32, y: f32| vec2(r.x + r.w * x, r.y + r.h * y);
    let shirt = if girl { Color::new(0.95, 0.45, 0.6, 1.0) } else { Color::new(0.35, 0.55, 0.95, 1.0) };
    let s = r.h * 0.75;
    let kid = |c: Vec2, mood: i32, ang: f32| draw_kid(c, s, girl, mood, ang, false, shirt, SKIN);
    let red = Color::new(0.9, 0.15, 0.15, 1.0);
    let ground = |col: Color| draw_rectangle(r.x, r.y + r.h * 0.82, r.w, r.h * 0.18, col);
    match sc {
        Scene::WetHands => {
            // Раковина, кран, капли с рук.
            draw_rectangle(at(0.15, 0.55).x, at(0.15, 0.55).y, r.w * 0.25, r.h * 0.1, WHITE);
            draw_rectangle(at(0.25, 0.4).x, at(0.25, 0.4).y, r.w * 0.03, r.h * 0.15, Color::new(0.6, 0.6, 0.65, 1.0));
            kid(at(0.6, 0.55), 1, 0.0);
            for j in 0..4 {
                let y = at(0.0, 0.62 + ((t * 1.2 + j as f32 * 0.25) % 1.0) * 0.2).y;
                for x in [0.52f32, 0.68] {
                    draw_circle(at(x, 0.0).x, y, ts * 0.15, Color::new(0.4, 0.65, 1.0, 1.0));
                }
            }
        }
        Scene::Socket => {
            // Розетка на стене, рука, молния, ребёнок отлетает.
            let so = at(0.25, 0.45);
            draw_rectangle(so.x - ts * 0.9, so.y - ts * 0.9, ts * 1.8, ts * 1.8, WHITE);
            draw_rectangle_lines(so.x - ts * 0.9, so.y - ts * 0.9, ts * 1.8, ts * 1.8, 2.0, Color::new(0.5, 0.5, 0.5, 1.0));
            for k in [-1.0f32, 1.0] {
                draw_circle(so.x + k * ts * 0.35, so.y, ts * 0.15, Color::new(0.2, 0.2, 0.2, 1.0));
            }
            kid(at(0.55, 0.55), -1, -0.25);
            if (t * 6.0).fract() < 0.6 {
                let mut p = so + vec2(ts * 1.0, 0.0);
                for j in 0..5 {
                    let q = p + vec2(ts * 0.6, if j % 2 == 0 { -ts * 0.5 } else { ts * 0.5 });
                    draw_line(p.x, p.y, q.x, q.y, 5.0, Color::new(1.0, 0.85, 0.1, 1.0));
                    p = q;
                }
            }
        }
        Scene::NoBelt | Scene::Brake => {
            // Машина сбоку, ребёнок внутри; ремень висит (не пристёгнут).
            let shift = if sc == Scene::Brake { (t * 3.0).min(1.0) * 0.06 } else { 0.0 };
            let car = Rect::new(r.x + r.w * 0.12, r.y + r.h * 0.35, r.w * 0.76, r.h * 0.4);
            ground(Color::new(0.5, 0.5, 0.52, 1.0));
            draw_rectangle(car.x, car.y, car.w, car.h, Color::new(0.85, 0.3, 0.25, 1.0));
            draw_rectangle(car.x + car.w * 0.3, car.y - car.h * 0.5, car.w * 0.45, car.h * 0.55, Color::new(0.85, 0.3, 0.25, 1.0));
            draw_rectangle(car.x + car.w * 0.34, car.y - car.h * 0.42, car.w * 0.37, car.h * 0.45, Color::new(0.75, 0.88, 1.0, 1.0));
            for x in [0.22f32, 0.78] {
                draw_circle(car.x + car.w * x, car.y + car.h, car.h * 0.3, Color::new(0.15, 0.15, 0.15, 1.0));
            }
            let head = vec2(car.x + car.w * (0.5 + shift), car.y - car.h * 0.15);
            draw_circle(head.x, head.y, ts * 0.9, SKIN);
            draw_circle(head.x, head.y - ts * 0.6, ts * 0.6, Color::new(0.35, 0.22, 0.1, 1.0));
            // Ремень висит сбоку.
            draw_line(car.x + car.w * 0.36, car.y - car.h * 0.35, car.x + car.w * 0.38, car.y + car.h * 0.1, 5.0, Color::new(0.2, 0.2, 0.2, 1.0));
            if sc == Scene::Brake {
                // Тормозной след и «бум» у лба.
                draw_line(car.x - ts * 2.0, car.y + car.h * 1.25, car.x, car.y + car.h * 1.25, 4.0, Color::new(0.2, 0.2, 0.2, 1.0));
                let b = head + vec2(ts * 1.2, -ts * 0.6);
                for j in 0..6 {
                    let a = j as f32 * 1.05;
                    draw_line(b.x, b.y, b.x + a.cos() * ts * 0.8, b.y + a.sin() * ts * 0.8, 3.0, Color::new(1.0, 0.8, 0.1, 1.0));
                }
                draw_circle(head.x + ts * 0.5, head.y - ts * 0.3, ts * 0.25, red);
            }
        }
        Scene::RunRoad | Scene::Fall => {
            ground(Color::new(0.5, 0.5, 0.52, 1.0));
            // Зебра в стороне — а ребёнок бежит не там.
            for j in 0..5 {
                draw_rectangle(r.x + r.w * (0.72 + j as f32 * 0.05), r.y + r.h * 0.84, r.w * 0.025, r.h * 0.14, WHITE);
            }
            let car_x = if sc == Scene::RunRoad { 0.05 + (t * 0.08).min(0.12) } else { 0.15 };
            draw_rectangle(r.x + r.w * car_x, r.y + r.h * 0.62, r.w * 0.2, r.h * 0.2, Color::new(0.4, 0.55, 0.75, 1.0));
            if sc == Scene::RunRoad {
                kid(at(0.5, 0.55), 0, 0.0);
            } else {
                kid(at(0.5, 0.7), -1, std::f32::consts::FRAC_PI_2 * 0.8);
                draw_circle(at(0.44, 0.78).x, at(0.44, 0.78).y, ts * 0.25, red);
                draw_text_nice_small("Би-би!", at(0.22, 0.5), ts);
            }
        }
        Scene::Kettle | Scene::Burn => {
            // Стол, чайник с паром.
            draw_rectangle(r.x + r.w * 0.1, r.y + r.h * 0.62, r.w * 0.4, r.h * 0.06, Color::new(0.6, 0.42, 0.28, 1.0));
            let k = at(0.3, 0.52);
            draw_circle(k.x, k.y, ts * 1.2, Color::new(0.75, 0.75, 0.8, 1.0));
            draw_rectangle(k.x + ts * 0.8, k.y - ts * 0.6, ts * 0.9, ts * 0.25, Color::new(0.75, 0.75, 0.8, 1.0));
            for j in 0..3 {
                let y = k.y - ts * (1.5 + ((t + j as f32 * 0.3) % 1.0) * 1.5);
                draw_circle(k.x + (j as f32 - 1.0) * ts * 0.4, y, ts * 0.3, Color::new(1.0, 1.0, 1.0, 0.7));
            }
            kid(at(0.65, 0.55), if sc == Scene::Burn { -1 } else { 0 }, 0.0);
            if sc == Scene::Burn {
                let h = at(0.55, 0.58);
                draw_circle(h.x, h.y, ts * 0.45, Color::new(1.0, 0.35, 0.3, 0.8));
            }
        }
        Scene::Berries | Scene::Belly => {
            ground(Color::new(0.5, 0.7, 0.42, 1.0));
            let b = at(0.27, 0.6);
            draw_circle(b.x, b.y, ts * 2.0, Color::new(0.25, 0.5, 0.25, 1.0));
            for j in 0..7 {
                let a = j as f32 * 0.9;
                draw_circle(b.x + a.cos() * ts * 1.2, b.y + a.sin() * ts * 1.0, ts * 0.22, Color::new(0.45, 0.1, 0.45, 1.0));
            }
            kid(at(0.65, 0.55), if sc == Scene::Belly { -1 } else { 1 }, 0.0);
            if sc == Scene::Belly {
                let p = at(0.65, 0.6);
                draw_circle_lines(p.x, p.y, ts * 0.6, 3.0, red);
            }
        }
        Scene::Sun | Scene::Dizzy => {
            ground(Color::new(0.85, 0.78, 0.55, 1.0));
            let sun = at(0.15, 0.2);
            draw_circle(sun.x, sun.y, ts * 1.4, Color::new(1.0, 0.85, 0.2, 1.0));
            for j in 0..8 {
                let a = j as f32 * 0.785 + t * 0.3;
                draw_line(sun.x + a.cos() * ts * 1.7, sun.y + a.sin() * ts * 1.7, sun.x + a.cos() * ts * 2.3, sun.y + a.sin() * ts * 2.3, 3.0, Color::new(1.0, 0.75, 0.1, 1.0));
            }
            kid(at(0.6, 0.55), if sc == Scene::Dizzy { -1 } else { 1 }, if sc == Scene::Dizzy { (t * 2.0).sin() * 0.15 } else { 0.0 });
            if sc == Scene::Dizzy {
                let h = at(0.6, 0.2);
                for j in 0..3 {
                    let a = t * 3.0 + j as f32 * 2.1;
                    draw_circle(h.x + a.cos() * ts * 0.9, h.y + a.sin() * ts * 0.3, ts * 0.15, Color::new(1.0, 0.85, 0.2, 1.0));
                }
            }
        }
        Scene::Tablet | Scene::Eyes => {
            kid(at(0.5, 0.55), if sc == Scene::Eyes { -1 } else { 0 }, 0.0);
            let p = at(0.5, 0.62);
            draw_rectangle(p.x - ts * 1.0, p.y - ts * 0.7, ts * 2.0, ts * 1.4, Color::new(0.15, 0.15, 0.18, 1.0));
            draw_rectangle(p.x - ts * 0.85, p.y - ts * 0.55, ts * 1.7, ts * 1.1, Color::new(0.4, 0.75, 1.0, 1.0));
            if sc == Scene::Eyes {
                for k in [-1.0f32, 1.0] {
                    let e = at(0.5, 0.0) + vec2(k * s * 0.05, r.y + r.h * 0.55 - s * 0.3 - r.y);
                    draw_circle_lines(e.x, e.y + r.y, ts * 0.3, 2.0, red);
                }
            }
        }
        Scene::Dog | Scene::Bite => {
            ground(Color::new(0.5, 0.7, 0.42, 1.0));
            let d = at(0.3, 0.66);
            let fur = Color::new(0.6, 0.45, 0.3, 1.0);
            draw_ellipse(d.x, d.y, ts * 1.6, ts * 0.8, 0.0, fur);
            draw_circle(d.x - ts * 1.6, d.y - ts * 0.6, ts * 0.7, fur);
            draw_circle(d.x - ts * 1.85, d.y - ts * 0.75, ts * 0.12, BLACK);
            for x in [-1.0f32, -0.3, 0.4, 1.1] {
                draw_rectangle(d.x + x * ts, d.y + ts * 0.5, ts * 0.3, ts * 0.8, fur);
            }
            kid(at(0.62, 0.55), if sc == Scene::Bite { -1 } else { 1 }, 0.0);
            if sc == Scene::Bite {
                let h = at(0.53, 0.58);
                draw_circle(h.x, h.y, ts * 0.3, red);
                draw_text_nice_small("Гав!", at(0.12, 0.45), ts);
            }
        }
        Scene::IceCream | Scene::Throat => {
            kid(at(0.5, 0.55), if sc == Scene::Throat { -1 } else { 1 }, 0.0);
            if sc == Scene::IceCream {
                for j in 0..3 {
                    let c = at(0.2 + j as f32 * 0.06, 0.7);
                    draw_triangle(c + vec2(-ts * 0.3, 0.0), c + vec2(ts * 0.3, 0.0), c + vec2(0.0, ts * 1.0), Color::new(0.85, 0.65, 0.35, 1.0));
                    draw_circle(c.x, c.y - ts * 0.1, ts * 0.38, [Color::new(1.0, 0.75, 0.85, 1.0), Color::new(0.95, 0.95, 0.9, 1.0), Color::new(0.6, 0.4, 0.25, 1.0)][j]);
                }
            } else {
                let p = at(0.5, 0.45);
                draw_circle_lines(p.x, p.y, ts * 0.5, 3.0, red);
            }
        }
    }
}

fn draw_text_nice_small(text: &str, at: Vec2, ts: f32) {
    crate::ui_text::draw_text_nice(text, at.x, at.y, ts * 1.0, Color::new(0.2, 0.2, 0.25, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// У каждой истории свой случай врача, и он есть.
    #[test]
    fn stories_point_to_cases() {
        for (i, st) in STORIES.iter().enumerate() {
            assert!(st.case < super::super::doctor::CASES.len(), "история {i}");
            assert_eq!(for_case(st.case), Some(i), "две истории про один случай");
        }
    }
}
