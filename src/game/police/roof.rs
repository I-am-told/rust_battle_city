//! «Беда»: наводнение у полицейского. Мама с малышом ждут на крыше
//! своего дома («Помогите!») — вода вокруг. Подъехал к дому — они
//! спускаются и садятся в машину; отвёз к пункту помощи у полиции
//! (палатка с флажком «Здесь безопасно») — все рады. Это тот же сюжет,
//! что «Потерялся» (`Lost`), только забираем с крыши и везём в
//! безопасное место.

use super::*;

impl Lost {
    /// Дом семьи — жилой, подальше от машины, у улицы (забираем с
    /// ближайшей к дому клетки улицы); безопасное место — у полиции (нет
    /// полиции — улица подальше). Нет подходящего дома — `None`.
    pub fn place_roof(w: i32, h: i32, car: IVec2, town: &fire::Town, free: &impl Fn(IVec2) -> bool) -> Option<Self> {
        let from_car = grid_dist(w, h, car, free);
        let at = |t: IVec2| if t.x >= 0 && t.y >= 0 && t.x < w && t.y < h { from_car[(t.x + t.y * w) as usize] } else { -1 };
        let bs = &town.layout.buildings;
        let center = |i: usize| bs[i].tile.as_vec2() + bs[i].size.as_vec2() / 2.0;
        // Клетка улицы вплотную к дому (ближайшая к его середине).
        let door = |i: usize| {
            let b = &bs[i];
            let mut best: Option<IVec2> = None;
            for x in b.tile.x - 1..=b.tile.x + b.size.x {
                for y in b.tile.y - 1..=b.tile.y + b.size.y {
                    let c = ivec2(x, y);
                    if free(c) && at(c) > 0 && best.is_none_or(|o| (c.as_vec2() - center(i)).length() < (o.as_vec2() - center(i)).length()) {
                        best = Some(c);
                    }
                }
            }
            best
        };
        let homes: Vec<(usize, IVec2)> = (0..bs.len()).filter(|&i| bs[i].lot == Lot::Home).filter_map(|i| door(i).map(|d| (i, d))).collect();
        // (не в верхних рядах — там подсказка закрыла бы семью)
        let good: Vec<&(usize, IVec2)> = homes.iter().filter(|(i, d)| (8..=20).contains(&at(*d)) && center(*i).y >= 5.0).collect();
        let &(house, pick) = if good.is_empty() { homes.iter().max_by_key(|(_, d)| at(*d))? } else { good[rand::gen_range(0, good.len())] };
        // Безопасное место — у полиции (если она не рядом с домом).
        let police = (0..bs.len()).find(|&i| bs[i].lot == Lot::Police).and_then(door).filter(|d| (*d - pick).as_vec2().length() >= 8.0);
        let safe = match police {
            Some(p) => p,
            None => far_road(w, h, &from_car, pick, &town.layout.hide_cells(), free)?,
        };
        Some(Self {
            kid: pick.as_vec2() + vec2(0.5, 0.5),
            mom: safe.as_vec2() + vec2(0.5, 0.5),
            picked: false,
            home: false,
            rails: None,
            roof: Some(center(house)),
        })
    }
}

const SKIN: Color = Color::new(0.98, 0.8, 0.65, 1.0);
const MOM: Color = Color::new(0.85, 0.35, 0.55, 1.0);
const KID: Color = Color::new(0.95, 0.6, 0.2, 1.0);

/// Палатка пункта помощи с флажком.
fn draw_tent(p: Vec2, ts: f32, t: f32) {
    let c = p + vec2(-ts * 1.3, -ts * 0.2);
    draw_triangle(c + vec2(-ts * 0.9, ts * 0.6), c + vec2(ts * 0.9, ts * 0.6), c + vec2(0.0, -ts * 0.8), Color::new(0.3, 0.6, 0.85, 1.0));
    draw_triangle(c + vec2(-ts * 0.25, ts * 0.6), c + vec2(ts * 0.25, ts * 0.6), c + vec2(0.0, -ts * 0.1), Color::new(0.15, 0.3, 0.5, 1.0));
    let pole = c + vec2(0.0, -ts * 0.8);
    draw_line(pole.x, pole.y, pole.x, pole.y - ts * 0.8, ts * 0.06, Color::new(0.5, 0.5, 0.5, 1.0));
    let wave = (t * 4.0).sin() * ts * 0.06;
    draw_triangle(pole + vec2(0.0, -ts * 0.8), pole + vec2(ts * 0.6, -ts * 0.65 + wave), pole + vec2(0.0, -ts * 0.5), Color::new(0.3, 0.8, 0.35, 1.0));
}

/// Семья на крыше (машет), в пути — никого, у палатки — рады.
pub fn draw_roof_scene(l: &Lost, ts: f32, t: f32) {
    let safe = l.mom * ts;
    draw_tent(safe, ts, t);
    if l.home {
        draw_kid(safe + vec2(ts * 0.2, 0.0), ts * 2.2, true, 1, 0.0, false, MOM, SKIN);
        draw_kid(safe + vec2(ts * 1.1, ts * 0.35), ts * 1.5, false, 1, 0.0, false, KID, SKIN);
        let hp = safe + vec2(ts * 0.6, -ts * 1.5 - (t * 3.0).sin().abs() * ts * 0.2);
        draw_circle(hp.x - ts * 0.15, hp.y, ts * 0.18, RED);
        draw_circle(hp.x + ts * 0.15, hp.y, ts * 0.18, RED);
        draw_triangle(hp + vec2(-ts * 0.32, ts * 0.05), hp + vec2(ts * 0.32, ts * 0.05), hp + vec2(0.0, ts * 0.4), RED);
        return;
    }
    bubble("Здесь безопасно", safe - vec2(ts * 1.3, ts * 2.2), ts);
    if !l.picked {
        if let Some(r) = l.roof {
            let p = r * ts;
            let wave = (t * 5.0).sin() * 0.25;
            draw_kid(p + vec2(-ts * 0.4, 0.0), ts * 2.0, true, 0, wave, false, MOM, SKIN);
            draw_kid(p + vec2(ts * 0.5, ts * 0.3), ts * 1.4, false, 0, -wave, false, KID, SKIN);
            if (t * 0.8).fract() < 0.6 {
                bubble("Помогите!", p - vec2(0.0, ts * 1.6), ts);
            }
        }
    }
}

/// Мама с малышом в машине — две головы в окне.
pub fn draw_family_in_car(car: Vec2, ts: f32) {
    for (dx, r) in [(-0.2f32, 0.3f32), (0.22, 0.22)] {
        let c = car + vec2(dx * ts, -ts * 0.1);
        draw_circle(c.x, c.y, r * ts, SKIN);
        draw_circle(c.x - r * ts * 0.35, c.y - r * ts * 0.15, ts * 0.035, BLACK);
        draw_circle(c.x + r * ts * 0.35, c.y - r * ts * 0.15, ts * 0.035, BLACK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// В сотне городков: забираем у жилого дома с улицы, безопасное место
    /// — на улице и не у самого дома; сначала забрать, потом отвезти.
    #[test]
    fn roof_family_placed() {
        let mut placed = 0;
        for _ in 0..100 {
            let town = fire::Town::quiet();
            let solid = town.layout.solid_tiles();
            let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < 26 && t.y < 26 && !solid.contains(&t);
            let Some(mut l) = Lost::place_roof(26, 26, ivec2(12, 12), &town, &free) else { continue };
            placed += 1;
            assert!(free((l.kid - vec2(0.5, 0.5)).as_ivec2()));
            assert!(free((l.mom - vec2(0.5, 0.5)).as_ivec2()));
            let roof = l.roof.unwrap();
            assert!((l.kid - roof).length() < 4.0, "забираем не у дома");
            assert!((l.mom - l.kid).length() >= 4.0);
            assert_eq!(l.step(l.mom), LostEvent::Nothing);
            assert_eq!(l.step(l.kid), LostEvent::Picked);
            assert_eq!(l.step(l.mom), LostEvent::Home);
        }
        assert!(placed >= 95, "дом нашёлся только в {placed} из 100");
    }
}
