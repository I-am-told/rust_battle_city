//! Полиция: «Угнали машину». Хозяин стоит у дороги («Угнали мою
//! машину!»), красная машина угонщика ездит по улицам (в скверы не
//! заезжает и не прячется). Полиция далеко — катается по городку, близко —
//! удирает. Догнал (коснулся или сеткой) — угонщик пойман, хозяин
//! радуется: «Спасибо!». После — вопрос «Кто поможет, если что-то украли?».

use super::*;

/// Во сколько раз машина угонщика быстрее воришки.
pub const CAR_SPEED: f32 = 1.1;
/// Сколько показывать «Угнали машину!» в начале.
pub const ALARM: f32 = 4.0;

/// Клетка улицы (не сквер) на расстоянии `lo..=hi` по дорогам от `car`;
/// нет такой — самая дальняя.
pub fn pick_road(w: i32, h: i32, car: IVec2, town: &fire::Town, free: &impl Fn(IVec2) -> bool, lo: i32, hi: i32) -> Option<IVec2> {
    let hides = town.layout.hide_cells();
    let dist = grid_dist(w, h, car, free);
    let cells: Vec<(IVec2, i32)> = (0..w).flat_map(|x| (0..h).map(move |y| ivec2(x, y)))
        .filter(|t| free(*t) && !hides.contains(t))
        .map(|t| (t, dist[(t.x + t.y * w) as usize]))
        .filter(|(_, d)| *d > 0)
        .collect();
    let good: Vec<IVec2> = cells.iter().filter(|(_, d)| (lo..=hi).contains(d)).map(|(t, _)| *t).collect();
    if good.is_empty() {
        cells.iter().max_by_key(|(_, d)| *d).map(|(t, _)| *t)
    } else {
        Some(good[rand::gen_range(0, good.len())])
    }
}

impl Chase {
    /// Куда ехать угонщику `k`: только по улицам; полиция далеко —
    /// катается (прямо, на перекрёстке — куда-нибудь, но не назад),
    /// близко — подальше от полиции. Нарушитель скорости — всегда
    /// катается.
    pub fn stolen_want(&self, k: usize, w: i32, h: i32, car: IVec2, free: &impl Fn(IVec2) -> bool) -> Option<Direction> {
        let hides = self.town.layout.hide_cells();
        let road = |t: IVec2| free(t) && !hides.contains(&t);
        let m = &self.thieves[k].m;
        let at = m.to;
        let dist = grid_dist(w, h, car, free);
        let at_d = dist[(at.x + at.y * w) as usize];
        let car_d = if at_d < 0 { 99 } else { at_d };
        let dirs: Vec<Direction> = Direction::all().into_iter().filter(|d| road(at + d.vector())).collect();
        if dirs.is_empty() {
            return None;
        }
        if car_d > HIDE_FAR || self.crime == Crime::Speeder {
            let ahead: Vec<Direction> = dirs.iter().copied().filter(|d| *d != m.dir.opposite()).collect();
            if ahead.contains(&m.dir) && rand::gen_range(0, 4) != 0 {
                return Some(m.dir);
            }
            let pool = if ahead.is_empty() { &dirs } else { &ahead };
            return Some(pool[rand::gen_range(0, pool.len())]);
        }
        let score = |d: Direction| {
            let nb = at + d.vector();
            let v = dist[(nb.x + nb.y * w) as usize];
            if d == m.dir.opposite() && m.moving() { v - 2 } else { v }
        };
        let top = dirs.iter().map(|d| score(*d)).max()?;
        let opts: Vec<Direction> = dirs.into_iter().filter(|d| score(*d) == top).collect();
        if opts.contains(&m.dir) {
            return Some(m.dir);
        }
        Some(opts[rand::gen_range(0, opts.len())])
    }
}

/// Красная машина угонщика сверху (носом по `dir`); поймали — стоит, а
/// рядом угонщик под сеткой.
pub fn draw_stolen_car(c: Vec2, dir: Direction, ts: f32, t: f32, caught: bool) {
    draw_car_top(c, dir, ts, Color::new(0.85, 0.2, 0.2, 1.0), 1.0);
    if caught {
        draw_thief(c + vec2(ts * 1.3, -ts * 0.2), ts * 2.2, t, true);
    }
}

/// Машина сверху (носом по `dir`) цвета `body`, прозрачность `a`.
pub fn draw_car_top(c: Vec2, dir: Direction, ts: f32, body: Color, a: f32) {
    let angle = match dir {
        Direction::Up => 0.0,
        Direction::Right => std::f32::consts::FRAC_PI_2,
        Direction::Down => std::f32::consts::PI,
        Direction::Left => -std::f32::consts::FRAC_PI_2,
    };
    let len = ts * 2.0;
    let (sn, cs) = angle.sin_cos();
    let p = |x: f32, y: f32| c + vec2(x * cs - y * sn, x * sn + y * cs) * len;
    let quad = |a: (f32, f32), b: (f32, f32), col: Color| {
        draw_triangle(p(a.0, a.1), p(b.0, a.1), p(b.0, b.1), col);
        draw_triangle(p(a.0, a.1), p(a.0, b.1), p(b.0, b.1), col);
    };
    let al = |c: Color| Color::new(c.r, c.g, c.b, c.a * a);
    for (x, y) in [(-0.25, -0.28), (0.25, -0.28), (-0.25, 0.28), (0.25, 0.28)] {
        quad((x - 0.05, y - 0.08), (x + 0.05, y + 0.08), al(Color::new(0.15, 0.15, 0.15, 1.0)));
    }
    quad((-0.23, -0.46), (0.23, 0.46), al(body));
    quad((-0.19, -0.38), (0.19, -0.2), al(Color::new(0.5, 0.8, 1.0, 1.0)));
    quad((-0.19, 0.22), (0.19, 0.34), al(Color::new(0.5, 0.8, 1.0, 1.0)));
    quad((-0.17, -0.15), (0.17, 0.15), al(Color::new(body.r * 0.82, body.g * 0.82, body.b * 0.82, 1.0)));
}

/// Хозяин машины у дороги: ждёт («Угнали мою машину!») или радуется.
pub fn draw_owner(p: Vec2, ts: f32, happy: bool, t: f32) {
    draw_kid(p, ts * 2.4, false, if happy { 1 } else { -1 }, 0.0, false, Color::new(0.3, 0.6, 0.4, 1.0), Color::new(0.98, 0.8, 0.65, 1.0));
    let text = if happy { "Спасибо!" } else { "Угнали мою машину!" };
    let fs = ts * 0.6;
    let d = measure_text_nice(text, None, fs as u16, 1.0);
    let fw = (town::GRID * town::CELL) as f32 * ts;
    let x = (p.x - d.width / 2.0).clamp(ts * 0.2, fw - d.width - ts * 0.2);
    let y = (p.y - ts * 1.6).max(d.height + ts * 0.3);
    draw_rectangle(x - ts * 0.2, y - d.offset_y - ts * 0.12, d.width + ts * 0.4, d.height + ts * 0.3, Color::new(1.0, 1.0, 1.0, 0.92));
    draw_text_nice(text, x, y, fs, Color::new(0.2, 0.25, 0.35, 1.0));
    if happy {
        let hp = p + vec2(ts * 0.8, -ts * 1.0 - (t * 3.0).sin().abs() * ts * 0.2);
        draw_circle(hp.x - ts * 0.15, hp.y, ts * 0.18, RED);
        draw_circle(hp.x + ts * 0.15, hp.y, ts * 0.18, RED);
        draw_triangle(hp + vec2(-ts * 0.32, ts * 0.05), hp + vec2(ts * 0.32, ts * 0.05), hp + vec2(0.0, ts * 0.4), RED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Угонщик в сорока городках: стоит на улице, ездит только по улицам
    /// (в скверы не заезжает), полиция близко — удаляется от неё.
    #[test]
    fn stolen_car_drives_on_roads() {
        for _ in 0..40 {
            let town = fire::Town::quiet();
            let solid = town.layout.solid_tiles();
            let hides = town.layout.hide_cells();
            let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < 26 && t.y < 26 && !solid.contains(&t);
            let road = |t: IVec2| free(t) && !hides.contains(&t);
            let car = ivec2(12, 12);
            let mut ch = Chase::new(26, 26, car, 25.0, town, &free, Crime::StolenCar);
            assert_eq!(ch.crime, Crime::StolenCar);
            assert_eq!(ch.thieves.len(), 1);
            assert!(ch.owner.is_some());
            for _ in 0..400 {
                let want = ch.stolen_want(0, 26, 26, car, &free);
                ch.thieves[0].m.step(want, 4.0, 0.05, false, &road);
                assert!(road(ch.thieves[0].m.to) && road(ch.thieves[0].m.from));
            }
        }
    }

    /// Машина полиции (4 клетки/с) едет к угонщику по дорогам; угонщик
    /// (2.8 × 1.1) катается и удирает. Почти всегда догоняет за время.
    #[test]
    fn stolen_car_is_catchable() {
        let (w, h) = (26, 26);
        let runs = 30;
        let mut caught = 0;
        for _ in 0..runs {
            let town = fire::Town::quiet();
            let solid = town.layout.solid_tiles();
            let hides = town.layout.hide_cells();
            let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && !solid.contains(&t);
            let road = |t: IVec2| free(t) && !hides.contains(&t);
            let fits = |t: IVec2| free(t) && free(t + ivec2(1, 0)) && free(t + ivec2(0, 1)) && free(t + ivec2(1, 1));
            let mut car = ivec2(12, 12);
            let mut ch = Chase::new(w, h, car + ivec2(1, 1), 25.0, town, &free, Crime::StolenCar);
            let dt = 1.0 / 30.0;
            let mut car_u = 0.0;
            while ch.left > 0.0 && ch.thieves[0].caught.is_none() {
                let cc = car.as_vec2() + vec2(1.0, 1.0);
                let want = ch.stolen_want(0, w, h, car + ivec2(1, 1), &free);
                ch.thieves[0].m.step(want, 2.8 * CAR_SPEED, dt, false, &road);
                if (ch.thieves[0].m.pos(1.0) - cc).length() < 1.5 {
                    ch.thieves[0].caught = Some(0.0);
                }
                car_u += 4.0 * dt;
                while car_u >= 1.0 {
                    car_u -= 1.0;
                    let goal = ch.thieves[0].m.to;
                    let d = multi_dist(w, h, &[goal - ivec2(1, 1), goal - ivec2(0, 1), goal - ivec2(1, 0), goal], &fits);
                    let here = d[(car.x + car.y * w) as usize];
                    if let Some(nb) = Direction::all().iter().map(|dir| car + dir.vector()).filter(|nb| fits(*nb)).min_by_key(|nb| {
                        let v = d[(nb.x + nb.y * w) as usize];
                        if v < 0 { i32::MAX } else { v }
                    }) {
                        if here < 0 || d[(nb.x + nb.y * w) as usize] < here {
                            car = nb;
                        }
                    }
                }
                ch.left -= dt;
            }
            if ch.thieves[0].caught.is_some() {
                caught += 1;
            }
        }
        eprintln!("угонщика поймали {caught} из {runs}");
        assert!(caught >= runs * 8 / 10, "поймали {caught} из {runs}");
    }
}
