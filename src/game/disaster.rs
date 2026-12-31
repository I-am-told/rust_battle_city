//! Бонус «Беда» (стихийное бедствие): в одном городке ребёнок по очереди
//! работает всеми тремя профессиями — сначала пожарный, потом врач
//! (отвезти пострадавшего в больницу), потом полицейский. Машина меняется
//! сама, в начале каждого дела — надпись «Теперь ты врач!». За каждое
//! дело — монетка; в конце один вопрос «Какой номер у пожарных?» (112).
//!
//! Всё спокойно: никто не пострадал всерьёз — ушибся, надышался дыма и
//! т. п., врач отвозит в больницу. Бедствия идут по очереди (колода
//! `session.disasters`).
//!
//! Сделаны «Большой пожар», «Землетрясение» и «Наводнение»; ураган —
//! следующий шаг.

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
}

impl Disaster {
    pub const ALL: [Disaster; 3] = [Disaster::BigFire, Disaster::Earthquake, Disaster::Flood];

    /// Название (в начале выезда).
    pub fn name(self) -> &'static str {
        match self {
            Disaster::BigFire => "Большой пожар!",
            Disaster::Earthquake => "Землетрясение!",
            Disaster::Flood => "Наводнение!",
        }
    }

    /// Что делает полицейский.
    pub fn police(self) -> PoliceJob {
        match self {
            Disaster::BigFire => PoliceJob::Cones,
            Disaster::Earthquake => PoliceJob::Lost,
            Disaster::Flood => PoliceJob::Roof,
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
        town
    }

    /// Землетрясение: экран трясётся в начале (сколько секунд).
    pub fn shake(self) -> f32 {
        if self == Disaster::Earthquake { 2.2 } else { 0.0 }
    }

    /// Какой пожар у пожарного.
    pub fn fire_scene(self) -> Scene {
        match self {
            Disaster::BigFire | Disaster::Earthquake | Disaster::Flood => Scene::Houses,
        }
    }

    /// Надпись в начале дела: 0 — пожарный, 1 — врач, 2 — полицейский.
    pub fn intro(self, stage: usize) -> String {
        match stage {
            0 => format!("{} Ты — пожарный", self.name()),
            1 => "Теперь ты врач!".to_string(),
            _ => "Теперь ты полицейский!".to_string(),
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

/// Значок бонуса: огонёк, красный крест и значок полиции вместе.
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
            assert!(w.flood.as_ref().is_some_and(|f| !f.dry()));
            assert_eq!(Disaster::Earthquake.police(), PoliceJob::Lost);
        }
    }
}
