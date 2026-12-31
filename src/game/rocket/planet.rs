//! Ракета: планета — поверхность, монетки, пришельцы, ураганы, бонус
//! с планеты (вынесено из rocket.rs без изменений).

use super::*;

impl Game {
    /// Новая планета: вид, кратеры/ураганы, узор, бонусы.
    pub(super) fn new_planet(&self, trip: &mut Trip, field: Vec2) -> Planet {
        let ts = self.tile_size;
        // Миры и планеты — по кругу, без повторов подряд.
        let (kind, place) = super::super::session::with(|s| {
            (PlanetKind::ALL[s.planets.take()], [Place::Space, Place::Sky, Place::Sea, Place::Underground][s.places.take()])
        });
        let c = field / 2.0;
        // Сатурн поменьше — вокруг кольца.
        let r = if kind == PlanetKind::Saturn { field.x * 0.36 } else { field.x * 0.48 };
        let mut craters: Vec<(Vec2, f32)> = Vec::new();
        let mut storms: Vec<Storm> = Vec::new();
        if place != Place::Space {
            // Небо и море: ни кратеров, ни ураганов.
        } else if kind.gas() {
            for _ in 0..4 {
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                let d = rand::gen_range(0.35, 0.75) * r;
                let va = rand::gen_range(0.0, std::f32::consts::TAU);
                storms.push(Storm {
                    pos: c + vec2(a.cos(), a.sin()) * d,
                    vel: vec2(va.cos(), va.sin()) * ts * rand::gen_range(1.2, 2.2),
                    r: ts * rand::gen_range(1.4, 2.0),
                });
            }
        } else {
            let mut tries = 0;
            while craters.len() < 7 && tries < 400 {
                tries += 1;
                let cr = ts * rand::gen_range(1.1, 2.0);
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                let d = rand::gen_range(0.0, r - cr - ts * 0.5);
                let p = c + vec2(a.cos(), a.sin()) * d;
                // Не в центре (там танк) и не друг на друге.
                if (p - c).length() < cr + ts * 2.5 || craters.iter().any(|(q, qr)| (*q - p).length() < cr + qr + ts * 1.2) {
                    continue;
                }
                craters.push((p, cr));
            }
        }
        // Карта для движения: за краем планеты и в кратерах — не проехать.
        let (w, h) = (self.map.width, self.map.height);
        let mut map = open_map(w, h);
        for y in 0..h {
            for x in 0..w {
                let p = (vec2(x as f32, y as f32) + vec2(0.5, 0.5)) * ts;
                let outside = (p - c).length() > r - ts * 0.3;
                // Кратеры — только рисунок: ребёнок торопится, и упираться
                // в них обидно. Не проехать только за край планеты.
                if outside && place == Place::Space {
                    map.set_tile(x, y, Tile::Water);
                }
            }
        }
        trip.map = map;
        place_tank_center(&mut trip.tank, field);
        let spots = surface(kind, c, r, ts);
        // Бонусов со старта нет — только инопланетяне.
        let mut pl = Planet {
            kind,
            place,
            field,
            decor: worlds::make_decor(place, field, ts),
            tunnel: Vec::new(),
            crumbs: Vec::new(),
            c,
            r,
            left: self.tuning.planet_time,
            craters,
            storms,
            bonuses: Vec::new(),
            coins: Vec::new(),
            dropped: Vec::new(),
            aliens: Vec::new(),
            shots: Vec::new(),
            pops: Vec::new(),
            spots,
        };
        let tp = trip.tank.pos;
        for _ in 0..self.tuning.planet_aliens.max(1) {
            let a = new_alien(&pl, tp, ts);
            pl.aliens.push(a);
        }
        pl
    }

    /// Какой бонус выпадет из сбитого инопланетянина (None — нечего дать):
    /// граната, лопата, часы и щит — по одному разу за полёт; звезда — пока
    /// у ребёнка (с учётом лежащих звёзд) не максимум; жизнь — пока жизней
    /// (с лежащими) меньше `planet_max_lives`.
    pub(super) fn planet_drop(&self, pl: &mut Planet) -> Option<BonusKind> {
        let lying = |k: BonusKind| pl.bonuses.iter().filter(|(b, _)| *b == k).count() as u32;
        let mut can: Vec<BonusKind> = [BonusKind::Grenade, BonusKind::Shovel, BonusKind::Timer, BonusKind::Helmet]
            .into_iter()
            .filter(|k| !pl.dropped.contains(k))
            .collect();
        let rank = self.players.get(self.child).map(|p| p.tank.rank as u32).unwrap_or(MAX_RANK as u32);
        if rank + lying(BonusKind::Star) < MAX_RANK as u32 {
            can.push(BonusKind::Star);
            can.push(BonusKind::Star);
        }
        if self.lives + lying(BonusKind::Life) < self.tuning.planet_max_lives {
            can.push(BonusKind::Life);
        }
        if can.is_empty() {
            return None;
        }
        let k = can[rand::gen_range(0, can.len())];
        if !matches!(k, BonusKind::Star | BonusKind::Life) {
            pl.dropped.push(k);
        }
        Some(k)
    }
}

/// Золотая монетка со звездой, крутится (`d` — диаметр).
pub(super) fn draw_coin(c: Vec2, d: f32, t: f32) {
    let w = (t * 4.0 + c.x * 0.01).cos().abs().max(0.15);
    let r = d / 2.0;
    draw_ellipse(c.x, c.y, r * w, r, 0.0, Color::new(0.8, 0.55, 0.05, 1.0));
    draw_ellipse(c.x, c.y, r * w * 0.82, r * 0.82, 0.0, Color::new(1.0, 0.82, 0.2, 1.0));
    if w > 0.4 {
        let k = r * 0.45;
        for i in 0..5 {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 / 5.0 * std::f32::consts::TAU;
            let tip = c + vec2(a.cos() * w, a.sin()) * k;
            let l = c + vec2((a - 0.63).cos() * w, (a - 0.63).sin()) * k * 0.4;
            let rr = c + vec2((a + 0.63).cos() * w, (a + 0.63).sin()) * k * 0.4;
            draw_triangle(tip, l, rr, Color::new(0.85, 0.6, 0.1, 1.0));
        }
    }
    draw_circle(c.x - r * 0.3 * w, c.y - r * 0.35, r * 0.12, Color::new(1.0, 1.0, 0.85, 0.8));
}

/// Новый инопланетянин: в случайном месте планеты, не рядом с танком.
pub(super) fn new_alien(pl: &Planet, tank: Vec2, ts: f32) -> Alien {
    let tc = tank + vec2(ts, ts);
    let mut pos = pl.c;
    let (lo, hi) = area(pl.place, pl.field, ts);
    for _ in 0..50 {
        pos = if pl.place == Place::Space {
            let ang = rand::gen_range(0.0, std::f32::consts::TAU);
            let d = rand::gen_range(0.2, 1.0) * (pl.r - ts * 1.5);
            pl.c + vec2(ang.cos(), ang.sin()) * d
        } else {
            vec2(rand::gen_range(lo.x, hi.x), rand::gen_range(lo.y, hi.y))
        };
        if (pos - tc).length() > ts * 4.0 {
            break;
        }
    }
    Alien { pos, vel: Vec2::ZERO, turn: 0.0, seed: rand::gen_range(0.0, 100.0) }
}

/// Где летают птички и плавают рыбки: не у самого края, птички — над
/// кронами, рыбки — над песком.
pub(super) fn area(place: Place, field: Vec2, ts: f32) -> (Vec2, Vec2) {
    let bottom = match place {
        Place::Sky => ts * 3.0,
        Place::Sea => ts * 2.5,
        Place::Space | Place::Underground => ts * 1.2,
    };
    // Кроты — под травой.
    let top = if place == Place::Underground { ts * 3.2 } else { ts * 1.6 };
    (vec2(ts * 1.2, top), vec2(field.x - ts * 1.2, field.y - bottom))
}

/// Обитатель не уходит с планеты (с поля) — отскакивает от края.
pub(super) fn keep_inside(place: Place, c: Vec2, r: f32, field: Vec2, a: &mut Alien, ts: f32) {
    if place == Place::Space {
        let off = a.pos - c;
        if off.length() > r - ts * 1.2 {
            let n = off.normalize_or_zero();
            a.vel -= 2.0 * a.vel.dot(n).max(0.0) * n;
            a.pos = c + n * (r - ts * 1.2);
        }
        return;
    }
    let (lo, hi) = area(place, field, ts);
    if (a.pos.x < lo.x && a.vel.x < 0.0) || (a.pos.x > hi.x && a.vel.x > 0.0) {
        a.vel.x = -a.vel.x;
    }
    if (a.pos.y < lo.y && a.vel.y < 0.0) || (a.pos.y > hi.y && a.vel.y > 0.0) {
        a.vel.y = -a.vel.y;
    }
    a.pos = a.pos.clamp(lo, hi);
}

/// Инопланетянин: зелёный (или сиреневый) малыш с антеннами и большими
/// глазами, подпрыгивает.
pub(super) fn draw_alien(a: &Alien, ts: f32, t: f32) {
    let s = ts * 2.0;
    let bob = (t * 6.0 + a.seed).sin().abs() * s * 0.08;
    let c = a.pos - vec2(0.0, bob);
    let body = if a.seed % 2.0 < 1.0 { Color::new(0.45, 0.9, 0.35, 1.0) } else { Color::new(0.75, 0.5, 1.0, 1.0) };
    // Тень.
    draw_ellipse(a.pos.x, a.pos.y + s * 0.4, s * 0.28, s * 0.07, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
    // Антенны.
    for k in [-1.0f32, 1.0] {
        let tip = c + vec2(k * s * 0.2, -s * 0.45);
        draw_line(c.x + k * s * 0.08, c.y - s * 0.2, tip.x, tip.y, s * 0.03, body);
        draw_circle(tip.x, tip.y, s * 0.06, Color::new(1.0, 0.9, 0.3, 1.0));
    }
    // Ножки и тело.
    for k in [-1.0f32, 1.0] {
        draw_line(c.x + k * s * 0.1, c.y + s * 0.15, c.x + k * s * 0.16, c.y + s * 0.38, s * 0.06, body);
    }
    draw_ellipse(c.x, c.y, s * 0.26, s * 0.3, 0.0, body);
    // Большие глаза.
    for k in [-1.0f32, 1.0] {
        let e = c + vec2(k * s * 0.1, -s * 0.05);
        draw_circle(e.x, e.y, s * 0.09, WHITE);
        draw_circle(e.x + s * 0.02, e.y + s * 0.01, s * 0.05, BLACK);
    }
    draw_line(c.x - s * 0.06, c.y + s * 0.13, c.x + s * 0.06, c.y + s * 0.13, s * 0.025, Color::new(0.1, 0.3, 0.1, 1.0));
}

/// Узор поверхности: пятна, материки, облака — для каждой планеты свой.
pub(super) fn surface(kind: PlanetKind, c: Vec2, r: f32, ts: f32) -> Vec<(Vec2, f32, Color)> {
    let mut v = Vec::new();
    let blob = |n: usize, rmin: f32, rmax: f32, col: Color, v: &mut Vec<(Vec2, f32, Color)>| {
        for _ in 0..n {
            let rr = ts * rand::gen_range(rmin, rmax);
            let a = rand::gen_range(0.0, std::f32::consts::TAU);
            let d = rand::gen_range(0.0, (r - rr).max(0.0));
            v.push((c + vec2(a.cos(), a.sin()) * d, rr, col));
        }
    };
    match kind {
        PlanetKind::Mercury => blob(18, 0.6, 2.2, Color::new(0.5, 0.48, 0.46, 0.6), &mut v),
        PlanetKind::Venus => blob(14, 1.5, 3.5, Color::new(1.0, 0.92, 0.7, 0.35), &mut v),
        PlanetKind::Mars => blob(12, 1.0, 3.0, Color::new(0.6, 0.25, 0.15, 0.5), &mut v),
        PlanetKind::Earth => {
            // Материки — кучки зелёных и коричневых кругов, сверху облака.
            for _ in 0..4 {
                let a = rand::gen_range(0.0, std::f32::consts::TAU);
                let d = rand::gen_range(0.0, r * 0.6);
                let center = c + vec2(a.cos(), a.sin()) * d;
                for _ in 0..7 {
                    let rr = ts * rand::gen_range(1.0, 2.4);
                    let off = vec2(rand::gen_range(-2.5, 2.5), rand::gen_range(-2.5, 2.5)) * ts;
                    let col = if rand::gen_range(0, 4) == 0 { Color::new(0.55, 0.45, 0.25, 1.0) } else { Color::new(0.2, 0.6, 0.25, 1.0) };
                    v.push((center + off, rr, col));
                }
            }
            blob(8, 0.8, 1.8, Color::new(1.0, 1.0, 1.0, 0.45), &mut v);
        }
        PlanetKind::Jupiter | PlanetKind::Saturn | PlanetKind::Uranus | PlanetKind::Neptune => {}
    }
    // Пятна не должны вылезать за край.
    v.retain(|(p, rr, _)| (*p - c).length() + rr <= r);
    v
}

/// Горизонтальная полоса внутри круга (для полос газовых гигантов).
pub(super) fn band(c: Vec2, r: f32, y0: f32, y1: f32, col: Color) {
    let steps = ((y1 - y0) / 2.0).ceil().max(1.0) as i32;
    let h = (y1 - y0) / steps as f32;
    for i in 0..steps {
        let y = y0 + i as f32 * h;
        let mid = y + h / 2.0 - c.y;
        if mid.abs() >= r {
            continue;
        }
        let half = (r * r - mid * mid).sqrt();
        draw_rectangle(c.x - half, y, half * 2.0, h + 0.5, col);
    }
}

/// Эллипс (кольцо Сатурна) — только ближняя (нижняя) или дальняя половина.
pub(super) fn ring_half(c: Vec2, rx: f32, ry: f32, width: f32, col: Color, front: bool) {
    let n = 64;
    for i in 0..n {
        let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
        let (p0, p1) = (c + vec2(a0.cos() * rx, a0.sin() * ry), c + vec2(a1.cos() * rx, a1.sin() * ry));
        let is_front = (p0.y + p1.y) / 2.0 > c.y;
        if is_front == front {
            draw_line(p0.x, p0.y, p1.x, p1.y, width, col);
        }
    }
}

pub(super) fn draw_planet(pl: &Planet, ts: f32) {
    let (c, r) = (pl.c, pl.r);
    let base = pl.kind.color();
    // Сияние атмосферы.
    for i in 0..4 {
        let k = i as f32;
        draw_circle(c.x, c.y, r + ts * (0.25 + k * 0.2), Color::new(base.r, base.g, base.b, 0.06));
    }
    if pl.kind == PlanetKind::Saturn {
        for (k, a) in [(1.25, 0.55), (1.45, 0.45), (1.62, 0.35)] {
            ring_half(c, r * k * 1.25, r * k * 0.32, ts * 0.45, Color::new(0.85, 0.75, 0.55, a), false);
        }
    }
    draw_circle(c.x, c.y, r, base);
    match pl.kind {
        PlanetKind::Jupiter => {
            let cols = [Color::new(0.75, 0.5, 0.32, 1.0), Color::new(0.95, 0.88, 0.75, 1.0)];
            let n = 12;
            for i in 0..n {
                let y0 = c.y - r + 2.0 * r * i as f32 / n as f32;
                band(c, r, y0, y0 + 2.0 * r / n as f32, cols[i % 2]);
            }
            // Большое красное пятно.
            draw_ellipse(c.x + r * 0.3, c.y + r * 0.3, r * 0.2, r * 0.11, 0.0, Color::new(0.8, 0.35, 0.25, 1.0));
        }
        PlanetKind::Saturn => {
            let cols = [Color::new(0.85, 0.74, 0.5, 1.0), Color::new(0.95, 0.87, 0.65, 1.0)];
            let n = 10;
            for i in 0..n {
                let y0 = c.y - r + 2.0 * r * i as f32 / n as f32;
                band(c, r, y0, y0 + 2.0 * r / n as f32, cols[i % 2]);
            }
        }
        PlanetKind::Uranus => {
            band(c, r, c.y - r * 0.2, c.y + r * 0.2, Color::new(0.68, 0.9, 0.93, 1.0));
        }
        PlanetKind::Neptune => {
            let cols = [Color::new(0.2, 0.34, 0.8, 1.0), Color::new(0.28, 0.45, 0.92, 1.0)];
            let n = 8;
            for i in 0..n {
                let y0 = c.y - r + 2.0 * r * i as f32 / n as f32;
                band(c, r, y0, y0 + 2.0 * r / n as f32, cols[i % 2]);
            }
            draw_ellipse(c.x - r * 0.3, c.y - r * 0.2, r * 0.16, r * 0.09, 0.0, Color::new(0.1, 0.18, 0.5, 1.0));
        }
        PlanetKind::Mars => {
            // Полярная шапка.
            band(c, r, c.y - r, c.y - r * 0.82, Color::new(0.95, 0.95, 0.95, 1.0));
        }
        PlanetKind::Earth => {
            band(c, r, c.y - r, c.y - r * 0.86, WHITE);
            band(c, r, c.y + r * 0.88, c.y + r, WHITE);
        }
        PlanetKind::Mercury | PlanetKind::Venus => {}
    }
    for (p, rr, col) in &pl.spots {
        draw_circle(p.x, p.y, *rr, *col);
    }
    // Кратеры: светлый край, тёмная чаша, блик.
    for (p, cr) in &pl.craters {
        let d = Color::new(base.r * 0.45, base.g * 0.45, base.b * 0.45, 1.0);
        let l = Color::new((base.r * 1.25).min(1.0), (base.g * 1.25).min(1.0), (base.b * 1.25).min(1.0), 1.0);
        draw_circle(p.x, p.y, *cr, l);
        draw_circle(p.x + cr * 0.06, p.y + cr * 0.06, cr * 0.82, d);
        draw_circle(p.x + cr * 0.2, p.y + cr * 0.2, cr * 0.45, Color::new(d.r * 0.8, d.g * 0.8, d.b * 0.8, 1.0));
    }
    // Свет солнца слева сверху, тень справа снизу.
    for i in 0..6 {
        let k = i as f32 / 6.0;
        draw_circle(c.x - r * 0.25 * k, c.y - r * 0.25 * k, r * (1.0 - k * 0.8), Color::new(1.0, 1.0, 1.0, 0.025));
    }
    // Край темнее середины — планета выглядит шаром.
    for i in 0..8 {
        let w = ts * 0.2;
        let rr = r - w * (i as f32 + 0.5);
        draw_circle_lines(c.x, c.y, rr, w, Color::new(0.0, 0.0, 0.05, 0.05 * (8 - i) as f32 / 8.0));
    }
    if pl.kind == PlanetKind::Saturn {
        for (k, a) in [(1.25, 0.75), (1.45, 0.6), (1.62, 0.45)] {
            ring_half(c, r * k * 1.25, r * k * 0.32, ts * 0.45, Color::new(0.85, 0.75, 0.55, a), true);
        }
    }
}

/// Ураган: вращающаяся спираль из облачков.
pub(super) fn draw_storm(s: &Storm, t: f32) {
    draw_circle(s.pos.x, s.pos.y, s.r, Color::new(1.0, 1.0, 1.0, 0.12));
    for arm in 0..3 {
        for i in 0..14 {
            let k = i as f32 / 14.0;
            let a = t * 4.0 + arm as f32 * std::f32::consts::TAU / 3.0 + k * 4.0;
            let p = s.pos + vec2(a.cos(), a.sin()) * s.r * k;
            draw_circle(p.x, p.y, s.r * (0.08 + 0.1 * k), Color::new(1.0, 1.0, 1.0, 0.55 * (1.0 - k * 0.6)));
        }
    }
    draw_circle(s.pos.x, s.pos.y, s.r * 0.12, Color::new(0.9, 0.95, 1.0, 0.9));
}
