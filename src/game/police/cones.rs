//! «Беда»: полицейский перекрывает улицу конусами. На улице у места
//! беды мигают три кружка — подъехал к кружку, там встаёт конус. Все
//! три — «Улица перекрыта!».

use super::*;

/// Сколько конусов.
const CONES: usize = 3;
/// Машина ставит конус ближе стольких клеток.
const NEAR: f32 = 1.5;

pub struct Cones {
    /// Места (центр, клетки) и поставлен ли конус (сколько назад).
    pub spots: Vec<(Vec2, Option<f32>)>,
}

/// Что случилось за кадр.
#[derive(PartialEq, Eq, Debug)]
pub enum ConeEvent {
    Nothing,
    Placed,
    Done,
}

impl Cones {
    /// Три места на улицах поближе к `near` (клетки): не в скверах, не
    /// у самой машины (`car` — клетка), не рядом друг с другом.
    pub fn place(w: i32, h: i32, car: IVec2, near: Vec2, town: &fire::Town, free: &impl Fn(IVec2) -> bool) -> Option<Self> {
        let hides = town.layout.hide_cells();
        let dist = grid_dist(w, h, car, free);
        let mut cells: Vec<IVec2> = (0..w).flat_map(|x| (0..h).map(move |y| ivec2(x, y)))
            .filter(|t| free(*t) && !hides.contains(t) && dist[(t.x + t.y * w) as usize] >= 4)
            .collect();
        cells.sort_by(|a, b| (a.as_vec2() + 0.5 - near).length().total_cmp(&(b.as_vec2() + 0.5 - near).length()));
        let mut spots: Vec<(Vec2, Option<f32>)> = Vec::new();
        for c in cells {
            let p = c.as_vec2() + vec2(0.5, 0.5);
            if spots.iter().all(|(q, _)| (*q - p).length() >= 3.5) {
                spots.push((p, None));
                if spots.len() == CONES {
                    break;
                }
            }
        }
        (spots.len() == CONES).then_some(Self { spots })
    }

    /// Шаг: `car` — центр машины (клетки).
    pub fn step(&mut self, car: Vec2, dt: f32) -> ConeEvent {
        let mut ev = ConeEvent::Nothing;
        for (p, put) in self.spots.iter_mut() {
            match put {
                Some(t) => *t += dt,
                None if (*p - car).length() < NEAR => {
                    *put = Some(0.0);
                    ev = ConeEvent::Placed;
                }
                None => {}
            }
        }
        if ev == ConeEvent::Placed && self.done() {
            ConeEvent::Done
        } else {
            ev
        }
    }

    pub fn done(&self) -> bool {
        self.spots.iter().all(|(_, p)| p.is_some())
    }

    /// Сколько поставлено.
    pub fn placed(&self) -> usize {
        self.spots.iter().filter(|(_, p)| p.is_some()).count()
    }

    /// Ближайшее свободное место (пиксели) — для стрелки.
    pub fn next_spot(&self, cc: Vec2, ts: f32) -> Option<Vec2> {
        self.spots.iter().filter(|(_, p)| p.is_none()).map(|(p, _)| *p * ts).min_by(|a, b| (*a - cc).length().total_cmp(&(*b - cc).length()))
    }
}

/// Дорожный конус: оранжевый треугольник с белыми полосками.
pub fn draw_cone(c: Vec2, s: f32) {
    let orange = Color::new(1.0, 0.5, 0.1, 1.0);
    draw_rectangle(c.x - s * 0.4, c.y + s * 0.3, s * 0.8, s * 0.14, Color::new(0.25, 0.25, 0.25, 1.0));
    draw_triangle(c + vec2(-s * 0.3, s * 0.32), c + vec2(s * 0.3, s * 0.32), c + vec2(0.0, -s * 0.45), orange);
    for (y, half) in [(-0.05f32, 0.14f32), (0.15, 0.22)] {
        draw_rectangle(c.x - s * half, c.y + s * y, s * half * 2.0, s * 0.08, WHITE);
    }
}

/// Места для конусов (мигают) и поставленные конусы.
pub fn draw_cones(c: &Cones, ts: f32, t: f32) {
    for (p, put) in &c.spots {
        let q = *p * ts;
        match put {
            None => {
                let k = 0.5 + 0.5 * (t * 5.0).sin();
                draw_circle_lines(q.x, q.y, ts * (0.7 + 0.15 * k), ts * 0.12, Color::new(1.0, 0.55, 0.1, 0.6 + 0.4 * k));
            }
            Some(a) => {
                let pop = 1.0 + 0.4 * (1.0 - (a / 0.3).min(1.0));
                draw_cone(q, ts * 1.3 * pop);
            }
        }
    }
}

/// Подсказка сверху.
pub fn cones_hint(c: &Cones, field: Vec2, ts: f32) {
    hint(&format!("Перекрой улицу: поставь конусы ({} из {})", c.placed(), c.spots.len()), field, ts);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Три места на улицах, не рядом; подъехал к каждому — конус, все —
    /// «готово».
    #[test]
    fn cones_placed_one_by_one() {
        for _ in 0..50 {
            let town = fire::Town::quiet();
            let solid = town.layout.solid_tiles();
            let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < 26 && t.y < 26 && !solid.contains(&t);
            let c = Cones::place(26, 26, ivec2(12, 12), vec2(5.0, 5.0), &town, &free);
            let mut c = c.expect("места для конусов");
            let spots: Vec<Vec2> = c.spots.iter().map(|s| s.0).collect();
            for p in &spots {
                assert!(free(p.floor().as_ivec2()));
            }
            assert_eq!(c.step(vec2(-30.0, -30.0), 0.1), ConeEvent::Nothing);
            assert_eq!(c.step(spots[0], 0.1), ConeEvent::Placed);
            assert_eq!(c.step(spots[0], 0.1), ConeEvent::Nothing);
            assert_eq!(c.step(spots[1], 0.1), ConeEvent::Placed);
            assert_eq!(c.step(spots[2], 0.1), ConeEvent::Done);
            assert!(c.done());
        }
    }
}
