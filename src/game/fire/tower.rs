//! Пожарный: «Высокий дом». Горит верхний этаж высокого дома. Снизу
//! струя не достаёт («Не достать — нужна лестница!»). Надо подъехать
//! вплотную и держать выстрел — машина поднимает лестницу; лестница
//! поднята — выстрел льёт воду сверху, прямо в окна верхнего этажа.
//! Отъехал — лестница складывается. Не тушить — дом сгорает (штраф).

use super::*;

/// Высокий дом сгорает совсем за столько секунд.
pub const TOWER_BURN: f32 = 45.0;
/// Лестницу можно поставить, если центр машины не дальше стольких клеток
/// от стены дома.
pub const LADDER_REACH: f32 = 2.6;
/// Лестница поднимается за столько секунд (пока держат выстрел).
pub const LADDER_TIME: f32 = 1.5;
/// Сколько огня в секунду гасит струя с лестницы.
const HOSE: f32 = 0.35;

/// Какое здание — высокий дом: самое большое из тех, что горят.
pub fn pick_tower(houses: &[House]) -> Option<usize> {
    (0..houses.len()).filter(|&i| houses[i].lot().burns()).max_by_key(|&i| houses[i].b.size.x * houses[i].b.size.y)
}

/// Точка `p` ближе `reach` к прямоугольнику `r` (пиксели).
pub fn near_rect(r: Rect, p: Vec2, reach: f32) -> bool {
    let q = vec2(p.x.clamp(r.x, r.x + r.w), p.y.clamp(r.y, r.y + r.h));
    (q - p).length() < reach
}

/// Как высокий дом выглядит: выше своего участка (тянется вверх на
/// `RISE` клеток), чтобы было видно, что он высокий.
pub fn tall(r: Rect, ts: f32) -> Rect {
    Rect::new(r.x, r.y - RISE * ts, r.w, r.h + RISE * ts)
}

/// Насколько клеток высокий дом выше своего участка.
const RISE: f32 = 2.5;

/// Где на высоком доме огонь (верхний этаж), пиксели; `r` — участок.
pub fn top_of(r: Rect, ts: f32) -> Vec2 {
    let r = tall(r, ts);
    vec2(r.x + r.w / 2.0, r.y + ts * 1.0)
}

impl Town {
    /// Лестница: у высокого дома и держат выстрел — поднимается; отъехал
    /// — складывается. Вернуть: сейчас поднимают (струи пока нет).
    pub fn ladder_step(&mut self, car: Vec2, held: bool, dt: f32, ts: f32) -> bool {
        self.hosing = false;
        self.high = (self.high - dt).max(0.0);
        let Some((rect, _)) = self.ladder_target(ts) else { return false };
        let near = near_rect(rect, car, LADDER_REACH * ts);
        let burnt = self.tower.is_some_and(|i| self.houses[i].burnt.is_some());
        if !near || burnt {
            self.ladder = (self.ladder - dt * 2.0).max(0.0);
            return false;
        }
        if held && self.ladder < 1.0 && self.done.is_none() {
            self.ladder = (self.ladder + dt / LADDER_TIME).min(1.0);
            return true;
        }
        false
    }

    /// Лестница поднята.
    pub fn ladder_up(&self) -> bool {
        self.ladder >= 1.0
    }

    /// Струя с лестницы — в верхний этаж высокого дома.
    pub fn hose_top(&mut self, dt: f32, ts: f32) {
        let Some(i) = self.tower else { return };
        self.hosing = true;
        let h = &mut self.houses[i];
        if h.fire > 0.0 {
            h.fire = (h.fire - HOSE * dt).max(0.0);
            let p = top_of(h.rect(ts), ts) + vec2(rand::gen_range(-1.0, 1.0), rand::gen_range(-0.5, 0.5)) * ts;
            self.steam.push((p, 0.0));
            if h.fire <= 0.0 {
                h.out = Some(0.0);
            }
        }
    }
}

/// Высокий дом «чуть сбоку»: тень (дом высокий), стена с окнами в
/// несколько этажей, плоская крыша; горит — окна верхнего этажа
/// оранжевые, сверху огонь.
pub fn draw_tower(h: &House, lot: Rect, ts: f32, t: f32) {
    let r = tall(lot, ts);
    draw_rectangle(r.x + ts * 0.5, r.y + ts * 0.5, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.3));
    let wall = Color::new(0.78, 0.8, 0.86, 1.0);
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.5, 0.52, 0.6, 1.0));
    draw_rectangle(r.x + ts * 0.1, r.y + ts * 0.1, r.w - ts * 0.2, r.h - ts * 0.2, wall);
    // Крыша — полоса сверху.
    draw_rectangle(r.x, r.y, r.w, ts * 0.35, Color::new(0.4, 0.42, 0.5, 1.0));
    // Окна: этажи сверху вниз.
    let floors = ((r.h / (ts * 0.7)) as i32).clamp(3, 7);
    let cols = ((r.w / (ts * 0.8)) as i32).clamp(2, 8);
    let k = 1.0 - h.hp.clamp(0.0, 1.0);
    for f in 0..floors {
        for c in 0..cols {
            let (w, hh) = (r.w / cols as f32 * 0.5, (r.h - ts * 0.5) / floors as f32 * 0.5);
            let x = r.x + (c as f32 + 0.25) * r.w / cols as f32;
            let y = r.y + ts * 0.45 + (f as f32 + 0.25) * (r.h - ts * 0.5) / floors as f32;
            let burning = h.fire > 0.0 && f == 0;
            let col = if burning {
                Color::new(1.0, 0.55 + 0.2 * (t * 7.0 + c as f32).sin(), 0.15, 1.0)
            } else {
                Color::new(0.5, 0.72, 0.92, 1.0)
            };
            draw_rectangle(x, y, w, hh, col);
        }
    }
    if k > 0.0 {
        draw_rectangle(r.x, r.y, r.w, r.h * 0.45, Color::new(0.1, 0.07, 0.05, 0.5 * k));
    }
    if h.fire > 0.0 {
        let s = r.w.min(r.h);
        draw_fire(top_of(lot, ts), s * (0.5 + 0.5 * h.fire), h.fire, t);
    }
}

/// Лестница от машины к верхнему этажу: выдвигается на долю `k`;
/// поднята и льют — струя из её конца в окна.
pub fn draw_ladder(town: &Town, car: Vec2, ts: f32, t: f32) {
    let Some((_, top)) = town.ladder_target(ts) else { return };
    if town.ladder <= 0.0 {
        return;
    }
    let tip = car.lerp(top, town.ladder);
    let d = (tip - car).normalize_or_zero();
    let side = vec2(-d.y, d.x) * ts * 0.28;
    let col = Color::new(0.85, 0.85, 0.88, 1.0);
    draw_line(car.x + side.x, car.y + side.y, tip.x + side.x, tip.y + side.y, ts * 0.12, col);
    draw_line(car.x - side.x, car.y - side.y, tip.x - side.x, tip.y - side.y, ts * 0.12, col);
    let n = ((tip - car).length() / (ts * 0.45)) as i32;
    for k in 1..=n {
        let p = car + d * k as f32 * ts * 0.45;
        draw_line(p.x + side.x, p.y + side.y, p.x - side.x, p.y - side.y, ts * 0.08, col);
    }
    if town.hosing {
        for k in 0..6 {
            let u = (t * 3.0 + k as f32 / 6.0) % 1.0;
            let p = tip.lerp(top, u) + vec2((t * 9.0 + k as f32).sin(), 0.0) * ts * 0.2;
            draw_circle(p.x, p.y, ts * 0.2, Color::new(0.45, 0.75, 1.0, 0.9));
        }
    }
}
