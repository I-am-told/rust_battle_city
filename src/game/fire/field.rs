//! Пожарный: «Горит трава». В сквере загорелась сухая трава, огонь ползёт
//! по клеткам травы (дорога его останавливает). Дошёл до домика — домик
//! загорается. Тушить с краю, не пускать огонь к домам. Клетка травы
//! горит `TILE_BURN` секунд и выгорает (чёрная), потушенная — больше не
//! горит; так огонь всегда кончается.
//!
//! «Горит лес» — то же на клетках сквера-леса, огня больше, и помогает
//! вертолёт: раз в `HELI_EVERY` секунд прилетает к огню рядом с машиной и
//! сбрасывает воду (гасит круг клеток).

use super::*;

/// Горящая клетка травы выгорает за столько секунд.
pub const TILE_BURN: f32 = 14.0;
/// Горящая клетка поджигает соседнюю раз в столько секунд (± разброс).
pub const SPREAD: f32 = 3.5;
/// Сразу горит не больше стольких клеток (чтобы малышу хватало сил).
pub const MAX_TILES: usize = 10;
/// Сколько огня гасит одна капля.
const DROP_PUT: f32 = 0.12;
/// Трава горит только там, куда достаёт струя: не дальше стольких клеток
/// от места, куда может заехать машина (дорога, сквер). Дальше — глухие
/// дворы с деревьями, туда не заехать и не дотянуться.
pub const REACH: i32 = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Grass {
    /// Не трава (дорога, здание, пруд).
    None,
    Dry,
    /// Горит: сила огня, сколько уже горит, через сколько подожжёт соседа.
    Burning { fire: f32, age: f32, next: f32 },
    /// Выгорела.
    Ash,
    /// Потушена (мокрая, больше не горит).
    Wet,
}

pub struct Field {
    /// Сразу горит не больше стольких клеток.
    pub max: usize,
    /// Вертолёт («Горит лес»).
    pub heli: Option<Heli>,
    /// Клетки поля (тайлы) построчно, `FIELD_N`×`FIELD_N`.
    pub tiles: Vec<Grass>,
    /// «Огонь дошёл до дома!»: сколько ещё показывать.
    pub reached: f32,
}

/// Сторона поля в тайлах.
pub const FIELD_N: i32 = town::GRID * town::CELL;

fn idx(c: IVec2) -> usize {
    (c.y * FIELD_N + c.x) as usize
}

/// Для каждой клетки: есть ли рядом (не дальше `REACH`) клетка, куда может
/// заехать машина.
fn reachable(l: &town::Layout) -> Vec<bool> {
    let solid: std::collections::HashSet<IVec2> = l.solid_tiles().into_iter().collect();
    let mut near = vec![false; (FIELD_N * FIELD_N) as usize];
    for y in 0..FIELD_N {
        for x in 0..FIELD_N {
            if solid.contains(&ivec2(x, y)) {
                continue;
            }
            for dy in -REACH..=REACH {
                for dx in -REACH..=REACH {
                    let c = ivec2(x + dx, y + dy);
                    if c.x >= 0 && c.y >= 0 && c.x < FIELD_N && c.y < FIELD_N {
                        near[idx(c)] = true;
                    }
                }
            }
        }
    }
    near
}

impl Field {
    /// Трава — во дворах и скверах, кроме зданий. Загорается кучка клеток
    /// в сквере подальше от начала.
    pub fn new(l: &town::Layout, houses: &[House]) -> Self {
        Self::make(l, houses, false)
    }

    /// Лес: горит только сквер (там деревья), очаг больше, огня больше,
    /// есть вертолёт.
    pub fn forest(l: &town::Layout, houses: &[House]) -> Self {
        Self::make(l, houses, true)
    }

    fn make(l: &town::Layout, houses: &[House], forest: bool) -> Self {
        let f = Self::make_on(l, houses, forest);
        // Леса (сквера) в городке нет или огню негде начаться — горит
        // трава во дворах, но вертолёт всё равно помогает.
        if forest && f.burning() == 0 {
            let mut g = Self::make_on(l, houses, false);
            g.max = f.max;
            g.heli = f.heli;
            return g;
        }
        f
    }

    fn make_on(l: &town::Layout, houses: &[House], forest: bool) -> Self {
        let mut tiles = vec![Grass::None; (FIELD_N * FIELD_N) as usize];
        let near = reachable(l);
        for y in 0..FIELD_N {
            for x in 0..FIELD_N {
                let c = ivec2(x, y);
                let g = l.at(c / town::CELL);
                let built = houses.iter().any(|h| h.rect(1.0).contains(c.as_vec2() + 0.5));
                let grass = if forest { g == Some(town::Ground::Park) } else { matches!(g, Some(town::Ground::Park) | Some(town::Ground::Yard)) };
                if grass && !built && near[idx(c)] {
                    tiles[idx(c)] = Grass::Dry;
                }
            }
        }
        let (max, heli) = if forest { (MAX_TILES + 6, Some(Heli { wait: HELI_EVERY * 0.5, target: None, u: 0.0, splashed: false })) } else { (MAX_TILES, None) };
        let mut f = Self { max, heli, tiles, reached: 0.0 };
        // Где начать: травяная клетка подальше от начала, лучше в сквере.
        let start_t = town::START * town::CELL;
        let cands: Vec<IVec2> = (0..FIELD_N * FIELD_N)
            .map(|i| ivec2(i % FIELD_N, i / FIELD_N))
            .filter(|c| f.tiles[idx(*c)] == Grass::Dry && (*c - start_t).abs().element_sum() >= 10)
            .collect();
        let park: Vec<IVec2> = cands.iter().copied().filter(|c| l.at(*c / town::CELL) == Some(town::Ground::Park)).collect();
        // Далеко от начала травы нет — где угодно.
        let any: Vec<IVec2> = (0..FIELD_N * FIELD_N).map(|i| ivec2(i % FIELD_N, i / FIELD_N)).filter(|c| f.tiles[idx(*c)] == Grass::Dry).collect();
        let pool = if !park.is_empty() {
            &park
        } else if !cands.is_empty() {
            &cands
        } else {
            &any
        };
        if !pool.is_empty() {
            let c0 = pool[rand::gen_range(0, pool.len())];
            f.light(c0);
            for d in [IVec2::X, IVec2::Y, -IVec2::X] {
                f.light(c0 + d);
            }
            if forest {
                for d in [-IVec2::Y, IVec2::X * 2, IVec2::Y * 2] {
                    f.light(c0 + d);
                }
            }
        }
        f
    }

    /// Клетка — трава, до которой может дотянуться струя (горит или нет).
    #[cfg(test)]
    pub fn grass(&self, c: IVec2) -> bool {
        self.at(c) != Grass::None
    }

    fn at(&self, c: IVec2) -> Grass {
        if c.x < 0 || c.y < 0 || c.x >= FIELD_N || c.y >= FIELD_N {
            return Grass::None;
        }
        self.tiles[idx(c)]
    }

    fn light(&mut self, c: IVec2) {
        if self.at(c) == Grass::Dry {
            self.tiles[idx(c)] = Grass::Burning { fire: 0.8, age: 0.0, next: SPREAD * rand::gen_range(0.7, 1.3) };
        }
    }

    /// Сколько клеток горит.
    pub fn burning(&self) -> usize {
        self.tiles.iter().filter(|t| matches!(t, Grass::Burning { .. })).count()
    }

    /// Капля в точке `p` (пиксели): попала в горящую траву — гасит.
    /// Вернуть: попала в огонь.
    pub fn douse(&mut self, p: Vec2, ts: f32) -> bool {
        let c = (p / ts).floor().as_ivec2();
        if let Grass::Burning { fire, .. } = self.at(c) {
            let f = fire - DROP_PUT;
            self.tiles[idx(c)] = if f <= 0.0 { Grass::Wet } else { Grass::Burning { fire: f, age: 0.0, next: SPREAD } };
            return true;
        }
        false
    }

    /// Огонь ползёт и выгорает. Вернуть дома (номера в `houses`), к
    /// которым огонь подошёл вплотную.
    pub fn step(&mut self, dt: f32, houses: &[House]) -> Vec<usize> {
        self.reached = (self.reached - dt).max(0.0);
        let mut light: Vec<IVec2> = Vec::new();
        let mut near_house: Vec<usize> = Vec::new();
        let total = self.burning();
        for i in 0..self.tiles.len() {
            let c = ivec2(i as i32 % FIELD_N, i as i32 / FIELD_N);
            if let Grass::Burning { fire, age, next } = self.tiles[i] {
                let (age, mut next) = (age + dt, next - dt);
                if age >= TILE_BURN {
                    self.tiles[i] = Grass::Ash;
                    continue;
                }
                if next <= 0.0 {
                    next = SPREAD * rand::gen_range(0.7, 1.3);
                    let dirs = [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y];
                    let dry: Vec<IVec2> = dirs.iter().map(|d| c + *d).filter(|n| self.at(*n) == Grass::Dry).collect();
                    if !dry.is_empty() && total + light.len() < self.max {
                        light.push(dry[rand::gen_range(0, dry.len())]);
                    }
                    // Рядом дом — он загорается.
                    for (k, h) in houses.iter().enumerate() {
                        if h.lot().burns() && dirs.iter().any(|d| h.rect(1.0).contains((c + *d).as_vec2() + 0.5)) {
                            near_house.push(k);
                        }
                    }
                }
                self.tiles[i] = Grass::Burning { fire, age, next };
            }
        }
        for c in light {
            self.light(c);
        }
        near_house
    }

    /// Подмога / родитель: всё гаснет.
    pub fn put_out(&mut self) {
        for t in self.tiles.iter_mut() {
            if matches!(t, Grass::Burning { .. }) {
                *t = Grass::Wet;
            }
        }
    }

    /// Ближайшая горящая клетка к `p` (пиксели) — центр, пиксели.
    pub fn nearest(&self, p: Vec2, ts: f32) -> Option<Vec2> {
        (0..self.tiles.len())
            .filter(|i| matches!(self.tiles[*i], Grass::Burning { .. }))
            .map(|i| (vec2((i as i32 % FIELD_N) as f32, (i as i32 / FIELD_N) as f32) + 0.5) * ts)
            .min_by(|a, b| (*a - p).length().total_cmp(&(*b - p).length()))
    }
}

/// Вертолёт прилетает раз в столько секунд.
pub const HELI_EVERY: f32 = 7.0;
/// Летит к огню столько секунд (и столько же обратно).
pub const HELI_FLY: f32 = 1.6;
/// Летит к огню не дальше стольких клеток от машины.
pub const HELI_RANGE: f32 = 8.0;
/// Вода из вертолёта гасит круг такого радиуса (клетки).
pub const HELI_SPLASH: f32 = 1.8;

/// Вертолёт: ждёт, летит к огню (`u` 0…1), сбрасывает воду, улетает
/// (`u` 1…2).
pub struct Heli {
    pub wait: f32,
    pub target: Option<Vec2>,
    pub u: f32,
    pub splashed: bool,
}

impl Field {
    /// Кадр вертолёта. `car` — машина (пиксели). Вернуть: сбросил воду.
    pub fn heli_step(&mut self, car: Vec2, dt: f32, ts: f32) -> bool {
        let near = self.nearest(car, ts).filter(|p| (*p - car).length() < HELI_RANGE * ts);
        let Some(h) = self.heli.as_mut() else { return false };
        let Some(target) = h.target else {
            h.wait -= dt;
            if h.wait <= 0.0 {
                if let Some(p) = near {
                    h.target = Some(p);
                    h.u = 0.0;
                    h.splashed = false;
                } else {
                    h.wait = 0.5;
                }
            }
            return false;
        };
        h.u += dt / HELI_FLY;
        let mut splash = false;
        if h.u >= 1.0 && !h.splashed {
            h.splashed = true;
            splash = true;
        }
        if h.u >= 2.0 {
            h.target = None;
            h.wait = HELI_EVERY;
        }
        if splash {
            let c = (target / ts).floor().as_ivec2();
            let r = HELI_SPLASH.ceil() as i32;
            for y in -r..=r {
                for x in -r..=r {
                    let p = c + ivec2(x, y);
                    if (p - c).as_vec2().length() <= HELI_SPLASH && matches!(self.at(p), Grass::Burning { .. }) {
                        self.tiles[idx(p)] = Grass::Wet;
                    }
                }
            }
        }
        splash
    }
}

/// Вертолёт с водой: подлетает из-за края к огню, сбрасывает воду (синий
/// столб), улетает.
pub fn draw_field_heli(f: &Field, field: Vec2, ts: f32, t: f32) {
    let Some(h) = &f.heli else { return };
    let Some(target) = h.target else { return };
    let from = vec2(-ts * 4.0, target.y - ts * 6.0);
    let to = vec2(field.x + ts * 4.0, target.y - ts * 8.0);
    let hover = target - vec2(0.0, ts * 2.5);
    let p = if h.u < 1.0 { from.lerp(hover, h.u * h.u * (3.0 - 2.0 * h.u)) } else { hover.lerp(to, ((h.u - 1.0) * 1.2 - 0.2).clamp(0.0, 1.0)) };
    if (1.0..1.35).contains(&h.u) {
        let k = (h.u - 1.0) / 0.35;
        draw_circle(target.x, target.y, ts * HELI_SPLASH * (0.5 + k), Color::new(0.45, 0.75, 1.0, 0.6 * (1.0 - k)));
        draw_rectangle(hover.x - ts * 0.4, hover.y, ts * 0.8, target.y - hover.y, Color::new(0.45, 0.75, 1.0, 0.7 * (1.0 - k)));
    }
    // Пожарный вертолёт — без ракет; под ним на тросе ведро с водой
    // (пока не вылил).
    if h.u < 1.0 {
        let b = p + vec2(0.0, ts * 1.6);
        draw_line(p.x, p.y, b.x, b.y, ts * 0.06, Color::new(0.3, 0.3, 0.32, 1.0));
        draw_rectangle(b.x - ts * 0.35, b.y - ts * 0.1, ts * 0.7, ts * 0.55, Color::new(0.85, 0.3, 0.2, 1.0));
        draw_rectangle(b.x - ts * 0.3, b.y - ts * 0.1, ts * 0.6, ts * 0.15, Color::new(0.45, 0.75, 1.0, 1.0));
    }
    crate::game::heli::draw_helicopter_ex(p, ts * 3.0, t, false);
}

/// Поле: выгоревшая трава — чёрная, потушенная — тёмно-зелёная, горящая —
/// огоньки.
pub fn draw_field(f: &Field, ts: f32, t: f32) {
    for (i, g) in f.tiles.iter().enumerate() {
        let p = vec2((i as i32 % FIELD_N) as f32, (i as i32 / FIELD_N) as f32) * ts;
        match *g {
            Grass::Ash => draw_rectangle(p.x, p.y, ts, ts, Color::new(0.18, 0.16, 0.15, 0.9)),
            Grass::Wet => draw_rectangle(p.x, p.y, ts, ts, Color::new(0.2, 0.4, 0.25, 0.5)),
            Grass::Burning { fire, age, .. } => {
                draw_rectangle(p.x, p.y, ts, ts, Color::new(0.25, 0.18, 0.1, 0.6 * (age / TILE_BURN).min(1.0) + 0.2));
                draw_fire(p + vec2(ts * 0.5, ts * 0.85), ts * (0.9 + 0.6 * fire), fire, t + i as f32 * 0.37);
            }
            _ => {}
        }
    }
}
