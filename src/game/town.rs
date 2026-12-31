//! Городок профессий (пожарный, полицейский, врач) — каждый раз новый.
//!
//! Поле 26×26 клеток делится на крупные клетки 2×2 (ровно машина), сетка
//! 13×13. Улицы прокладывают «ходоки»: от площади в середине идут в
//! случайную сторону, иногда сворачивают, упираются в другую улицу —
//! получаются кварталы неправильной формы. Тупики потом убираются, чтобы
//! по улицам можно было ездить по кругу. Вдоль улиц ставятся дома разного
//! размера (у каждого есть выход к дороге), пожарная часть, больница и
//! полиция, два сквера (там можно проехать и спрятаться воришке). Большие
//! пустые места: самое большое — пруд с утками и камышом, остальные —
//! лесок с тропинкой; в мелких дворах — трава и деревья.
//!
//! Картинка спокойная: приглушённые цвета, ничего не мигает и не
//! двигается, надписи только на пожарной части и полиции.
//! Машинки и светофоры — в traffic.rs, дорожные знаки и зебры — в
//! town/roadsigns.rs.

use macroquad::prelude::*;
use crate::entities::direction::Direction;

mod roadsigns;
use crate::ui_text::{draw_text_nice, measure_text_nice};

/// Крупная клетка — 2×2 обычных.
pub const CELL: i32 = 2;
/// Крупная сетка: GRID×GRID (поле 26×26).
pub const GRID: i32 = 13;
/// Крупная клетка площади в середине (там машина начинает).
pub const START: IVec2 = IVec2::new(6, 6);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lot {
    Home,
    Shop,
    FireStation,
    Hospital,
    Police,
}

impl Lot {
    /// Может загореться.
    pub fn burns(self) -> bool {
        matches!(self, Lot::Home | Lot::Shop)
    }
}

/// Что на крупной клетке.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ground {
    Road,
    Building,
    Yard,
    Park,
    /// Пруд (не проехать).
    Water,
}

/// Здание: левый верхний угол и размер — в обычных клетках.
#[derive(Clone, Debug)]
pub struct Building {
    pub tile: IVec2,
    pub size: IVec2,
    pub lot: Lot,
    /// Оттенок крыши (0..3).
    pub tone: u8,
}

#[derive(Clone)]
pub struct Layout {
    pub ground: Vec<Ground>,
    pub buildings: Vec<Building>,
    /// Гидранты: центр в обычных клетках (дробный).
    pub hydrants: Vec<Vec2>,
    /// Перекрёстки со светофорами — крупные клетки.
    pub lights: Vec<IVec2>,
    /// Деревья во дворах: центр (обычные клетки) и размер.
    pub trees: Vec<(Vec2, f32)>,
    /// Утки на пруду (обычные клетки).
    pub ducks: Vec<Vec2>,
    /// Тропинки в лесках: отрезки (обычные клетки).
    pub paths: Vec<(Vec2, Vec2)>,
    /// Дорожные знаки: где стоит столбик (обычные клетки) и какой знак.
    pub signs: Vec<(Vec2, super::police::Pic)>,
    /// Зебры: крупная клетка улицы и откуда к ней перекрёсток.
    pub zebras: Vec<(IVec2, Direction)>,
}

fn idx(c: IVec2) -> usize {
    (c.x + c.y * GRID) as usize
}

fn inside(c: IVec2) -> bool {
    c.x >= 0 && c.y >= 0 && c.x < GRID && c.y < GRID
}

fn shuffle<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, rand::gen_range(0, i + 1));
    }
}

impl Layout {
    /// Что на крупной клетке (за краем — None).
    pub fn at(&self, c: IVec2) -> Option<Ground> {
        inside(c).then(|| self.ground[idx(c)])
    }

    pub fn road(&self, c: IVec2) -> bool {
        self.at(c) == Some(Ground::Road)
    }

    /// Куда от крупной клетки можно проехать по дороге.
    pub fn road_dirs(&self, c: IVec2) -> Vec<Direction> {
        Direction::all().into_iter().filter(|d| self.road(c + d.vector())).collect()
    }

    /// Обычные клетки, куда нельзя: всё, кроме дорог и скверов.
    pub fn solid_tiles(&self) -> Vec<IVec2> {
        let mut v = Vec::new();
        for y in 0..GRID {
            for x in 0..GRID {
                let c = ivec2(x, y);
                if !matches!(self.ground[idx(c)], Ground::Road | Ground::Park) {
                    for k in 0..4 {
                        v.push(c * CELL + ivec2(k % 2, k / 2));
                    }
                }
            }
        }
        v
    }

    /// Где можно спрятаться: обычные клетки скверов.
    pub fn hide_cells(&self) -> Vec<IVec2> {
        let mut v = Vec::new();
        for y in 0..GRID {
            for x in 0..GRID {
                let c = ivec2(x, y);
                if self.ground[idx(c)] == Ground::Park {
                    for k in 0..4 {
                        v.push(c * CELL + ivec2(k % 2, k / 2));
                    }
                }
            }
        }
        v
    }

    /// Новый случайный городок (если не вышло — ещё раз; на крайний
    /// случай — простая сетка).
    pub fn generate() -> Self {
        for _ in 0..300 {
            if let Some(l) = Self::try_generate() {
                return l;
            }
        }
        Self::fallback()
    }

    fn try_generate() -> Option<Self> {
        let mut g = vec![Ground::Yard; (GRID * GRID) as usize];
        g[idx(START)] = Ground::Road;
        roads(&mut g);
        let road_n = g.iter().filter(|x| **x == Ground::Road).count();
        if !(45..=80).contains(&road_n) {
            return None;
        }
        Self::furnish(g)
    }

    /// Простая сетка улиц (если генератор не справился).
    fn fallback() -> Self {
        let mut g = vec![Ground::Yard; (GRID * GRID) as usize];
        for k in 0..GRID {
            for line in [0, 3, 6, 9, 12] {
                g[idx(ivec2(k, line))] = Ground::Road;
                g[idx(ivec2(line, k))] = Ground::Road;
            }
        }
        Self::furnish(g).expect("простая сетка всегда подходит")
    }

    /// По готовым улицам: скверы, здания, гидранты, светофоры, деревья.
    fn furnish(mut g: Vec<Ground>) -> Option<Self> {
        let road = |g: &[Ground], c: IVec2| inside(c) && g[idx(c)] == Ground::Road;
        let by_road = |g: &[Ground], c: IVec2| Direction::all().iter().any(|d| road(g, c + d.vector()));
        // Скверы: два, подальше друг от друга, у дороги.
        let mut cands: Vec<IVec2> = (0..GRID * GRID).map(|i| ivec2(i % GRID, i / GRID)).filter(|c| g[idx(*c)] == Ground::Yard && by_road(&g, *c)).collect();
        shuffle(&mut cands);
        let mut parks: Vec<IVec2> = Vec::new();
        for c in &cands {
            if parks.len() == 2 {
                break;
            }
            if parks.iter().all(|p| (*p - *c).abs().element_sum() >= 6) {
                g[idx(*c)] = Ground::Park;
                // Иногда сквер на две клетки.
                for d in Direction::all() {
                    let n = *c + d.vector();
                    if inside(n) && g[idx(n)] == Ground::Yard && rand::gen_range(0, 2) == 0 {
                        g[idx(n)] = Ground::Park;
                        break;
                    }
                }
                parks.push(*c);
            }
        }
        if parks.len() < 2 {
            return None;
        }
        // Здания вдоль улиц: разного размера, у каждого — клетка у дороги.
        let mut spots: Vec<IVec2> = (0..GRID * GRID).map(|i| ivec2(i % GRID, i / GRID)).filter(|c| g[idx(*c)] == Ground::Yard && by_road(&g, *c)).collect();
        shuffle(&mut spots);
        let mut rects: Vec<(IVec2, IVec2)> = Vec::new();
        for c in spots {
            if rects.len() >= 22 {
                break;
            }
            if g[idx(c)] != Ground::Yard {
                continue;
            }
            let mut sizes = [ivec2(2, 2), ivec2(2, 1), ivec2(1, 2), ivec2(2, 1), ivec2(1, 2), ivec2(1, 1)];
            shuffle(&mut sizes);
            'size: for s in sizes {
                for oy in 0..s.y {
                    for ox in 0..s.x {
                        let o = c - ivec2(ox, oy);
                        let fits = (0..s.y).all(|y| (0..s.x).all(|x| {
                            let q = o + ivec2(x, y);
                            inside(q) && g[idx(q)] == Ground::Yard
                        }));
                        if fits {
                            for y in 0..s.y {
                                for x in 0..s.x {
                                    g[idx(o + ivec2(x, y))] = Ground::Building;
                                }
                            }
                            rects.push((o, s));
                            break 'size;
                        }
                    }
                }
            }
        }
        if rects.len() < 16 {
            return None;
        }
        // Пожарная, больница, полиция — большие здания подальше друг от друга.
        let mut order: Vec<usize> = (0..rects.len()).collect();
        shuffle(&mut order);
        order.sort_by_key(|&i| -(rects[i].1.x * rects[i].1.y));
        let mut service: Vec<usize> = Vec::new();
        for &i in &order {
            if service.len() == 3 {
                break;
            }
            if rects[i].1.x * rects[i].1.y >= 2 && service.iter().all(|&j| (rects[j].0 - rects[i].0).abs().element_sum() >= 4) {
                service.push(i);
            }
        }
        if service.len() < 3 {
            return None;
        }
        let services = [Lot::FireStation, Lot::Hospital, Lot::Police];
        let buildings: Vec<Building> = rects
            .iter()
            .enumerate()
            .map(|(i, (o, s))| {
                let lot = match service.iter().position(|&j| j == i) {
                    Some(k) => services[k],
                    None if rand::gen_range(0, 4) == 0 => Lot::Shop,
                    None => Lot::Home,
                };
                Building { tile: *o * CELL, size: *s * CELL, lot, tone: rand::gen_range(0, 3) }
            })
            .collect();
        if buildings.iter().filter(|b| b.lot.burns()).count() < 10 {
            return None;
        }
        // Гидранты: во дворе у дороги, подальше друг от друга.
        let mut edges: Vec<Vec2> = Vec::new();
        for y in 0..GRID {
            for x in 0..GRID {
                let c = ivec2(x, y);
                if g[idx(c)] != Ground::Road {
                    continue;
                }
                for d in Direction::all() {
                    let n = c + d.vector();
                    if inside(n) && g[idx(n)] == Ground::Yard {
                        let center = (c * CELL).as_vec2() + vec2(1.0, 1.0);
                        edges.push(center + d.vector().as_vec2() * 1.45);
                    }
                }
            }
        }
        let mut hydrants: Vec<Vec2> = Vec::new();
        shuffle(&mut edges);
        if let Some(first) = edges.first() {
            hydrants.push(*first);
        }
        while hydrants.len() < 5 {
            let best = edges.iter().copied().max_by(|a, b| {
                let da = hydrants.iter().map(|h| (*h - *a).length()).fold(f32::MAX, f32::min);
                let db = hydrants.iter().map(|h| (*h - *b).length()).fold(f32::MAX, f32::min);
                da.total_cmp(&db)
            });
            match best {
                Some(b) if hydrants.iter().all(|h| (*h - b).length() > 4.0) => hydrants.push(b),
                _ => break,
            }
        }
        if hydrants.len() < 4 {
            return None;
        }
        // Светофоры: на перекрёстках (лучше — где сходятся четыре улицы).
        let mut cross: Vec<(IVec2, usize)> = (0..GRID * GRID)
            .map(|i| ivec2(i % GRID, i / GRID))
            .filter(|c| road(&g, *c))
            .map(|c| (c, Direction::all().iter().filter(|d| road(&g, c + d.vector())).count()))
            .filter(|(_, n)| *n >= 3)
            .collect();
        shuffle(&mut cross);
        cross.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        let mut lights: Vec<IVec2> = Vec::new();
        for (c, _) in cross {
            if lights.len() == 4 {
                break;
            }
            if lights.iter().all(|l| (*l - c).abs().element_sum() >= 4) {
                lights.push(c);
            }
        }
        // Большие пустые места (связные дворы от 6 крупных клеток): самое
        // большое — пруд (его клетки не у дороги), остальные — лесок.
        let mut comps: Vec<Vec<IVec2>> = Vec::new();
        let mut seen = vec![false; (GRID * GRID) as usize];
        for i in 0..GRID * GRID {
            let c = ivec2(i % GRID, i / GRID);
            if g[idx(c)] != Ground::Yard || seen[idx(c)] {
                continue;
            }
            let mut comp = vec![c];
            seen[idx(c)] = true;
            let mut k = 0;
            while k < comp.len() {
                for d in Direction::all() {
                    let n = comp[k] + d.vector();
                    if inside(n) && g[idx(n)] == Ground::Yard && !seen[idx(n)] {
                        seen[idx(n)] = true;
                        comp.push(n);
                    }
                }
                k += 1;
            }
            if comp.len() >= 6 {
                comps.push(comp);
            }
        }
        comps.sort_by_key(|c| std::cmp::Reverse(c.len()));
        let near_hydrant = |c: IVec2| hydrants.iter().any(|h| (*h - ((c * CELL).as_vec2() + vec2(1.0, 1.0))).length() < 2.2);
        let mut ducks = Vec::new();
        let mut forests: Vec<Vec<IVec2>> = Vec::new();
        for (k, comp) in comps.into_iter().enumerate() {
            let mut inner: Vec<IVec2> = comp.iter().copied().filter(|c| !by_road(&g, *c) && !near_hydrant(*c)).collect();
            if k == 0 && inner.len() >= 3 {
                // Пруд не больше 8 крупных клеток (ближайшие к середине),
                // остальное — лесок вокруг пруда.
                let mid = inner.iter().fold(Vec2::ZERO, |m, c| m + c.as_vec2()) / inner.len() as f32;
                inner.sort_by(|a, b| (a.as_vec2() - mid).length().total_cmp(&(b.as_vec2() - mid).length()));
                inner.truncate(8);
                for c in &inner {
                    g[idx(*c)] = Ground::Water;
                }
                let rest: Vec<IVec2> = comp.iter().copied().filter(|c| !inner.contains(c)).collect();
                if rest.len() >= 4 {
                    forests.push(rest);
                }
                for c in inner.iter().take(3) {
                    ducks.push((*c * CELL).as_vec2() + vec2(rand::gen_range(0.6, 1.4), rand::gen_range(0.6, 1.4)));
                }
            } else {
                forests.push(comp);
            }
        }
        // Деревья: в каждом втором пустом дворе (не на гидранте); в лесках —
        // гуще, с тропинкой через лесок.
        let mut trees = Vec::new();
        let mut paths = Vec::new();
        for comp in &forests {
            let a = (comp[0] * CELL).as_vec2() + vec2(1.0, 1.0);
            let b = (comp[comp.len() - 1] * CELL).as_vec2() + vec2(1.0, 1.0);
            // Тропинка — только если вся идёт по леску.
            let along = (0..=20).all(|k| {
                let p = a.lerp(b, k as f32 / 20.0);
                comp.contains(&(p / CELL as f32).floor().as_ivec2())
            });
            let (a, b) = if along { paths.push((a, b)); (a, b) } else { (vec2(-99.0, -99.0), vec2(-98.0, -98.0)) };
            for c in comp {
                if near_hydrant(*c) {
                    continue;
                }
                for _ in 0..2 {
                    let p = (*c * CELL).as_vec2() + vec2(rand::gen_range(0.3, 1.7), rand::gen_range(0.3, 1.7));
                    // Не на тропинке.
                    let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-3)).clamp(0.0, 1.0);
                    if (a + (b - a) * t - p).length() > 0.8 {
                        trees.push((p, rand::gen_range(0.5, 0.75)));
                    }
                }
            }
        }
        for y in 0..GRID {
            for x in 0..GRID {
                let c = ivec2(x, y);
                if g[idx(c)] == Ground::Yard && !forests.iter().any(|f| f.contains(&c)) && rand::gen_range(0, 2) == 0 {
                    let p = (c * CELL).as_vec2() + vec2(rand::gen_range(0.7, 1.3), rand::gen_range(0.7, 1.3));
                    if hydrants.iter().all(|h| (*h - p).length() > 1.2) {
                        trees.push((p, rand::gen_range(0.55, 0.8)));
                    }
                }
            }
        }
        let mut l = Self { ground: g, buildings, hydrants, lights, trees, ducks, paths, signs: Vec::new(), zebras: Vec::new() };
        l.add_signs();
        Some(l)
    }
}

/// Прокладка улиц на крупной сетке: ходоки от уже проложенных улиц, без
/// площадей 2×2 из дорог; потом убираем тупики.
fn roads(g: &mut [Ground]) {
    let is_road = |g: &[Ground], c: IVec2| inside(c) && g[idx(c)] == Ground::Road;
    // Стала бы дорога в `c` квадратом 2×2 из дорог?
    let square = |g: &[Ground], c: IVec2| {
        [ivec2(0, 0), ivec2(-1, 0), ivec2(0, -1), ivec2(-1, -1)].iter().any(|o| {
            let a = c + *o;
            [ivec2(0, 0), ivec2(1, 0), ivec2(0, 1), ivec2(1, 1)].iter().all(|k| a + *k == c || is_road(g, a + *k))
        })
    };
    let target = rand::gen_range(62, 74);
    let mut guard = 0;
    let dirs = Direction::all();
    while g.iter().filter(|x| **x == Ground::Road).count() < target && guard < 3000 {
        guard += 1;
        let all: Vec<IVec2> = (0..GRID * GRID).map(|i| ivec2(i % GRID, i / GRID)).filter(|c| is_road(g, *c)).collect();
        let mut c = all[rand::gen_range(0, all.len())];
        let mut d = dirs[rand::gen_range(0, 4)];
        let len = rand::gen_range(3, 10);
        for step in 0..len {
            if step > 0 && rand::gen_range(0, 4) == 0 {
                // Поворот налево или направо.
                let side = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];
                let turns: Vec<Direction> = side.into_iter().filter(|x| *x != d && *x != d.opposite()).collect();
                d = turns[rand::gen_range(0, turns.len())];
            }
            let n = c + d.vector();
            if !inside(n) {
                break;
            }
            if is_road(g, n) {
                c = n;
                if step >= 2 {
                    break;
                }
                continue;
            }
            if square(g, n) {
                break;
            }
            g[idx(n)] = Ground::Road;
            c = n;
        }
    }
    // Тупики — долой (по кругу ездить интереснее, и машинкам некуда
    // упереться).
    loop {
        let mut changed = false;
        for i in 0..(GRID * GRID) {
            let c = ivec2(i % GRID, i / GRID);
            if c != START && is_road(g, c) && dirs.iter().filter(|d| is_road(g, c + d.vector())).count() <= 1 {
                g[idx(c)] = Ground::Yard;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
}

const GRASS: Color = Color::new(0.52, 0.64, 0.46, 1.0);
const ROAD: Color = Color::new(0.47, 0.47, 0.5, 1.0);

fn tree(c: Vec2, r: f32) {
    draw_circle(c.x + r * 0.2, c.y + r * 0.25, r, Color::new(0.0, 0.0, 0.0, 0.12));
    draw_circle(c.x, c.y, r, Color::new(0.33, 0.5, 0.33, 1.0));
    draw_circle(c.x - r * 0.25, c.y - r * 0.25, r * 0.45, Color::new(0.42, 0.6, 0.4, 1.0));
}

/// Земля: трава, улицы, скверы с деревьями, деревья во дворах.
/// Здания — `draw_building`.
pub fn draw_ground(l: &Layout, field: Vec2, ts: f32) {
    draw_rectangle(0.0, 0.0, field.x, field.y, GRASS);
    let s = CELL as f32 * ts;
    for y in 0..GRID {
        for x in 0..GRID {
            let c = ivec2(x, y);
            let p = (c * CELL).as_vec2() * ts;
            match l.ground[idx(c)] {
                Ground::Road => draw_rectangle(p.x, p.y, s, s, ROAD),
                Ground::Park => {
                    draw_rectangle(p.x, p.y, s, s, Color::new(0.48, 0.68, 0.44, 1.0));
                    tree(p + vec2(s * 0.3, s * 0.32), ts * 0.42);
                    tree(p + vec2(s * 0.72, s * 0.68), ts * 0.38);
                    draw_rectangle(p.x + s * 0.55, p.y + s * 0.18, ts * 0.6, ts * 0.16, Color::new(0.55, 0.42, 0.32, 1.0));
                }
                _ => {}
            }
        }
    }
    roadsigns::draw_zebras(l, ts);
    // Пруд: клетки воды скруглены кругами, по краю камыш, на воде утки.
    let water = Color::new(0.45, 0.62, 0.78, 1.0);
    for y in 0..GRID {
        for x in 0..GRID {
            let c = ivec2(x, y);
            if l.ground[idx(c)] == Ground::Water {
                let m = ((c * CELL).as_vec2() + vec2(1.0, 1.0)) * ts;
                draw_circle(m.x, m.y, s * 0.72, water);
                // Соседняя вода справа и снизу — перемычка между кругами.
                if l.at(c + ivec2(1, 0)) == Some(Ground::Water) {
                    draw_rectangle(m.x, m.y - s * 0.72, s, s * 1.44, water);
                }
                if l.at(c + ivec2(0, 1)) == Some(Ground::Water) {
                    draw_rectangle(m.x - s * 0.72, m.y, s * 1.44, s, water);
                }
                for d in Direction::all() {
                    if l.at(c + d.vector()) != Some(Ground::Water) {
                        let e = m + d.vector().as_vec2() * s * 0.62;
                        let side = vec2(-d.vector().y as f32, d.vector().x as f32);
                        for k in -1..=1 {
                            let q = e + side * k as f32 * ts * 0.35;
                            draw_line(q.x, q.y, q.x + ts * 0.05, q.y - ts * 0.4, 2.0, Color::new(0.35, 0.5, 0.3, 1.0));
                        }
                    }
                }
            }
        }
    }
    for d in &l.ducks {
        super::duck::draw_duck(*d * ts, ts * 0.9, true, 0.0, false);
    }
    // Тропинки в лесках.
    for (a, b) in &l.paths {
        draw_line(a.x * ts, a.y * ts, b.x * ts, b.y * ts, ts * 0.45, Color::new(0.72, 0.64, 0.48, 1.0));
    }
    for (p, r) in &l.trees {
        tree(*p * ts, *r * ts);
    }
    roadsigns::draw_signs(l, ts);
}

/// Надпись по центру, ужатая до ширины `w`.
fn sign(text: &str, c: Vec2, w: f32, ts: f32, fg: Color) {
    let mut fs = ts * 0.55;
    let tw = measure_text_nice(text, None, fs as u16, 1.0).width;
    if tw > w {
        fs *= w / tw;
    }
    let d = measure_text_nice(text, None, fs as u16, 1.0);
    draw_text_nice(text, c.x - d.width / 2.0, c.y + d.height / 2.0 - d.offset_y * 0.15, fs, fg);
}

/// Здание сверху: тень, крыша с каёмкой; у домиков — конёк, у служб —
/// знак или надпись. `r` — прямоугольник здания, пиксели.
pub fn draw_building(b: &Building, r: Rect, ts: f32) {
    let k = ts * 0.15;
    let (x, y, w, h) = (r.x + k, r.y + k, r.w - 2.0 * k, r.h - 2.0 * k);
    draw_rectangle(x + ts * 0.12, y + ts * 0.15, w, h, Color::new(0.0, 0.0, 0.0, 0.15));
    let roof = match b.lot {
        Lot::Home => [Color::new(0.68, 0.45, 0.38, 1.0), Color::new(0.56, 0.5, 0.46, 1.0), Color::new(0.5, 0.56, 0.62, 1.0)][b.tone as usize % 3],
        Lot::Shop => Color::new(0.78, 0.74, 0.64, 1.0),
        Lot::FireStation => Color::new(0.78, 0.3, 0.26, 1.0),
        Lot::Hospital => Color::new(0.93, 0.93, 0.92, 1.0),
        Lot::Police => Color::new(0.35, 0.48, 0.72, 1.0),
    };
    let edge = Color::new(roof.r * 0.8, roof.g * 0.8, roof.b * 0.8, 1.0);
    if b.lot == Lot::Home {
        draw_home(roof, x, y, w, h, ts);
        return;
    }
    draw_rectangle(x, y, w, h, edge);
    draw_rectangle(x + ts * 0.1, y + ts * 0.1, w - ts * 0.2, h - ts * 0.2, roof);
    match b.lot {
        Lot::Home => {}
        Lot::Shop => {
            draw_rectangle(x + w * 0.2, y + h * 0.25, ts * 0.45, ts * 0.35, Color::new(0.62, 0.62, 0.62, 1.0));
        }
        Lot::Hospital => {
            let c = vec2(x + w / 2.0, y + h / 2.0);
            let a = w.min(h) * 0.22;
            let red = Color::new(0.85, 0.25, 0.25, 1.0);
            draw_rectangle(c.x - a * 0.35, c.y - a, a * 0.7, a * 2.0, red);
            draw_rectangle(c.x - a, c.y - a * 0.35, a * 2.0, a * 0.7, red);
        }
        Lot::FireStation => sign("ПОЖАРНАЯ", vec2(x + w / 2.0, y + h / 2.0), w - ts * 0.4, ts, Color::new(1.0, 0.95, 0.9, 1.0)),
        Lot::Police => sign("ПОЛИЦИЯ", vec2(x + w / 2.0, y + h / 2.0), w - ts * 0.4, ts, Color::new(0.95, 0.97, 1.0, 1.0)),
    }
}

/// Жилой дом «чуть сбоку», чтобы ребёнок сразу видел домик, а не
/// прямоугольник: снизу стена с окнами и дверью, над ней двускатная
/// крыша — светлый и тёмный скаты, конёк, черепица, труба.
fn draw_home(roof: Color, x: f32, y: f32, w: f32, h: f32, ts: f32) {
    let shade = |c: Color, k: f32| Color::new(c.r * k, c.g * k, c.b * k, 1.0);
    // Стена (фасад) снизу.
    let fh = (h * 0.42).clamp(ts * 0.9, ts * 1.6);
    let wy = y + h - fh;
    let wall = Color::new(0.96, 0.9, 0.78, 1.0);
    draw_rectangle(x, wy, w, fh, shade(wall, 0.75));
    draw_rectangle(x + ts * 0.06, wy, w - ts * 0.12, fh - ts * 0.06, wall);
    // Дверь посередине, окна по сторонам.
    let dw = (fh * 0.42).min(w * 0.22);
    let dh = fh * 0.72;
    let dx = x + w / 2.0 - dw / 2.0;
    draw_rectangle(dx, wy + fh - dh - ts * 0.06, dw, dh, Color::new(0.5, 0.3, 0.17, 1.0));
    draw_circle(dx + dw * 0.78, wy + fh - dh * 0.5, dw * 0.09, Color::new(0.95, 0.8, 0.3, 1.0));
    let win = fh * 0.42;
    let gap = (w / 2.0 - dw / 2.0 - win) / 2.0;
    if gap > ts * 0.08 {
        for wx in [x + gap, x + w - gap - win] {
            let wy2 = wy + fh * 0.22;
            draw_rectangle(wx - ts * 0.05, wy2 - ts * 0.05, win + ts * 0.1, win + ts * 0.1, WHITE);
            draw_rectangle(wx, wy2, win, win, Color::new(0.55, 0.78, 0.95, 1.0));
            draw_line(wx + win / 2.0, wy2, wx + win / 2.0, wy2 + win, ts * 0.06, WHITE);
            draw_line(wx, wy2 + win / 2.0, wx + win, wy2 + win / 2.0, ts * 0.06, WHITE);
        }
    }
    // Крыша над стеной: два ската — дальний светлее, ближний темнее.
    let rh = h - fh;
    let over = ts * 0.12;
    let (rx, rw) = (x - over, w + over * 2.0);
    let mid = y + rh * 0.45;
    draw_rectangle(rx, y, rw, mid - y, shade(roof, 1.12));
    draw_rectangle(rx, mid, rw, y + rh - mid + over, shade(roof, 0.82));
    // Черепица — полоски по скатам.
    let tile = shade(roof, 0.7);
    let n = ((rh / (ts * 0.35)) as i32).max(2);
    for k in 1..n {
        let ly = y + rh * k as f32 / n as f32;
        if (ly - mid).abs() > ts * 0.1 {
            draw_line(rx, ly, rx + rw, ly, ts * 0.04, Color::new(tile.r, tile.g, tile.b, 0.6));
        }
    }
    // Конёк и край крыши.
    draw_line(rx, mid, rx + rw, mid, ts * 0.12, shade(roof, 0.6));
    draw_line(rx, y + rh + over, rx + rw, y + rh + over, ts * 0.08, shade(roof, 0.55));
    // Труба на дальнем скате.
    let (cw, ch) = (ts * 0.4, (mid - y) * 0.7);
    let cx = x + w * 0.72;
    draw_rectangle(cx, mid - ch - ts * 0.05, cw, ch, Color::new(0.6, 0.32, 0.25, 1.0));
    draw_rectangle(cx - ts * 0.05, mid - ch - ts * 0.12, cw + ts * 0.1, ts * 0.12, Color::new(0.35, 0.2, 0.17, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Машина 2×2 (крупная клетка) из середины доезжает по дорогам до всех
    /// улиц, до каждого здания (вплотную), до скверов; тупиков нет.
    #[test]
    fn generated_towns_are_playable() {
        for _ in 0..200 {
            let l = Layout::generate();
            assert!(l.road(START));
            let mut seen = vec![START];
            let mut i = 0;
            while i < seen.len() {
                let c = seen[i];
                for d in Direction::all() {
                    let n = c + d.vector();
                    if matches!(l.at(n), Some(Ground::Road | Ground::Park)) && !seen.contains(&n) {
                        seen.push(n);
                    }
                }
                i += 1;
            }
            for y in 0..GRID {
                for x in 0..GRID {
                    let c = ivec2(x, y);
                    if l.road(c) {
                        assert!(seen.contains(&c), "улица {c} отрезана");
                        assert!(c == START || l.road_dirs(c).len() >= 2, "тупик {c}");
                    }
                }
            }
            for b in &l.buildings {
                let cells: Vec<IVec2> = (0..b.size.y / CELL).flat_map(|y| (0..b.size.x / CELL).map(move |x| b.tile / CELL + ivec2(x, y))).collect();
                assert!(cells.iter().any(|c| Direction::all().iter().any(|d| l.road(*c + d.vector()))), "к зданию {:?} не подъехать", b.tile);
            }
            assert!((16..=22).contains(&l.buildings.len()));
            assert_eq!(l.buildings.iter().filter(|b| !b.lot.burns()).count(), 3);
            assert!(l.hide_cells().len() >= 8);
            assert!(l.hydrants.len() >= 4);
        }
    }
}
