//! Полиция: «У детского сада». У садика (вывеска «ДЕТСКИЙ САД» с
//! солнышком) незнакомец с конфетой зовёт малыша, рядом воспитательница.
//! Машина подъехала — незнакомец убегает (дальше — как воришка), а малыш
//! бежит к воспитательнице. Никто не пострадает: незнакомец ждёт, пока
//! полиция не приедет. После — вопрос «Незнакомец зовёт с собой. Что
//! делать?».

use super::*;

/// Где стоит воспитательница (пиксели): на крыльце садика, с той
/// стороны здания, что дальше от незнакомца (чтобы не стояли друг на
/// друге).
fn teacher_at(ch: &Chase, ts: f32) -> Option<Vec2> {
    let b = &ch.town.layout.buildings[ch.shop?];
    let r = Rect::new(b.tile.x as f32 * ts, b.tile.y as f32 * ts, b.size.x as f32 * ts, b.size.y as f32 * ts);
    let away = ch.thieves.first().is_some_and(|t| t.m.pos(ts).x > r.center().x);
    let x = if away { r.x + ts * 0.7 } else { r.right() - ts * 0.7 };
    Some(vec2(x, r.bottom() + ts * 0.3))
}

/// Вывеска садика, воспитательница, малыш: пока незнакомец рядом —
/// малыш возле него; убежал — малыш у воспитательницы, сердечко.
pub fn draw_kindergarten(ch: &Chase, ts: f32) {
    let (Some(i), Some(teacher)) = (ch.shop, teacher_at(ch, ts)) else { return };
    let b = &ch.town.layout.buildings[i];
    let r = Rect::new(b.tile.x as f32 * ts, b.tile.y as f32 * ts, b.size.x as f32 * ts, b.size.y as f32 * ts);
    // Солнышко на крыше.
    let c = vec2(r.center().x, r.y + ts * 0.6);
    draw_circle(c.x, c.y, ts * 0.6, Color::new(1.0, 0.85, 0.2, 1.0));
    for k in 0..8 {
        let a = k as f32 * 0.785;
        draw_line(c.x + a.cos() * ts * 0.75, c.y + a.sin() * ts * 0.75, c.x + a.cos() * ts * 1.05, c.y + a.sin() * ts * 1.05, ts * 0.1, Color::new(1.0, 0.85, 0.2, 1.0));
    }
    let m = "ДЕТСКИЙ САД";
    let fs = ts * 0.55;
    let d = measure_text_nice(m, None, fs as u16, 1.0);
    // Вывеска над садиком, а если сверху край поля — на самом садике.
    let y = if r.y > ts * 1.2 { r.y - ts * 0.2 } else { r.y + ts * 0.75 };
    draw_rectangle(c.x - d.width / 2.0 - ts * 0.15, y - d.height - ts * 0.1, d.width + ts * 0.3, d.height + ts * 0.25, Color::new(0.95, 0.5, 0.6, 0.95));
    draw_text_nice(m, c.x - d.width / 2.0, y, fs, WHITE);
    let skin = Color::new(0.98, 0.8, 0.65, 1.0);
    draw_kid(teacher, ts * 2.4, true, 1, 0.0, false, Color::new(0.55, 0.4, 0.85, 1.0), skin);
    let waiting = ch.thieves.first().filter(|t| t.waiting);
    let kid = match waiting {
        Some(th) => th.m.pos(ts) + vec2(ts * 1.1, ts * 0.2),
        None => teacher + vec2(ts * 1.0, ts * 0.3),
    };
    draw_kid(kid, ts * 1.6, false, if waiting.is_some() { 0 } else { 1 }, 0.0, false, Color::new(0.3, 0.7, 0.95, 1.0), skin);
    if waiting.is_none() {
        let h = teacher + vec2(ts * 0.5, -ts * 1.4);
        draw_circle(h.x - ts * 0.15, h.y, ts * 0.18, RED);
        draw_circle(h.x + ts * 0.15, h.y, ts * 0.18, RED);
        draw_triangle(h + vec2(-ts * 0.32, ts * 0.05), h + vec2(ts * 0.32, ts * 0.05), h + vec2(0.0, ts * 0.4), RED);
    }
}

/// Незнакомец: серое пальто, шляпа, в руке конфета; пойман — грустный.
pub fn draw_stranger(c: Vec2, s: f32, t: f32, caught: bool) {
    let skin = Color::new(0.98, 0.8, 0.65, 1.0);
    draw_kid(c, s, false, if caught { -1 } else { 0 }, 0.0, false, Color::new(0.45, 0.45, 0.5, 1.0), skin);
    // Шляпа.
    let h = c + vec2(0.0, -s * 0.42);
    draw_rectangle(h.x - s * 0.17, h.y - s * 0.02, s * 0.34, s * 0.05, Color::new(0.2, 0.2, 0.22, 1.0));
    draw_rectangle(h.x - s * 0.1, h.y - s * 0.12, s * 0.2, s * 0.11, Color::new(0.2, 0.2, 0.22, 1.0));
    // Конфета в руке (пока не пойман).
    if !caught {
        let p = c + vec2(s * 0.28, s * 0.05 + (t * 4.0).sin() * s * 0.02);
        draw_circle(p.x, p.y, s * 0.06, Color::new(1.0, 0.3, 0.5, 1.0));
        draw_triangle(p + vec2(-s * 0.05, 0.0), p + vec2(-s * 0.12, -s * 0.05), p + vec2(-s * 0.12, s * 0.05), Color::new(1.0, 0.3, 0.5, 1.0));
        draw_triangle(p + vec2(s * 0.05, 0.0), p + vec2(s * 0.12, -s * 0.05), p + vec2(s * 0.12, s * 0.05), Color::new(1.0, 0.3, 0.5, 1.0));
    }
}
