//! Дорожные знаки и зебры в городке (только картинка — на езду не
//! влияют): у светофоров — зебра и знак «Пешеходный переход», у больницы —
//! «Больница», на перекрёстках без светофора — «Стоп» или «Уступи
//! дорогу», у сквера — «Велосипедная дорожка», где-нибудь у дороги —
//! «Остановка автобуса». У детского сада (сюжет полиции) — «Осторожно,
//! дети» (`add_sign_near`). Ребёнок видит знаки в городке и потом узнаёт
//! их в вопросах.
//!
//! Знак стоит на траве (двор или сквер) у самого края дороги; деревья,
//! которые его закрыли бы, убираются.

use super::*;
use super::super::police::{self, Pic};

/// Знаки не ближе друг к другу (обычные клетки).
const APART: f32 = 3.0;

impl Layout {
    /// Расставить знаки и зебры (при создании городка).
    pub(super) fn add_signs(&mut self) {
        // Зебры и «Пешеходный переход» — у каждого светофора: на одной из
        // улиц перекрёстка, знак — на траве рядом с зеброй.
        for c in self.lights.clone() {
            let mut dirs = Direction::all();
            shuffle(&mut dirs);
            for d in dirs {
                let n = c + d.vector();
                if !self.road(n) {
                    continue;
                }
                // Зебра — на половине клетки ближе к перекрёстку.
                let mid = (n * CELL).as_vec2() + vec2(1.0, 1.0) - d.vector().as_vec2() * 0.55;
                let side = ivec2(d.vector().y, d.vector().x);
                let grass = [side, -side].into_iter().find(|s| matches!(self.at(n + *s), Some(Ground::Yard | Ground::Park)));
                if let Some(s) = grass {
                    let foot = mid + s.as_vec2() * 1.3;
                    if self.sign_fits(foot, true) {
                        self.zebras.push((n, d));
                        self.put(foot, Pic::SignCrossing);
                        break;
                    }
                }
            }
        }
        // «Больница» — у больницы.
        if let Some(b) = self.buildings.iter().find(|b| b.lot == Lot::Hospital) {
            let m = b.tile.as_vec2() + b.size.as_vec2() / 2.0;
            self.add_sign_near(Pic::SignHospital, m, 5.0);
        }
        // «Стоп» / «Уступи дорогу» — на двух перекрёстках без светофора.
        let mut cross: Vec<IVec2> = (0..GRID * GRID)
            .map(|i| ivec2(i % GRID, i / GRID))
            .filter(|c| self.road(*c) && self.road_dirs(*c).len() >= 3 && self.lights.iter().all(|l| (*l - *c).abs().element_sum() >= 2))
            .collect();
        shuffle(&mut cross);
        let mut n = 0;
        for c in cross {
            if n == 2 {
                break;
            }
            let kind = if n == 0 { Pic::SignStop } else { Pic::SignYield };
            if self.add_sign_near(kind, (c * CELL).as_vec2() + vec2(1.0, 1.0), 2.6) {
                n += 1;
            }
        }
        // «Велосипедная дорожка» — у сквера.
        let parks: Vec<IVec2> = (0..GRID * GRID).map(|i| ivec2(i % GRID, i / GRID)).filter(|c| self.at(*c) == Some(Ground::Park)).collect();
        if let Some(p) = parks.first() {
            self.add_sign_in(Pic::SignBike, (*p * CELL).as_vec2() + vec2(1.0, 1.0), 2.0, true, false);
        }
        // «Остановка автобуса» — у какой-нибудь улицы подальше от середины.
        let mut roads: Vec<IVec2> = (0..GRID * GRID).map(|i| ivec2(i % GRID, i / GRID)).filter(|c| self.road(*c) && (*c - START).abs().element_sum() >= 4).collect();
        shuffle(&mut roads);
        for r in roads.into_iter().take(10) {
            if self.add_sign_near(Pic::SignBus, (r * CELL).as_vec2() + vec2(1.0, 1.0), 2.6) {
                break;
            }
        }
    }

    /// Поставить знак у дороги на траве, поближе к `near` (обычные клетки),
    /// не дальше `max`. Вернуть: поставили.
    pub fn add_sign_near(&mut self, kind: Pic, near: Vec2, max: f32) -> bool {
        self.add_sign_in(kind, near, max, false, false)
    }

    /// Главный знак сюжета (у садика): ставится обязательно — ближайшее
    /// место у дороги, а знаки, что стоят слишком близко, убираются
    /// (кроме переходов — они при зебрах).
    pub fn add_main_sign(&mut self, kind: Pic, near: Vec2) -> bool {
        self.add_sign_in(kind, near, f32::MAX, false, true)
    }

    /// То же; `park` — только в сквере, `main` — см. `add_main_sign`.
    fn add_sign_in(&mut self, kind: Pic, near: Vec2, max: f32, park: bool, main: bool) -> bool {
        let mut best: Option<(f32, Vec2)> = None;
        for i in 0..GRID * GRID {
            let c = ivec2(i % GRID, i / GRID);
            // Обычно — на траве у края дороги; главный знак может стоять
            // и на обочине самой улицы (у края, где не дорога).
            let (ok, edge) = match self.at(c) {
                Some(Ground::Park) => (true, 0.7),
                Some(Ground::Yard) => (!park, 0.7),
                Some(Ground::Road) => (main, 0.8),
                _ => (false, 0.0),
            };
            if !ok {
                continue;
            }
            let on_road = self.road(c);
            for d in Direction::all() {
                if self.road(c + d.vector()) == on_road || (on_road && self.at(c + d.vector()).is_none()) {
                    continue;
                }
                // У края клетки (со стороны дороги, а на улице — со стороны
                // обочины), чуть сбоку от середины.
                let side = vec2(d.vector().y as f32, d.vector().x as f32);
                for k in [-0.5f32, 0.5] {
                    let foot = (c * CELL).as_vec2() + vec2(1.0, 1.0) + d.vector().as_vec2() * edge + side * k;
                    let dist = (foot - near).length();
                    if dist <= max && self.sign_fits(foot, !main) && best.is_none_or(|(b, _)| dist < b) {
                        best = Some((dist, foot));
                    }
                }
            }
        }
        match best {
            Some((_, foot)) => {
                self.signs.retain(|(p, k)| *k == Pic::SignCrossing || (*p - foot).length() > APART);
                self.put(foot, kind);
                true
            }
            None => false,
        }
    }

    /// Знак тут не мешает: внутри поля, не у гидранта, не на здании, не
    /// рядом с другим знаком (`others: false` — только не рядом с
    /// переходом).
    fn sign_fits(&self, foot: Vec2, others: bool) -> bool {
        let edge = (GRID * CELL) as f32;
        // Табличка со столбиком (обычные клетки).
        let me = Rect::new(foot.x - 0.5, foot.y - 1.4, 1.0, 1.4);
        foot.x > 0.4 && foot.x < edge - 0.4 && foot.y > 1.2 && foot.y < edge - 0.1
            && self.hydrants.iter().all(|h| (*h - foot).length() > 1.2)
            && self.buildings.iter().all(|b| !me.overlaps(&Rect::new(b.tile.x as f32, b.tile.y as f32, b.size.x as f32, b.size.y as f32)))
            && self.signs.iter().all(|(p, k)| (*p - foot).length() > if others || *k == Pic::SignCrossing { APART } else { 0.0 })
    }

    /// Поставить и убрать деревья, которые закрыли бы знак.
    fn put(&mut self, foot: Vec2, kind: Pic) {
        self.signs.push((foot, kind));
        let plate = foot - vec2(0.0, 1.0);
        self.trees.retain(|(p, r)| (*p - plate).length() > 0.7 + r && (*p - foot).length() > 0.5 + r);
    }
}

/// Зебры (на улице, под машинками) — до деревьев и знаков.
pub fn draw_zebras(l: &Layout, ts: f32) {
    let white = Color::new(0.95, 0.95, 0.92, 0.9);
    for (n, d) in &l.zebras {
        let m = ((*n * CELL).as_vec2() + vec2(1.0, 1.0) - d.vector().as_vec2() * 0.55) * ts;
        let along = d.vector().as_vec2();
        let across = vec2(along.y, along.x).abs();
        // Полоски вдоль движения, рядком поперёк улицы.
        for k in 0..5 {
            let o = m + across * (k as f32 - 2.0) * ts * 0.38;
            let (w, h) = if along.x != 0.0 { (ts * 0.55, ts * 0.2) } else { (ts * 0.2, ts * 0.55) };
            draw_rectangle(o.x - w / 2.0, o.y - h / 2.0, w, h, white);
        }
    }
}

/// Знаки на столбиках (после деревьев).
pub fn draw_signs(l: &Layout, ts: f32) {
    for (foot, kind) in &l.signs {
        police::draw_road_sign(*kind, *foot * ts, ts * 2.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// В сотне городков: у каждой зебры — свой знак перехода, знаки не на
    /// зданиях, не за полем и не друг на друге; главный знак ставится
    /// всегда.
    #[test]
    fn town_signs_placed_well() {
        for _ in 0..100 {
            let mut l = Layout::generate();
            assert_eq!(l.signs.iter().filter(|(_, k)| *k == Pic::SignCrossing).count(), l.zebras.len());
            for (foot, _) in &l.signs {
                let me = Rect::new(foot.x - 0.5, foot.y - 1.4, 1.0, 1.4);
                for b in &l.buildings {
                    assert!(!me.overlaps(&Rect::new(b.tile.x as f32, b.tile.y as f32, b.size.x as f32, b.size.y as f32)), "знак на здании");
                }
                assert!(foot.x > 0.0 && foot.y > 1.0 && foot.x < 26.0 && foot.y < 26.0);
            }
            for (i, (a, _)) in l.signs.iter().enumerate() {
                for (b, _) in &l.signs[i + 1..] {
                    assert!((*a - *b).length() > APART);
                }
            }
            let crossings = l.zebras.len();
            let b = &l.buildings[rand::gen_range(0, l.buildings.len())];
            let m = b.tile.as_vec2() + vec2(b.size.x as f32 / 2.0, b.size.y as f32 + 1.0);
            assert!(l.add_main_sign(Pic::SignChildren, m));
            assert_eq!(l.signs.iter().filter(|(_, k)| *k == Pic::SignCrossing).count(), crossings);
        }
    }
}
