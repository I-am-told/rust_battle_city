//! Копилка ребёнка: монетки — на рамке слева от поля. Медалек больше нет,
//! валюта одна.
//!
//! Это «деньги»: они не только прибавляются, но и отнимаются. Штраф
//! (неверный ответ, непристёгнутый ремень) — десятая часть копилки,
//! округлённая вверх, но не меньше 1: из 5 монеток −1, из 23 −3. Так
//! ошибка ощутима и в большой копилке. За верный ответ, нарисованную
//! фигуру, прочитанное, пристёгнутый ремень, победу у зверят — +1 монетка.
//! Каждое изменение показывается примером на рамке и над полем: «5 + 1 = 6»
//! (зелёным) или «23 − 3 = 20» (красным). Меньше нуля не бывает.
//!
//! Копится, пока игра запущена (и между уровнями, и в новой игре), после
//! выхода — с нуля.

use std::sync::atomic::{AtomicU32, Ordering};
use macroquad::prelude::*;
use crate::ui_text::{draw_text_nice, measure_text_nice};

static COINS: AtomicU32 = AtomicU32::new(0);

pub fn get() -> u32 {
    COINS.load(Ordering::Relaxed)
}

/// Изменить на `delta` (не меньше нуля). Вернуть пример: было, сколько
/// изменили (как просили), стало.
pub fn change(delta: i32) -> Change {
    let from = get();
    let to = (from as i64 + delta as i64).max(0) as u32;
    COINS.store(to, Ordering::Relaxed);
    Change { from, delta, to, t: 0.0 }
}

/// Штраф при копилке `n`: десятая часть вверх, не меньше 1.
pub fn fine_for(n: u32) -> u32 {
    n.div_ceil(10).max(1)
}

/// Оштрафовать (см. `fine_for`).
pub fn fine() -> Change {
    change(-(fine_for(get()) as i32))
}

/// Пример на экране: было ± сколько = стало.
#[derive(Clone, Copy, Debug)]
pub struct Change {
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

/// Где на рамке лежит копилка (центр картинки).
pub fn spot(ts: f32) -> Vec2 {
    vec2(-super::hud::FRAME_LEFT * ts / 2.0, ts * 2.4)
}

/// Копилка на рамке: монетка и число под ней (пустая — не рисуем).
/// `now` — пример, который сейчас показывается: число мигает
/// зелёным/красным.
pub fn draw(ts: f32, now: Option<&Change>) {
    let n = get();
    if n == 0 && now.is_none() {
        return;
    }
    let m = spot(ts);
    draw_coin(m, ts * 1.6);
    // Пока пример не досчитан — на рамке старое число.
    let shown = match now {
        Some(c) if c.t < ANSWER => c.from,
        _ => n,
    };
    let col = match now {
        Some(c) if c.delta >= 0 => Color::new(0.1, 0.55, 0.15, 1.0),
        Some(_) => Color::new(0.75, 0.1, 0.1, 1.0),
        None => BLACK,
    };
    let t = shown.to_string();
    let d = measure_text_nice(&t, None, (ts * 1.4) as u16, 1.0);
    draw_text_nice(&t, m.x - d.width / 2.0, m.y + ts * 2.2, ts * 1.4, col);
}

/// Пример внизу поля по центру: [монетка] 5 + 1 = 6 (`top` — вверху,
/// если внизу занято).
pub fn draw_example(c: &Change, field: Vec2, ts: f32, top: bool) {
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
    let y = if top { ts * 3.2 } else { field.y - ts * 0.75 };
    draw_rectangle(x0 - ts * 0.5, y - ts * 1.5, w + ts, ts * 2.3, Color::new(0.0, 0.0, 0.0, 0.6 * a));
    draw_coin(vec2(x0 + icon / 2.0, y - ts * 0.4), icon);
    let col = if plus { Color::new(0.55, 1.0, 0.55, a) } else { Color::new(1.0, 0.5, 0.45, a) };
    draw_text_nice(&left, x0 + icon + ts * 0.5, y, fs, Color::new(1.0, 1.0, 1.0, a));
    // Ответ «выпрыгивает».
    let pop = if c.t >= ANSWER { 1.0 + 0.3 * (1.0 - ((c.t - ANSWER) / 0.25).min(1.0)) } else { 1.0 };
    draw_text_nice(&right, x0 + icon + ts * 0.5 + dl.width, y, fs * pop, col);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Прибавить и отнять; ниже нуля — ноль. (Копилка общая на все
    /// тесты — проверяем через from/to одного изменения.)
    #[test]
    fn wallet_adds_and_takes() {
        let c = change(3);
        assert_eq!(c.to, c.from + 3);
        let c = change(-2);
        assert_eq!(c.to, c.from - 2);
        let c = change(-(c.to as i32 + 5));
        assert_eq!(c.to, 0);
    }

    /// Штраф — десятая часть вверх, не меньше 1.
    #[test]
    fn fine_is_tenth_rounded_up() {
        for (n, f) in [(0, 1), (1, 1), (5, 1), (10, 1), (11, 2), (23, 3), (100, 10), (101, 11)] {
            assert_eq!(fine_for(n), f, "из {n}");
        }
    }
}
