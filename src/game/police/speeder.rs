//! Полиция: «Нарушитель скорости». Жёлтая машина носится по улицам
//! (быстрее воришки, но медленнее полиции), за ней полоски ветра, над
//! ней мигает знак «60» — едет слишком быстро. От полиции не удирает —
//! просто гоняет; надо догнать (коснуться или сеткой). Остановил —
//! водитель выходит с квитанцией-штрафом: «Больше не буду!». После —
//! вопрос «Где переходить дорогу?» (машины бывают быстрыми — переходим
//! по зебре).
//!
//! Ездит так же, как угонщик (`stolen_want`), только всегда «катается».

use super::*;

/// Во сколько раз нарушитель быстрее воришки.
pub const SPEEDER_SPEED: f32 = 1.25;

/// Машина-нарушитель: жёлтая, сзади полоски ветра, над ней знак «60».
/// Остановили — рядом водитель с квитанцией.
pub fn draw_speeder(c: Vec2, dir: Direction, ts: f32, t: f32, caught: bool) {
    let v = dir.vector().as_vec2();
    if !caught {
        // Полоски ветра позади.
        let side = vec2(-v.y, v.x);
        for k in -1..=1 {
            let len = ts * (0.8 + 0.4 * ((t * 9.0 + k as f32).sin() * 0.5 + 0.5));
            let a = c - v * ts * 1.1 + side * k as f32 * ts * 0.28;
            let b = a - v * len;
            draw_line(a.x, a.y, b.x, b.y, ts * 0.07, Color::new(1.0, 1.0, 1.0, 0.75));
        }
    }
    draw_car_top(c, dir, ts, Color::new(0.95, 0.8, 0.15, 1.0), 1.0);
    if caught {
        let d = c + vec2(ts * 1.4, -ts * 0.1);
        draw_kid(d, ts * 2.2, false, -1, 0.0, false, Color::new(0.4, 0.4, 0.75, 1.0), Color::new(0.98, 0.8, 0.65, 1.0));
        // Квитанция в руке.
        let p = d + vec2(ts * 0.45, ts * 0.0);
        draw_rectangle(p.x - ts * 0.2, p.y - ts * 0.28, ts * 0.4, ts * 0.52, WHITE);
        for k in 0..3 {
            let y = p.y - ts * 0.16 + k as f32 * ts * 0.14;
            draw_line(p.x - ts * 0.13, y, p.x + ts * 0.13, y, ts * 0.04, Color::new(0.5, 0.5, 0.55, 1.0));
        }
        draw_circle(p.x + ts * 0.1, p.y + ts * 0.16, ts * 0.06, RED);
        say("Больше не буду!", d - vec2(0.0, ts * 1.5), ts);
    } else if (t * 3.0).fract() < 0.7 {
        // Знак «60» над машиной (ограничение скорости).
        let s = c - vec2(0.0, ts * 1.4);
        draw_circle(s.x, s.y, ts * 0.5, RED);
        draw_circle(s.x, s.y, ts * 0.38, WHITE);
        let fs = ts * 0.5;
        let d = measure_text_nice("60", None, fs as u16, 1.0);
        draw_text_nice("60", s.x - d.width / 2.0, s.y + d.height / 2.0 - d.offset_y * 0.1, fs, BLACK);
    }
}

/// Облачко со словами над `p` (в пределах поля).
fn say(text: &str, p: Vec2, ts: f32) {
    let fs = ts * 0.6;
    let d = measure_text_nice(text, None, fs as u16, 1.0);
    let fw = (town::GRID * town::CELL) as f32 * ts;
    let x = (p.x - d.width / 2.0).clamp(ts * 0.2, fw - d.width - ts * 0.2);
    let y = p.y.max(d.height + ts * 0.3);
    draw_rectangle(x - ts * 0.2, y - d.offset_y - ts * 0.12, d.width + ts * 0.4, d.height + ts * 0.3, Color::new(1.0, 1.0, 1.0, 0.92));
    draw_text_nice(text, x, y, fs, Color::new(0.2, 0.25, 0.35, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Нарушитель не удирает, а катается по улицам (не в скверах), и
    /// машина полиции (4 клетки/с) почти всегда его догоняет.
    #[test]
    fn speeder_cruises_and_is_catchable() {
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
            let mut ch = Chase::new(w, h, car + ivec2(1, 1), 25.0, town, &free, Crime::Speeder);
            assert_eq!(ch.crime, Crime::Speeder);
            assert_eq!(ch.thieves.len(), 1);
            let dt = 1.0 / 30.0;
            let mut car_u = 0.0;
            while ch.left > 0.0 && ch.thieves[0].caught.is_none() {
                let cc = car.as_vec2() + vec2(1.0, 1.0);
                let want = ch.stolen_want(0, w, h, car + ivec2(1, 1), &free);
                ch.thieves[0].m.step(want, 2.8 * SPEEDER_SPEED, dt, false, &road);
                assert!(road(ch.thieves[0].m.to));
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
        eprintln!("нарушителя догнали {caught} из {runs}");
        assert!(caught >= runs * 8 / 10, "догнали {caught} из {runs}");
    }
}
