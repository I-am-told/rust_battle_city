//! Полиция: «Воришка из магазина». Из магазина (вывеска «МАГАЗИН»)
//! выбегает воришка с большой сумкой и убегает (как обычный воришка —
//! может спрятаться в кустах). Пока бежит, из сумки выпадают вещи: мячик,
//! книжка, машинка… — по этому следу его легче найти. Вещи можно
//! подбирать машиной. Поймал — «Вещи вернутся в магазин». После — вопрос
//! «Кто поможет, если что-то украли?».

use super::*;

/// Раз во сколько секунд из сумки что-то выпадает (пока воришка бежит).
const DROP: f32 = 1.1;
/// Что может выпасть (по очереди).
const ITEMS: [Icon; 6] = [Icon::Ball, Icon::Book, Icon::ToyCar, Icon::Cup, Icon::Umbrella, Icon::Bucket];
/// Машина подбирает вещь ближе стольких клеток.
const PICK: f32 = 1.4;

pub struct Bag {
    /// Выпавшие вещи: где (центр, клетки) и что.
    pub items: Vec<(Vec2, Icon)>,
    /// Сколько выпало всего.
    pub dropped: usize,
    /// Сколько машина подобрала.
    pub picked: usize,
    /// Сколько ещё до следующей.
    next: f32,
}

impl Bag {
    pub fn new() -> Self {
        Self { items: Vec::new(), dropped: 0, picked: 0, next: 0.2 }
    }
}

impl Default for Bag {
    fn default() -> Self {
        Self::new()
    }
}

impl Chase {
    /// Шаг сумки: воришка бежит — роняет вещи, машина (`car` — центр,
    /// клетки) подбирает. Вернуть, сколько подобрала за кадр.
    pub fn bag_step(&mut self, dt: f32, car: Vec2) -> usize {
        let Some(bag) = &mut self.bag else { return 0 };
        if let Some(th) = self.thieves.first() {
            // Первая вещь выпадает сразу у магазина, дальше — на бегу.
            if th.caught.is_none() && (th.m.moving() || bag.dropped == 0) && bag.dropped < ITEMS.len() {
                bag.next -= dt;
                let p = th.m.pos(1.0);
                if bag.next <= 0.0 && bag.items.iter().all(|(q, _)| (*q - p).length() > 1.5) {
                    bag.items.push((p, ITEMS[bag.dropped]));
                    bag.dropped += 1;
                    bag.next = DROP;
                }
            }
        }
        let before = bag.items.len();
        bag.items.retain(|(q, _)| (*q - car).length() > PICK);
        let got = before - bag.items.len();
        bag.picked += got;
        got
    }
}

/// Вывеска «МАГАЗИН» над магазином и выпавшие вещи.
pub fn draw_shop_bag(ch: &Chase, ts: f32, t: f32) {
    let (Some(bag), Some(i)) = (&ch.bag, ch.shop) else { return };
    let b = &ch.town.layout.buildings[i];
    let r = Rect::new(b.tile.x as f32 * ts, b.tile.y as f32 * ts, b.size.x as f32 * ts, b.size.y as f32 * ts);
    let c = r.center();
    let m = "МАГАЗИН";
    let fs = ts * 0.55;
    let d = measure_text_nice(m, None, fs as u16, 1.0);
    let y = if r.y > ts * 1.2 { r.y - ts * 0.2 } else { r.y + ts * 0.75 };
    draw_rectangle(c.x - d.width / 2.0 - ts * 0.15, y - d.height - ts * 0.1, d.width + ts * 0.3, d.height + ts * 0.25, Color::new(0.2, 0.5, 0.3, 0.95));
    draw_text_nice(m, c.x - d.width / 2.0, y, fs, WHITE);
    for (k, (p, icon)) in bag.items.iter().enumerate() {
        let q = *p * ts;
        draw_circle(q.x, q.y, ts * 0.6, Color::new(1.0, 1.0, 0.8, 0.35 + 0.15 * (t * 3.0 + k as f32).sin()));
        fire::draw_icon(*icon, q, ts * 1.1, t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Воришка у магазина, сумка: пока бежит — роняет вещи (не больше
    /// шести и не кучкой), машина у вещи — подбирает.
    #[test]
    fn shop_thief_drops_items() {
        for _ in 0..15 {
            let town = fire::Town::quiet();
            let solid = town.layout.solid_tiles();
            let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < 26 && t.y < 26 && !solid.contains(&t);
            let car = ivec2(12, 12);
            let mut ch = Chase::new(26, 26, car, 25.0, town, &free, Crime::ShopThief);
            assert_eq!(ch.crime, Crime::ShopThief);
            assert!(ch.bag.is_some() && ch.shop.is_some());
            assert_eq!(ch.thieves.len(), 1);
            assert!(!ch.thieves[0].waiting);
            let far = vec2(-50.0, -50.0);
            for _ in 0..400 {
                let want = ch.want(0, 26, 26, car, &free);
                ch.thieves[0].m.step(want, 2.8, 0.05, false, &free);
                assert_eq!(ch.bag_step(0.05, far), 0);
            }
            let bag = ch.bag.as_ref().unwrap();
            assert!(bag.dropped >= 1, "ничего не выпало");
            assert!(bag.dropped <= ITEMS.len());
            for (i, (a, _)) in bag.items.iter().enumerate() {
                for (b, _) in &bag.items[i + 1..] {
                    assert!((*a - *b).length() > 1.5);
                }
            }
            let at = bag.items[0].0;
            let n = bag.items.len();
            assert_eq!(ch.bag_step(0.05, at), 1);
            assert_eq!(ch.bag.as_ref().unwrap().items.len(), n - 1);
        }
    }
}
