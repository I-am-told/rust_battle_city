//! Полиция: «Собачка у рельсов». Во дворе у улицы проходят рельсы, рядом
//! бегает потерявшаяся собачка («Гав!»). Хозяйка стоит далеко на улице
//! («Где моя собачка?»). Подъехал — собачка запрыгивает в машину; отвёз —
//! хозяйка радуется. Собачке ничего не грозит: поездов нет, она ждёт
//! полицию. После — вопрос «Где можно играть в мяч?» (у рельсов — нельзя).
//!
//! Это тот же сюжет, что «Потерялся» (`Lost`), только с рельсами,
//! собачкой и хозяйкой.

use super::*;

/// Сколько крупных клеток в рельсах, не больше.
const RUN: i32 = 3;

impl Lost {
    /// Рельсы — во дворе вдоль улицы (2–3 крупные клетки подряд), подальше
    /// от машины; собачка — между рельсами и улицей; хозяйка — на улице
    /// подальше. Подходящего двора нет — `None`.
    pub fn place_dog(w: i32, h: i32, car: IVec2, town: &fire::Town, free: &impl Fn(IVec2) -> bool) -> Option<Self> {
        let l = &town.layout;
        let from_car = grid_dist(w, h, car, free);
        let at = |t: IVec2| if t.x >= 0 && t.y >= 0 && t.x < w && t.y < h { from_car[(t.x + t.y * w) as usize] } else { -1 };
        let yard = |c: IVec2| l.at(c) == Some(town::Ground::Yard);
        // (собачка, рельсы, клетка улицы рядом, расстояние от машины)
        let mut cands: Vec<(Vec2, (Vec2, Vec2), i32)> = Vec::new();
        for i in 0..town::GRID * town::GRID {
            let c = ivec2(i % town::GRID, i / town::GRID);
            for n in Direction::all() {
                let n = n.vector();
                let t = ivec2(n.y.abs(), n.x.abs());
                // Начало ряда: дальше назад ряда нет.
                if !yard(c) || !l.road(c + n) || (yard(c - t) && l.road(c - t + n)) {
                    continue;
                }
                let len = (0..RUN).take_while(|k| yard(c + t * *k) && l.road(c + t * *k + n)).count() as i32;
                if len < 2 {
                    continue;
                }
                let mid = c + t * (len / 2);
                let center = |c: IVec2| (c * town::CELL).as_vec2() + vec2(1.0, 1.0);
                let tv = t.as_vec2();
                let rails = (center(c) - tv * 0.9, center(c + t * (len - 1)) + tv * 0.9);
                let dog = center(mid) + n.as_vec2() * 0.65 + if len % 2 == 0 { -tv } else { Vec2::ZERO };
                let road = (mid + n) * town::CELL;
                let d = at(road);
                if d > 0 {
                    cands.push((dog, rails, d));
                }
            }
        }
        let good: Vec<usize> = (0..cands.len()).filter(|&i| (8..=20).contains(&cands[i].2)).collect();
        let pick = if good.is_empty() { (0..cands.len()).max_by_key(|&i| cands[i].2)? } else { good[rand::gen_range(0, good.len())] };
        let (dog, rails, _) = cands[pick];
        // Хозяйка — подальше от ближайшей к собачке клетки улицы.
        let by_dog = (0..w).flat_map(|x| (0..h).map(move |y| ivec2(x, y))).filter(|t| free(*t)).min_by(|a, b| {
            (a.as_vec2() + 0.5 - dog).length().total_cmp(&(b.as_vec2() + 0.5 - dog).length())
        })?;
        let owner = far_road(w, h, &from_car, by_dog, &l.hide_cells(), free)?;
        Some(Self { kid: dog, mom: owner.as_vec2() + vec2(0.5, 0.5), picked: false, home: false, rails: Some(rails), roof: None })
    }
}

/// Убрать с рельсов деревья и знаки (они там были до рельсов).
pub fn clear_rails(layout: &mut town::Layout, rails: (Vec2, Vec2)) {
    let near = |p: Vec2, r: f32| {
        let (a, b) = rails;
        let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-3)).clamp(0.0, 1.0);
        (a + (b - a) * t - p).length() < r
    };
    layout.trees.retain(|(p, r)| !near(*p, 0.8 + r));
    layout.signs.retain(|(p, _)| !near(*p, 1.2) && !near(*p - vec2(0.0, 0.8), 1.2));
}

/// Рельсы: шпалы поперёк и два рельса.
pub fn draw_rails(rails: (Vec2, Vec2), ts: f32) {
    let (a, b) = (rails.0 * ts, rails.1 * ts);
    let d = (b - a).normalize_or_zero();
    let side = vec2(-d.y, d.x);
    let len = (b - a).length();
    let mut k = ts * 0.25;
    while k < len {
        let p = a + d * k;
        let (q, r) = (p + side * ts * 0.45, p - side * ts * 0.45);
        draw_line(q.x, q.y, r.x, r.y, ts * 0.18, Color::new(0.45, 0.32, 0.2, 1.0));
        k += ts * 0.5;
    }
    for s in [-0.3f32, 0.3] {
        let (q, r) = (a + side * ts * s, b + side * ts * s);
        draw_line(q.x, q.y, r.x, r.y, ts * 0.09, Color::new(0.6, 0.6, 0.65, 1.0));
    }
}

/// Собачка: рыжая, висячие уши, виляет хвостом (`s` — размер).
pub fn draw_dog(c: Vec2, s: f32, t: f32, bark: bool) {
    let fur = Color::new(0.85, 0.6, 0.3, 1.0);
    let dark = Color::new(0.5, 0.3, 0.12, 1.0);
    let white = Color::new(0.98, 0.95, 0.88, 1.0);
    let h = c - vec2(0.0, s * 0.14);
    let wag = (t * 14.0).sin() * 0.6;
    let tb = c + vec2(s * 0.2, s * 0.2);
    let tt = tb + vec2((0.6 + wag).cos(), -(0.6 + wag).sin().abs() - 0.3).normalize() * s * 0.2;
    draw_line(tb.x, tb.y, tt.x, tt.y, s * 0.07, fur);
    draw_ellipse(c.x, c.y + s * 0.2, s * 0.24, s * 0.17, 0.0, fur);
    draw_circle(c.x, c.y + s * 0.18, s * 0.1, white);
    for dx in [-0.16, -0.06, 0.06, 0.16] {
        draw_circle(c.x + dx * s, c.y + s * 0.36, s * 0.05, white);
    }
    for side in [-1.0f32, 1.0] {
        draw_ellipse(h.x + side * s * 0.17, h.y + s * 0.05, s * 0.07, s * 0.14, side * 15.0, dark);
    }
    draw_circle(h.x, h.y, s * 0.17, fur);
    draw_circle(h.x, h.y + s * 0.07, s * 0.09, white);
    for dx in [-0.06, 0.06] {
        draw_circle(h.x + dx * s, h.y - s * 0.04, s * 0.03, WHITE);
        draw_circle(h.x + dx * s, h.y - s * 0.035, s * 0.018, BLACK);
    }
    draw_circle(h.x, h.y + s * 0.03, s * 0.035, BLACK);
    if bark {
        draw_ellipse(h.x, h.y + s * 0.11, s * 0.05, s * 0.04, 0.0, Color::new(0.55, 0.1, 0.15, 1.0));
    } else {
        draw_ellipse(h.x, h.y + s * 0.13, s * 0.025, s * 0.035, 0.0, Color::new(1.0, 0.45, 0.55, 1.0));
    }
}

/// Рельсы, собачка (бегает туда-сюда и лает) и хозяйка.
pub fn draw_dog_scene(l: &Lost, ts: f32, t: f32) {
    if let Some(r) = l.rails {
        draw_rails(r, ts);
    }
    let owner = l.mom * ts;
    let shirt = Color::new(0.45, 0.6, 0.9, 1.0);
    let skin = Color::new(0.98, 0.8, 0.65, 1.0);
    if l.home {
        draw_kid(owner, ts * 2.4, true, 1, 0.0, false, shirt, skin);
        draw_dog(owner + vec2(ts * 1.0, ts * 0.4), ts * 1.6, t, false);
        let hp = owner + vec2(ts * 0.4, -ts * 1.5 - (t * 3.0).sin().abs() * ts * 0.2);
        draw_circle(hp.x - ts * 0.15, hp.y, ts * 0.18, RED);
        draw_circle(hp.x + ts * 0.15, hp.y, ts * 0.18, RED);
        draw_triangle(hp + vec2(-ts * 0.32, ts * 0.05), hp + vec2(ts * 0.32, ts * 0.05), hp + vec2(0.0, ts * 0.4), RED);
        return;
    }
    draw_kid(owner, ts * 2.4, true, 0, (t * 1.5).sin() * 0.08, false, shirt, skin);
    bubble("Где моя собачка?", owner - vec2(0.0, ts * 1.6), ts);
    if !l.picked {
        // Бегает туда-сюда вдоль рельсов (немножко).
        let along = l.rails.map_or(Vec2::ZERO, |(a, b)| (b - a).normalize_or_zero());
        let p = (l.kid + along * (t * 1.3).sin() * 0.5) * ts;
        let bark = (t * 0.8).fract() < 0.35;
        draw_dog(p, ts * 1.6, t, bark);
        if bark {
            bubble("Гав!", p - vec2(0.0, ts * 1.0), ts);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// В двухстах городках: рельсы во дворе (не на улице и не на домах),
    /// собачка рядом с улицей (подъехать можно), хозяйка далеко на улице.
    #[test]
    fn dog_by_rails_placed() {
        let mut placed = 0;
        for _ in 0..200 {
            let town = fire::Town::quiet();
            let solid = town.layout.solid_tiles();
            let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < 26 && t.y < 26 && !solid.contains(&t);
            let Some(l) = Lost::place_dog(26, 26, ivec2(12, 12), &town, &free) else { continue };
            placed += 1;
            let (a, b) = l.rails.unwrap();
            for k in 0..=10 {
                let p = a.lerp(b, k as f32 / 10.0);
                let c = (p / town::CELL as f32).floor().as_ivec2();
                assert_eq!(town.layout.at(c), Some(town::Ground::Yard), "рельсы не во дворе");
            }
            for bl in &town.layout.buildings {
                let r = Rect::new(bl.tile.x as f32, bl.tile.y as f32, bl.size.x as f32, bl.size.y as f32);
                assert!(!r.contains(l.kid), "собачка на доме");
            }
            // До собачки можно доехать: рядом клетка улицы, где помещается машина.
            let fits = |t: IVec2| free(t) && free(t + ivec2(1, 0)) && free(t + ivec2(0, 1)) && free(t + ivec2(1, 1));
            let reach = (0..26).flat_map(|x| (0..26).map(move |y| ivec2(x, y))).filter(|t| fits(*t)).any(|t| (t.as_vec2() + vec2(1.0, 1.0) - l.kid).length() < 1.7);
            assert!(reach, "к собачке не подъехать");
            assert!((l.mom - l.kid).length() >= 5.0);
        }
        assert!(placed >= 180, "рельсы нашлись только в {placed} из 200");
    }
}
