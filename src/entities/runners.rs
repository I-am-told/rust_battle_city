//! Герои бонуса «Бегун» — салки: кот (ребёнок) ловит мышку (родитель или
//! компьютер). Рисуем сбоку, мордой вправо; влево — отражаем камерой
//! (см. runner_show.rs).

use macroquad::prelude::*;

/// Ножки-палочки с подушечками: бегут «ножницами» или стоят.
fn paws(hips: [Vec2; 2], s: f32, t: f32, running: bool, len: f32, col: Color, pad: Color) {
    for (i, hip) in hips.into_iter().enumerate() {
        for k in [-1.0f32, 1.0] {
            let ph = if running { (t * 16.0 + i as f32 * 1.6).sin() * k } else { 0.0 };
            let foot = hip + vec2(ph * s * 0.1, s * len);
            draw_line(hip.x, hip.y, foot.x, foot.y, s * 0.07, col);
            draw_ellipse(foot.x + s * 0.02, foot.y, s * 0.05, s * 0.03, 0.0, pad);
        }
    }
}

/// Кот: рыжий полосатый, хвост трубой, ошейник цветом ребёнка.
/// `c` — центр, `s` — размер (около двух тайлов).
pub fn draw_cat(c: Vec2, s: f32, t: f32, running: bool, collar: Color) {
    let fur = Color::new(1.0, 0.62, 0.2, 1.0);
    let dark = Color::new(0.85, 0.42, 0.1, 1.0);
    let light = Color::new(1.0, 0.88, 0.7, 1.0);
    let bob = if running { (t * 16.0).sin().abs() * s * 0.03 } else { 0.0 };
    let c = c - vec2(0.0, bob);
    // Хвост трубой, покачивается.
    let sway = (t * 4.0).sin() * s * 0.05;
    let mut prev = c + vec2(-s * 0.25, -s * 0.02);
    for k in 1..=6 {
        let u = k as f32 / 6.0;
        let p = c + vec2(-s * 0.25 - u * s * 0.15 + sway * u, -s * 0.02 - u * s * 0.32);
        draw_line(prev.x, prev.y, p.x, p.y, s * 0.07, fur);
        prev = p;
    }
    draw_circle(prev.x, prev.y, s * 0.04, dark);
    paws([c + vec2(-s * 0.16, s * 0.05), c + vec2(s * 0.14, s * 0.05)], s, t, running, 0.25, fur, light);
    // Тело с полосками.
    draw_ellipse(c.x, c.y, s * 0.28, s * 0.15, 0.0, fur);
    for k in [-0.12f32, 0.0, 0.12] {
        draw_line(c.x + k * s, c.y - s * 0.14, c.x + k * s + s * 0.03, c.y - s * 0.04, s * 0.035, dark);
    }
    draw_ellipse(c.x + s * 0.05, c.y + s * 0.07, s * 0.16, s * 0.06, 0.0, light);
    // Голова.
    let h = c + vec2(s * 0.3, -s * 0.15);
    for k in [-1.0f32, 1.0] {
        let e = h + vec2(k * s * 0.08, -s * 0.06);
        draw_triangle(e + vec2(-s * 0.06, 0.0), e + vec2(s * 0.06, 0.0), e + vec2(k * s * 0.01, -s * 0.13), fur);
        draw_triangle(e + vec2(-s * 0.03, -s * 0.01), e + vec2(s * 0.03, -s * 0.01), e + vec2(k * s * 0.01, -s * 0.09), Color::new(1.0, 0.7, 0.7, 1.0));
    }
    draw_circle(h.x, h.y, s * 0.14, fur);
    draw_ellipse(h.x + s * 0.06, h.y + s * 0.05, s * 0.08, s * 0.05, 0.0, light);
    // Глаза (зелёные), нос, усы.
    for k in [-0.03f32, 0.07] {
        draw_circle(h.x + k * s, h.y - s * 0.03, s * 0.035, Color::new(0.5, 0.9, 0.3, 1.0));
        draw_ellipse(h.x + k * s + s * 0.005, h.y - s * 0.03, s * 0.01, s * 0.025, 0.0, BLACK);
    }
    let nose = h + vec2(s * 0.12, s * 0.03);
    draw_triangle(nose + vec2(-s * 0.025, -s * 0.015), nose + vec2(s * 0.02, -s * 0.015), nose + vec2(0.0, s * 0.015), Color::new(1.0, 0.5, 0.6, 1.0));
    for dy in [-0.02f32, 0.02] {
        draw_line(nose.x, nose.y + dy * s, nose.x + s * 0.14, nose.y + dy * s * 2.5, s * 0.008, WHITE);
        draw_line(nose.x - s * 0.04, nose.y + dy * s, nose.x - s * 0.17, nose.y + dy * s * 2.5, s * 0.008, WHITE);
    }
    // Ошейник с колокольчиком.
    draw_line(h.x - s * 0.1, h.y + s * 0.1, h.x + s * 0.04, h.y + s * 0.13, s * 0.04, collar);
    draw_circle(h.x - s * 0.02, h.y + s * 0.16, s * 0.025, GOLD);
}

/// Мышка: серая, большие розовые уши, длинный хвостик, ошейник цветом
/// того, кто ей управляет.
pub fn draw_mouse(c: Vec2, s: f32, t: f32, running: bool, collar: Color) {
    let fur = Color::new(0.62, 0.62, 0.66, 1.0);
    let light = Color::new(0.85, 0.85, 0.88, 1.0);
    let pink = Color::new(1.0, 0.65, 0.72, 1.0);
    let bob = if running { (t * 20.0).sin().abs() * s * 0.025 } else { 0.0 };
    let c = c - vec2(0.0, bob);
    // Хвостик волной.
    let mut prev = c + vec2(-s * 0.2, s * 0.02);
    for k in 1..=10 {
        let u = k as f32 / 10.0;
        let p = c + vec2(-s * 0.2 - u * s * 0.3, s * 0.02 + (t * 10.0 + u * 6.0).sin() * s * 0.04 - u * s * 0.05);
        draw_line(prev.x, prev.y, p.x, p.y, s * 0.02, pink);
        prev = p;
    }
    paws([c + vec2(-s * 0.1, s * 0.06), c + vec2(s * 0.1, s * 0.06)], s, t, running, 0.13, fur, pink);
    draw_ellipse(c.x, c.y, s * 0.22, s * 0.12, 0.0, fur);
    draw_ellipse(c.x + s * 0.03, c.y + s * 0.05, s * 0.12, s * 0.05, 0.0, light);
    // Голова-капелька, уши, глаз, нос, усы.
    let h = c + vec2(s * 0.2, -s * 0.06);
    draw_circle(h.x - s * 0.03, h.y - s * 0.13, s * 0.09, fur);
    draw_circle(h.x - s * 0.03, h.y - s * 0.13, s * 0.06, pink);
    draw_circle(h.x, h.y, s * 0.1, fur);
    draw_triangle(h + vec2(0.0, -s * 0.08), h + vec2(0.0, s * 0.08), h + vec2(s * 0.17, s * 0.02), fur);
    draw_circle(h.x + s * 0.03, h.y - s * 0.02, s * 0.03, BLACK);
    draw_circle(h.x + s * 0.04, h.y - s * 0.03, s * 0.01, WHITE);
    let nose = h + vec2(s * 0.17, s * 0.02);
    draw_circle(nose.x, nose.y, s * 0.025, pink);
    for dy in [-0.02f32, 0.02] {
        draw_line(nose.x, nose.y, nose.x + s * 0.1, nose.y + dy * s * 2.0, s * 0.007, Color::new(0.3, 0.3, 0.3, 1.0));
    }
    draw_line(h.x - s * 0.08, h.y + s * 0.07, h.x + s * 0.02, h.y + s * 0.1, s * 0.03, collar);
}

/// Мордочка кота — значок бонуса «Бегун».
pub fn draw_cat_face(c: Vec2, s: f32) {
    let fur = Color::new(1.0, 0.62, 0.2, 1.0);
    for k in [-1.0f32, 1.0] {
        let e = c + vec2(k * s * 0.22, -s * 0.18);
        draw_triangle(e + vec2(-s * 0.14, s * 0.06), e + vec2(s * 0.14, s * 0.06), e + vec2(k * s * 0.04, -s * 0.22), fur);
    }
    draw_circle(c.x, c.y + s * 0.04, s * 0.34, fur);
    for k in [-1.0f32, 1.0] {
        draw_circle(c.x + k * s * 0.13, c.y - s * 0.02, s * 0.07, Color::new(0.5, 0.9, 0.3, 1.0));
        draw_ellipse(c.x + k * s * 0.13, c.y - s * 0.02, s * 0.02, s * 0.06, 0.0, BLACK);
        draw_line(c.x + k * s * 0.08, c.y + s * 0.14, c.x + k * s * 0.4, c.y + s * 0.1, s * 0.015, WHITE);
        draw_line(c.x + k * s * 0.08, c.y + s * 0.17, c.x + k * s * 0.4, c.y + s * 0.2, s * 0.015, WHITE);
    }
    draw_triangle(c + vec2(-s * 0.05, s * 0.09), c + vec2(s * 0.05, s * 0.09), c + vec2(0.0, s * 0.15), Color::new(1.0, 0.5, 0.6, 1.0));
}
