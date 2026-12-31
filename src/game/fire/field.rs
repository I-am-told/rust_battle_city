//! Пожарный: «Горит трава». В сквере загорелась сухая трава, огонь ползёт
//! по клеткам травы (дорога его останавливает). Дошёл до домика — домик
//! загорается. Тушить с краю, не пускать огонь к домам. Клетка травы
//! горит `TILE_BURN` секунд и выгорает (чёрная), потушенная — больше не
//! горит; так огонь всегда кончается.

use super::*;

/// Горящая клетка травы выгорает за столько секунд.
pub const TILE_BURN: f32 = 14.0;
/// Горящая клетка поджигает соседнюю раз в столько секунд (± разброс).
pub const SPREAD: f32 = 3.5;
/// Сразу горит не больше стольких клеток (чтобы малышу хватало сил).
pub const MAX_TILES: usize = 10;
/// Сколько огня гасит одна капля.
const DROP_PUT: f32 = 0.12;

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

impl Field {
    /// Трава — во дворах и скверах, кроме зданий. Загорается кучка клеток
    /// в сквере подальше от начала.
    pub fn new(l: &town::Layout, houses: &[House]) -> Self {
        let mut tiles = vec![Grass::None; (FIELD_N * FIELD_N) as usize];
        for y in 0..FIELD_N {
            for x in 0..FIELD_N {
                let c = ivec2(x, y);
                let g = l.at(c / town::CELL);
                let built = houses.iter().any(|h| h.rect(1.0).contains(c.as_vec2() + 0.5));
                if matches!(g, Some(town::Ground::Park) | Some(town::Ground::Yard)) && !built {
                    tiles[idx(c)] = Grass::Dry;
                }
            }
        }
        let mut f = Self { tiles, reached: 0.0 };
        // Где начать: травяная клетка подальше от начала, лучше в сквере.
        let start_t = town::START * town::CELL;
        let cands: Vec<IVec2> = (0..FIELD_N * FIELD_N)
            .map(|i| ivec2(i % FIELD_N, i / FIELD_N))
            .filter(|c| f.tiles[idx(*c)] == Grass::Dry && (*c - start_t).abs().element_sum() >= 10)
            .collect();
        let park: Vec<IVec2> = cands.iter().copied().filter(|c| l.at(*c / town::CELL) == Some(town::Ground::Park)).collect();
        let pool = if park.is_empty() { &cands } else { &park };
        if !pool.is_empty() {
            let c0 = pool[rand::gen_range(0, pool.len())];
            f.light(c0);
            for d in [IVec2::X, IVec2::Y, -IVec2::X] {
                f.light(c0 + d);
            }
        }
        f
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
                    if !dry.is_empty() && total + light.len() < MAX_TILES {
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
