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
    /// Взял острый нож / порезал палец.
    Knife,
    Cut,
    /// Бежит по дому / ударилась лбом о дверь.
    RunHome,
    DoorBump,
    /// Ковыряет в носу / кровь из носа.
    PickNose,
    NoseBleed,
    /// Босиком по старым доскам / заноза.
    Boards,
    Splinter,
    /// Много конфет / болит зуб.
    Sweets,
    Toothache,
    /// Машет на пчелу / ужалила.
    WaveBee,
    Sting,
    /// Кидаются песком / песок в глазу.
    SandThrow,
    SandEye,
    /// Прыгает с высокой лавочки / подвернул ногу.
    Bench,
    Ankle,
    /// Играет с дверью / прищемил палец.
    DoorPlay,
    Pinch,
    /// Лезет на шкаф по стулу / синяк.
    Climb,
    Bruise,
    /// Мыльные руки / мыло в глазу.
    SoapHands,
    SoapEye,
    /// Вечер у речки / комар.
    River,
    Mosquito,
    /// Зима без шапки / замёрзла.
    Winter,
    Frozen,
    /// Карусель / кружится голова.
    Carousel,
    Spin,
    /// Разбитое стекло / порезала коленку.
    Glass,
    KneeCut,
    /// Монетка во рту / проглотил.
    CoinMouth,
    Swallow,
    /// Стоит на качелях / ударилась зубом.
    Swing,
    ToothHit,
    /// Загорает без крема / обгорел.
    Sunbathe,
    Sunburn,
}

/// История: номер случая врача и два кадра (подпись, картинка).
pub struct Story {
    pub case: usize,
    pub frames: [(&'static str, Scene); 2],
}

/// Номера `doctor::CASES`: 30 — розетка, 31 — ремень (добавлены для
/// историй), остальные — старые случаи. Без истории — только то, где
/// причина не в поступке (температура, ухо, насморк) или слишком серьёзно
/// для истории (человек не отвечает, не дышит).
pub const STORIES: [Story; 27] = [
    Story { case: 30, frames: [("Мальчик помыл руки и не вытер их", Scene::WetHands), ("Сунул мокрую руку в розетку — его ударило током!", Scene::Socket)] },
    Story { case: 31, frames: [("Мальчик сел в машину и не пристегнулся", Scene::NoBelt), ("Машина резко затормозила — он ударился лбом", Scene::Brake)] },
    Story { case: 9, frames: [("Девочка побежала через дорогу не по зебре", Scene::RunRoad), ("Машина бибикнула, девочка упала и разбила коленку", Scene::Fall)] },
    Story { case: 2, frames: [("Мальчик потянулся к горячему чайнику", Scene::Kettle), ("И обжёг руку", Scene::Burn)] },
    Story { case: 8, frames: [("Мальчик нашёл в лесу незнакомые ягоды", Scene::Berries), ("Съел их — заболел живот", Scene::Belly)] },
    Story { case: 12, frames: [("Мальчик долго играл на солнце без панамки", Scene::Sun), ("Закружилась голова", Scene::Dizzy)] },
    Story { case: 23, frames: [("Мальчик весь день смотрел в планшет", Scene::Tablet), ("Заболели глаза", Scene::Eyes)] },
    Story { case: 18, frames: [("Девочка погладила чужую собаку без спроса", Scene::Dog), ("Собака испугалась и укусила", Scene::Bite)] },
    Story { case: 17, frames: [("Мальчик съел много мороженого", Scene::IceCream), ("Заболело горло", Scene::Throat)] },
    Story { case: 0, frames: [("Мальчик взял острый нож без спроса", Scene::Knife), ("И порезал палец", Scene::Cut)] },
    Story { case: 1, frames: [("Девочка бегала по дому и не смотрела вперёд", Scene::RunHome), ("Ударилась лбом о дверь", Scene::DoorBump)] },
    Story { case: 3, frames: [("Девочка ковыряла в носу", Scene::PickNose), ("Пошла кровь из носа", Scene::NoseBleed)] },
    Story { case: 4, frames: [("Мальчик бегал босиком по старым доскам", Scene::Boards), ("И занозил ногу", Scene::Splinter)] },
    Story { case: 5, frames: [("Девочка ела много конфет и не чистила зубы", Scene::Sweets), ("Заболел зуб", Scene::Toothache)] },
    Story { case: 7, frames: [("Девочка махала руками на пчелу", Scene::WaveBee), ("Пчела испугалась и ужалила", Scene::Sting)] },
    Story { case: 14, frames: [("Мальчики кидались песком", Scene::SandThrow), ("Песок попал мальчику в глаз", Scene::SandEye)] },
    Story { case: 15, frames: [("Мальчик прыгнул с высокой лавочки", Scene::Bench), ("И подвернул ногу", Scene::Ankle)] },
    Story { case: 19, frames: [("Мальчик играл с дверью", Scene::DoorPlay), ("Дверь закрылась и прищемила палец", Scene::Pinch)] },
    Story { case: 20, frames: [("Девочка полезла на шкаф по стулу", Scene::Climb), ("Упала — на коленке синяк", Scene::Bruise)] },
    Story { case: 21, frames: [("Мальчик тёр глаза мыльными руками", Scene::SoapHands), ("Мыло попало в глаз — щиплет", Scene::SoapEye)] },
    Story { case: 22, frames: [("Девочка вечером гуляла у речки, там комары", Scene::River), ("Комар укусил — чешется", Scene::Mosquito)] },
    Story { case: 24, frames: [("Девочка пошла гулять зимой без шапки и варежек", Scene::Winter), ("И замёрзла", Scene::Frozen)] },
    Story { case: 25, frames: [("Мальчик долго-долго крутился на карусели", Scene::Carousel), ("Закружилась голова", Scene::Spin)] },
    Story { case: 26, frames: [("Девочка бегала там, где разбитое стекло", Scene::Glass), ("И порезала коленку", Scene::KneeCut)] },
    Story { case: 27, frames: [("Мальчик взял монетку в рот", Scene::CoinMouth), ("И проглотил её!", Scene::Swallow)] },
    Story { case: 28, frames: [("Девочка встала ногами на качели", Scene::Swing), ("Упала, ударилась — шатается зуб", Scene::ToothHit)] },
    Story { case: 29, frames: [("Мальчик весь день загорал без крема", Scene::Sunbathe), ("Кожа покраснела — обгорел", Scene::Sunburn)] },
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
    // Ребёнок наверху (лавочка, стул, качели) — чуть меньше, чтобы влез.
    let up = s * 0.8;
    let kid_up = |c: Vec2, mood: i32, ang: f32| draw_kid(c, up, girl, mood, ang, false, shirt, SKIN);
    // Точки на ребёнке с центром `c` (как в `draw_kid`).
    let head = |c: Vec2| c + vec2(0.0, -0.28 * s);
    let hand = |c: Vec2, k: f32| c + vec2(k * 0.22 * s, 0.06 * s);
    let knee = |c: Vec2, k: f32| c + vec2(k * 0.07 * s, 0.23 * s);
    let foot = |c: Vec2, k: f32| c + vec2(k * 0.09 * s, 0.38 * s);
    // Где болит — красное колечко.
    let ring = |p: Vec2| draw_circle_lines(p.x, p.y, ts * 0.55, 3.0, red);
    // «Бум» — жёлтые лучики.
    let burst = |b: Vec2| {
        for j in 0..6 {
            let a = j as f32 * 1.05;
            draw_line(b.x, b.y, b.x + a.cos() * ts * 0.8, b.y + a.sin() * ts * 0.8, 3.0, Color::new(1.0, 0.8, 0.1, 1.0));
        }
    };
    let floor = Color::new(0.78, 0.62, 0.45, 1.0);
    let grass = Color::new(0.5, 0.7, 0.42, 1.0);
    let wood = Color::new(0.55, 0.38, 0.22, 1.0);
    let hurt = sc != scene_first(sc);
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
                    let e = head(at(0.5, 0.55)) + vec2(k * s * 0.05, -s * 0.02);
                    draw_circle_lines(e.x, e.y, ts * 0.3, 2.0, red);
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
        Scene::Knife | Scene::Cut => {
            ground(floor);
            draw_rectangle(at(0.08, 0.6).x, at(0.0, 0.6).y, r.w * 0.36, r.h * 0.05, wood);
            let c = at(0.6, 0.55);
            kid(c, if hurt { -1 } else { 0 }, 0.0);
            let (kp, ang) = if hurt { (at(0.25, 0.58), 0.0) } else { (hand(c, -1.0), -0.6) };
            let d = Vec2::from_angle(ang);
            draw_line(kp.x, kp.y, kp.x + d.x * ts * 1.0, kp.y + d.y * ts * 1.0, ts * 0.35, Color::new(0.2, 0.2, 0.25, 1.0));
            let tip = kp - d * ts * 2.6;
            draw_triangle(kp + d.perp() * ts * 0.25, kp - d.perp() * ts * 0.25, tip, Color::new(0.75, 0.78, 0.82, 1.0));
            if hurt {
                let h = hand(c, -1.0);
                draw_circle(h.x, h.y, ts * 0.15, red);
                ring(h);
            }
        }
        Scene::RunHome | Scene::DoorBump => {
            ground(floor);
            draw_rectangle(r.x + r.w * 0.12, r.y + r.h * 0.12, r.w * 0.16, r.h * 0.7, wood);
            draw_circle(r.x + r.w * 0.25, r.y + r.h * 0.5, ts * 0.2, Color::new(0.9, 0.8, 0.3, 1.0));
            if hurt {
                let c = at(0.42, 0.55);
                kid(c, -1, -0.12);
                let h = head(c) + vec2(-0.1 * s, -0.04 * s);
                burst(h - vec2(ts * 0.6, 0.0));
                draw_circle(h.x, h.y, ts * 0.2, red);
            } else {
                let c = at(0.72 - (t * 0.05).min(0.12), 0.55);
                kid(c, 1, -0.1);
                for j in 0..3 {
                    let y = c.y - s * 0.1 + j as f32 * s * 0.1;
                    draw_line(c.x + s * 0.25, y, c.x + s * 0.45, y, 3.0, Color::new(0.4, 0.4, 0.45, 0.7));
                }
            }
        }
        Scene::PickNose | Scene::NoseBleed => {
            let c = at(0.5, 0.55);
            kid(c, if hurt { -1 } else { 0 }, 0.0);
            let nose = head(c) + vec2(0.0, 0.03 * s);
            if hurt {
                draw_circle(nose.x, nose.y + 0.03 * s, s * 0.018, red);
                ring(nose);
            } else {
                let h = hand(c, 1.0);
                draw_line(h.x, h.y, nose.x + s * 0.01, nose.y, s * 0.03, SKIN);
            }
        }
        Scene::Boards | Scene::Splinter => {
            for j in 0..6 {
                let x = r.x + r.w * j as f32 / 6.0;
                draw_rectangle(x, r.y + r.h * 0.82, r.w / 6.0 - 3.0, r.h * 0.18, Color::new(0.6, 0.48, 0.35, 1.0));
                draw_line(x + 6.0, r.y + r.h * 0.88, x + r.w / 6.0 - 12.0, r.y + r.h * 0.9, 2.0, Color::new(0.4, 0.3, 0.2, 1.0));
            }
            let c = at(if hurt { 0.5 } else { 0.35 + (t * 0.05).min(0.2) }, 0.55);
            kid(c, if hurt { -1 } else { 1 }, 0.0);
            if hurt {
                let f = foot(c, 1.0);
                draw_line(f.x - ts * 0.2, f.y - ts * 0.1, f.x + ts * 0.2, f.y + ts * 0.1, 3.0, wood);
                ring(f);
            }
        }
        Scene::Sweets | Scene::Toothache => {
            draw_rectangle(at(0.06, 0.62).x, at(0.0, 0.62).y, r.w * 0.34, r.h * 0.05, wood);
            let cols = [Color::new(0.95, 0.3, 0.4, 1.0), Color::new(0.3, 0.7, 0.95, 1.0), Color::new(0.95, 0.8, 0.2, 1.0), Color::new(0.5, 0.85, 0.4, 1.0)];
            for j in 0..7 {
                let p = at(0.1 + j as f32 * 0.04, 0.58 - (j % 2) as f32 * 0.03);
                draw_circle(p.x, p.y, ts * 0.32, cols[j % 4]);
                draw_triangle(p + vec2(-ts * 0.3, 0.0), p + vec2(-ts * 0.6, -ts * 0.2), p + vec2(-ts * 0.6, ts * 0.2), cols[j % 4]);
            }
            let c = at(0.65, 0.55);
            kid(c, if hurt { -1 } else { 1 }, 0.0);
            if hurt {
                let cheek = head(c) + vec2(0.1 * s, 0.05 * s);
                ring(cheek);
                let h = hand(c, 1.0);
                draw_line(h.x, h.y, cheek.x, cheek.y, s * 0.03, SKIN);
            }
        }
        Scene::WaveBee | Scene::Sting => {
            ground(grass);
            let c = at(0.55, 0.55);
            kid(c, if hurt { -1 } else { 0 }, 0.0);
            let h = hand(c, 1.0);
            if hurt {
                draw_circle(h.x, h.y, ts * 0.12, red);
                ring(h);
                super::bee::draw_bee(at(0.85, 0.2), ts * 1.5, t, false, false);
            } else {
                super::bee::draw_bee(h + vec2(ts * 1.3, -ts * 0.8), ts * 1.5, t, true, false);
                for j in 0..2 {
                    let a = h + vec2(0.0, -ts * (0.5 + j as f32 * 0.4));
                    draw_circle_lines(a.x, a.y, ts * (0.5 + j as f32 * 0.3), 2.0, Color::new(0.3, 0.3, 0.35, 0.6));
                }
            }
        }
        Scene::SandThrow | Scene::SandEye => {
            ground(Color::new(0.93, 0.83, 0.55, 1.0));
            let (a, b) = (at(0.3, 0.55), at(0.72, 0.55));
            draw_kid(a, s, false, if hurt { 0 } else { 1 }, 0.0, false, shirt, SKIN);
            draw_kid(b, s, false, if hurt { -1 } else { 1 }, 0.0, hurt, Color::new(0.4, 0.75, 0.45, 1.0), SKIN);
            if hurt {
                ring(head(b) + vec2(0.05 * s, -0.02 * s));
            } else {
                let h = hand(a, 1.0);
                for j in 0..8 {
                    let u = ((t * 0.8 + j as f32 * 0.13) % 1.0) * 0.8;
                    let p = h.lerp(head(b), u) - vec2(0.0, (u * (1.0 - u)) * ts * 3.0);
                    draw_circle(p.x, p.y, ts * 0.12, Color::new(0.85, 0.7, 0.4, 1.0));
                }
            }
        }
        Scene::Bench | Scene::Ankle => {
            ground(grass);
            let top = r.y + r.h * 0.6;
            draw_rectangle(r.x + r.w * 0.2, top, r.w * 0.3, r.h * 0.05, wood);
            for x in [0.22f32, 0.46] {
                draw_rectangle(r.x + r.w * x, top, r.w * 0.025, r.h * 0.22, wood);
            }
            if hurt {
                let c = at(0.68, 0.55);
                kid(c, -1, 0.0);
                ring(foot(c, 1.0));
            } else {
                let c = vec2(r.x + r.w * 0.35, top - 0.4 * up);
                kid_up(c, 1, 0.0);
            }
        }
        Scene::DoorPlay | Scene::Pinch => {
            ground(floor);
            // Проём и дверь: открыта и качается — или захлопнулась.
            let x0 = r.x + r.w * 0.2;
            draw_rectangle(x0 - 4.0, r.y + r.h * 0.12, 8.0, r.h * 0.7, Color::new(0.4, 0.3, 0.2, 1.0));
            let w = if hurt { r.w * 0.2 } else { r.w * (0.06 + 0.06 * (t * 2.0).sin().abs()) };
            draw_rectangle(x0, r.y + r.h * 0.12, w, r.h * 0.7, wood);
            let c = vec2(x0 + w + 0.22 * s, at(0.0, 0.55).y);
            kid(c, if hurt { -1 } else { 1 }, 0.0);
            if hurt {
                let h = hand(c, -1.0);
                ring(h);
                draw_text_nice_small("Ай!", head(c) + vec2(s * 0.2, -s * 0.1), ts);
            }
        }
        Scene::Climb | Scene::Bruise => {
            ground(floor);
            draw_rectangle(r.x + r.w * 0.08, r.y + r.h * 0.08, r.w * 0.26, r.h * 0.74, Color::new(0.65, 0.48, 0.32, 1.0));
            draw_line(r.x + r.w * 0.21, r.y + r.h * 0.1, r.x + r.w * 0.21, r.y + r.h * 0.8, 2.0, Color::new(0.4, 0.3, 0.2, 1.0));
            let seat = r.y + r.h * 0.66;
            draw_rectangle(r.x + r.w * 0.4, seat, r.w * 0.14, r.h * 0.04, wood);
            draw_rectangle(r.x + r.w * 0.52, seat - r.h * 0.2, r.w * 0.02, r.h * 0.2, wood);
            for x in [0.41f32, 0.51] {
                draw_rectangle(r.x + r.w * x, seat, r.w * 0.02, r.h * 0.2, wood);
            }
            if hurt {
                let c = at(0.72, 0.55);
                kid(c, -1, 0.0);
                let k = knee(c, 1.0);
                draw_circle(k.x, k.y, ts * 0.2, Color::new(0.55, 0.35, 0.65, 1.0));
                ring(k);
            } else {
                let c = vec2(r.x + r.w * 0.47, seat - 0.4 * up);
                kid_up(c, 0, -0.1);
            }
        }
        Scene::SoapHands | Scene::SoapEye => {
            draw_rectangle(at(0.1, 0.6).x, at(0.0, 0.6).y, r.w * 0.25, r.h * 0.1, WHITE);
            draw_rectangle(at(0.2, 0.45).x, at(0.0, 0.45).y, r.w * 0.03, r.h * 0.15, Color::new(0.6, 0.6, 0.65, 1.0));
            let c = at(0.6, 0.55);
            draw_kid(c, s, girl, if hurt { -1 } else { 0 }, 0.0, hurt, shirt, SKIN);
            let eye = head(c) + vec2(0.05 * s, -0.02 * s);
            let h = hand(c, 1.0);
            draw_line(h.x, h.y, eye.x + 0.03 * s, eye.y + 0.02 * s, s * 0.03, SKIN);
            for j in 0..6 {
                let a = j as f32 * 1.1 + t;
                let p = if hurt { eye } else { h.lerp(eye, 0.5) } + vec2(a.cos(), a.sin()) * ts * 0.6;
                draw_circle_lines(p.x, p.y, ts * 0.18, 2.0, Color::new(0.55, 0.75, 1.0, 1.0));
            }
            if hurt {
                ring(eye);
            }
        }
        Scene::River | Scene::Mosquito => {
            draw_rectangle(r.x, r.y, r.w, r.h * 0.82, Color::new(0.55, 0.55, 0.75, 1.0));
            draw_rectangle(r.x, r.y + r.h * 0.62, r.w * 0.35, r.h * 0.2, Color::new(0.35, 0.55, 0.85, 1.0));
            ground(grass);
            let c = at(0.62, 0.55);
            kid(c, if hurt { -1 } else { 1 }, 0.0);
            let n = if hurt { 2 } else { 5 };
            for j in 0..n {
                let a = t * 2.0 + j as f32 * 1.3;
                let p = at(0.35 + 0.1 * (j as f32 * 1.7).sin(), 0.35) + vec2(a.cos(), a.sin() * 0.5) * ts * 1.5;
                draw_circle(p.x, p.y, ts * 0.1, Color::new(0.15, 0.15, 0.15, 1.0));
                draw_circle(p.x, p.y - ts * 0.1, ts * 0.08, Color::new(1.0, 1.0, 1.0, 0.6));
            }
            if hurt {
                let h = hand(c, 1.0) + vec2(-0.05 * s, -0.08 * s);
                draw_circle(h.x, h.y, ts * 0.15, Color::new(1.0, 0.55, 0.55, 1.0));
                ring(h);
            }
        }
        Scene::Winter | Scene::Frozen => {
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.75, 0.82, 0.92, 1.0));
            ground(WHITE);
            for j in 0..18 {
                let x = r.x + r.w * ((j as f32 * 0.37) % 1.0);
                let y = r.y + r.h * ((j as f32 * 0.21 + t * 0.15) % 0.82);
                draw_circle(x, y, ts * 0.12, WHITE);
            }
            let shake = if hurt { (t * 25.0).sin() * 0.04 } else { 0.0 };
            let c = at(0.5, 0.55);
            kid(c, if hurt { -1 } else { 1 }, shake);
            if hurt {
                draw_text_nice_small("Брр!", head(c) + vec2(s * 0.2, -s * 0.1), ts);
                for k in [-1.0f32, 1.0] {
                    let h = hand(c, k);
                    draw_circle(h.x, h.y, s * 0.04, Color::new(0.7, 0.8, 1.0, 1.0));
                }
            }
        }
        Scene::Carousel | Scene::Spin => {
            ground(grass);
            let base = at(0.35, 0.78);
            draw_ellipse(base.x, base.y, r.w * 0.22, r.h * 0.05, 0.0, Color::new(0.85, 0.35, 0.3, 1.0));
            draw_rectangle(base.x - 3.0, r.y + r.h * 0.2, 6.0, base.y - r.y - r.h * 0.2, Color::new(0.5, 0.5, 0.55, 1.0));
            if hurt {
                let c = at(0.72, 0.55);
                kid(c, -1, (t * 2.0).sin() * 0.15);
                let h = head(c) - vec2(0.0, 0.2 * s);
                for j in 0..3 {
                    let a = t * 3.0 + j as f32 * 2.1;
                    draw_circle(h.x + a.cos() * ts * 0.9, h.y + a.sin() * ts * 0.3, ts * 0.15, Color::new(1.0, 0.85, 0.2, 1.0));
                }
            } else {
                let c = vec2(base.x + (t * 3.0).sin() * r.w * 0.15, base.y - 0.38 * s);
                kid(c, 1, 0.0);
            }
        }
        Scene::Glass | Scene::KneeCut => {
            ground(Color::new(0.55, 0.55, 0.57, 1.0));
            for j in 0..6 {
                let p = at(0.2 + j as f32 * 0.05, 0.86 + (j % 2) as f32 * 0.04);
                draw_triangle(p, p + vec2(ts * 0.5, -ts * 0.3), p + vec2(ts * 0.2, ts * 0.25), Color::new(0.7, 0.9, 1.0, 0.9));
            }
            if hurt {
                let c = at(0.55, 0.55);
                kid(c, -1, 0.0);
                let k = knee(c, 1.0);
                draw_circle(k.x, k.y, ts * 0.15, red);
                ring(k);
            } else {
                let c = at(0.75 - (t * 0.05).min(0.15), 0.55);
                kid(c, 1, -0.1);
            }
        }
        Scene::CoinMouth | Scene::Swallow => {
            let c = at(0.5, 0.55);
            kid(c, if hurt { -1 } else { 0 }, 0.0);
            if hurt {
                let th = c - vec2(0.0, 0.12 * s);
                ring(th);
                draw_text_nice_small("Ой!", head(c) + vec2(s * 0.2, -s * 0.1), ts);
            } else {
                let m = head(c) + vec2(0.0, 0.07 * s);
                draw_circle(m.x, m.y, s * 0.035, Color::new(0.95, 0.78, 0.2, 1.0));
                draw_circle_lines(m.x, m.y, s * 0.035, 2.0, Color::new(0.7, 0.55, 0.1, 1.0));
            }
        }
        Scene::Swing | Scene::ToothHit => {
            ground(grass);
            let (top, x0, x1) = (r.y + r.h * 0.06, r.x + r.w * 0.2, r.x + r.w * 0.55);
            for x in [x0, x1] {
                draw_line(x, top, x, r.y + r.h * 0.82, 6.0, Color::new(0.45, 0.45, 0.5, 1.0));
            }
            draw_line(x0, top, x1, top, 6.0, Color::new(0.45, 0.45, 0.5, 1.0));
            let pivot = vec2((x0 + x1) / 2.0, top);
            let a = if hurt { 0.0 } else { (t * 2.5).sin() * 0.4 };
            let seat = pivot + Vec2::from_angle(std::f32::consts::FRAC_PI_2 + a) * r.h * 0.62;
            for k in [-1.0f32, 1.0] {
                let side = vec2(k * ts * 0.9, 0.0);
                draw_line(pivot.x + side.x, pivot.y, seat.x + side.x, seat.y, 2.0, Color::new(0.3, 0.3, 0.3, 1.0));
            }
            draw_rectangle(seat.x - ts * 1.1, seat.y, ts * 2.2, ts * 0.3, wood);
            if hurt {
                let c = at(0.78, 0.55);
                kid(c, -1, 0.0);
                ring(head(c) + vec2(0.0, 0.07 * s));
            } else {
                let c = seat + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + a) * 0.4 * up;
                kid_up(c, 1, a);
            }
        }
        Scene::Sunbathe | Scene::Sunburn => {
            draw_rectangle(r.x, r.y + r.h * 0.55, r.w, r.h * 0.27, Color::new(0.35, 0.6, 0.85, 1.0));
            ground(Color::new(0.93, 0.83, 0.55, 1.0));
            let sun = at(0.85, 0.15);
            draw_circle(sun.x, sun.y, ts * 1.3, Color::new(1.0, 0.85, 0.2, 1.0));
            if hurt {
                let c = at(0.45, 0.55);
                draw_kid(c, s, girl, -1, 0.0, false, shirt, Color::new(0.98, 0.55, 0.45, 1.0));
                ring(hand(c, 1.0) - vec2(0.0, 0.1 * s));
            } else {
                draw_rectangle(r.x + r.w * 0.2, r.y + r.h * 0.84, r.w * 0.5, r.h * 0.08, Color::new(0.95, 0.4, 0.4, 1.0));
                draw_kid(at(0.45, 0.83), s, girl, 1, std::f32::consts::FRAC_PI_2, true, shirt, SKIN);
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

/// Первый кадр пары (причина) — второй (что случилось) рисуется той же
/// ветвью с `hurt`.
fn scene_first(sc: Scene) -> Scene {
    use Scene::*;
    match sc {
        Socket => WetHands,
        Brake => NoBelt,
        Fall => RunRoad,
        Burn => Kettle,
        Belly => Berries,
        Dizzy => Sun,
        Eyes => Tablet,
        Bite => Dog,
        Throat => IceCream,
        Cut => Knife,
        DoorBump => RunHome,
        NoseBleed => PickNose,
        Splinter => Boards,
        Toothache => Sweets,
        Sting => WaveBee,
        SandEye => SandThrow,
        Ankle => Bench,
        Pinch => DoorPlay,
        Bruise => Climb,
        SoapEye => SoapHands,
        Mosquito => River,
        Frozen => Winter,
        Spin => Carousel,
        KneeCut => Glass,
        Swallow => CoinMouth,
        ToothHit => Swing,
        Sunburn => Sunbathe,
        other => other,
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
            // Мальчик/девочка в истории — как в случае врача.
            let girl = super::super::doctor::CASES[st.case].girl;
            let first = st.frames[0].0;
            assert_eq!(first.starts_with("Девочк"), girl, "история {i} «{first}»: не тот ребёнок для случая {}", st.case);
            // Второй кадр — пара первого.
            assert_eq!(scene_first(st.frames[1].1), scene_first(st.frames[0].1), "история {i}: кадры из разных пар");
        }
    }
}
