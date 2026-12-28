//! Профессия «Врач» (бонус «Скорая», лёгкий режим): танк ребёнка
//! становится скорой и едет к больному. Два вопроса (читает родитель):
//! 1. «Что болит у мальчика/девочки?» — большой человечек, больное место
//!    обведено красным кружком (в тексте — ни слова, что именно болит);
//!    ответы — человечки с подсвеченной частью тела;
//! 2. «<что случилось>. Что делать?» — ответы-картинки с действием:
//!    «обработать антисептиком и заклеить пластырем», «достать занозу
//!    пинцетом»…
//!
//! Правильный ответ — всегда один. «Позвать взрослого», «позвонить 112» и
//! «к врачу» никогда не бывают неверными ответами: так поступить можно
//! всегда, и ребёнок не должен услышать, что это «неправильно».
//!
//! Сама поездка (выезд, задания, возвращение) — в rocket.rs.

use macroquad::prelude::*;
use crate::ui_text::{draw_text_nice, measure_text_nice};

/// Часть тела.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Head,
    Arm,
    Leg,
    Belly,
    Nose,
    Tooth,
    Ear,
    Eye,
}

impl Part {
    pub const ALL: [Part; 8] = [Part::Head, Part::Arm, Part::Leg, Part::Belly, Part::Nose, Part::Tooth, Part::Ear, Part::Eye];

    pub fn word(self) -> &'static str {
        match self {
            Part::Head => "голова",
            Part::Arm => "рука",
            Part::Leg => "нога",
            Part::Belly => "живот",
            Part::Nose => "нос",
            Part::Tooth => "зуб",
            Part::Ear => "ухо",
            Part::Eye => "глаз",
        }
    }

    /// Где на человечке (доли размера, центр — середина картинки).
    fn spot(self) -> Vec2 {
        match self {
            Part::Head => vec2(0.0, -0.32),
            Part::Arm => vec2(0.22, 0.02),
            Part::Leg => vec2(0.08, 0.3),
            Part::Belly => vec2(0.0, 0.02),
            Part::Nose => vec2(0.0, -0.27),
            Part::Tooth => vec2(0.0, -0.22),
            Part::Ear => vec2(0.145, -0.28),
            Part::Eye => vec2(0.05, -0.3),
        }
    }

    /// Радиус подсветки (доли размера).
    fn glow(self) -> f32 {
        match self {
            Part::Head => 0.17,
            Part::Arm | Part::Leg | Part::Belly => 0.1,
            _ => 0.05,
        }
    }
}

/// Что делать.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aid {
    Plaster,
    Cold,
    Water,
    Tweezers,
    Bed,
    Dentist,
    Shade,
    Forward,
    RinseEye,
    // Неверные «ловушки».
    HeadBack,
    Oil,
    Play,
    Candy,
    // Всегда допустимые — только как верные ответы.
    Adult,
    Call112,
    Doctor,
}

impl Aid {
    /// Из этих выбираются неверные ответы.
    const POOL: [Aid; 13] = [
        Aid::Plaster, Aid::Cold, Aid::Water, Aid::Tweezers, Aid::Bed, Aid::Dentist, Aid::Shade, Aid::Forward, Aid::RinseEye, Aid::HeadBack, Aid::Oil, Aid::Play, Aid::Candy,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Aid::Plaster => "обработать антисептиком и заклеить пластырем",
            Aid::Cold => "приложить холодное",
            Aid::Water => "подержать под холодной водой",
            Aid::Tweezers => "достать занозу пинцетом",
            Aid::Bed => "измерить температуру и лечь",
            Aid::Dentist => "пойти к зубному врачу",
            Aid::Shade => "уйти в тень и попить",
            Aid::Forward => "наклонить голову вперёд",
            Aid::RinseEye => "промыть глаз водой",
            Aid::HeadBack => "запрокинуть голову назад",
            Aid::Oil => "намазать маслом",
            Aid::Play => "играть дальше",
            Aid::Candy => "съесть конфету",
            Aid::Adult => "позвать взрослого",
            Aid::Call112 => "позвонить 112",
            Aid::Doctor => "пойти к врачу",
        }
    }
}

/// Случай: что случилось, где болит (None — сразу «Что делать?»), что
/// правильно (первое — верный ответ; остальные не берутся в неверные),
/// «ловушка», какие части не давать в неверные (похожи на верную).
pub struct Case {
    pub text: &'static str,
    pub girl: bool,
    pub part: Option<Part>,
    pub ok: &'static [Aid],
    pub trap: Option<Aid>,
    pub near: &'static [Part],
}

pub const CASES: [Case; 15] = [
    Case { text: "Мальчик порезал палец", girl: false, part: Some(Part::Arm), ok: &[Aid::Plaster, Aid::Water], trap: None, near: &[] },
    Case { text: "Девочка ударилась лбом", girl: true, part: Some(Part::Head), ok: &[Aid::Cold], trap: Some(Aid::Play), near: &[Part::Eye, Part::Nose] },
    Case { text: "Мальчик обжёг руку", girl: false, part: Some(Part::Arm), ok: &[Aid::Water, Aid::Cold], trap: Some(Aid::Oil), near: &[] },
    Case { text: "У девочки кровь из носа", girl: true, part: Some(Part::Nose), ok: &[Aid::Forward, Aid::Cold], trap: Some(Aid::HeadBack), near: &[Part::Head] },
    Case { text: "Мальчик занозил ногу", girl: false, part: Some(Part::Leg), ok: &[Aid::Tweezers], trap: None, near: &[] },
    Case { text: "У девочки болит зуб", girl: true, part: Some(Part::Tooth), ok: &[Aid::Dentist], trap: Some(Aid::Candy), near: &[Part::Head] },
    // Температура — не «болит», поэтому сразу «Что делать?».
    Case { text: "У мальчика температура", girl: false, part: None, ok: &[Aid::Bed], trap: Some(Aid::Play), near: &[] },
    Case { text: "Девочку ужалила пчела в руку", girl: true, part: Some(Part::Arm), ok: &[Aid::Adult, Aid::Cold], trap: None, near: &[] },
    Case { text: "Мальчик съел незнакомые ягоды", girl: false, part: Some(Part::Belly), ok: &[Aid::Adult], trap: Some(Aid::Candy), near: &[] },
    Case { text: "Девочка разбила коленку", girl: true, part: Some(Part::Leg), ok: &[Aid::Plaster, Aid::Water], trap: None, near: &[] },
    Case { text: "Человек упал и не отвечает", girl: false, part: None, ok: &[Aid::Call112, Aid::Adult], trap: Some(Aid::Play), near: &[] },
    Case { text: "Человек не дышит", girl: true, part: None, ok: &[Aid::Call112, Aid::Adult], trap: Some(Aid::Candy), near: &[] },
    Case { text: "Мальчик перегрелся на солнце", girl: false, part: Some(Part::Head), ok: &[Aid::Shade], trap: Some(Aid::Play), near: &[] },
    Case { text: "У девочки болит ухо", girl: true, part: Some(Part::Ear), ok: &[Aid::Doctor], trap: None, near: &[Part::Head] },
    Case { text: "Мальчику в глаз попала соринка", girl: false, part: Some(Part::Eye), ok: &[Aid::RinseEye, Aid::Water], trap: None, near: &[Part::Head] },
];

/// Перемешать (Фишер — Йейтс).
fn shuffle<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, rand::gen_range(0, i + 1));
    }
}

/// «Где болит?»: верная часть и три другие (не из `near`).
pub fn part_answers(case: usize) -> Vec<(Part, bool)> {
    let c = &CASES[case];
    let right = c.part.unwrap_or(Part::Head);
    let mut others: Vec<Part> = Part::ALL.iter().copied().filter(|p| *p != right && !c.near.contains(p)).collect();
    shuffle(&mut others);
    let mut v = vec![(right, true)];
    v.extend(others.into_iter().take(3).map(|p| (p, false)));
    shuffle(&mut v);
    v
}

/// «Что делать?»: верное, «ловушка» (если есть) и случайные неверные.
pub fn aid_answers(case: usize) -> Vec<(Aid, bool)> {
    let c = &CASES[case];
    let mut v = vec![(c.ok[0], true)];
    if let Some(t) = c.trap {
        v.push((t, false));
    }
    let mut pool: Vec<Aid> = Aid::POOL.iter().copied().filter(|a| !c.ok.contains(a) && Some(*a) != c.trap).collect();
    shuffle(&mut pool);
    let need = 4 - v.len();
    v.extend(pool.into_iter().take(need).map(|a| (a, false)));
    shuffle(&mut v);
    v
}

// ---------- Рисунки ----------

const SKIN: Color = Color::new(0.98, 0.8, 0.65, 1.0);

/// Подпись снизу в пузыре: по словам в одну–три строки (`width` — ширина
/// строки), если не влезает — шрифт меньше.
pub fn caption(text: &str, c: Vec2, width: f32, alpha: f32) {
    let col = Color::new(1.0, 1.0, 1.0, alpha);
    let mut fs = 28.0;
    let wrap = |fs: f32| -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        for word in text.split(' ') {
            match lines.last_mut() {
                Some(l) if measure_text_nice(format!("{l} {word}"), None, fs as u16, 1.0).width <= width => {
                    l.push(' ');
                    l.push_str(word);
                }
                _ => lines.push(word.to_string()),
            }
        }
        lines
    };
    let mut lines = wrap(fs);
    while fs > 18.0 && (lines.len() > 3 || lines.iter().any(|l| measure_text_nice(l, None, fs as u16, 1.0).width > width)) {
        fs -= 2.0;
        lines = wrap(fs);
    }
    let n = lines.len() as f32;
    for (i, l) in lines.iter().enumerate() {
        let d = measure_text_nice(l, None, fs as u16, 1.0);
        let y = c.y - (n - 1.0) * fs * 0.5 + i as f32 * fs;
        draw_text_nice(l, c.x - d.width / 2.0, y, fs, col);
    }
}

/// Человечек: `c` — центр, `s` — размер; `ang` — наклон (лежит —
/// π/2); `mood`: −1 грустный, 0 спокойный, 1 радостный; `closed` — глаза
/// закрыты.
#[allow(clippy::too_many_arguments)]
pub fn draw_kid(c: Vec2, s: f32, girl: bool, mood: i32, ang: f32, closed: bool, shirt: Color, skin: Color) {
    let (sn, cs) = ang.sin_cos();
    let p = |x: f32, y: f32| c + vec2(x * cs - y * sn, x * sn + y * cs) * s;
    let line = |a: Vec2, b: Vec2, w: f32, col: Color| draw_line(a.x, a.y, b.x, b.y, w * s, col);
    let pants = Color::new(0.25, 0.35, 0.6, 1.0);
    // Ноги, руки, туловище.
    for k in [-1.0f32, 1.0] {
        line(p(k * 0.06, 0.1), p(k * 0.08, 0.36), 0.08, pants);
        let f = p(k * 0.09, 0.38);
        draw_circle(f.x, f.y, s * 0.045, Color::new(0.3, 0.2, 0.15, 1.0));
        line(p(k * 0.12, -0.1), p(k * 0.22, 0.05), 0.065, shirt);
        let h = p(k * 0.22, 0.06);
        draw_circle(h.x, h.y, s * 0.04, skin);
    }
    line(p(0.0, -0.1), p(0.0, 0.1), 0.26, shirt);
    if girl {
        draw_triangle(p(-0.15, 0.16), p(0.15, 0.16), p(0.0, -0.05), shirt);
    }
    // Голова, волосы.
    let hair = if girl { Color::new(0.55, 0.3, 0.12, 1.0) } else { Color::new(0.35, 0.22, 0.1, 1.0) };
    if girl {
        for k in [-1.0f32, 1.0] {
            let t = p(k * 0.17, -0.25);
            draw_circle(t.x, t.y, s * 0.05, hair);
        }
    }
    let h = p(0.0, -0.28);
    draw_circle(h.x, h.y, s * 0.14, skin);
    let top = p(0.0, -0.36);
    draw_circle(top.x, top.y, s * 0.1, hair);
    for k in [-1.0f32, 1.0] {
        let e = p(k * 0.145, -0.28);
        draw_circle(e.x, e.y, s * 0.03, skin);
    }
    // Лицо.
    for k in [-0.05f32, 0.05] {
        if closed {
            line(p(k - 0.02, -0.29), p(k + 0.02, -0.29), 0.012, BLACK);
        } else {
            let e = p(k, -0.3);
            draw_circle(e.x, e.y, s * 0.018, BLACK);
        }
    }
    let m = p(0.0, -0.21);
    match mood {
        1 => {
            for k in 0..5 {
                let u = k as f32 / 4.0 - 0.5;
                let q = p(u * 0.08, -0.215 + (0.25 - u * u) * 0.04);
                draw_circle(q.x, q.y, s * 0.01, Color::new(0.6, 0.1, 0.1, 1.0));
            }
        }
        -1 => {
            for k in 0..5 {
                let u = k as f32 / 4.0 - 0.5;
                let q = p(u * 0.07, -0.2 - (0.25 - u * u) * 0.03);
                draw_circle(q.x, q.y, s * 0.009, Color::new(0.4, 0.1, 0.1, 1.0));
            }
        }
        _ => draw_circle(m.x, m.y, s * 0.012, Color::new(0.6, 0.1, 0.1, 1.0)),
    }
}

/// Ответ «Где болит?»: человечек, нужная часть светится.
pub fn draw_part(part: Part, c: Vec2, s: f32, t: f32) {
    let kc = c - vec2(0.0, s * 0.1);
    let ks = s * 0.95;
    let sp = kc + part.spot() * ks;
    let pulse = 0.5 + 0.5 * (t * 5.0).sin();
    draw_circle(sp.x, sp.y, ks * (part.glow() + 0.04 + 0.02 * pulse), Color::new(1.0, 0.9, 0.2, 0.55));
    draw_kid(kc, ks, false, 0, 0.0, false, Color::new(0.3, 0.7, 0.4, 1.0), SKIN);
    draw_circle_lines(sp.x, sp.y, ks * (part.glow() + 0.04), 2.5, Color::new(1.0, 0.85, 0.1, 1.0));
}

/// Больной (картинка сверху): человечек и что с ним случилось; `ring` —
/// обвести больное место красным кружком (вопрос «Что болит?»).
pub fn draw_patient(case: usize, c: Vec2, s: f32, healed: bool, ring: bool, t: f32) {
    draw_patient_body(case, c, s, healed, t);
    if let (true, Some(part)) = (ring, CASES[case].part) {
        let sp = c + part.spot() * s;
        let r = s * (part.glow() + 0.05) * (1.0 + 0.08 * (t * 5.0).sin());
        draw_circle_lines(sp.x, sp.y, r, s * 0.018, Color::new(1.0, 0.1, 0.1, 1.0));
    }
}

fn draw_patient_body(case: usize, c: Vec2, s: f32, healed: bool, t: f32) {
    let cs = &CASES[case];
    let shirt = if cs.girl { Color::new(0.95, 0.45, 0.6, 1.0) } else { Color::new(0.35, 0.55, 0.95, 1.0) };
    let mood = if healed { 1 } else { -1 };
    let red = Color::new(0.85, 0.1, 0.1, 1.0);
    let lying = case == 10 || case == 11;
    if lying && !healed {
        let skin = if case == 11 { Color::new(0.85, 0.85, 0.92, 1.0) } else { SKIN };
        draw_kid(c + vec2(0.0, s * 0.15), s, cs.girl, 0, -std::f32::consts::FRAC_PI_2, true, shirt, skin);
        return;
    }
    let skin = if case == 12 && !healed { Color::new(1.0, 0.6, 0.5, 1.0) } else { SKIN };
    draw_kid(c, s, cs.girl, mood, 0.0, false, shirt, skin);
    if healed {
        // Вылечили: пластырь (если надо) и сердечки.
        for k in 0..3 {
            let a = t * 1.5 + k as f32 * 2.1;
            let q = c + vec2(a.cos() * s * 0.42, -s * 0.2 + a.sin() * s * 0.15);
            heart(q, s * 0.07, Color::new(1.0, 0.3, 0.45, 1.0));
        }
        return;
    }
    let at = |x: f32, y: f32| c + vec2(x, y) * s;
    match case {
        0 => {
            // Порез на пальце и капли.
            let h = at(0.22, 0.06);
            draw_line(h.x - s * 0.03, h.y - s * 0.02, h.x + s * 0.03, h.y + s * 0.02, s * 0.015, red);
            for k in 0..2 {
                let d = at(0.23, 0.12 + 0.06 * k as f32 + (t * 2.0).fract() * 0.03);
                draw_circle(d.x, d.y, s * 0.015, red);
            }
        }
        1 => {
            let b = at(0.03, -0.38);
            draw_circle(b.x, b.y, s * 0.04, Color::new(0.95, 0.45, 0.45, 1.0));
        }
        2 => {
            let h = at(0.22, 0.06);
            draw_circle(h.x, h.y, s * 0.05, Color::new(1.0, 0.4, 0.3, 1.0));
            for k in [-0.03f32, 0.0, 0.03] {
                let y = (t * 1.5 + k * 10.0).fract();
                let q = at(0.22 + k, 0.0 - y * 0.12);
                draw_circle(q.x, q.y, s * 0.012, Color::new(0.85, 0.85, 0.85, 1.0 - y));
            }
            // Горячая кружка рядом.
            let m = at(0.38, 0.12);
            draw_rectangle(m.x - s * 0.05, m.y - s * 0.06, s * 0.1, s * 0.1, Color::new(0.9, 0.9, 0.95, 1.0));
        }
        3 => {
            for k in 0..3 {
                let d = at(-0.01 + k as f32 * 0.015, -0.24 + k as f32 * 0.03);
                draw_circle(d.x, d.y, s * 0.012, red);
            }
        }
        4 => {
            let f = at(0.09, 0.38);
            draw_line(f.x - s * 0.04, f.y - s * 0.04, f.x + s * 0.01, f.y, s * 0.012, Color::new(0.35, 0.22, 0.1, 1.0));
            draw_circle(f.x, f.y, s * 0.012, red);
        }
        5 => {
            // Опухшая щека и ладошка на ней.
            let ch = at(0.09, -0.24);
            draw_circle(ch.x, ch.y, s * 0.05, Color::new(1.0, 0.65, 0.65, 1.0));
            let h = at(0.15, -0.23);
            draw_circle(h.x, h.y, s * 0.04, SKIN);
        }
        6 => {
            // Градусник во рту, щёки красные, капли пота.
            let m = at(0.0, -0.21);
            draw_line(m.x, m.y, m.x + s * 0.14, m.y + s * 0.05, s * 0.015, WHITE);
            draw_circle(m.x + s * 0.14, m.y + s * 0.05, s * 0.015, red);
            for k in [-1.0f32, 1.0] {
                let ch = at(k * 0.08, -0.25);
                draw_circle(ch.x, ch.y, s * 0.025, Color::new(1.0, 0.5, 0.5, 0.8));
            }
            let d = at(-0.12, -0.36);
            draw_circle(d.x, d.y, s * 0.015, Color::new(0.5, 0.8, 1.0, 1.0));
        }
        7 => {
            let r = at(0.2, 0.0);
            draw_circle(r.x, r.y, s * 0.025, Color::new(1.0, 0.4, 0.4, 1.0));
            let b = at(0.34 + (t * 3.0).sin() * 0.03, -0.08);
            draw_ellipse(b.x, b.y, s * 0.04, s * 0.028, 0.0, Color::new(1.0, 0.85, 0.1, 1.0));
            draw_line(b.x - s * 0.01, b.y - s * 0.028, b.x - s * 0.01, b.y + s * 0.028, s * 0.012, BLACK);
            draw_circle(b.x, b.y - s * 0.04, s * 0.02, Color::new(0.9, 0.95, 1.0, 0.8));
        }
        8 => {
            // Ладошки на животе, рядом ягоды.
            for k in [-1.0f32, 1.0] {
                let h = at(k * 0.05, 0.03);
                draw_circle(h.x, h.y, s * 0.04, SKIN);
            }
            for k in 0..3 {
                let b = at(-0.35 + k as f32 * 0.04, 0.36 - (k % 2) as f32 * 0.03);
                draw_circle(b.x, b.y, s * 0.025, Color::new(0.45, 0.15, 0.55, 1.0));
            }
        }
        9 => {
            let k = at(0.075, 0.24);
            draw_circle(k.x, k.y, s * 0.03, Color::new(0.9, 0.3, 0.3, 1.0));
        }
        12 => {
            let sun = at(0.35, -0.42);
            draw_circle(sun.x, sun.y, s * 0.07, Color::new(1.0, 0.85, 0.2, 1.0));
            for k in 0..8 {
                let a = k as f32 / 8.0 * std::f32::consts::TAU + t;
                let q = sun + vec2(a.cos(), a.sin()) * s * 0.1;
                draw_circle(q.x, q.y, s * 0.012, Color::new(1.0, 0.85, 0.2, 1.0));
            }
        }
        13 => {
            let e = at(0.145, -0.28);
            draw_circle(e.x, e.y, s * 0.035, Color::new(1.0, 0.45, 0.45, 1.0));
            let h = at(0.18, -0.27);
            draw_circle(h.x, h.y, s * 0.035, SKIN);
        }
        14 => {
            let e = at(0.05, -0.3);
            draw_circle(e.x, e.y, s * 0.03, Color::new(1.0, 0.5, 0.5, 0.9));
            draw_circle(e.x, e.y, s * 0.012, BLACK);
            let tear = at(0.06, -0.26 + (t * 1.5).fract() * 0.05);
            draw_circle(tear.x, tear.y, s * 0.012, Color::new(0.5, 0.8, 1.0, 1.0));
        }
        _ => {}
    }
}

fn heart(c: Vec2, r: f32, col: Color) {
    draw_circle(c.x - r * 0.5, c.y, r * 0.6, col);
    draw_circle(c.x + r * 0.5, c.y, r * 0.6, col);
    draw_triangle(c + vec2(-r * 1.05, r * 0.2), c + vec2(r * 1.05, r * 0.2), c + vec2(0.0, r * 1.3), col);
}

/// Ответ «Что делать?»: картинка (центр `c`, размер `s`).
pub fn draw_aid(aid: Aid, c: Vec2, s: f32, t: f32) {
    let c = c - vec2(0.0, s * 0.1);
    let red = Color::new(0.9, 0.15, 0.15, 1.0);
    let grey = Color::new(0.7, 0.7, 0.75, 1.0);
    match aid {
        Aid::Plaster => {
            // Пузырёк антисептика слева, пластырь справа.
            let b = c + vec2(-s * 0.22, -s * 0.02);
            draw_rectangle(b.x - s * 0.08, b.y - s * 0.1, s * 0.16, s * 0.24, Color::new(0.85, 0.92, 1.0, 0.95));
            draw_rectangle(b.x - s * 0.08, b.y - s * 0.02, s * 0.16, s * 0.1, WHITE);
            draw_rectangle(b.x - s * 0.015, b.y + s * 0.0, s * 0.03, s * 0.06, red);
            draw_rectangle(b.x - s * 0.03, b.y + s * 0.015, s * 0.06, s * 0.03, red);
            draw_rectangle(b.x - s * 0.04, b.y - s * 0.17, s * 0.08, s * 0.07, Color::new(0.3, 0.5, 0.9, 1.0));
            let c = c + vec2(s * 0.12, 0.0);
            let s = s * 0.75;
            let a = vec2(-1.0, 0.5).normalize();
            let col = Color::new(0.95, 0.8, 0.6, 1.0);
            draw_line(c.x - a.x * s * 0.3, c.y - a.y * s * 0.3, c.x + a.x * s * 0.3, c.y + a.y * s * 0.3, s * 0.16, col);
            draw_circle(c.x, c.y, s * 0.075, Color::new(1.0, 0.95, 0.9, 1.0));
            for k in [-0.18f32, 0.18] {
                draw_circle(c.x + a.x * s * k, c.y + a.y * s * k, s * 0.012, Color::new(0.7, 0.5, 0.35, 1.0));
            }
        }
        Aid::Cold => {
            draw_rectangle(c.x - s * 0.22, c.y - s * 0.15, s * 0.44, s * 0.3, Color::new(0.5, 0.75, 1.0, 1.0));
            for k in 0..3 {
                let a = k as f32 / 3.0 * std::f32::consts::PI;
                let d = vec2(a.cos(), a.sin()) * s * 0.1;
                draw_line(c.x - d.x, c.y - d.y, c.x + d.x, c.y + d.y, s * 0.025, WHITE);
            }
        }
        Aid::Water => {
            // Кран и капли.
            draw_rectangle(c.x - s * 0.25, c.y - s * 0.22, s * 0.3, s * 0.08, grey);
            draw_rectangle(c.x - s * 0.02, c.y - s * 0.22, s * 0.08, s * 0.14, grey);
            draw_circle(c.x - s * 0.15, c.y - s * 0.26, s * 0.05, Color::new(0.3, 0.5, 0.95, 1.0));
            for k in 0..3 {
                let y = ((t * 1.2 + k as f32 / 3.0) % 1.0) * s * 0.3;
                draw_circle(c.x + s * 0.02, c.y - s * 0.04 + y, s * 0.03, Color::new(0.45, 0.75, 1.0, 1.0));
            }
        }
        Aid::Tweezers => {
            draw_line(c.x - s * 0.25, c.y - s * 0.2, c.x + s * 0.18, c.y + s * 0.05, s * 0.04, grey);
            draw_line(c.x - s * 0.25, c.y - s * 0.2, c.x + s * 0.12, c.y + s * 0.13, s * 0.04, grey);
            draw_line(c.x + s * 0.2, c.y + s * 0.12, c.x + s * 0.28, c.y + s * 0.16, s * 0.015, Color::new(0.4, 0.25, 0.1, 1.0));
        }
        Aid::Bed => {
            // Кровать и градусник.
            draw_rectangle(c.x - s * 0.3, c.y, s * 0.6, s * 0.1, Color::new(0.6, 0.4, 0.25, 1.0));
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.12, s * 0.05, s * 0.28, Color::new(0.6, 0.4, 0.25, 1.0));
            draw_rectangle(c.x - s * 0.24, c.y - s * 0.05, s * 0.5, s * 0.06, Color::new(0.8, 0.9, 1.0, 1.0));
            draw_ellipse(c.x - s * 0.18, c.y - s * 0.08, s * 0.06, s * 0.035, 0.0, WHITE);
            draw_line(c.x + s * 0.1, c.y - s * 0.28, c.x + s * 0.1, c.y - s * 0.1, s * 0.035, WHITE);
            draw_circle(c.x + s * 0.1, c.y - s * 0.09, s * 0.03, red);
            draw_line(c.x + s * 0.1, c.y - s * 0.2, c.x + s * 0.1, c.y - s * 0.1, s * 0.015, red);
        }
        Aid::Dentist => {
            // Зуб с блеском.
            let w = Color::new(0.98, 0.98, 0.98, 1.0);
            draw_circle(c.x - s * 0.08, c.y - s * 0.08, s * 0.12, w);
            draw_circle(c.x + s * 0.08, c.y - s * 0.08, s * 0.12, w);
            draw_rectangle(c.x - s * 0.18, c.y - s * 0.08, s * 0.36, s * 0.12, w);
            draw_triangle(c + vec2(-s * 0.18, s * 0.03), c + vec2(-s * 0.02, s * 0.03), c + vec2(-s * 0.12, s * 0.25), w);
            draw_triangle(c + vec2(s * 0.18, s * 0.03), c + vec2(s * 0.02, s * 0.03), c + vec2(s * 0.12, s * 0.25), w);
            let sp = c + vec2(s * 0.22, -s * 0.22);
            draw_line(sp.x - s * 0.05, sp.y, sp.x + s * 0.05, sp.y, s * 0.015, YELLOW);
            draw_line(sp.x, sp.y - s * 0.05, sp.x, sp.y + s * 0.05, s * 0.015, YELLOW);
        }
        Aid::Shade => {
            // Зонтик и стакан воды.
            draw_triangle(c + vec2(-s * 0.3, -s * 0.05), c + vec2(s * 0.1, -s * 0.05), c + vec2(-s * 0.1, -s * 0.28), red);
            draw_line(c.x - s * 0.1, c.y - s * 0.05, c.x - s * 0.1, c.y + s * 0.22, s * 0.02, grey);
            draw_rectangle(c.x + s * 0.12, c.y + s * 0.02, s * 0.13, s * 0.2, Color::new(0.8, 0.9, 1.0, 0.7));
            draw_rectangle(c.x + s * 0.13, c.y + s * 0.08, s * 0.11, s * 0.13, Color::new(0.4, 0.7, 1.0, 0.9));
        }
        Aid::RinseEye => {
            // Глаз и капли воды из крана.
            draw_ellipse(c.x, c.y + s * 0.08, s * 0.22, s * 0.12, 0.0, WHITE);
            draw_circle(c.x, c.y + s * 0.08, s * 0.08, Color::new(0.35, 0.6, 0.3, 1.0));
            draw_circle(c.x, c.y + s * 0.08, s * 0.04, BLACK);
            draw_rectangle(c.x - s * 0.2, c.y - s * 0.32, s * 0.24, s * 0.06, grey);
            draw_rectangle(c.x - s * 0.0, c.y - s * 0.32, s * 0.06, s * 0.1, grey);
            for k in 0..2 {
                let y = ((t * 1.2 + k as f32 / 2.0) % 1.0) * s * 0.18;
                draw_circle(c.x + s * 0.03, c.y - s * 0.2 + y, s * 0.025, Color::new(0.45, 0.75, 1.0, 1.0));
            }
        }
        Aid::Forward | Aid::HeadBack => {
            // Голова сбоку: наклонена вперёд или запрокинута, стрелка.
            let fwd = aid == Aid::Forward;
            let tilt: f32 = if fwd { 0.45 } else { -0.55 };
            let h = c + vec2(0.0, -s * 0.02);
            draw_line(c.x - s * 0.02, c.y + s * 0.12, c.x - s * 0.02, c.y + s * 0.28, s * 0.12, Color::new(0.35, 0.55, 0.95, 1.0));
            draw_circle(h.x, h.y, s * 0.17, SKIN);
            let nose = h + Vec2::from_angle(tilt) * s * 0.18;
            draw_circle(nose.x, nose.y, s * 0.04, SKIN);
            let hair = h + Vec2::from_angle(tilt + std::f32::consts::PI * 0.85) * s * 0.08;
            draw_circle(hair.x, hair.y, s * 0.13, Color::new(0.35, 0.22, 0.1, 1.0));
            let eye = h + Vec2::from_angle(tilt - 0.6) * s * 0.1;
            draw_circle(eye.x, eye.y, s * 0.02, BLACK);
            let tip = h + if fwd { vec2(s * 0.3, s * 0.2) } else { vec2(-s * 0.3, -s * 0.2) };
            let from = h + if fwd { vec2(s * 0.3, -s * 0.12) } else { vec2(-s * 0.05, -s * 0.32) };
            let col = if fwd { Color::new(0.3, 0.9, 0.4, 1.0) } else { Color::new(1.0, 0.6, 0.2, 1.0) };
            draw_line(from.x, from.y, tip.x, tip.y, s * 0.03, col);
            let d = (tip - from).normalize();
            let n = vec2(-d.y, d.x);
            draw_triangle(tip + d * s * 0.05, tip - d * s * 0.04 + n * s * 0.05, tip - d * s * 0.04 - n * s * 0.05, col);
        }
        Aid::Oil => {
            draw_rectangle(c.x - s * 0.1, c.y - s * 0.1, s * 0.2, s * 0.32, Color::new(1.0, 0.85, 0.2, 0.9));
            draw_rectangle(c.x - s * 0.04, c.y - s * 0.22, s * 0.08, s * 0.12, Color::new(1.0, 0.85, 0.2, 0.9));
            draw_rectangle(c.x - s * 0.05, c.y - s * 0.26, s * 0.1, s * 0.05, red);
        }
        Aid::Play => {
            draw_circle(c.x, c.y, s * 0.22, Color::new(1.0, 0.5, 0.2, 1.0));
            draw_line(c.x - s * 0.22, c.y, c.x + s * 0.22, c.y, s * 0.025, WHITE);
            draw_line(c.x, c.y - s * 0.22, c.x, c.y + s * 0.22, s * 0.025, WHITE);
        }
        Aid::Candy => {
            let col = Color::new(1.0, 0.4, 0.7, 1.0);
            draw_ellipse(c.x, c.y, s * 0.17, s * 0.11, 0.0, col);
            for k in [-1.0f32, 1.0] {
                draw_triangle(c + vec2(k * s * 0.15, 0.0), c + vec2(k * s * 0.32, -s * 0.12), c + vec2(k * s * 0.32, s * 0.12), col);
            }
            draw_line(c.x - s * 0.05, c.y - s * 0.1, c.x + s * 0.05, c.y + s * 0.1, s * 0.025, WHITE);
        }
        Aid::Adult => {
            // Взрослый и ребёнок за руку, у взрослого — «!».
            draw_kid(c + vec2(-s * 0.1, -s * 0.02), s * 0.62, false, 0, 0.0, false, Color::new(0.3, 0.7, 0.4, 1.0), SKIN);
            draw_kid(c + vec2(s * 0.17, s * 0.09), s * 0.38, false, -1, 0.0, false, Color::new(0.35, 0.55, 0.95, 1.0), SKIN);
            draw_text_nice("!", c.x - s * 0.36, c.y - s * 0.12, s * 0.35, YELLOW);
        }
        Aid::Call112 => {
            // Телефон и «112».
            draw_rectangle(c.x - s * 0.13, c.y - s * 0.25, s * 0.26, s * 0.46, Color::new(0.2, 0.2, 0.25, 1.0));
            draw_rectangle(c.x - s * 0.1, c.y - s * 0.21, s * 0.2, s * 0.3, Color::new(0.5, 0.8, 1.0, 1.0));
            let d = measure_text_nice("112", None, (s * 0.16) as u16, 1.0);
            draw_text_nice("112", c.x - d.width / 2.0, c.y - s * 0.02, s * 0.16, red);
            draw_circle(c.x, c.y + s * 0.15, s * 0.025, grey);
        }
        Aid::Doctor => {
            // Врач: белый халат, шапочка с крестиком.
            draw_kid(c, s * 0.7, true, 1, 0.0, false, WHITE, SKIN);
            let cap = c + vec2(0.0, -s * 0.3);
            draw_rectangle(cap.x - s * 0.08, cap.y - s * 0.05, s * 0.16, s * 0.07, WHITE);
            draw_rectangle(cap.x - s * 0.01, cap.y - s * 0.045, s * 0.02, s * 0.06, red);
            draw_rectangle(cap.x - s * 0.03, cap.y - s * 0.025, s * 0.06, s * 0.02, red);
        }
    }
}

/// Скорая сверху (`angle` 0 — носом вверх): белый кузов, красная полоса
/// и крест, мигалка.
pub fn draw_ambulance(c: Vec2, len: f32, angle: f32, t: f32) {
    let (sn, cs) = angle.sin_cos();
    let p = |x: f32, y: f32| c + vec2(x * cs - y * sn, x * sn + y * cs) * len;
    let quad = |a: (f32, f32), b: (f32, f32), col: Color| {
        draw_triangle(p(a.0, a.1), p(b.0, a.1), p(b.0, b.1), col);
        draw_triangle(p(a.0, a.1), p(a.0, b.1), p(b.0, b.1), col);
    };
    let red = Color::new(0.9, 0.15, 0.15, 1.0);
    // Колёса.
    for (x, y) in [(-0.27, -0.28), (0.27, -0.28), (-0.27, 0.3), (0.27, 0.3)] {
        quad((x - 0.05, y - 0.08), (x + 0.05, y + 0.08), Color::new(0.15, 0.15, 0.15, 1.0));
    }
    quad((-0.25, -0.48), (0.25, 0.48), WHITE);
    quad((-0.25, 0.05), (0.25, 0.13), red);
    quad((-0.21, -0.42), (0.21, -0.26), Color::new(0.5, 0.8, 1.0, 1.0));
    // Крест на крыше.
    quad((-0.04, 0.17), (0.04, 0.39), red);
    quad((-0.11, 0.24), (0.11, 0.32), red);
    // Мигалка: синий/красный по очереди.
    let on = (t * 6.0) as i32 % 2 == 0;
    quad((-0.16, -0.2), (-0.02, -0.12), if on { Color::new(0.2, 0.4, 1.0, 1.0) } else { Color::new(0.1, 0.15, 0.4, 1.0) });
    quad((0.02, -0.2), (0.16, -0.12), if on { Color::new(0.4, 0.1, 0.1, 1.0) } else { red });
    if on {
        let g = p(-0.09, -0.16);
        draw_circle(g.x, g.y, len * 0.18, Color::new(0.3, 0.5, 1.0, 0.25));
    }
}

/// Значок бонуса «Скорая»: красный крест на белом.
pub fn draw_red_cross(c: Vec2, s: f32) {
    draw_circle(c.x, c.y, s * 0.45, WHITE);
    let red = Color::new(0.9, 0.15, 0.15, 1.0);
    draw_rectangle(c.x - s * 0.1, c.y - s * 0.3, s * 0.2, s * 0.6, red);
    draw_rectangle(c.x - s * 0.3, c.y - s * 0.1, s * 0.6, s * 0.2, red);
}

/// Фон больницы: тёмно-бирюзовая стена, плитка на полу, крест на стене.
pub fn draw_hospital(field: Vec2, ts: f32) {
    draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.06, 0.2, 0.24, 1.0));
    let floor = field.y * 0.62;
    let cell = ts * 2.0;
    let mut y = floor;
    let mut j = 0;
    while y < field.y {
        let mut x = 0.0;
        let mut i = 0;
        while x < field.x {
            let col = if (i + j) % 2 == 0 { Color::new(0.1, 0.27, 0.3, 1.0) } else { Color::new(0.08, 0.23, 0.26, 1.0) };
            draw_rectangle(x, y, cell.min(field.x - x), cell.min(field.y - y), col);
            x += cell;
            i += 1;
        }
        y += cell;
        j += 1;
    }
    draw_rectangle(0.0, floor - ts * 0.15, field.x, ts * 0.15, Color::new(0.2, 0.4, 0.42, 1.0));
}
