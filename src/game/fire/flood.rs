//! «Беда»: наводнение у пожарного. Часть улиц залита водой — лужи.
//! Пожарная машина их откачивает: подъехал к луже и держи «выстрел» —
//! шланг тянется к луже, она уменьшается и пропадает. Все лужи откачаны —
//! готово. Пожаров нет.
//!
//! Ураган — то же самое, только вместо луж на дорогах лежат упавшие
//! деревья (`trees`): подъехал, держи «выстрел» — машина тросом
//! оттаскивает дерево, оно становится меньше и пропадает.

use super::*;

/// Сколько луж.
const PUDDLES: usize = 4;
/// Откачать целую лужу — столько секунд.
const PUMP_TIME: f32 = 2.5;
/// Качать можно, если машина ближе стольких клеток к краю лужи.
const REACH: f32 = 1.6;

pub struct Puddle {
    /// Середина (обычные клетки).
    pub c: Vec2,
    /// Сколько осталось воды: 1 — полная, 0 — откачали.
    pub left: f32,
    /// Форма: случайные «кляксы» вокруг середины.
    blobs: Vec<(Vec2, f32)>,
    /// Упавшее дерево: куда лежит ствол (поперёк улицы).
    pub dir: Vec2,
}

impl Puddle {
    /// Радиус лужи (клетки) сейчас.
    pub fn radius(&self) -> f32 {
        1.4 * self.left.sqrt().max(0.25)
    }
}

pub struct Flood {
    pub puddles: Vec<Puddle>,
    /// Сейчас качаем лужу (номер).
    pub pumping: Option<usize>,
    /// Ураган: это упавшие деревья, а не лужи.
    pub trees: bool,
}

impl Flood {
    /// Лужи на улицах (крупные клетки дорог), подальше от середины и друг
    /// от друга. Мест нет — меньше луж (хотя бы одна).
    pub fn place(layout: &town::Layout) -> Self {
        Self::place_n(layout, PUDDLES, false)
    }

    /// Ураган: три упавших дерева на улицах (ствол поперёк улицы).
    pub fn place_trees(layout: &town::Layout) -> Self {
        Self::place_n(layout, 3, true)
    }

    fn place_n(layout: &town::Layout, n: usize, trees: bool) -> Self {
        let mut roads: Vec<IVec2> = (0..town::GRID * town::GRID)
            .map(|i| ivec2(i % town::GRID, i / town::GRID))
            .filter(|c| layout.road(*c) && (*c - town::START).abs().element_sum() >= 3)
            .collect();
        for i in (1..roads.len()).rev() {
            roads.swap(i, rand::gen_range(0, i + 1));
        }
        let mut puddles: Vec<Puddle> = Vec::new();
        for c in roads {
            if puddles.len() == n {
                break;
            }
            let m = (c * town::CELL).as_vec2() + vec2(1.0, 1.0);
            if puddles.iter().all(|p| (p.c - m).length() >= 6.0) {
                let blobs = (0..5).map(|_| (vec2(rand::gen_range(-0.5, 0.5), rand::gen_range(-0.5, 0.5)), rand::gen_range(0.55, 0.8))).collect();
                // Улица вдоль x — ствол лежит вдоль y, и наоборот.
                let along_x = layout.road(c + ivec2(1, 0)) || layout.road(c - ivec2(1, 0));
                let dir = if along_x { vec2(0.25, 1.0).normalize() } else { vec2(1.0, 0.25).normalize() };
                puddles.push(Puddle { c: m, left: 1.0, blobs, dir });
            }
        }
        Self { puddles, pumping: None, trees }
    }

    /// Все откачаны.
    pub fn dry(&self) -> bool {
        self.puddles.is_empty()
    }

    /// Шаг: `car` — центр машины (клетки), `held` — держат «выстрел».
    /// Вернуть (качаем, откачали лужу целиком).
    pub fn step(&mut self, car: Vec2, held: bool, dt: f32) -> (bool, bool) {
        self.pumping = None;
        if !held {
            return (false, false);
        }
        let near = self.puddles.iter().enumerate()
            .map(|(i, p)| (i, (p.c - car).length() - p.radius()))
            .filter(|(_, d)| *d < REACH)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i);
        let Some(i) = near else { return (false, false) };
        self.pumping = Some(i);
        self.puddles[i].left -= dt / PUMP_TIME;
        if self.puddles[i].left <= 0.0 {
            self.puddles.remove(i);
            self.pumping = None;
            return (true, true);
        }
        (true, false)
    }

    /// Ближайшая лужа (пиксели) — для стрелки.
    pub fn nearest(&self, cc: Vec2, ts: f32) -> Option<Vec2> {
        self.puddles.iter().map(|p| p.c * ts).min_by(|a, b| (*a - cc).length().total_cmp(&(*b - cc).length()))
    }
}

/// Лужи: голубые кляксы с рябью (ураган — упавшие деревья).
pub fn draw_puddles(f: &Flood, ts: f32, t: f32) {
    if f.trees {
        for p in &f.puddles {
            draw_fallen_tree(p, ts);
        }
        return;
    }
    for (k, p) in f.puddles.iter().enumerate() {
        let r = p.radius();
        let c = p.c * ts;
        let col = Color::new(0.4, 0.6, 0.85, 0.9);
        draw_circle(c.x, c.y, r * ts, col);
        for (o, s) in &p.blobs {
            let q = c + *o * r * ts;
            draw_circle(q.x, q.y, s * r * ts, col);
        }
        // Рябь.
        let w = (t * 2.0 + k as f32).sin() * 0.15;
        draw_line(c.x - r * ts * 0.4, c.y + w * ts, c.x + r * ts * 0.1, c.y + w * ts, ts * 0.08, Color::new(0.85, 0.95, 1.0, 0.7));
        draw_line(c.x, c.y - r * ts * 0.3 - w * ts, c.x + r * ts * 0.4, c.y - r * ts * 0.3 - w * ts, ts * 0.06, Color::new(0.85, 0.95, 1.0, 0.6));
    }
}

/// Упавшее дерево: ствол поперёк улицы, с одной стороны крона, с другой
/// корни; оттаскивают — становится меньше.
fn draw_fallen_tree(p: &Puddle, ts: f32) {
    let k = p.left.max(0.2);
    let c = p.c * ts;
    let half = p.dir * ts * 1.5 * k;
    let (a, b) = (c - half, c + half);
    draw_circle(c.x + ts * 0.1, c.y + ts * 0.15, ts * 0.9 * k, Color::new(0.0, 0.0, 0.0, 0.12));
    draw_line(a.x, a.y, b.x, b.y, ts * 0.38 * k, Color::new(0.5, 0.33, 0.18, 1.0));
    // Корни.
    for s in [-1.0f32, 0.0, 1.0] {
        let side = vec2(-p.dir.y, p.dir.x) * s * ts * 0.25 * k;
        let r = a - p.dir * ts * 0.3 * k + side;
        draw_line(a.x, a.y, r.x, r.y, ts * 0.1 * k, Color::new(0.4, 0.26, 0.14, 1.0));
    }
    // Крона.
    for (o, r) in [(0.0f32, 0.7f32), (0.35, 0.5), (-0.35, 0.5)] {
        let q = b + vec2(-p.dir.y, p.dir.x) * o * ts * k + p.dir * ts * 0.2 * k;
        draw_circle(q.x, q.y, ts * r * k, Color::new(0.3, 0.55, 0.3, 1.0));
    }
}

/// Шланг (у урагана — трос) от машины (`car` — центр, пиксели) к луже или
/// дереву, которые сейчас убираем.
pub fn draw_hose(f: &Flood, car: Vec2, ts: f32, t: f32) {
    if let Some(p) = f.pumping.and_then(|i| f.puddles.get(i)) {
        let c = p.c * ts;
        if f.trees {
            draw_line(car.x, car.y, c.x, c.y, ts * 0.1, Color::new(0.25, 0.25, 0.28, 1.0));
            return;
        }
        draw_line(car.x, car.y, c.x, c.y, ts * 0.22, Color::new(0.85, 0.75, 0.2, 1.0));
        // Пузырьки вдоль шланга — вода бежит в машину.
        for k in 0..4 {
            let u = (t * 2.5 + k as f32 * 0.25).fract();
            let q = c.lerp(car, u);
            draw_circle(q.x, q.y, ts * 0.12, Color::new(0.6, 0.85, 1.0, 0.9));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Лужи — на улицах и не рядом; качаем только у лужи и только с
    /// выстрелом; держим — лужа уменьшается и пропадает.
    #[test]
    fn puddles_pumped_dry() {
        for _ in 0..50 {
            let layout = town::Layout::generate();
            let mut f = Flood::place(&layout);
            assert!(!f.puddles.is_empty());
            for p in &f.puddles {
                assert!(layout.road((p.c / town::CELL as f32).floor().as_ivec2()));
            }
            let far = vec2(-40.0, -40.0);
            assert_eq!(f.step(far, true, 0.1), (false, false));
            let at = f.puddles[0].c;
            assert_eq!(f.step(at, false, 0.1), (false, false));
            let n = f.puddles.len();
            let mut emptied = false;
            for _ in 0..200 {
                let (pumping, done) = f.step(at, true, 0.05);
                if done {
                    emptied = true;
                    break;
                }
                assert!(pumping);
            }
            assert!(emptied);
            assert_eq!(f.puddles.len(), n - 1);
        }
    }
}
