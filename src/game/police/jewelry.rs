//! Полиция: «Ограбили ювелирный». Один из магазинов — ювелирный: на
//! крыше вывеска с бриллиантом, мигает красная сигнализация. Грабитель
//! пока внутри; машина подъехала поближе — выбегает с мешком и убегает
//! (дальше — как обычный воришка). Стрелка ведёт к магазину.

use super::*;

/// Грабитель выбегает, когда машина ближе стольких клеток (по прямой).
pub const RELEASE: f32 = 6.0;

/// Ювелирный: магазин подальше от машины (`car` — клетка). Грабитель
/// ждёт на свободной клетке у магазина. Вернуть (номер здания, клетка).
/// (Садик — то же, только из жилых домов: `lot`.)
pub fn pick_shop(town: &fire::Town, car: IVec2, free: &impl Fn(IVec2) -> bool, lot: Lot) -> Option<(usize, IVec2)> {
    let bs = &town.layout.buildings;
    let mut shops: Vec<usize> = (0..bs.len()).filter(|&i| bs[i].lot == lot).collect();
    if shops.is_empty() {
        shops = (0..bs.len()).filter(|&i| bs[i].lot.burns()).collect();
    }
    let center = |i: usize| bs[i].tile.as_vec2() + bs[i].size.as_vec2() / 2.0;
    let far: Vec<usize> = shops.iter().copied().filter(|&i| (center(i) - car.as_vec2()).length() >= 9.0).collect();
    let pool = if far.is_empty() { &shops } else { &far };
    let i = *pool.get(rand::gen_range(0, pool.len().max(1)))?;
    // Свободная клетка вплотную к магазину (ближайшая к его середине).
    let b = &bs[i];
    let mut around: Vec<IVec2> = Vec::new();
    for x in b.tile.x - 1..=b.tile.x + b.size.x {
        for y in b.tile.y - 1..=b.tile.y + b.size.y {
            let c = ivec2(x, y);
            if free(c) {
                around.push(c);
            }
        }
    }
    let door = around.into_iter().min_by(|a, b| (a.as_vec2() - center(i)).length().total_cmp(&(b.as_vec2() - center(i)).length()))?;
    Some((i, door))
}

/// Вывеска «ЮВЕЛИРНЫЙ» с бриллиантом над магазином и мигалка (пока
/// грабитель внутри — мигает).
pub fn draw_jewelry(ch: &Chase, ts: f32, t: f32) {
    let Some(i) = ch.shop.filter(|_| ch.crime == Crime::Jewelry) else { return };
    let b = &ch.town.layout.buildings[i];
    let r = Rect::new(b.tile.x as f32 * ts, b.tile.y as f32 * ts, b.size.x as f32 * ts, b.size.y as f32 * ts);
    let c = r.center();
    // Бриллиант.
    let s = ts * 0.9;
    let gem = Color::new(0.55, 0.85, 1.0, 1.0);
    draw_triangle(c + vec2(-s, -s * 0.2), c + vec2(s, -s * 0.2), c + vec2(0.0, s), gem);
    draw_triangle(c + vec2(-s, -s * 0.2), c + vec2(s, -s * 0.2), c + vec2(0.0, -s * 0.7), Color::new(0.8, 0.95, 1.0, 1.0));
    draw_line(c.x - s * 0.5, c.y - s * 0.2, c.x, c.y + s, 2.0, WHITE);
    draw_line(c.x + s * 0.5, c.y - s * 0.2, c.x, c.y + s, 2.0, WHITE);
    let m = "ЮВЕЛИРНЫЙ";
    let fs = ts * 0.55;
    let d = measure_text_nice(m, None, fs as u16, 1.0);
    let y = r.y - ts * 0.2;
    draw_rectangle(c.x - d.width / 2.0 - ts * 0.15, y - d.height - ts * 0.1, d.width + ts * 0.3, d.height + ts * 0.25, Color::new(0.15, 0.1, 0.3, 0.9));
    draw_text_nice(m, c.x - d.width / 2.0, y, fs, Color::new(1.0, 0.85, 0.3, 1.0));
    if ch.thieves.iter().any(|t| t.waiting) && (t * 4.0).fract() < 0.5 {
        for k in [-1.0f32, 1.0] {
            draw_circle(r.x + r.w * (0.5 + 0.42 * k), r.y + ts * 0.4, ts * 0.35, Color::new(1.0, 0.15, 0.1, 1.0));
        }
    }
}

/// Подсказка сверху (как у пожарного).
pub fn hint(m: &str, field: Vec2, ts: f32) {
    let full = measure_text_nice(m, None, 44, 1.0).width;
    let fs = 44.0 * ((field.x - ts * 3.0) / full).min(1.0);
    let d = measure_text_nice(m, None, fs as u16, 1.0);
    let (x, y) = (field.x / 2.0 - d.width / 2.0, ts * 3.0);
    draw_rectangle(x - ts * 0.4, y - d.offset_y - ts * 0.25, d.width + ts * 0.8, d.height + ts * 0.5, Color::new(0.0, 0.0, 0.0, 0.6));
    draw_text_nice(m, x, y, fs, Color::new(1.0, 0.85, 0.5, 1.0));
}
