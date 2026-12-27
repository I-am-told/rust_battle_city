//! Рамка и боковая панель, как на Dandy: серый фон, чёрное поле,
//! справа — значки оставшихся врагов, жизни и флажок с номером уровня.
//!
//! Все размеры — в тайлах поля (тайл = половина танка), поэтому
//! картинка одинаковая при любом tile_size.

use std::sync::atomic::{AtomicU32, Ordering};
use macroquad::prelude::*;
use crate::ui_text::draw_text;

/// Золотые медальки ребёнка: за верный ответ с первой попытки (ракета и
/// профессии). Копятся, пока игра запущена (и между уровнями, и в новой
/// игре), после выхода — с нуля.
pub static MEDALS: AtomicU32 = AtomicU32::new(0);

pub fn medals() -> u32 {
    MEDALS.load(Ordering::Relaxed)
}

pub fn add_medal() {
    MEDALS.fetch_add(1, Ordering::Relaxed);
}

/// Где на рамке (слева от поля) лежат медальки — туда прилетает новая.
pub fn medal_spot(ts: f32) -> Vec2 {
    vec2(-FRAME_LEFT * ts / 2.0, ts * 2.4)
}

/// Медальки — на рамке слева от поля: медалька и число под ней.
pub fn draw_medals(ts: f32, n: u32) {
    if n == 0 {
        return;
    }
    let m = medal_spot(ts);
    draw_medal(m, ts * 1.6);
    let t = n.to_string();
    let d = measure_text(&t, None, (ts * 1.6) as u16, 1.0);
    draw_text(t, m.x - d.width / 2.0, m.y + ts * 2.4, ts * 1.6, INK);
}

/// Золотая медалька на ленточке (`c` — центр медали, `s` — диаметр).
pub fn draw_medal(c: Vec2, s: f32) {
    let r = s / 2.0;
    draw_triangle(c + vec2(-r * 0.9, -r * 2.0), c + vec2(-r * 0.1, -r * 2.0), c + vec2(r * 0.25, -r * 0.4), Color::new(0.85, 0.15, 0.15, 1.0));
    draw_triangle(c + vec2(r * 0.9, -r * 2.0), c + vec2(r * 0.1, -r * 2.0), c + vec2(-r * 0.25, -r * 0.4), Color::new(0.2, 0.4, 0.9, 1.0));
    draw_circle(c.x, c.y, r, Color::new(0.85, 0.6, 0.1, 1.0));
    draw_circle(c.x, c.y, r * 0.82, Color::new(1.0, 0.82, 0.2, 1.0));
    let gold = Color::new(0.85, 0.6, 0.1, 1.0);
    for k in 0..5 {
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 / 5.0 * std::f32::consts::TAU;
        let tip = c + Vec2::from_angle(a) * r * 0.62;
        draw_triangle(tip, c + Vec2::from_angle(a - 0.63) * r * 0.25, c + Vec2::from_angle(a + 0.63) * r * 0.25, gold);
    }
    draw_circle(c.x - r * 0.35, c.y - r * 0.35, r * 0.15, Color::new(1.0, 1.0, 0.85, 0.8));
}

/// Поля рамки вокруг игрового поля, в тайлах (как в оригинале:
/// слева 2, сверху и снизу по 1, справа — панель шириной 4).
pub const FRAME_LEFT: f32 = 2.0;
pub const FRAME_TOP: f32 = 1.0;
pub const FRAME_RIGHT: f32 = 4.0;
pub const FRAME_BOTTOM: f32 = 1.0;

/// Цвет рамки (серый, как в оригинале).
pub const FRAME_COLOR: Color = Color::new(0.45, 0.45, 0.45, 1.0);
const INK: Color = Color::new(0.0, 0.0, 0.0, 1.0);

/// Размер всего «экрана» игры (поле + рамка) в пикселях мира.
pub fn frame_size(tile_size: f32, grid_w: i32, grid_h: i32) -> Vec2 {
    vec2(
        (grid_w as f32 + FRAME_LEFT + FRAME_RIGHT) * tile_size,
        (grid_h as f32 + FRAME_TOP + FRAME_BOTTOM) * tile_size,
    )
}

/// Камера для игры: поле в координатах мира начинается в (0, 0),
/// рамка — вокруг. Масштаб одинаковый по обеим осям (пропорции
/// сохраняются при любом размере окна), лишнее место — чёрные полосы.
pub fn game_camera(tile_size: f32, grid_w: i32, grid_h: i32) -> Camera2D {
    let size = frame_size(tile_size, grid_w, grid_h);
    let origin = vec2(-FRAME_LEFT * tile_size, -FRAME_TOP * tile_size);
    let center = origin + size / 2.0;

    let sw = screen_width().max(1.0);
    let sh = screen_height().max(1.0);
    let scale = (sw / size.x).min(sh / size.y);

    Camera2D {
        target: center,
        zoom: vec2(2.0 * scale / sw, 2.0 * scale / sh),
        ..Default::default()
    }
}

/// Серая рамка и чёрное поле. Рисовать в камере `game_camera`.
pub fn draw_frame(tile_size: f32, grid_w: i32, grid_h: i32) {
    let size = frame_size(tile_size, grid_w, grid_h);
    draw_rectangle(
        -FRAME_LEFT * tile_size,
        -FRAME_TOP * tile_size,
        size.x,
        size.y,
        FRAME_COLOR,
    );
    draw_rectangle(
        0.0,
        0.0,
        grid_w as f32 * tile_size,
        grid_h as f32 * tile_size,
        BLACK,
    );
}

/// Значок танка (вид сверху, ствол вверх). `x, y` — левый верхний угол.
pub fn draw_tank_icon(x: f32, y: f32, size: f32, color: Color) {
    let track = size * 0.25;
    // Гусеницы.
    draw_rectangle(x, y + size * 0.1, track, size * 0.9, color);
    draw_rectangle(x + size - track, y + size * 0.1, track, size * 0.9, color);
    // Корпус.
    draw_rectangle(x + track * 0.6, y + size * 0.3, size - track * 1.2, size * 0.55, color);
    // Ствол.
    draw_rectangle(x + size * 0.42, y, size * 0.16, size * 0.5, color);
}

/// Данные для панели.
pub struct PanelInfo<'a> {
    pub enemies_left: u32,
    pub lives: u32,
    /// Цвета танков игроков (1 или 2).
    pub player_colors: &'a [Color],
    pub level: u32,
    pub freeze_timer: f32,
    pub shovel_timer: f32,
    /// Сколько ещё действует «мама» (обезьянка).
    pub mama_timer: f32,
    /// Золотые медальки ребёнка.
    pub medals: u32,
}

/// Сетка значков запаса врагов: (шаг клетки, столбцов, отступ слева от
/// края панели). До 2×N, где все помещаются по тайлу, — как в оригинале;
/// иначе клетка уменьшается (а столбцов больше, до ширины 3 тайла),
/// пока все `n` не влезут в высоту `height`.
fn reserve_grid(n: u32, ts: f32, height: f32) -> (f32, u32, f32) {
    let rows_full = (height / ts).floor() as u32;
    if n <= 2 * rows_full {
        return (ts, 2, ts);
    }
    let width = ts * 3.0;
    let mut cell = ts;
    while cell > ts * 0.15 {
        let cols = (width / cell).floor() as u32;
        let rows = (height / cell).floor() as u32;
        if cols * rows >= n {
            // Столбцы — по центру трёх тайлов панели.
            let left = ts * 0.5 + (width - cols as f32 * cell) / 2.0 + cell * 0.1;
            return (cell, cols, left);
        }
        cell *= 0.97;
    }
    let cols = (width / cell).floor().max(1.0) as u32;
    (cell, cols, ts * 0.5)
}

/// Боковая панель справа от поля. Рисовать в камере `game_camera`.
pub fn draw_panel(tile_size: f32, grid_w: i32, grid_h: i32, info: &PanelInfo) {
    let ts = tile_size;
    let x0 = grid_w as f32 * ts; // левый край панели
    let gh = grid_h as f32;

    draw_medals(ts, info.medals);

    // Значки врагов, которые ещё не вышли, сверху вниз. Обычно — 2 столбца
    // по тайлу; если врагов больше, чем помещается (на уровне их много),
    // значки уменьшаются и столбцов становится больше, чтобы видно было всех.
    let (cell, cols, left) = reserve_grid(info.enemies_left, ts, gh * ts * 0.55 - ts * 0.5);
    let icon = ts * 0.8;
    for i in 0..info.enemies_left {
        let col = (i % cols) as f32;
        let row = (i / cols) as f32;
        draw_tank_icon(x0 + left + col * cell, ts * 0.5 + row * cell, cell * 0.8, INK);
    }

    // Жизни (общий запас): значки игроков и число.
    let ly = gh * ts * 0.58;
    draw_text("IP", x0 + ts * 1.0, ly, ts * 1.1, INK);
    for (i, c) in info.player_colors.iter().enumerate() {
        draw_tank_icon(x0 + ts * 1.0 + i as f32 * ts, ly + ts * 0.3, icon, *c);
    }
    draw_text(
        info.lives.to_string(),
        x0 + ts * 1.0,
        ly + ts * 2.6,
        ts * 1.6,
        INK,
    );

    // Действующие бонусы: заморозка и лопата (секунды).
    let mut ty = gh * ts * 0.75;
    if info.freeze_timer > 0.0 {
        draw_text(
            format!("T {:.0}", info.freeze_timer.ceil()),
            x0 + ts * 1.0,
            ty,
            ts * 1.1,
            DARKBLUE,
        );
        ty += ts;
    }
    if info.mama_timer > 0.0 {
        draw_text(
            format!("M {:.0}", info.mama_timer.ceil()),
            x0 + ts * 1.0,
            ty,
            ts * 1.1,
            Color::new(0.75, 0.15, 0.45, 1.0),
        );
        ty += ts;
    }
    if info.shovel_timer > 0.0 {
        draw_text(
            format!("S {:.0}", info.shovel_timer.ceil()),
            x0 + ts * 1.0,
            ty,
            ts * 1.1,
            DARKBROWN,
        );
    }

    // Флажок и номер уровня внизу.
    let fx = x0 + ts * 1.1;
    let fy = gh * ts * 0.84;
    draw_rectangle(fx, fy, ts * 0.15, ts * 1.6, INK); // древко
    draw_triangle(
        vec2(fx + ts * 0.15, fy),
        vec2(fx + ts * 0.15, fy + ts * 0.9),
        vec2(fx + ts * 1.3, fy + ts * 0.45),
        ORANGE,
    );
    draw_text(
        info.level.to_string(),
        x0 + ts * 1.0,
        fy + ts * 2.9,
        ts * 1.6,
        INK,
    );
}
