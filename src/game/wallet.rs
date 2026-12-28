//! Копилка ребёнка: медальки и монетки — на рамке слева от поля.
//!
//! Это «деньги»: они не только прибавляются, но и отнимаются: штраф за
//! непристёгнутый ремень и −1 монетка за каждый неверный ответ (чтобы не
//! стрелять в первый попавшийся пузырь, не прочитав вопрос). За верный
//! ответ — +1 монетка (с первой попытки ещё и медалька). Каждое изменение показывается примером на
//! рамке и над полем: «5 + 1 = 6» (зелёным) или «6 − 2 = 4» (красным), с
//! картинкой медальки или монетки. Меньше нуля не бывает: «1 − 2 = 0».
//!
//! Копится, пока игра запущена (и между уровнями, и в новой игре), после
//! выхода — с нуля.

use std::sync::atomic::{AtomicU32, Ordering};
use macroquad::prelude::*;
use crate::ui_text::{draw_text_nice, measure_text_nice};

static MEDALS: AtomicU32 = AtomicU32::new(0);
static COINS: AtomicU32 = AtomicU32::new(0);

/// Чем платим.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Medal,
    Coin,
}

fn cell(k: Kind) -> &'static AtomicU32 {
    match k {
        Kind::Medal => &MEDALS,
        Kind::Coin => &COINS,
    }
}

pub fn get(k: Kind) -> u32 {
    cell(k).load(Ordering::Relaxed)
}

/// Изменить на `delta` (не меньше нуля). Вернуть пример: было, сколько
/// изменили (как просили), стало.
pub fn change(k: Kind, delta: i32) -> Change {
    let from = get(k);
    let to = (from as i64 + delta as i64).max(0) as u32;
    cell(k).store(to, Ordering::Relaxed);
    Change { kind: k, from, delta, to, t: 0.0 }
}

/// Пример на экране: было ± сколько = стало.
#[derive(Clone, Copy, Debug)]
pub struct Change {
    pub kind: Kind,
    pub from: u32,
    pub delta: i32,
    pub to: u32,
    /// Сколько уже показываем.
    pub t: f32,
}

/// Сколько показываем один пример.
pub const SHOW: f32 = 2.2;
/// Ответ («= 6») появляется через столько секунд.
const ANSWER: f32 = 0.7;

/// Медалька — центр и высота картинки.
pub fn draw_icon(k: Kind, c: Vec2, s: f32) {
    match k {
        Kind::Medal => super::hud::draw_medal(c, s),
        Kind::Coin => draw_coin(c, s),
    }
}

/// Монетка: золотой кружок со звёздочкой.
pub fn draw_coin(c: Vec2, d: f32) {
    let r = d / 2.0;
    draw_circle(c.x, c.y, r, Color::new(0.8, 0.55, 0.05, 1.0));
    draw_circle(c.x, c.y, r * 0.82, Color::new(1.0, 0.82, 0.2, 1.0));
    let k = r * 0.45;
    for i in 0..5 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 / 5.0 * std::f32::consts::TAU;
        let tip = c + Vec2::from_angle(a) * k;
        draw_triangle(tip, c + Vec2::from_angle(a - 0.63) * k * 0.4, c + Vec2::from_angle(a + 0.63) * k * 0.4, Color::new(0.85, 0.6, 0.1, 1.0));
    }
}

/// Где на рамке лежит копилка `k` (центр картинки).
pub fn spot(k: Kind, ts: f32) -> Vec2 {
    let x = -super::hud::FRAME_LEFT * ts / 2.0;
    match k {
        Kind::Medal => vec2(x, ts * 2.4),
        Kind::Coin => vec2(x, ts * 7.6),
    }
}

/// Копилка на рамке: картинка и число под ней (пустые — не рисуем).
/// `now` — пример, который сейчас показывается: его число мигает
/// зелёным/красным.
pub fn draw(ts: f32, now: Option<&Change>) {
    for k in [Kind::Medal, Kind::Coin] {
        let n = get(k);
        let active = now.filter(|c| c.kind == k);
        if n == 0 && active.is_none() {
            continue;
        }
        let m = spot(k, ts);
        draw_icon(k, m, ts * 1.6);
        // Пока пример не досчитан — на рамке старое число.
        let shown = match active {
            Some(c) if c.t < ANSWER => c.from,
            _ => n,
        };
        let col = match active {
            Some(c) if c.delta >= 0 => Color::new(0.1, 0.55, 0.15, 1.0),
            Some(_) => Color::new(0.75, 0.1, 0.1, 1.0),
            None => BLACK,
        };
        let t = shown.to_string();
        let d = measure_text_nice(&t, None, (ts * 1.4) as u16, 1.0);
        draw_text_nice(&t, m.x - d.width / 2.0, m.y + ts * 2.2, ts * 1.4, col);
    }
}

/// Пример над полем (вверху по центру): [картинка] 5 + 1 = 6.
pub fn draw_example(c: &Change, field: Vec2, ts: f32) {
    let a = if c.t < 0.2 { c.t / 0.2 } else if c.t > SHOW - 0.3 { ((SHOW - c.t) / 0.3).max(0.0) } else { 1.0 };
    let plus = c.delta >= 0;
    let sign = if plus { "+" } else { "−" };
    let left = format!("{} {} {} = ", c.from, sign, c.delta.unsigned_abs());
    let right = if c.t >= ANSWER { c.to.to_string() } else { "?".to_string() };
    let fs = ts * 1.5;
    let dl = measure_text_nice(&left, None, fs as u16, 1.0);
    let dr = measure_text_nice(&right, None, fs as u16, 1.0);
    let icon = ts * 1.5;
    let w = icon + ts * 0.5 + dl.width + dr.width;
    let x0 = field.x / 2.0 - w / 2.0;
    let y = ts * 3.2;
    draw_rectangle(x0 - ts * 0.5, y - ts * 1.5, w + ts, ts * 2.3, Color::new(0.0, 0.0, 0.0, 0.6 * a));
    draw_icon(c.kind, vec2(x0 + icon / 2.0, y - ts * 0.4), icon);
    let col = if plus { Color::new(0.55, 1.0, 0.55, a) } else { Color::new(1.0, 0.5, 0.45, a) };
    draw_text_nice(&left, x0 + icon + ts * 0.5, y, fs, Color::new(1.0, 1.0, 1.0, a));
    // Ответ «выпрыгивает».
    let pop = if c.t >= ANSWER { 1.0 + 0.3 * (1.0 - ((c.t - ANSWER) / 0.25).min(1.0)) } else { 1.0 };
    draw_text_nice(&right, x0 + icon + ts * 0.5 + dl.width, y, fs * pop, col);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Прибавить и отнять; ниже нуля — ноль.
    #[test]
    fn wallet_adds_and_takes() {
        let k = Kind::Coin;
        let start = get(k);
        let c = change(k, 3);
        assert_eq!((c.from, c.to), (start, start + 3));
        let c = change(k, -2);
        assert_eq!(c.to, start + 1);
        let c = change(k, -(start as i32 + 5));
        assert_eq!(c.to, 0);
        assert_eq!(c.delta, -(start as i32 + 5));
    }
}
