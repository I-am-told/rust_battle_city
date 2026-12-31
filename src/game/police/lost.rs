//! Полиция: «Потерялся в сквере». В сквере сидит малыш и плачет («Мама!»),
//! мама стоит далеко на улице и ищет его («Где мой малыш?»). Подъехал к
//! малышу — он садится в машину; отвёз к маме — они обнимаются, сердечко.
//! Малышу ничего не грозит: он сидит на месте и ждёт полицию. Не успели —
//! мама сама находит малыша. После — вопрос «Потерялся в магазине. Что
//! делать?» (ответ — к полицейскому).

use super::*;

/// Ближе стольких клеток — подъехал (к малышу, к маме).
const NEAR: f32 = 1.8;

pub struct Lost {
    /// Где сидит малыш (центр, обычные клетки).
    pub kid: Vec2,
    /// Где стоит мама (центр, обычные клетки).
    pub mom: Vec2,
    /// Малыш в машине.
    pub picked: bool,
    /// Малыш с мамой (довезли или мама нашла сама).
    pub home: bool,
    /// «Собачка у рельсов» (police/dog.rs): рельсы (концы, обычные
    /// клетки); тогда `kid` — собачка, `mom` — хозяйка.
    pub rails: Option<(Vec2, Vec2)>,
    /// Наводнение в «Беде» (police/roof.rs): середина дома, на крыше
    /// которого ждёт семья; `kid` — откуда забираем, `mom` — безопасное
    /// место.
    pub roof: Option<Vec2>,
}

/// Где стоять маме (хозяйке): клетка улицы (не из `avoid`) подальше от
/// `kid` и по дорогам, и по прямой (а не за забором рядом), и не у самой
/// машины. `from_car` — расстояния от машины.
pub(super) fn far_road(w: i32, h: i32, from_car: &[i32], kid: IVec2, avoid: &[IVec2], free: &impl Fn(IVec2) -> bool) -> Option<IVec2> {
    let at = |d: &[i32], t: IVec2| d[(t.x + t.y * w) as usize];
    let from_kid = grid_dist(w, h, kid, free);
    let roads: Vec<IVec2> = (0..w).flat_map(|x| (0..h).map(move |y| ivec2(x, y)))
        .filter(|t| free(*t) && !avoid.contains(t) && at(&from_kid, *t) > 0 && at(from_car, *t) > 0)
        .collect();
    let line = |t: IVec2| (t - kid).as_vec2().length();
    let good: Vec<IVec2> = roads.iter().copied().filter(|t| at(&from_kid, *t) >= 12 && line(*t) >= 8.0 && at(from_car, *t) >= 5).collect();
    if good.is_empty() {
        roads.iter().copied().max_by(|a, b| line(*a).total_cmp(&line(*b)))
    } else {
        Some(good[rand::gen_range(0, good.len())])
    }
}

/// Что случилось за кадр.
#[derive(PartialEq, Eq, Debug)]
pub enum LostEvent {
    Nothing,
    /// Малыш сел в машину.
    Picked,
    /// Отвезли к маме.
    Home,
}

impl Lost {
    /// Малыш — в сквере подальше от машины (по дорогам), мама — на улице
    /// подальше от малыша. Скверов нет — `None`.
    pub fn place(w: i32, h: i32, car: IVec2, town: &fire::Town, free: &impl Fn(IVec2) -> bool) -> Option<Self> {
        let from_car = grid_dist(w, h, car, free);
        let at = |d: &[i32], t: IVec2| d[(t.x + t.y * w) as usize];
        let parks: Vec<IVec2> = town.layout.hide_cells().into_iter().filter(|t| free(*t) && at(&from_car, *t) > 0).collect();
        if parks.is_empty() {
            return None;
        }
        let good: Vec<IVec2> = parks.iter().copied().filter(|t| (8..=18).contains(&at(&from_car, *t))).collect();
        let kid = if good.is_empty() { *parks.iter().max_by_key(|t| at(&from_car, **t)).unwrap() } else { good[rand::gen_range(0, good.len())] };
        let mom = far_road(w, h, &from_car, kid, &parks, free)?;
        Some(Self { kid: kid.as_vec2() + vec2(0.5, 0.5), mom: mom.as_vec2() + vec2(0.5, 0.5), picked: false, home: false, rails: None, roof: None })
    }

    /// Шаг: `car` — центр машины (обычные клетки).
    pub fn step(&mut self, car: Vec2) -> LostEvent {
        if self.home {
            LostEvent::Nothing
        } else if !self.picked {
            if (self.kid - car).length() < NEAR {
                self.picked = true;
                LostEvent::Picked
            } else {
                LostEvent::Nothing
            }
        } else if (self.mom - car).length() < NEAR + 0.4 {
            self.home = true;
            LostEvent::Home
        } else {
            LostEvent::Nothing
        }
    }

    /// Куда показывать стрелку (пиксели): к малышу, потом к маме.
    pub fn goal(&self, ts: f32) -> Option<Vec2> {
        match (self.home, self.picked) {
            (true, _) => None,
            (false, false) => Some(self.kid * ts),
            (false, true) => Some(self.mom * ts),
        }
    }
}

const SKIN: Color = Color::new(0.98, 0.8, 0.65, 1.0);
const KID_SHIRT: Color = Color::new(0.95, 0.6, 0.2, 1.0);

/// Облачко со словами над `p`.
pub(super) fn bubble(text: &str, p: Vec2, ts: f32) {
    let fs = ts * 0.6;
    let d = measure_text_nice(text, None, fs as u16, 1.0);
    let fw = (town::GRID * town::CELL) as f32 * ts;
    let x = (p.x - d.width / 2.0).clamp(ts * 0.2, fw - d.width - ts * 0.2);
    let y = p.y.max(d.height + ts * 0.3);
    draw_rectangle(x - ts * 0.2, y - d.offset_y - ts * 0.12, d.width + ts * 0.4, d.height + ts * 0.3, Color::new(1.0, 1.0, 1.0, 0.92));
    draw_text_nice(text, x, y, fs, Color::new(0.2, 0.25, 0.35, 1.0));
}

/// Малыш (плачет в сквере или уже с мамой) и мама; собачка у рельсов и
/// хозяйка — `draw_dog_scene`.
pub fn draw_lost(l: &Lost, ts: f32, t: f32) {
    if l.rails.is_some() {
        draw_dog_scene(l, ts, t);
        return;
    }
    if l.roof.is_some() {
        draw_roof_scene(l, ts, t);
        return;
    }
    let mom = l.mom * ts;
    let mom_shirt = Color::new(0.85, 0.35, 0.55, 1.0);
    if l.home {
        draw_kid(mom + vec2(-ts * 0.3, 0.0), ts * 2.4, true, 1, 0.0, false, mom_shirt, SKIN);
        draw_kid(mom + vec2(ts * 0.8, ts * 0.35), ts * 1.6, false, 1, 0.0, false, KID_SHIRT, SKIN);
        let hp = mom + vec2(ts * 0.3, -ts * 1.5 - (t * 3.0).sin().abs() * ts * 0.2);
        draw_circle(hp.x - ts * 0.15, hp.y, ts * 0.18, RED);
        draw_circle(hp.x + ts * 0.15, hp.y, ts * 0.18, RED);
        draw_triangle(hp + vec2(-ts * 0.32, ts * 0.05), hp + vec2(ts * 0.32, ts * 0.05), hp + vec2(0.0, ts * 0.4), RED);
        return;
    }
    // Мама озирается и ищет.
    draw_kid(mom, ts * 2.4, true, 0, (t * 1.5).sin() * 0.08, false, mom_shirt, SKIN);
    bubble("Где мой малыш?", mom - vec2(0.0, ts * 1.6), ts);
    if !l.picked {
        let kid = l.kid * ts;
        draw_kid(kid, ts * 1.6, false, -1, 0.0, false, KID_SHIRT, SKIN);
        // Слёзки капают.
        for k in 0..2 {
            let u = (t * 1.2 + k as f32 * 0.5).fract();
            let side = if k == 0 { -1.0 } else { 1.0 };
            draw_circle(kid.x + side * ts * 0.18, kid.y - ts * 0.35 + u * ts * 0.5, ts * 0.06 * (1.0 - u * 0.5), Color::new(0.4, 0.7, 1.0, 0.9));
        }
        if (t * 0.7).fract() < 0.6 {
            bubble("Мама!", kid - vec2(0.0, ts * 1.2), ts);
        }
    }
}

/// Малыш (или собачка) в машине — выглядывает из окна.
pub fn draw_kid_in_car(l: &Lost, car: Vec2, ts: f32) {
    if l.rails.is_some() {
        draw_dog(car, ts * 1.2, 0.0, false);
        return;
    }
    if l.roof.is_some() {
        draw_family_in_car(car, ts);
        return;
    }
    draw_circle(car.x, car.y - ts * 0.1, ts * 0.32, SKIN);
    draw_circle(car.x - ts * 0.1, car.y - ts * 0.14, ts * 0.04, BLACK);
    draw_circle(car.x + ts * 0.1, car.y - ts * 0.14, ts * 0.04, BLACK);
    draw_line(car.x - ts * 0.1, car.y, car.x + ts * 0.1, car.y, ts * 0.04, Color::new(0.6, 0.25, 0.25, 1.0));
}

/// Подсказка сверху.
pub fn lost_hint(l: &Lost, field: Vec2, ts: f32) {
    if l.home {
        return;
    }
    if l.roof.is_some() {
        hint(if l.picked { "Отвези семью в безопасное место — к палатке" } else { "Вода вокруг дома! Забери семью с крыши" }, field, ts);
        return;
    }
    hint(match (l.rails.is_some(), l.picked) {
        (false, true) => "Малыш в машине. Отвези его к маме!",
        (false, false) => "Малыш потерялся в сквере! Найди его",
        (true, true) => "Собачка в машине. Отвези её хозяйке!",
        (true, false) => "Собачка бегает у рельсов! Забери её",
    }, field, ts);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// В сотне городков малыш сидит в сквере, мама — на улице подальше;
    /// сначала надо подъехать к малышу (к маме без него — ничего), потом
    /// к маме.
    #[test]
    fn lost_kid_to_mom() {
        let mut placed = 0;
        for _ in 0..100 {
            let town = fire::Town::quiet();
            let solid = town.layout.solid_tiles();
            let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < 26 && t.y < 26 && !solid.contains(&t);
            let hides = town.layout.hide_cells();
            let Some(mut l) = Lost::place(26, 26, ivec2(12, 12), &town, &free) else { continue };
            placed += 1;
            let kid = (l.kid - vec2(0.5, 0.5)).as_ivec2();
            let mom = (l.mom - vec2(0.5, 0.5)).as_ivec2();
            assert!(hides.contains(&kid) && free(kid));
            assert!(free(mom) && !hides.contains(&mom));
            assert!((l.kid - l.mom).length() > 3.0);
            assert_eq!(l.step(l.mom), LostEvent::Nothing);
            assert!(!l.home);
            assert_eq!(l.step(l.kid), LostEvent::Picked);
            assert_eq!(l.step(l.kid), LostEvent::Nothing);
            assert_eq!(l.step(l.mom), LostEvent::Home);
            assert!(l.goal(32.0).is_none());
        }
        assert!(placed >= 95, "малыш нашёлся только в {placed} городках");
    }
}
