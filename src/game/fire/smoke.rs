//! Пожарный: «Дым в доме». Огня не видно, но из окон дома валит дым, а
//! внутри люди. Подъехать к дому и держать выстрел — пожарный зовёт, люди
//! по одному выходят: в дыму пригнувшись, ползком (как учит вопрос «В
//! комнате дым. Как идти?»), на воздухе — встают и идут к безопасному
//! месту (зелёный флажок). Все вышли — дым рассеивается, конец. Штрафа
//! нет: время вышло — людей выводит подмога.

use super::*;

/// Сколько человек в доме.
pub const PEOPLE: u32 = 3;
/// Держать выстрел у дома столько секунд — выходит следующий.
pub const CALL: f32 = 1.2;
/// Человек идёт от двери до флажка столько секунд (первую половину —
/// ползком).
pub const WALK: f32 = 3.5;

pub struct Smoke {
    /// Какой дом (номер в `houses`).
    pub house: usize,
    /// Сколько ещё внутри.
    pub inside: u32,
    /// Вышедшие: сколько уже идут.
    pub out: Vec<f32>,
    /// Сколько уже держат выстрел (зовут).
    pub call: f32,
    /// Безопасное место (центр клетки, клетки).
    pub safe: Vec2,
}

impl Smoke {
    /// Все вышли и дошли до флажка.
    pub fn all_safe(&self) -> bool {
        self.inside == 0 && self.out.iter().all(|t| *t >= WALK)
    }
}

/// Дом с дымом: жилой, побольше, подальше от начала; безопасное место —
/// ближайший двор или сквер в паре клеток от дома (или улица).
pub fn place_smoke(l: &town::Layout, houses: &[House]) -> Option<Smoke> {
    let start = (town::START * town::CELL).as_vec2();
    let homes: Vec<usize> = (0..houses.len()).filter(|&i| houses[i].lot() == Lot::Home && (houses[i].rect(1.0).center() - start).length() > 6.0).collect();
    let homes = if homes.is_empty() { (0..houses.len()).filter(|&i| houses[i].lot() == Lot::Home).collect() } else { homes };
    let house = *homes.get(rand::gen_range(0, homes.len().max(1)))?;
    let hc = houses[house].rect(1.0).center();
    let center = |c: IVec2| (c * town::CELL).as_vec2() + vec2(1.0, 1.0);
    let cells: Vec<IVec2> = (0..town::GRID * town::GRID).map(|i| ivec2(i % town::GRID, i / town::GRID)).collect();
    let by = |p: &Vec2| (*p - hc).length();
    let green: Vec<Vec2> = cells.iter().copied().filter(|c| matches!(l.at(*c), Some(town::Ground::Park) | Some(town::Ground::Yard))).map(center).filter(|p| (3.0..8.0).contains(&by(p))).collect();
    let road: Vec<Vec2> = cells.iter().copied().filter(|c| l.road(*c)).map(center).filter(|p| by(p) >= 3.0).collect();
    let pool = if green.is_empty() { road } else { green };
    let safe = pool.into_iter().min_by(|a, b| by(a).total_cmp(&by(b)))?;
    Some(Smoke { house, inside: PEOPLE, out: Vec::new(), call: 0.0, safe })
}

/// Где дверь дома (пиксели): середина нижней стены.
pub fn door_of(r: Rect) -> Vec2 {
    vec2(r.x + r.w / 2.0, r.y + r.h)
}

impl Town {
    /// Дым: у дома держат выстрел — люди выходят по одному; вышедшие идут
    /// к флажку. Вернуть: (сейчас зовут — струи нет, кто-то вышел).
    pub fn smoke_step(&mut self, car: Vec2, held: bool, dt: f32, ts: f32) -> (bool, bool) {
        let Some(s) = self.smoke.as_mut() else { return (false, false) };
        for t in s.out.iter_mut() {
            *t += dt;
        }
        let r = self.houses[s.house].rect(ts);
        let near = near_rect(r, car, LADDER_REACH * ts);
        if !near || !held || s.inside == 0 {
            s.call = 0.0;
            return (false, false);
        }
        s.call += dt;
        if s.call >= CALL {
            s.call = 0.0;
            s.inside -= 1;
            s.out.push(0.0);
            return (true, true);
        }
        (true, false)
    }

    /// Подмога / родитель: все сразу у флажка.
    pub fn smoke_now(&mut self) {
        if let Some(s) = self.smoke.as_mut() {
            for _ in 0..s.inside {
                s.out.push(WALK);
            }
            s.inside = 0;
            for t in s.out.iter_mut() {
                *t = t.max(WALK);
            }
        }
    }
}

/// Дым из окон (чем больше людей внутри, тем гуще), флажок безопасного
/// места, люди: ползком в дыму, потом идут к флажку.
pub fn draw_smoke(town: &Town, ts: f32, t: f32) {
    let Some(s) = &town.smoke else { return };
    let r = town.houses[s.house].rect(ts);
    let door = door_of(r);
    let safe = s.safe * ts;
    // Флажок.
    draw_circle(safe.x, safe.y, ts * 1.6, Color::new(0.4, 1.0, 0.4, 0.22));
    draw_line(safe.x + ts * 0.9, safe.y + ts * 0.8, safe.x + ts * 0.9, safe.y - ts * 1.2, ts * 0.1, Color::new(0.3, 0.25, 0.2, 1.0));
    draw_triangle(vec2(safe.x + ts * 0.95, safe.y - ts * 1.2), vec2(safe.x + ts * 0.95, safe.y - ts * 0.5), vec2(safe.x + ts * 1.8, safe.y - ts * 0.85), Color::new(0.2, 0.8, 0.3, 1.0));
    // Дым: клубы из окон, поднимаются и тают.
    let thick = if s.all_safe() { 0.0 } else { 0.35 + 0.65 * s.inside as f32 / PEOPLE as f32 };
    if thick > 0.0 {
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.3, 0.3, 0.32, 0.45 * thick));
        for k in 0..16 {
            let u = (t * 0.35 + k as f32 / 16.0) % 1.0;
            let x = r.x + r.w * ((k as f32 * 0.37) % 1.0) + (t + k as f32).sin() * ts * 0.3;
            let y = r.y + r.h * 0.6 - u * ts * 4.0;
            draw_circle(x, y, ts * (0.8 + u * 1.4), Color::new(0.35, 0.35, 0.38, 0.75 * thick * (1.0 - u)));
        }
    }
    // Люди.
    let skin = Color::new(0.98, 0.8, 0.65, 1.0);
    let shirts = [Color::new(0.3, 0.6, 0.95, 1.0), Color::new(0.95, 0.45, 0.5, 1.0), Color::new(0.4, 0.8, 0.45, 1.0)];
    for (k, w) in s.out.iter().enumerate() {
        let u = (w / WALK).min(1.0);
        let p = door.lerp(safe + vec2(-ts * 0.8 + k as f32 * ts * 0.8, ts * 0.3), u);
        let crawling = u < 0.5;
        let ang = if crawling { std::f32::consts::FRAC_PI_2 * 0.9 } else { 0.0 };
        let size = if crawling { ts * 1.9 } else { ts * 2.3 };
        draw_kid(p, size, k % 2 == 1, if u >= 1.0 { 1 } else { 0 }, ang, false, shirts[k % 3], skin);
    }
}
