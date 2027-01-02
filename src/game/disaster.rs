//! «Беда» (стихийное бедствие, на колесе «Спасателей»): в одном городке
//! ребёнок по очереди работает всеми тремя профессиями — сначала пожарный, потом врач
//! (отвезти пострадавшего в больницу), потом полицейский. Машина меняется
//! сама, в начале каждого дела — надпись «Теперь ты врач!». За каждое
//! дело — монетка; в конце один вопрос «Какой номер у пожарных?» (112).
//!
//! Всё спокойно: никто не пострадал всерьёз — ушибся, надышался дыма и
//! т. п., врач отвозит в больницу. Бедствия идут по очереди (колода
//! `session.disasters`).
//!
//! Бедствия: большой пожар, землетрясение, наводнение, ураган.

use macroquad::prelude::*;
use super::fire::{self, Scene, Town};
use super::town::Lot;

/// Вид бедствия.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Disaster {
    /// Горят дома: пожарный тушит, врач везёт надышавшегося дымом в
    /// больницу, полиция ставит конусы — перекрывает улицу у пожара.
    BigFire,
    /// Земля мягко трясётся, у домиков трещины, загорелись два дома.
    /// Пожарный тушит, врач везёт ушибившего ногу в больницу, полиция
    /// находит потерявшегося малыша и отвозит к маме.
    Earthquake,
    /// Улицы залило водой. Пожарный откачивает лужи, врач везёт
    /// замёрзшего (укрыт пледом) в больницу, полиция забирает семью с
    /// крыши и отвозит в безопасное место.
    Flood,
    /// Дует ветер, летят листья, на дорогах упавшие деревья. Пожарный
    /// оттаскивает деревья, врач везёт ушибленного веткой в больницу,
    /// полицейский регулирует перекрёсток, где ураган выключил светофор.
    Hurricane,
}

/// Что делает полицейский в «Беде».
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PoliceJob {
    /// Перекрыть улицу конусами.
    Cones,
    /// Найти малыша и отвезти к маме (как сюжет «Потерялся»).
    Lost,
    /// Забрать семью с крыши и отвезти в безопасное место.
    Roof,
    /// Регулировщик на перекрёстке без светофора.
    Controller,
}

impl Disaster {
    pub const ALL: [Disaster; 4] = [Disaster::BigFire, Disaster::Earthquake, Disaster::Flood, Disaster::Hurricane];

    /// Название (в начале выезда).
    pub fn name(self) -> &'static str {
        match self {
            Disaster::BigFire => "Большой пожар!",
            Disaster::Earthquake => "Землетрясение!",
            Disaster::Flood => "Наводнение!",
            Disaster::Hurricane => "Ураган!",
        }
    }

    /// Что делает полицейский.
    pub fn police(self) -> PoliceJob {
        match self {
            Disaster::BigFire => PoliceJob::Cones,
            Disaster::Earthquake => PoliceJob::Lost,
            Disaster::Flood => PoliceJob::Roof,
            Disaster::Hurricane => PoliceJob::Controller,
        }
    }

    /// Городок для пожарного: какой пожар и что ещё случилось.
    pub fn town(self, time: f32) -> Town {
        let mut town = Town::new(time, self.fire_scene());
        if self == Disaster::Earthquake {
            // Загорелись два дома (не пять), у пяти домиков — трещины.
            town.pending = 1;
            let mut homes: Vec<usize> = (0..town.houses.len()).filter(|&i| town.houses[i].lot() == Lot::Home && town.houses[i].fire <= 0.0).collect();
            for i in (1..homes.len()).rev() {
                homes.swap(i, rand::gen_range(0, i + 1));
            }
            town.cracks = homes.into_iter().take(5).collect();
        }
        if self == Disaster::Flood {
            // Пожаров нет — лужи на улицах.
            for h in town.houses.iter_mut() {
                h.fire = 0.0;
            }
            town.pending = 0;
            town.flood = Some(fire::Flood::place(&town.layout));
        }
        if self == Disaster::Hurricane {
            // Пожаров нет — упавшие деревья на дорогах.
            for h in town.houses.iter_mut() {
                h.fire = 0.0;
            }
            town.pending = 0;
            town.flood = Some(fire::Flood::place_trees(&town.layout));
        }
        town
    }

    /// Ураган: ветер и листья у пожарного (сколько секунд).
    pub fn wind(self) -> f32 {
        if self == Disaster::Hurricane { 8.0 } else { 0.0 }
    }

    /// Землетрясение: экран трясётся в начале (сколько секунд).
    pub fn shake(self) -> f32 {
        if self == Disaster::Earthquake { 2.2 } else { 0.0 }
    }

    /// Какой пожар у пожарного.
    pub fn fire_scene(self) -> Scene {
        match self {
            Disaster::BigFire | Disaster::Earthquake | Disaster::Flood | Disaster::Hurricane => Scene::Houses,
        }
    }

    /// Надпись в начале дела (строки): 0 — пожарный, 1 — врач, 2 —
    /// полицейский. У пожарного сначала само бедствие, ниже — «Ты —
    /// пожарный».
    pub fn intro(self, stage: usize) -> Vec<&'static str> {
        match stage {
            0 => vec![self.name(), "Ты — пожарный"],
            1 => vec!["Теперь ты врач!"],
            _ => vec!["Теперь ты полицейский!"],
        }
    }
}

/// Сколько видов бедствия.
pub const DISASTERS: usize = Disaster::ALL.len();

/// Сколько показывать надпись в начале дела.
pub const INTRO: f32 = 2.5;

/// Вопрос в конце — номер в `fire::QUESTIONS` («Какой номер у
/// пожарных?», ответ 112).
pub const QUESTION: usize = 4;

/// Где был пожар (середина горевших домов, обычные клетки); не горело
/// ничего — середина поля.
pub fn fire_center(town: &Town) -> Vec2 {
    let hit: Vec<Vec2> = town.houses.iter()
        .filter(|h| h.out.is_some() || h.burnt.is_some() || h.hp < 1.0)
        .map(|h| h.b.tile.as_vec2() + h.b.size.as_vec2() / 2.0)
        .collect();
    if hit.is_empty() {
        return vec2(13.0, 13.0);
    }
    hit.iter().fold(Vec2::ZERO, |a, b| a + *b) / hit.len() as f32
}

/// К кому едет врач: целый жилой домик поближе к пожару (номер в
/// `town.houses`).
pub fn doctor_target(town: &Town) -> usize {
    let c = fire_center(town);
    let mid = |i: usize| {
        let b = &town.houses[i].b;
        b.tile.as_vec2() + b.size.as_vec2() / 2.0
    };
    let homes: Vec<usize> = (0..town.houses.len()).filter(|&i| town.houses[i].lot() == Lot::Home && town.houses[i].burnt.is_none()).collect();
    homes.iter().copied()
        .filter(|&i| (mid(i) - c).length() > 3.0)
        .min_by(|a, b| (mid(*a) - c).length().total_cmp(&(mid(*b) - c).length()))
        .or_else(|| homes.first().copied())
        .unwrap_or(0)
}

/// Ветер: летящие листья и полоски ветра поверх поля, к концу `left`
/// стихает (`t` — время).
pub fn draw_wind(field: Vec2, ts: f32, t: f32, k: f32) {
    let k = k.clamp(0.0, 1.0);
    for i in 0..26 {
        let seed = i as f32 * 7.31;
        let x = ((t * (0.35 + (i % 5) as f32 * 0.05) + seed * 0.13).fract()) * (field.x + ts * 4.0) - ts * 2.0;
        let y = ((seed * 0.37).fract() * field.y) + (t * 3.0 + seed).sin() * ts * 0.8;
        let a = t * 6.0 + seed;
        let col = if i % 3 == 0 { Color::new(0.85, 0.6, 0.2, 0.9 * k) } else { Color::new(0.45, 0.65, 0.3, 0.9 * k) };
        let d = vec2(a.cos(), a.sin()) * ts * 0.45;
        draw_triangle(vec2(x, y) - d, vec2(x, y) + d, vec2(x, y) + vec2(-d.y, d.x) * 0.6, col);
    }
    for i in 0..6 {
        let seed = i as f32 * 3.7;
        let x = ((t * 0.8 + seed * 0.21).fract()) * (field.x + ts * 8.0) - ts * 4.0;
        let y = (seed * 0.41).fract() * field.y;
        draw_line(x, y, x + ts * 3.0, y, ts * 0.06, Color::new(1.0, 1.0, 1.0, 0.35 * k));
    }
}

/// Значок «Беды»: огонёк, красный крест и значок полиции вместе.
pub fn draw_icon(c: Vec2, s: f32, t: f32) {
    fire::draw_fire_icon(c + vec2(0.0, -s * 0.2), s * 0.55, t);
    super::doctor::draw_red_cross(c + vec2(-s * 0.24, s * 0.22), s * 0.42);
    super::police::draw_badge(c + vec2(s * 0.24, s * 0.22), s * 0.42);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Землетрясение: горит один дом и загорится ещё один (не пять), у
    /// пяти целых домиков трещины; у большого пожара трещин нет.
    #[test]
    fn earthquake_town() {
        for _ in 0..30 {
            let t = Disaster::Earthquake.town(60.0);
            assert_eq!(t.pending, 1);
            assert_eq!(t.cracks.len(), 5);
            for &i in &t.cracks {
                assert_eq!(t.houses[i].lot(), Lot::Home);
                assert!(t.houses[i].fire <= 0.0);
            }
            assert_eq!(t.houses.iter().filter(|h| h.fire > 0.0).count(), 1);
            let f = Disaster::BigFire.town(60.0);
            assert!(f.cracks.is_empty());
            assert!(f.flood.is_none());
            // Наводнение: ни одного пожара, есть лужи.
            let w = Disaster::Flood.town(60.0);
            assert!(w.houses.iter().all(|h| h.fire <= 0.0));
            assert_eq!(w.pending, 0);
            assert!(w.flood.as_ref().is_some_and(|f| !f.dry() && !f.trees));
            // Ураган: ни одного пожара, на дорогах деревья.
            let u = Disaster::Hurricane.town(60.0);
            assert!(u.houses.iter().all(|h| h.fire <= 0.0));
            assert!(u.flood.as_ref().is_some_and(|f| !f.dry() && f.trees));
            assert_eq!(Disaster::Hurricane.police(), PoliceJob::Controller);
            assert_eq!(Disaster::Earthquake.police(), PoliceJob::Lost);
        }
    }
}
