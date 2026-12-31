//! Полиция: «Найди знак». Сверху подсказка «Найди знак «Стоп»!» — надо
//! подъехать к такому знаку в городке (знаки и зебры — town/roadsigns.rs).
//! Подъехал к другому — знак подпрыгивает и показывает своё название,
//! штрафа нет. Нашёл — «Нашёл знак!», потом вопрос про этот же знак. Не
//! нашёл за половину времени — появляется стрелка-подсказка.

use super::*;

/// Ближе стольких клеток к знаку (к столбику или табличке) — «подъехал».
pub const NEAR: f32 = 2.0;

/// Насколько машина (`car` — центр, обычные клетки) далеко от знака.
pub fn sign_dist(foot: Vec2, car: Vec2) -> f32 {
    (foot - car).length().min((foot - vec2(0.0, 0.8) - car).length())
}
/// Сколько знак подпрыгивает и показывает название.
pub const POP: f32 = 1.6;

/// Что ищем и что уже показали.
pub struct Find {
    pub kind: Pic,
    /// У какого знака стоит машина (номер в `town.layout.signs`).
    near: Option<usize>,
    /// Подпрыгивающие знаки: номер и сколько уже прыгает.
    pub pops: Vec<(usize, f32)>,
}

/// Что случилось за кадр.
#[derive(PartialEq, Eq, Debug)]
pub enum FindEvent {
    Nothing,
    /// Подъехал не к тому знаку.
    Wrong,
    /// Нашёл.
    Found,
}

/// Полное название знака и номер его вопроса в `QUESTIONS` («Где знак
/// «…»?»).
pub fn sign_question(kind: Pic) -> Option<(usize, &'static str)> {
    QUESTIONS.iter().enumerate().find_map(|(i, (q, pics))| {
        let name = q.strip_prefix("Где знак «")?.strip_suffix("»?")?;
        (pics[0] == kind).then_some((i, name))
    })
}

/// Какой знак искать: из тех, что есть в городке (и у которых есть
/// вопрос), такой, чей ближайший столбик подальше от машины и не под
/// подсказкой наверху. Знаков меньше двух — искать нечего (`None`).
pub fn pick_target(town: &fire::Town, car: IVec2) -> Option<Pic> {
    let signs = &town.layout.signs;
    if signs.len() < 2 {
        return None;
    }
    let car = car.as_vec2() + vec2(0.5, 0.5);
    let mut kinds: Vec<(Pic, f32)> = Vec::new();
    for (foot, k) in signs {
        if sign_question(*k).is_none() {
            continue;
        }
        // Под подсказкой (верхние ряды) — как будто далеко не бывает.
        let d = if foot.y < 5.0 { 0.0 } else { (*foot - car).length() };
        match kinds.iter_mut().find(|(p, _)| p == k) {
            Some(e) => e.1 = e.1.min(d),
            None => kinds.push((*k, d)),
        }
    }
    let far: Vec<Pic> = kinds.iter().filter(|(_, d)| *d >= 6.0).map(|(k, _)| *k).collect();
    if far.is_empty() {
        return kinds.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map(|(k, _)| *k);
    }
    Some(far[rand::gen_range(0, far.len())])
}

impl Find {
    pub fn new(kind: Pic) -> Self {
        Self { kind, near: None, pops: Vec::new() }
    }
}

impl Chase {
    /// Номер вопроса после сюжета: у «Найди знак» — про найденный знак.
    pub fn question(&self) -> Option<usize> {
        match &self.find {
            Some(f) => sign_question(f.kind).map(|(i, _)| i),
            None => self.crime.question(),
        }
    }

    /// Шаг поиска: `cc` — центр машины (пиксели).
    pub fn find_step(&mut self, cc: Vec2, ts: f32, dt: f32) -> FindEvent {
        let Some(f) = &mut self.find else { return FindEvent::Nothing };
        for p in f.pops.iter_mut() {
            p.1 += dt;
        }
        f.pops.retain(|p| p.1 < POP);
        let car = cc / ts;
        // Ближайший знак, к которому подъехали (столбик и табличка).
        let near = self.town.layout.signs.iter().enumerate()
            .map(|(i, (foot, _))| (i, sign_dist(*foot, car)))
            .filter(|(_, d)| *d < NEAR)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i);
        let was = std::mem::replace(&mut f.near, near);
        let Some(i) = near else { return FindEvent::Nothing };
        if was == Some(i) {
            return FindEvent::Nothing;
        }
        f.pops.retain(|p| p.0 != i);
        f.pops.push((i, 0.0));
        if self.town.layout.signs[i].1 == f.kind {
            FindEvent::Found
        } else {
            FindEvent::Wrong
        }
    }

    /// Ближайший нужный знак (пиксели, табличка) — для стрелки-подсказки.
    pub fn find_target(&self, cc: Vec2, ts: f32) -> Option<Vec2> {
        let f = self.find.as_ref()?;
        self.town.layout.signs.iter()
            .filter(|(_, k)| *k == f.kind)
            .map(|(foot, _)| (*foot - vec2(0.0, 1.0)) * ts)
            .min_by(|a, b| (*a - cc).length().total_cmp(&(*b - cc).length()))
    }
}

/// Подсказка сверху: какой знак ищем; сам знак — крупно на рамке справа,
/// под картой, чтобы ребёнок знал, как он выглядит.
pub fn find_hint(kind: Pic, field: Vec2, ts: f32) {
    let name = sign_question(kind).map_or("", |(_, n)| n);
    hint(&format!("Найди знак «{name}»!"), field, ts);
    let c = vec2(field.x + ts * 2.0, ts * 6.6);
    draw_circle(c.x, c.y, ts * 1.75, Color::new(1.0, 1.0, 1.0, 0.9));
    signs::sign(c + vec2(0.0, ts * 0.35), ts * 3.8, kind);
}

/// Подпрыгнувшие знаки: знак крупно над столбиком и название; нужный —
/// с зелёным кругом.
pub fn draw_find(ch: &Chase, ts: f32) {
    let Some(f) = &ch.find else { return };
    for (i, t) in &f.pops {
        let (foot, kind) = ch.town.layout.signs[*i];
        let up = (t / POP * std::f32::consts::PI * 3.0).sin().abs() * ts * 0.5 * (1.0 - t / POP);
        let p = foot * ts - vec2(0.0, ts * 1.6 + up);
        let good = kind == f.kind;
        let ring = if good { Color::new(0.3, 0.9, 0.4, 0.9) } else { Color::new(1.0, 1.0, 1.0, 0.85) };
        draw_circle(p.x, p.y, ts * 1.2, ring);
        signs::sign(p + vec2(0.0, ts * 0.25), ts * 2.6, kind);
        let name = sign_question(kind).map_or(kind.word(), |(_, n)| n);
        let fs = ts * 0.7;
        let d = measure_text_nice(name, None, fs as u16, 1.0);
        let fw = (town::GRID * town::CELL) as f32 * ts;
        let x = (p.x - d.width / 2.0).clamp(ts * 0.2, fw - d.width - ts * 0.2);
        let y = (p.y - ts * 1.45).max(d.height + ts * 0.2);
        draw_rectangle(x - ts * 0.2, y - d.offset_y - ts * 0.1, d.width + ts * 0.4, d.height + ts * 0.25, Color::new(0.0, 0.0, 0.0, 0.7));
        draw_text_nice(name, x, y, fs, if good { Color::new(0.5, 1.0, 0.6, 1.0) } else { WHITE });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// В двухстах городках: к каждому знаку можно подъехать по улице, у
    /// каждого знака городка есть свой вопрос, а «Найди знак» почти всегда
    /// находит, что искать.
    #[test]
    fn signs_reachable_and_asked() {
        let mut found = 0;
        for _ in 0..200 {
            let town = fire::Town::quiet();
            let l = &town.layout;
            // Где может быть центр машины: середины улиц и между ними.
            let mut spots = Vec::new();
            for i in 0..town::GRID * town::GRID {
                let c = ivec2(i % town::GRID, i / town::GRID);
                if !l.road(c) {
                    continue;
                }
                let m = (c * town::CELL).as_vec2() + vec2(1.0, 1.0);
                spots.push(m);
                for d in l.road_dirs(c) {
                    for k in 1..4 {
                        spots.push(m + d.vector().as_vec2() * k as f32 * 0.5);
                    }
                }
            }
            for (foot, kind) in &l.signs {
                assert!(spots.iter().any(|s| sign_dist(*foot, *s) < NEAR - 0.2), "к знаку {kind:?} не подъехать");
                assert!(sign_question(*kind).is_some(), "нет вопроса про {kind:?}");
            }
            match pick_target(&town, ivec2(13, 13)) {
                Some(kind) => {
                    assert!(l.signs.iter().any(|(_, k)| *k == kind));
                    found += 1;
                }
                None => assert!(l.signs.len() < 2),
            }
        }
        // Почти всегда есть что искать (иначе — обычный воришка).
        assert!(found >= 180, "есть что искать только в {found} из 200");
    }

    /// Подъехал к чужому знаку — «не тот» (один раз, пока стоишь рядом), к
    /// нужному — «нашёл»; вопрос — про этот знак.
    #[test]
    fn find_sign_wrong_then_found() {
        let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < 26 && t.y < 26;
        // (В редком городке знаков меньше двух — тогда берём другой.)
        let mut ch = (0..50)
            .map(|_| Chase::new(26, 26, ivec2(13, 13), 25.0, fire::Town::quiet(), &free, Crime::FindSign))
            .find(|c| c.find.is_some())
            .expect("ищем знак");
        let kind = ch.find.as_ref().unwrap().kind;
        assert!(ch.thieves.is_empty());
        let ts = 32.0;
        let signs = ch.town.layout.signs.clone();
        let wrong = signs.iter().find(|(_, k)| *k != kind).expect("есть другой знак");
        let at = |foot: Vec2| (foot + vec2(0.0, 0.3)) * ts;
        assert_eq!(ch.find_step(at(wrong.0), ts, 0.1), FindEvent::Wrong);
        assert_eq!(ch.find_step(at(wrong.0), ts, 0.1), FindEvent::Nothing);
        assert_eq!(ch.find_step(vec2(-100.0, -100.0), ts, 0.1), FindEvent::Nothing);
        let right = signs.iter().find(|(_, k)| *k == kind).unwrap();
        assert_eq!(ch.find_step(at(right.0), ts, 0.1), FindEvent::Found);
        let q = ch.question().expect("вопрос про знак");
        assert_eq!(QUESTIONS[q].1[0], kind);
    }
}
