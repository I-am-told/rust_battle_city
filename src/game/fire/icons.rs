//! Пожарный: картинки-ответы на вопросы и подписи к ним (вынесено из
//! fire.rs без изменений).

use super::*;

/// Машина сбоку (для вопроса «Какая машина едет на пожар?»).
pub(super) fn side_car(c: Vec2, s: f32, body: Color, long: bool) {
    let w = if long { 0.42 } else { 0.34 };
    draw_rectangle(c.x - s * w, c.y - s * 0.12, s * w * 2.0, s * 0.22, body);
    draw_rectangle(c.x + s * (w - 0.18), c.y - s * 0.24, s * 0.18, s * 0.14, body);
    draw_rectangle(c.x + s * (w - 0.15), c.y - s * 0.21, s * 0.11, s * 0.08, Color::new(0.6, 0.85, 1.0, 1.0));
    for x in [-w + 0.1, w - 0.1] {
        draw_circle(c.x + x * s, c.y + s * 0.11, s * 0.07, Color::new(0.15, 0.15, 0.15, 1.0));
        draw_circle(c.x + x * s, c.y + s * 0.11, s * 0.03, GRAY);
    }
}

pub(super) fn number(text: &str, c: Vec2, s: f32) {
    let fs = s * 0.42;
    let d = measure_text_nice(text, None, fs as u16, 1.0);
    draw_text_nice(text, c.x - d.width / 2.0, c.y + d.height * 0.35, fs, WHITE);
}

/// Ответ: картинка (центр `c`, размер `s`).
pub fn draw_icon(icon: Icon, c: Vec2, s: f32, t: f32) {
    let c = c - vec2(0.0, s * 0.1);
    let red = Color::new(0.9, 0.15, 0.12, 1.0);
    let grey = Color::new(0.7, 0.7, 0.75, 1.0);
    let wood = Color::new(0.6, 0.4, 0.22, 1.0);
    let skin = Color::new(0.98, 0.8, 0.65, 1.0);
    match icon {
        Icon::Extinguisher => {
            draw_rectangle(c.x - s * 0.09, c.y - s * 0.15, s * 0.18, s * 0.38, red);
            draw_circle(c.x, c.y - s * 0.15, s * 0.09, red);
            draw_rectangle(c.x - s * 0.03, c.y - s * 0.3, s * 0.06, s * 0.08, Color::new(0.2, 0.2, 0.2, 1.0));
            draw_line(c.x + s * 0.03, c.y - s * 0.27, c.x + s * 0.2, c.y - s * 0.12, s * 0.03, Color::new(0.2, 0.2, 0.2, 1.0));
            draw_rectangle(c.x - s * 0.06, c.y - s * 0.02, s * 0.12, s * 0.1, WHITE);
        }
        Icon::Foam => {
            // Огнетушитель, из раструба — белая пена облачками.
            let red = Color::new(0.85, 0.15, 0.12, 1.0);
            draw_rectangle(c.x - s * 0.22, c.y - s * 0.12, s * 0.16, s * 0.34, red);
            draw_circle(c.x - s * 0.14, c.y - s * 0.12, s * 0.08, red);
            draw_line(c.x - s * 0.1, c.y - s * 0.2, c.x + s * 0.05, c.y - s * 0.12, s * 0.035, Color::new(0.2, 0.2, 0.2, 1.0));
            for (dx, dy, r) in [(0.1f32, -0.1f32, 0.07f32), (0.18, -0.02, 0.09), (0.26, -0.12, 0.07), (0.2, 0.1, 0.08), (0.3, 0.03, 0.06)] {
                draw_circle(c.x + s * dx, c.y + s * dy, s * r, WHITE);
            }
        }
        Icon::Gas => {
            draw_rectangle(c.x - s * 0.17, c.y - s * 0.15, s * 0.34, s * 0.38, Color::new(0.2, 0.55, 0.25, 1.0));
            draw_rectangle(c.x + s * 0.06, c.y - s * 0.24, s * 0.08, s * 0.1, Color::new(0.2, 0.2, 0.2, 1.0));
            draw_line(c.x - s * 0.1, c.y - s * 0.07, c.x + s * 0.1, c.y + s * 0.15, s * 0.025, Color::new(0.1, 0.35, 0.15, 1.0));
            draw_line(c.x + s * 0.1, c.y - s * 0.07, c.x - s * 0.1, c.y + s * 0.15, s * 0.025, Color::new(0.1, 0.35, 0.15, 1.0));
        }
        Icon::Paper => {
            draw_rectangle(c.x - s * 0.16, c.y - s * 0.22, s * 0.32, s * 0.42, WHITE);
            for k in 0..4 {
                let y = c.y - s * 0.12 + k as f32 * s * 0.08;
                draw_line(c.x - s * 0.1, y, c.x + s * 0.1, y, s * 0.015, grey);
            }
        }
        Icon::Ball => {
            draw_circle(c.x, c.y, s * 0.22, Color::new(1.0, 0.5, 0.2, 1.0));
            draw_line(c.x - s * 0.22, c.y, c.x + s * 0.22, c.y, s * 0.025, WHITE);
            draw_line(c.x, c.y - s * 0.22, c.x, c.y + s * 0.22, s * 0.025, WHITE);
        }
        Icon::Door => {
            draw_rectangle(c.x - s * 0.2, c.y - s * 0.28, s * 0.24, s * 0.5, wood);
            draw_circle(c.x - s * 0.0, c.y, s * 0.02, YELLOW);
            let g = Color::new(0.3, 0.9, 0.4, 1.0);
            draw_line(c.x + s * 0.06, c.y, c.x + s * 0.26, c.y, s * 0.04, g);
            draw_triangle(vec2(c.x + s * 0.32, c.y), vec2(c.x + s * 0.22, c.y - s * 0.07), vec2(c.x + s * 0.22, c.y + s * 0.07), g);
        }
        Icon::Bed => {
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.02, s * 0.6, s * 0.1, wood);
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.14, s * 0.05, s * 0.3, wood);
            draw_rectangle(c.x + s * 0.25, c.y - s * 0.06, s * 0.05, s * 0.22, wood);
            draw_rectangle(c.x - s * 0.24, c.y - s * 0.07, s * 0.5, s * 0.06, Color::new(0.8, 0.9, 1.0, 1.0));
            draw_circle(c.x, c.y + s * 0.15, s * 0.05, Color::new(0.98, 0.8, 0.65, 1.0));
        }
        Icon::Wardrobe => {
            draw_rectangle(c.x - s * 0.2, c.y - s * 0.28, s * 0.4, s * 0.52, wood);
            draw_line(c.x, c.y - s * 0.26, c.x, c.y + s * 0.22, s * 0.015, Color::new(0.35, 0.22, 0.1, 1.0));
            for k in [-1.0f32, 1.0] {
                draw_circle(c.x + k * s * 0.04, c.y, s * 0.015, YELLOW);
            }
        }
        Icon::Matches => {
            draw_rectangle(c.x - s * 0.2, c.y - s * 0.02, s * 0.4, s * 0.2, Color::new(0.95, 0.8, 0.3, 1.0));
            for k in 0..3 {
                let x = c.x - s * 0.1 + k as f32 * s * 0.1;
                draw_line(x, c.y - s * 0.02, x + s * 0.03, c.y - s * 0.25, s * 0.025, Color::new(0.9, 0.85, 0.7, 1.0));
                draw_circle(x + s * 0.03, c.y - s * 0.26, s * 0.03, red);
            }
        }
        Icon::Book => {
            draw_rectangle(c.x - s * 0.22, c.y - s * 0.18, s * 0.21, s * 0.36, Color::new(0.3, 0.5, 0.9, 1.0));
            draw_rectangle(c.x + s * 0.01, c.y - s * 0.18, s * 0.21, s * 0.36, Color::new(0.3, 0.5, 0.9, 1.0));
            draw_rectangle(c.x - s * 0.19, c.y - s * 0.15, s * 0.17, s * 0.3, WHITE);
            draw_rectangle(c.x + s * 0.02, c.y - s * 0.15, s * 0.17, s * 0.3, WHITE);
        }
        Icon::ToyCar => side_car(c, s * 0.8, Color::new(0.3, 0.6, 1.0, 1.0), false),
        Icon::Lid => {
            // Сковорода с крышкой.
            draw_ellipse(c.x - s * 0.04, c.y + s * 0.08, s * 0.24, s * 0.08, 0.0, Color::new(0.25, 0.25, 0.28, 1.0));
            draw_line(c.x + s * 0.18, c.y + s * 0.08, c.x + s * 0.38, c.y + s * 0.04, s * 0.04, Color::new(0.25, 0.25, 0.28, 1.0));
            draw_ellipse(c.x - s * 0.04, c.y + s * 0.02, s * 0.25, s * 0.1, 0.0, grey);
            draw_circle(c.x - s * 0.04, c.y - s * 0.08, s * 0.04, Color::new(0.3, 0.3, 0.3, 1.0));
        }
        Icon::Bucket => {
            draw_triangle(vec2(c.x - s * 0.2, c.y - s * 0.15), vec2(c.x + s * 0.2, c.y - s * 0.15), vec2(c.x + s * 0.15, c.y + s * 0.2), Color::new(0.3, 0.6, 0.95, 1.0));
            draw_triangle(vec2(c.x - s * 0.2, c.y - s * 0.15), vec2(c.x - s * 0.15, c.y + s * 0.2), vec2(c.x + s * 0.15, c.y + s * 0.2), Color::new(0.3, 0.6, 0.95, 1.0));
            for k in 0..3 {
                let y = ((t * 1.5 + k as f32 / 3.0) % 1.0) * s * 0.15;
                draw_circle(c.x + s * 0.25, c.y - s * 0.12 + y, s * 0.03, Color::new(0.5, 0.8, 1.0, 1.0));
            }
        }
        Icon::Blow => {
            draw_circle(c.x - s * 0.08, c.y, s * 0.18, Color::new(0.98, 0.8, 0.65, 1.0));
            draw_circle(c.x + s * 0.08, c.y + s * 0.02, s * 0.04, Color::new(0.8, 0.4, 0.4, 1.0));
            for k in 0..3 {
                let y = c.y - s * 0.06 + k as f32 * s * 0.06;
                draw_line(c.x + s * 0.15, y, c.x + s * 0.32, y, s * 0.02, Color::new(0.8, 0.9, 1.0, 1.0));
            }
        }
        Icon::N112 => number("112", c, s),
        Icon::N5 => number("5", c, s),
        Icon::N33 => number("33", c, s),
        Icon::N777 => number("777", c, s),
        Icon::Helmet => {
            draw_circle(c.x, c.y + s * 0.06, s * 0.22, Color::new(0.9, 0.12, 0.1, 1.0));
            draw_rectangle(c.x - s * 0.32, c.y + s * 0.06, s * 0.64, s * 0.07, Color::new(0.9, 0.12, 0.1, 1.0));
            draw_rectangle(c.x - s * 0.04, c.y - s * 0.16, s * 0.08, s * 0.22, Color::new(1.0, 0.85, 0.2, 1.0));
        }
        Icon::Crown => {
            let gold = Color::new(1.0, 0.82, 0.2, 1.0);
            draw_rectangle(c.x - s * 0.22, c.y, s * 0.44, s * 0.12, gold);
            for k in 0..3 {
                let x = c.x - s * 0.22 + k as f32 * s * 0.22;
                draw_triangle(vec2(x, c.y), vec2(x + s * 0.22, c.y), vec2(x + s * 0.11, c.y - s * 0.2), gold);
            }
            draw_circle(c.x, c.y + s * 0.06, s * 0.03, red);
        }
        Icon::Bow => {
            let pink = Color::new(1.0, 0.45, 0.7, 1.0);
            draw_triangle(c, vec2(c.x - s * 0.25, c.y - s * 0.15), vec2(c.x - s * 0.25, c.y + s * 0.15), pink);
            draw_triangle(c, vec2(c.x + s * 0.25, c.y - s * 0.15), vec2(c.x + s * 0.25, c.y + s * 0.15), pink);
            draw_circle(c.x, c.y, s * 0.05, pink);
        }
        Icon::Panama => {
            let col = Color::new(0.95, 0.9, 0.6, 1.0);
            draw_ellipse(c.x, c.y + s * 0.06, s * 0.3, s * 0.07, 0.0, col);
            draw_circle(c.x, c.y + s * 0.02, s * 0.16, col);
            draw_rectangle(c.x - s * 0.16, c.y - s * 0.01, s * 0.32, s * 0.04, Color::new(0.3, 0.6, 1.0, 1.0));
        }
        Icon::Socket => {
            draw_rectangle(c.x - s * 0.2, c.y - s * 0.2, s * 0.4, s * 0.4, WHITE);
            draw_circle(c.x, c.y, s * 0.14, Color::new(0.88, 0.88, 0.9, 1.0));
            for k in [-1.0f32, 1.0] {
                draw_circle(c.x + k * s * 0.06, c.y, s * 0.025, Color::new(0.2, 0.2, 0.2, 1.0));
            }
            draw_triangle(vec2(c.x + s * 0.25, c.y - s * 0.3), vec2(c.x + s * 0.18, c.y - s * 0.12), vec2(c.x + s * 0.3, c.y - s * 0.16), YELLOW);
        }
        Icon::Soap => {
            draw_ellipse(c.x, c.y + s * 0.05, s * 0.22, s * 0.12, 0.0, Color::new(1.0, 0.75, 0.85, 1.0));
            for k in 0..3 {
                draw_circle_lines(c.x - s * 0.1 + k as f32 * s * 0.1, c.y - s * 0.12 - k as f32 * s * 0.04, s * 0.05, 2.0, Color::new(0.8, 0.9, 1.0, 1.0));
            }
        }
        Icon::Towel => {
            draw_rectangle(c.x - s * 0.18, c.y - s * 0.22, s * 0.36, s * 0.44, Color::new(0.4, 0.75, 0.9, 1.0));
            for k in [-0.15f32, 0.15] {
                draw_rectangle(c.x - s * 0.18, c.y + k * s, s * 0.36, s * 0.03, WHITE);
            }
        }
        Icon::FireTruck => {
            side_car(c, s, Color::new(0.9, 0.12, 0.1, 1.0), true);
            draw_line(c.x - s * 0.38, c.y - s * 0.18, c.x + s * 0.15, c.y - s * 0.26, s * 0.03, grey);
            draw_line(c.x - s * 0.38, c.y - s * 0.14, c.x + s * 0.15, c.y - s * 0.22, s * 0.03, grey);
        }
        Icon::Ambulance => {
            side_car(c, s, WHITE, true);
            draw_rectangle(c.x - s * 0.12, c.y - s * 0.07, s * 0.05, s * 0.15, red);
            draw_rectangle(c.x - s * 0.17, c.y - s * 0.02, s * 0.15, s * 0.05, red);
        }
        Icon::Bus => {
            draw_rectangle(c.x - s * 0.4, c.y - s * 0.22, s * 0.8, s * 0.32, Color::new(1.0, 0.8, 0.15, 1.0));
            for k in 0..4 {
                draw_rectangle(c.x - s * 0.35 + k as f32 * s * 0.18, c.y - s * 0.17, s * 0.13, s * 0.1, Color::new(0.6, 0.85, 1.0, 1.0));
            }
            for x in [-0.28f32, 0.28] {
                draw_circle(c.x + x * s, c.y + s * 0.11, s * 0.07, Color::new(0.15, 0.15, 0.15, 1.0));
            }
        }
        Icon::Police => {
            side_car(c, s, Color::new(0.95, 0.95, 0.98, 1.0), false);
            draw_rectangle(c.x - s * 0.34, c.y - s * 0.02, s * 0.68, s * 0.06, Color::new(0.2, 0.35, 0.9, 1.0));
            draw_rectangle(c.x - s * 0.04, c.y - s * 0.2, s * 0.08, s * 0.06, Color::new(0.2, 0.35, 0.9, 1.0));
        }
        Icon::Iron => {
            draw_triangle(vec2(c.x - s * 0.25, c.y + s * 0.12), vec2(c.x + s * 0.25, c.y + s * 0.12), vec2(c.x + s * 0.2, c.y - s * 0.05), grey);
            draw_triangle(vec2(c.x - s * 0.25, c.y + s * 0.12), vec2(c.x - s * 0.15, c.y - s * 0.05), vec2(c.x + s * 0.2, c.y - s * 0.05), grey);
            draw_line(c.x - s * 0.1, c.y - s * 0.05, c.x - s * 0.05, c.y - s * 0.18, s * 0.04, Color::new(0.3, 0.3, 0.35, 1.0));
            draw_line(c.x - s * 0.05, c.y - s * 0.18, c.x + s * 0.15, c.y - s * 0.18, s * 0.04, Color::new(0.3, 0.3, 0.35, 1.0));
            for k in 0..3 {
                let x = c.x - s * 0.15 + k as f32 * s * 0.15;
                let y = (t * 1.5 + k as f32 * 0.3) % 1.0;
                draw_circle(x, c.y - s * 0.25 - y * s * 0.1, s * 0.025, Color::new(1.0, 0.5, 0.3, 1.0 - y));
            }
        }
        Icon::Pillow => draw_ellipse(c.x, c.y, s * 0.28, s * 0.16, 0.0, Color::new(0.9, 0.9, 1.0, 1.0)),
        Icon::Apple => {
            draw_circle(c.x, c.y + s * 0.02, s * 0.18, Color::new(0.9, 0.2, 0.15, 1.0));
            draw_line(c.x, c.y - s * 0.14, c.x + s * 0.03, c.y - s * 0.24, s * 0.025, wood);
            draw_ellipse(c.x + s * 0.08, c.y - s * 0.2, s * 0.06, s * 0.03, 0.0, Color::new(0.3, 0.7, 0.3, 1.0));
        }
        Icon::RollKid => {
            // Лежит на боку, вокруг стрелки «катается».
            draw_kid(c + vec2(0.0, s * 0.08), s * 0.55, false, 0, std::f32::consts::FRAC_PI_2, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
            draw_circle_lines(c.x, c.y + s * 0.08, s * 0.32, 2.0, Color::new(1.0, 1.0, 1.0, 0.7));
            draw_line(c.x - s * 0.3, c.y + s * 0.3, c.x + s * 0.3, c.y + s * 0.3, s * 0.03, Color::new(0.4, 0.7, 0.3, 1.0));
        }
        Icon::RunKid => {
            draw_kid(c, s * 0.6, false, 0, 0.3, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
            for k in 0..3 {
                let y = c.y - s * 0.1 + k as f32 * s * 0.07;
                draw_line(c.x - s * 0.35, y, c.x - s * 0.2, y, s * 0.02, WHITE);
            }
        }
        Icon::SmokeAlarm => {
            draw_circle(c.x, c.y, s * 0.22, Color::new(0.92, 0.92, 0.9, 1.0));
            draw_circle_lines(c.x, c.y, s * 0.15, 2.0, grey);
            draw_circle(c.x + s * 0.08, c.y - s * 0.08, s * 0.03, if (t * 3.0) as i32 % 2 == 0 { red } else { Color::new(0.4, 0.1, 0.1, 1.0) });
            for k in 1..3 {
                draw_circle_lines(c.x, c.y, s * (0.22 + k as f32 * 0.07), 1.5, Color::new(1.0, 1.0, 1.0, 0.4));
            }
        }
        Icon::Station | Icon::Hospital | Icon::Shop => {
            let wall = match icon {
                Icon::Station => Color::new(0.85, 0.25, 0.2, 1.0),
                Icon::Hospital => Color::new(0.92, 0.92, 0.95, 1.0),
                _ => Color::new(0.95, 0.8, 0.45, 1.0),
            };
            draw_rectangle(c.x - s * 0.3, c.y - s * 0.15, s * 0.6, s * 0.38, wall);
            draw_triangle(c + vec2(-s * 0.34, -s * 0.15), c + vec2(s * 0.34, -s * 0.15), c + vec2(0.0, -s * 0.32), Color::new(0.4, 0.4, 0.45, 1.0));
            match icon {
                Icon::Station => {
                    for k in [-1.0f32, 1.0] {
                        draw_rectangle(c.x + k * s * 0.14 - s * 0.11, c.y, s * 0.22, s * 0.23, Color::new(0.3, 0.3, 0.32, 1.0));
                    }
                }
                Icon::Hospital => {
                    draw_rectangle(c.x - s * 0.03, c.y - s * 0.1, s * 0.06, s * 0.18, red);
                    draw_rectangle(c.x - s * 0.09, c.y - s * 0.04, s * 0.18, s * 0.06, red);
                }
                _ => {
                    for k in 0..6 {
                        let col = if k % 2 == 0 { Color::new(0.2, 0.5, 0.9, 1.0) } else { WHITE };
                        draw_rectangle(c.x - s * 0.3 + k as f32 * s * 0.1, c.y - s * 0.1, s * 0.1, s * 0.07, col);
                    }
                    draw_rectangle(c.x - s * 0.06, c.y + s * 0.05, s * 0.12, s * 0.18, wood);
                }
            }
        }
        Icon::Ladder => {
            for k in [-1.0f32, 1.0] {
                draw_line(c.x + k * s * 0.1, c.y - s * 0.3, c.x + k * s * 0.1, c.y + s * 0.25, s * 0.04, grey);
            }
            for k in 0..5 {
                let y = c.y - s * 0.22 + k as f32 * s * 0.11;
                draw_line(c.x - s * 0.1, y, c.x + s * 0.1, y, s * 0.03, grey);
            }
        }
        Icon::Umbrella => {
            draw_triangle(c + vec2(-s * 0.28, -s * 0.02), c + vec2(s * 0.28, -s * 0.02), c + vec2(0.0, -s * 0.26), Color::new(0.3, 0.5, 0.95, 1.0));
            draw_line(c.x, c.y - s * 0.02, c.x, c.y + s * 0.22, s * 0.025, grey);
            draw_circle_lines(c.x - s * 0.04, c.y + s * 0.22, s * 0.04, 2.0, grey);
        }
        Icon::Rope => {
            let col = Color::new(0.9, 0.5, 0.2, 1.0);
            let mut prev = c + vec2(-s * 0.25, -s * 0.1);
            for k in 1..=12 {
                let u = k as f32 / 12.0;
                let p = c + vec2(-s * 0.25 + u * s * 0.5, -s * 0.1 + (u * std::f32::consts::PI).sin() * s * 0.25);
                draw_line(prev.x, prev.y, p.x, p.y, s * 0.02, col);
                prev = p;
            }
            for k in [-1.0f32, 1.0] {
                draw_rectangle(c.x + k * s * 0.25 - s * 0.03, c.y - s * 0.22, s * 0.06, s * 0.14, Color::new(0.3, 0.6, 0.9, 1.0));
            }
        }
        Icon::Stove => {
            draw_rectangle(c.x - s * 0.25, c.y - s * 0.2, s * 0.5, s * 0.42, Color::new(0.9, 0.9, 0.92, 1.0));
            for (x, y) in [(-0.12f32, -0.1f32), (0.12, -0.1), (-0.12, 0.08), (0.12, 0.08)] {
                draw_circle_lines(c.x + x * s, c.y + y * s, s * 0.06, 2.0, Color::new(0.3, 0.3, 0.32, 1.0));
            }
            draw_circle(c.x - s * 0.12, c.y - s * 0.1, s * 0.04, Color::new(1.0, 0.4, 0.1, 0.9));
        }
        Icon::Hydrant => {
            draw_rectangle(c.x - s * 0.08, c.y - s * 0.15, s * 0.16, s * 0.36, red);
            draw_circle(c.x, c.y - s * 0.15, s * 0.08, red);
            draw_rectangle(c.x - s * 0.16, c.y - s * 0.03, s * 0.32, s * 0.07, red);
            draw_rectangle(c.x - s * 0.13, c.y + s * 0.2, s * 0.26, s * 0.04, Color::new(0.5, 0.5, 0.5, 1.0));
        }
        Icon::Cup => {
            draw_rectangle(c.x - s * 0.1, c.y - s * 0.1, s * 0.2, s * 0.22, Color::new(0.95, 0.6, 0.7, 1.0));
            draw_circle_lines(c.x + s * 0.13, c.y, s * 0.05, 3.0, Color::new(0.95, 0.6, 0.7, 1.0));
        }
        Icon::Puddle => {
            draw_ellipse(c.x, c.y + s * 0.1, s * 0.28, s * 0.1, 0.0, Color::new(0.35, 0.55, 0.8, 0.9));
            draw_ellipse(c.x - s * 0.08, c.y + s * 0.08, s * 0.08, s * 0.02, 0.0, Color::new(0.8, 0.9, 1.0, 0.8));
        }
        Icon::Swatch(i) => {
            let (r, g, b, _) = SWATCHES[i as usize];
            draw_circle(c.x, c.y, s * 0.24, Color::new(r, g, b, 1.0));
            draw_circle(c.x - s * 0.08, c.y - s * 0.08, s * 0.05, Color::new(1.0, 1.0, 1.0, 0.4));
        }
        Icon::Crawl => {
            draw_kid(c + vec2(0.0, s * 0.12), s * 0.55, false, 0, 1.2, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
            draw_rectangle(c.x - s * 0.35, c.y - s * 0.3, s * 0.7, s * 0.14, Color::new(0.5, 0.5, 0.5, 0.6));
        }
        Icon::Jump => {
            let up = (t * 4.0).sin().abs() * s * 0.08;
            draw_kid(c - vec2(0.0, up), s * 0.6, false, 1, 0.0, false, Color::new(0.35, 0.55, 0.95, 1.0), skin);
        }
        Icon::Stand => draw_kid(c, s * 0.65, false, 0, 0.0, false, Color::new(0.35, 0.55, 0.95, 1.0), skin),
        Icon::Fireman => draw_fireman(c + vec2(0.0, s * 0.05), s * 0.7, true),
        Icon::Cook => super::super::police::draw_pic(super::super::police::Pic::Cook, c + vec2(0.0, s * 0.1), s, t),
        Icon::Clown => super::super::police::draw_pic(super::super::police::Pic::Clown, c + vec2(0.0, s * 0.1), s, t),
    }
}

/// Подпись снизу в пузыре (общая с врачом).
pub fn icon_caption(icon: Icon, c: Vec2, width: f32, alpha: f32) {
    // Числа и так видно крупно — подпись не нужна.
    if matches!(icon, Icon::N112 | Icon::N5 | Icon::N33 | Icon::N777) {
        return;
    }
    caption(icon.word(), c, width, alpha);
}
