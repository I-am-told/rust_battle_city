//! Пожарный: рисование городка с пожаром (вынесено из fire.rs без
//! изменений) — дома, огонь, шкалы, развалины, гидранты, вода, стрелки,
//! машина, пожарная часть, пожарный.

use super::*;

/// Городок: улицы и здания (town.rs), огонь и дым, капли, пар.
pub fn draw_town(town: &Town, field: Vec2, ts: f32, t: f32) {
    town::draw_ground(&town.layout, field, ts);
    if let Some(f) = &town.flood {
        draw_puddles(f, ts, t);
    }
    if let Some(f) = &town.field {
        draw_field(f, ts, t);
    }
    for h in &town.houses {
        let r = h.rect(ts);
        // Огонь и дымок — по меньшей стороне здания.
        let (x, y, s) = (r.x + (r.w - r.w.min(r.h)) / 2.0, r.y + (r.h - r.w.min(r.h)) / 2.0, r.w.min(r.h));
        if let Some(b) = h.burnt {
            draw_ruins(h, r, ts, b);
            continue;
        }
        // Высокий дом рисуется сам (окна, огонь сверху).
        if town.tower.is_some_and(|i| std::ptr::eq(h, &town.houses[i])) {
            draw_tower(h, r, ts, t);
            if let Some(o) = h.out.filter(|o| *o < 1.5) {
                let p = top_of(r, ts);
                for k in 0..5 {
                    let a = k as f32 * 1.26 + o * 2.0;
                    let q = p + vec2(a.cos(), a.sin()) * s * (0.3 + o * 0.3);
                    draw_circle(q.x, q.y, s * 0.03 * (1.5 - o), YELLOW);
                }
            }
            continue;
        }
        town::draw_building(&h.b, r, ts);
        draw_damage(h, r, ts);
        if town.cracks.iter().any(|&i| std::ptr::eq(h, &town.houses[i])) {
            draw_cracks(r, ts);
        }
        if h.fire > 0.0 {
            // Крыша в саже, сверху огонь.
            draw_rectangle(r.x + ts * 0.25, r.y + ts * 0.25, r.w - ts * 0.5, r.h - ts * 0.5, Color::new(0.15, 0.1, 0.08, 0.45 * h.fire.min(1.0) + 0.2));
            draw_fire(vec2(x + s * 0.5, y + s * 0.7), s * (0.6 + 0.6 * h.fire), h.fire, t + x * 0.01);
        } else if let Some(o) = h.out {
            // Потушили: белый дымок вверх и звёздочки.
            if o < 1.5 {
                for k in 0..3 {
                    let u = (o + k as f32 * 0.3) / 1.5;
                    draw_circle(x + s * (0.4 + 0.1 * k as f32), y - u * s * 0.5, s * 0.08 * (1.0 + u), Color::new(0.9, 0.9, 0.9, 0.6 * (1.0 - u)));
                }
                for k in 0..5 {
                    let a = k as f32 * 1.26 + o * 2.0;
                    let q = vec2(x + s * 0.5, y + s * 0.5) + vec2(a.cos(), a.sin()) * s * (0.3 + o * 0.3);
                    draw_circle(q.x, q.y, s * 0.03 * (1.5 - o), YELLOW);
                }
            }
        }
    }
    // Гидранты — только у пожарного (полицейскому и врачу они ни к чему).
    if town.left > 0.0 || town.done.is_some() {
        for h in &town.layout.hydrants {
            draw_hydrant(*h * ts, ts);
        }
    }
    // «Дым в доме»: дым, флажок, люди.
    draw_smoke(town, ts, t);
    // «Горит машина»: бочка с пеной и машина.
    if let Some(b) = town.barrel {
        draw_barrel(b, ts, t);
    }
    for c in town.car.iter().chain(town.bins.iter()) {
        draw_car_fire(c, ts, t);
    }
    for d in &town.drops {
        if d.foam {
            draw_circle(d.pos.x, d.pos.y, ts * 0.26, Color::new(1.0, 1.0, 1.0, 0.95));
        } else {
            draw_circle(d.pos.x, d.pos.y, ts * 0.18, Color::new(0.45, 0.75, 1.0, 0.9));
        }
    }
    for (p, a) in &town.steam {
        draw_circle(p.x, p.y - a * ts, ts * 0.3 * (1.0 + a * 2.0), Color::new(1.0, 1.0, 1.0, 0.5 * (1.0 - a / 0.6)));
    }
    // Шкалы «сколько ещё простоит» — над горящими, поверх огня.
    for (i, h) in town.houses.iter().enumerate().filter(|(_, h)| h.fire > 0.0) {
        let r = if town.tower == Some(i) { tall(h.rect(ts), ts) } else { h.rect(ts) };
        draw_hp_bar(h, r, ts);
    }
    for b in town.bins.iter().filter(|b| b.fire > 0.0) {
        bar(b.hp, b.rect(ts), ts);
    }
    if let Some(f) = town.flood.as_ref().filter(|f| !f.dry()) {
        let m = if f.trees {
            format!("Убери деревья: подъедь и держи выстрел. Осталось: {}", f.puddles.len())
        } else {
            format!("Откачай лужи: подъедь и держи выстрел. Осталось: {}", f.puddles.len())
        };
        banner(&m, field, ts, Color::new(0.6, 0.85, 1.0, 1.0));
    }
    let bins_left = town.bins.iter().filter(|b| b.fire > 0.0).count();
    if bins_left > 0 {
        banner(&format!("Во дворах горят мусорные баки! Осталось: {bins_left}"), field, ts, Color::new(1.0, 0.85, 0.5, 1.0));
    }
    if let Some(s) = town.smoke.as_ref().filter(|s| s.inside > 0) {
        let m = format!("В доме дым! Подъедь и держи выстрел — выводи людей. Внутри: {}", s.inside);
        banner(&m, field, ts, Color::new(1.0, 0.85, 0.5, 1.0));
    }
    if let Some(f) = town.field.as_ref().filter(|f| f.burning() > 0 || f.reached > 0.0) {
        let m = if f.reached > 0.0 {
            "Огонь дошёл до дома! Туши скорее!"
        } else if f.heli.is_some() {
            "Горит лес! Подъедь ближе к огню — вертолёт сбросит воду"
        } else {
            "Горит трава! Туши с краю — не пускай огонь к домам"
        };
        banner(m, field, ts, Color::new(1.0, 0.85, 0.5, 1.0));
    }
    if let Some(r) = &town.rescue {
        let burning = town.tower.is_some_and(|i| town.houses[i].fire > 0.0);
        let cat = r.tree.is_some();
        let tip = match r.kid {
            Kid::Window if cat => Some("Котёнок на дереве! Подъедь и держи выстрел — лестница"),
            Kid::Window => Some("В окне ребёнок! Подъедь и держи выстрел — лестница"),
            Kid::InCar if cat => Some("Отвези котёнка хозяйке!"),
            Kid::InCar => Some("Отвези ребёнка к маме!"),
            Kid::Home(_) if burning && !town.ladder_up() => Some("Теперь потуши дом!"),
            _ => None,
        };
        if let Some(m) = tip {
            banner(m, field, ts, Color::new(1.0, 0.85, 0.5, 1.0));
        }
    } else if town.tower.is_some_and(|i| town.houses[i].fire > 0.0) {
        let tip = if town.high > 0.0 {
            Some("Не достать — нужна лестница!")
        } else if !town.ladder_up() {
            Some("Высокий дом! Подъедь вплотную и держи выстрел — лестница")
        } else {
            None
        };
        if let Some(m) = tip {
            banner(m, field, ts, Color::new(1.0, 0.85, 0.5, 1.0));
        }
    }
    if let Some(c) = town.car.as_ref().filter(|c| c.fire > 0.0) {
        bar(c.hp, c.rect(ts), ts);
        // Подсказка: пока пены нет — «нужна пена»; лили водой — «водой нельзя».
        let tip = if town.wrong > 0.0 {
            Some("Водой машину не потушить! Нужна пена")
        } else if !town.foam {
            Some("Горит машина! Её тушат пеной — возьми пену")
        } else {
            None
        };
        if let Some(m) = tip {
            banner(m, field, ts, Color::new(1.0, 0.85, 0.5, 1.0));
        }
    }
    // Пожар позади («Беда») — без значков и итоговой надписи.
    if town.after {
        return;
    }
    // Ряд значков пожаров сверху.
    draw_fire_row(town, field, ts, t);
    if town.done.is_some() {
        let lost = town.burnt();
        let car_lost = town.car.as_ref().is_some_and(|c| c.burnt.is_some());
        let msg = if town.flood.as_ref().is_some_and(|f| f.trees) && !town.helped {
            "Дороги свободны! Молодец!".to_string()
        } else if town.flood.is_some() && !town.helped {
            "Откачал всю воду! Молодец!".to_string()
        } else if town.helped {
            "Приехала подмога!".to_string()
        } else if car_lost {
            "Машина сгорела".to_string()
        } else if lost > 0 && town.scene == Scene::Tower {
            "Дом сгорел".to_string()
        } else if lost > 0 {
            format!("Сгорело домиков: {lost}")
        } else if town.skipped {
            "Потушили!".to_string()
        } else if town.scene == Scene::Car {
            "Потушил машину пеной! Молодец!".to_string()
        } else if town.scene == Scene::Tower {
            "Потушил высокий дом! Молодец!".to_string()
        } else if town.scene == Scene::Rescue {
            "Спас ребёнка и потушил дом! Молодец!".to_string()
        } else if town.scene == Scene::Grass {
            "Остановил огонь в поле! Молодец!".to_string()
        } else if town.scene == Scene::Forest {
            "Потушили лес вместе с вертолётом! Молодец!".to_string()
        } else if town.scene == Scene::Kitten {
            "Котёнок дома! Молодец!".to_string()
        } else if town.scene == Scene::Smoke {
            "Все вышли из дыма! Молодец!".to_string()
        } else if town.scene == Scene::Bins && town.missed > 0 {
            format!("Сгорело баков: {}", town.missed)
        } else if town.scene == Scene::Bins {
            "Потушил все баки! Молодец!".to_string()
        } else {
            let saved = town.houses.iter().filter(|h| h.out.is_some()).count();
            if saved == FIRES as usize {
                format!("Потушил все {FIRES} домиков! Молодец!")
            } else {
                "Потушил все пожары! Молодец!".to_string()
            }
        };
        crate::ui_text::draw_banner(&msg, field.x, field.y * 0.45, 90.0, ts * 1.5, Color::new(0.5, 0.9, 1.0, 1.0), 0.5);
    }
}

/// Трещины на стене домика (землетрясение): тонкие ломаные линии на
/// стене (снизу, где окна) и одна на крыше.
fn draw_cracks(r: Rect, ts: f32) {
    let col = Color::new(0.25, 0.2, 0.18, 0.9);
    for (x0, y0, k, n) in [(0.22f32, 0.58f32, 1.0f32, 3), (0.78, 0.6, -1.0, 3), (0.55, 0.12, 1.0, 2)] {
        let mut p = vec2(r.x + r.w * x0, r.y + r.h * y0);
        for j in 0..n {
            let q = p + vec2(k * if j % 2 == 0 { 0.14 } else { -0.08 } * ts, ts * 0.2);
            draw_line(p.x, p.y, q.x, q.y, ts * 0.045, col);
            p = q;
        }
    }
}

/// Сверху по центру: значок на каждый пожар — потушенный (зелёный домик
/// с галочкой), горящий (красный домик с огоньком), ещё не начавшийся
/// (серый домик).
pub(super) fn draw_fire_row(town: &Town, field: Vec2, ts: f32, t: f32) {
    let saved = town.houses.iter().filter(|h| h.out.is_some() && !h.missed).count();
    // Не потушенные ребёнком: сгоревшие и потушенные подмогой.
    let lost = town.missed as usize;
    let burning = town.burning();
    let total = saved + lost + burning + town.pending as usize;
    if total == 0 {
        return;
    }
    let step = ts * 2.2;
    let x0 = field.x / 2.0 - step * (total as f32 - 1.0) / 2.0;
    let y = ts * 1.6;
    draw_rectangle(x0 - step * 0.6, y - ts * 1.0, step * total as f32 + step * 0.2, ts * 2.0, Color::new(0.0, 0.0, 0.0, 0.45));
    for i in 0..total {
        let c = vec2(x0 + i as f32 * step, y);
        let burning_from = saved + lost;
        if (saved..burning_from).contains(&i) {
            // Сгоревший: чёрные развалины.
            let dark = Color::new(0.2, 0.2, 0.22, 1.0);
            draw_rectangle(c.x - ts * 0.55, c.y + ts * 0.3, ts * 1.1, ts * 0.3, dark);
            draw_rectangle(c.x - ts * 0.5, c.y - ts * 0.1, ts * 0.3, ts * 0.45, dark);
            draw_rectangle(c.x + ts * 0.15, c.y + ts * 0.05, ts * 0.35, ts * 0.3, dark);
            continue;
        }
        let (body, roof) = if i < saved {
            (Color::new(0.4, 0.85, 0.4, 1.0), Color::new(0.2, 0.6, 0.25, 1.0))
        } else if i < burning_from + burning {
            (Color::new(1.0, 0.45, 0.3, 1.0), Color::new(0.8, 0.15, 0.1, 1.0))
        } else {
            (Color::new(0.55, 0.55, 0.55, 1.0), Color::new(0.4, 0.4, 0.4, 1.0))
        };
        draw_rectangle(c.x - ts * 0.5, c.y - ts * 0.1, ts, ts * 0.7, body);
        draw_triangle(c + vec2(-ts * 0.7, -ts * 0.05), c + vec2(ts * 0.7, -ts * 0.05), c + vec2(0.0, -ts * 0.7), roof);
        if i < saved {
            draw_line(c.x - ts * 0.3, c.y + ts * 0.2, c.x - ts * 0.05, c.y + ts * 0.45, ts * 0.15, WHITE);
            draw_line(c.x - ts * 0.05, c.y + ts * 0.45, c.x + ts * 0.35, c.y - ts * 0.05, ts * 0.15, WHITE);
        } else if i < burning_from + burning {
            draw_fire(c + vec2(0.0, ts * 0.5), ts * 0.9, 1.0, t + i as f32);
        }
    }
}

/// Надпись-подсказка над полем (под рядом значков).
fn banner(m: &str, field: Vec2, ts: f32, col: Color) {
    let full = measure_text_nice(m, None, 44, 1.0).width;
    let fs = 44.0 * ((field.x - ts * 3.0) / full).min(1.0);
    let d = measure_text_nice(m, None, fs as u16, 1.0);
    let (x, y) = (field.x / 2.0 - d.width / 2.0, ts * 4.2);
    draw_rectangle(x - ts * 0.4, y - d.offset_y - ts * 0.25, d.width + ts * 0.8, d.height + ts * 0.5, Color::new(0.0, 0.0, 0.0, 0.6));
    draw_text_nice(m, x, y, fs, col);
}

/// Шкала над горящим домиком: сколько он ещё простоит (зелёная → красная).
pub(super) fn draw_hp_bar(h: &House, r: Rect, ts: f32) {
    bar(h.hp, r, ts);
}

/// Шкала «сколько ещё простоит» над прямоугольником `r`.
fn bar(hp: f32, r: Rect, ts: f32) {
    let (w, hh) = ((r.w * 0.8).max(ts * 2.6), ts * 0.45);
    let (x, y) = (r.x + (r.w - w) / 2.0, r.y - hh - ts * 0.15);
    draw_rectangle(x - 2.0, y - 2.0, w + 4.0, hh + 4.0, Color::new(0.0, 0.0, 0.0, 0.75));
    let k = hp.clamp(0.0, 1.0);
    let col = Color::new(1.0 - k * 0.7, 0.25 + k * 0.6, 0.2, 1.0);
    draw_rectangle(x, y, w * k, hh, col);
}

/// Следы огня на доме: чем меньше осталось, тем темнее; потом трещины и
/// провалы в крыше. Потушенный так и остаётся «подпорченным».
pub(super) fn draw_damage(h: &House, r: Rect, ts: f32) {
    let k = 1.0 - h.hp.clamp(0.0, 1.0);
    if k <= 0.0 {
        return;
    }
    let inner = Rect::new(r.x + ts * 0.25, r.y + ts * 0.25, r.w - ts * 0.5, r.h - ts * 0.5);
    draw_rectangle(inner.x, inner.y, inner.w, inner.h, Color::new(0.1, 0.07, 0.05, 0.5 * k));
    let crack = Color::new(0.08, 0.05, 0.04, 1.0);
    if k > 0.35 {
        let c = inner.center();
        draw_line(inner.x + inner.w * 0.2, inner.y + inner.h * 0.3, c.x, c.y, ts * 0.1, crack);
        draw_line(c.x, c.y, inner.x + inner.w * 0.35, inner.y + inner.h * 0.8, ts * 0.1, crack);
        draw_line(c.x, c.y, inner.x + inner.w * 0.8, inner.y + inner.h * 0.45, ts * 0.08, crack);
    }
    if k > 0.65 {
        // Провалы крыши.
        draw_rectangle(inner.x + inner.w * 0.55, inner.y + inner.h * 0.15, inner.w * 0.25, inner.h * 0.3, Color::new(0.05, 0.03, 0.02, 1.0));
        draw_rectangle(inner.x + inner.w * 0.15, inner.y + inner.h * 0.55, inner.w * 0.2, inner.h * 0.25, Color::new(0.05, 0.03, 0.02, 1.0));
    }
}

/// Сгоревший домик: чёрное пятно, обломки, первые секунды — дымок.
pub(super) fn draw_ruins(h: &House, r: Rect, ts: f32, since: f32) {
    let inner = Rect::new(r.x + ts * 0.2, r.y + ts * 0.2, r.w - ts * 0.4, r.h - ts * 0.4);
    draw_rectangle(inner.x, inner.y, inner.w, inner.h, Color::new(0.22, 0.2, 0.19, 1.0));
    // Обломки — всегда одни и те же для этого дома.
    let seed = (h.b.tile.x * 31 + h.b.tile.y * 17) as f32;
    for k in 0..7 {
        let u = ((seed + k as f32 * 3.7).sin() * 0.5 + 0.5) * 0.8 + 0.05;
        let v = ((seed * 1.3 + k as f32 * 2.3).cos() * 0.5 + 0.5) * 0.8 + 0.05;
        let (w, hh) = (ts * (0.5 + 0.4 * ((k % 3) as f32)), ts * (0.3 + 0.2 * ((k % 2) as f32)));
        let col = if k % 2 == 0 { Color::new(0.1, 0.09, 0.09, 1.0) } else { Color::new(0.4, 0.33, 0.28, 1.0) };
        draw_rectangle(inner.x + inner.w * u - w / 2.0, inner.y + inner.h * v - hh / 2.0, w, hh, col);
    }
    if since < 4.0 {
        let c = inner.center();
        for k in 0..3 {
            let u = ((since + k as f32 * 0.5) % 1.5) / 1.5;
            draw_circle(c.x + ts * 0.3 * k as f32 - ts * 0.3, c.y - u * ts * 2.0, ts * (0.3 + 0.4 * u), Color::new(0.4, 0.4, 0.42, 0.5 * (1.0 - u) * (1.0 - since / 4.0)));
        }
    }
}

/// Гидрант сверху: красная тумба с крышкой и двумя патрубками.
pub(super) fn draw_hydrant(c: Vec2, ts: f32) {
    let red = Color::new(0.9, 0.15, 0.12, 1.0);
    draw_circle(c.x + ts * 0.08, c.y + ts * 0.1, ts * 0.32, Color::new(0.0, 0.0, 0.0, 0.3));
    draw_rectangle(c.x - ts * 0.42, c.y - ts * 0.1, ts * 0.84, ts * 0.2, Color::new(0.7, 0.1, 0.08, 1.0));
    draw_circle(c.x, c.y, ts * 0.3, red);
    draw_circle(c.x, c.y, ts * 0.17, Color::new(1.0, 0.45, 0.4, 1.0));
    draw_circle(c.x, c.y, ts * 0.07, Color::new(0.5, 0.05, 0.05, 1.0));
}

/// Бак у машины: шланг к гидранту при заправке, полоска воды над машиной
/// и «Вода кончилась — к гидранту!».
pub fn draw_water(town: &Town, car: Vec2, ts: f32, t: f32) {
    if town.refilling {
        let h = match town.barrel {
            Some(b) if town.foam => b * ts,
            _ => town.nearest_hydrant(car, ts),
        };
        draw_line(h.x, h.y, car.x, car.y, ts * 0.16, Color::new(0.85, 0.85, 0.2, 1.0));
        for k in 0..4 {
            let u = (t * 2.0 + k as f32 / 4.0) % 1.0;
            let p = h.lerp(car, u);
            draw_circle(p.x, p.y, ts * 0.1, if town.foam { WHITE } else { Color::new(0.45, 0.75, 1.0, 1.0) });
        }
    }
    // Полоска над машиной.
    let (w, hh) = (ts * 1.8, ts * 0.28);
    let p = car - vec2(w / 2.0, ts * 1.55);
    draw_rectangle(p.x - 2.0, p.y - 2.0, w + 4.0, hh + 4.0, Color::new(0.0, 0.0, 0.0, 0.6));
    let col = if town.water < 0.25 {
        Color::new(1.0, 0.45, 0.3, 1.0)
    } else if town.foam {
        Color::new(0.95, 0.95, 0.95, 1.0)
    } else {
        Color::new(0.35, 0.7, 1.0, 1.0)
    };
    draw_rectangle(p.x, p.y, w * town.water, hh, col);
    let msg = if town.refilling && town.foam {
        Some(("Заправка пеной…", Color::new(1.0, 1.0, 1.0, 1.0)))
    } else if town.refilling {
        Some(("Заправка водой…", Color::new(0.6, 0.85, 1.0, 1.0)))
    } else if town.foam && (town.dry > 0.0 || (town.water <= 0.0 && town.done.is_none())) {
        Some(("Пена кончилась — к бочке!", Color::new(1.0, 0.6, 0.4, 1.0)))
    } else if town.dry > 0.0 || (town.water <= 0.0 && town.done.is_none() && town.car.is_none()) {
        Some(("Вода кончилась — к гидранту!", Color::new(1.0, 0.6, 0.4, 1.0)))
    } else {
        None
    };
    if let Some((m, c)) = msg {
        let d = measure_text_nice(m, None, 32, 1.0);
        let q = vec2(car.x - d.width / 2.0, p.y - ts * 0.55);
        draw_rectangle(q.x - ts * 0.2, q.y - d.offset_y - ts * 0.12, d.width + ts * 0.4, d.height + ts * 0.24, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_text_nice(m, q.x, q.y, 32.0, c);
    }
}

/// Стрелка у машины (`from`) к ближайшему горящему домику.
pub fn draw_hint_arrow(town: &Town, from: Vec2, ts: f32, t: f32) {
    if town.done.is_some() {
        return;
    }
    // «Спасти ребёнка»: ребёнок в машине — к маме.
    if let Some(r) = town.rescue.as_ref().filter(|r| r.kid == Kid::InCar) {
        draw_arrow(from, r.mom * ts, ts, t);
        return;
    }
    // Дым: пока внутри люди — к дому.
    if let Some(s) = town.smoke.as_ref().filter(|s| s.inside > 0) {
        draw_arrow(from, town.houses[s.house].rect(ts).center(), ts, t);
        return;
    }
    // Котёнок ещё на дереве — к дереву.
    if let (Some(r), Some((rect, _))) = (&town.rescue, town.ladder_target(ts)) {
        if r.tree.is_some() && r.kid == Kid::Window {
            draw_arrow(from, rect.center(), ts, t);
            return;
        }
    }
    // «Горит машина»: нет пены (или кончилась) — к бочке, есть — к машине.
    if let (Some(car), Some(b)) = (&town.car, town.barrel) {
        if car.fire > 0.0 {
            if (!town.foam || town.water <= 0.02) && !town.refilling {
                draw_arrow(from, b * ts, ts, t);
            } else if town.foam {
                draw_arrow(from, car.at * ts, ts, t);
            }
        }
        return;
    }
    // Воды нет — к гидранту.
    if town.water <= 0.02 && !town.refilling {
        draw_arrow(from, town.nearest_hydrant(from, ts), ts, t);
        return;
    }
    let centre = |h: &House| h.rect(ts).center();
    let house = town.houses.iter().filter(|h| h.fire > 0.0).map(centre).min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()));
    // Трава: ближайший огонь — дом или клетка травы.
    let grass = town.field.as_ref().and_then(|f| f.nearest(from, ts));
    let bin = town.bins.iter().filter(|b| b.fire > 0.0).map(|b| b.at * ts).min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()));
    let target = [house, grass, bin].into_iter().flatten().min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()));
    let Some(target) = target else { return };
    draw_arrow(from, target, ts, t);
}

/// Стрелка у машины (`from`) в сторону `to` (если цель близко — нет).
pub fn draw_arrow(from: Vec2, to: Vec2, ts: f32, t: f32) {
    let d = to - from;
    if d.length() < ts * 5.0 {
        return;
    }
    let dir = d.normalize();
    let n = vec2(-dir.y, dir.x);
    let bob = (t * 6.0).sin() * ts * 0.3;
    let tip = from + dir * (ts * 3.2 + bob);
    let col = Color::new(1.0, 0.9, 0.2, 0.95);
    let base = tip - dir * ts * 1.6;
    let neck = tip - dir * ts * 0.4;
    draw_line(base.x, base.y, neck.x, neck.y, ts * 0.35, col);
    draw_triangle(tip, tip - dir * ts * 0.8 + n * ts * 0.6, tip - dir * ts * 0.8 - n * ts * 0.6, col);
}

/// Язычки пламени (`c` — низ огня, `s` — высота).
pub(super) fn draw_fire(c: Vec2, s: f32, k: f32, t: f32) {
    // Дым сверху.
    for i in 0..3 {
        let u = (t * 0.6 + i as f32 / 3.0) % 1.0;
        draw_circle(c.x + (t * 2.0 + i as f32).sin() * s * 0.1, c.y - s * (0.6 + u * 0.6), s * (0.12 + u * 0.15), Color::new(0.3, 0.3, 0.3, 0.45 * (1.0 - u) * k));
    }
    for (col, w) in [(Color::new(1.0, 0.3, 0.1, 0.95), 1.0f32), (Color::new(1.0, 0.65, 0.1, 0.95), 0.7), (Color::new(1.0, 0.95, 0.4, 0.95), 0.4)] {
        for j in 0..3 {
            let x = (j as f32 - 1.0) * s * 0.18 * w;
            let h = s * w * (0.5 + 0.15 * (t * 9.0 + j as f32 * 2.0).sin());
            draw_triangle(vec2(c.x + x - s * 0.15 * w, c.y), vec2(c.x + x + s * 0.15 * w, c.y), vec2(c.x + x + (t * 7.0 + j as f32).sin() * s * 0.05, c.y - h), col);
        }
    }
}

/// Пожарная машина сверху (`angle` 0 — носом вверх): красная, с
/// лестницей и мигалкой.
pub fn draw_firetruck(c: Vec2, len: f32, angle: f32, t: f32) {
    let (sn, cs) = angle.sin_cos();
    let p = |x: f32, y: f32| c + vec2(x * cs - y * sn, x * sn + y * cs) * len;
    let quad = |a: (f32, f32), b: (f32, f32), col: Color| {
        draw_triangle(p(a.0, a.1), p(b.0, a.1), p(b.0, b.1), col);
        draw_triangle(p(a.0, a.1), p(a.0, b.1), p(b.0, b.1), col);
    };
    for (x, y) in [(-0.27, -0.3), (0.27, -0.3), (-0.27, 0.15), (0.27, 0.15), (-0.27, 0.35), (0.27, 0.35)] {
        quad((x - 0.05, y - 0.07), (x + 0.05, y + 0.07), Color::new(0.15, 0.15, 0.15, 1.0));
    }
    quad((-0.25, -0.5), (0.25, 0.5), Color::new(0.9, 0.12, 0.1, 1.0));
    quad((-0.21, -0.44), (0.21, -0.3), Color::new(0.5, 0.8, 1.0, 1.0));
    // Лестница.
    let grey = Color::new(0.85, 0.85, 0.85, 1.0);
    quad((-0.12, -0.15), (-0.08, 0.45), grey);
    quad((0.08, -0.15), (0.12, 0.45), grey);
    for k in 0..6 {
        let y = -0.12 + k as f32 * 0.1;
        quad((-0.1, y), (0.1, y + 0.025), grey);
    }
    let on = (t * 6.0) as i32 % 2 == 0;
    quad((-0.16, -0.27), (-0.02, -0.2), if on { Color::new(0.3, 0.5, 1.0, 1.0) } else { Color::new(0.1, 0.15, 0.4, 1.0) });
    quad((0.02, -0.27), (0.16, -0.2), if on { Color::new(0.1, 0.15, 0.4, 1.0) } else { Color::new(0.3, 0.5, 1.0, 1.0) });
}

/// Значок бонуса: красная каска пожарного.
pub fn draw_fire_icon(c: Vec2, s: f32, t: f32) {
    draw_fire(c + vec2(0.0, s * 0.42), s * 0.75, 1.0, t);
    let red = Color::new(0.9, 0.12, 0.1, 1.0);
    draw_circle(c.x, c.y + s * 0.08, s * 0.24, red);
    draw_rectangle(c.x - s * 0.36, c.y + s * 0.08, s * 0.72, s * 0.08, red);
    draw_rectangle(c.x - s * 0.04, c.y - s * 0.17, s * 0.08, s * 0.25, Color::new(1.0, 0.85, 0.2, 1.0));
}

/// Фон вопроса: пожарная часть — тёмно-красная стена, плитка на полу.
pub fn draw_station(field: Vec2, ts: f32) {
    draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.24, 0.08, 0.07, 1.0));
    let floor = field.y * 0.62;
    let cell = ts * 2.0;
    let mut y = floor;
    let mut j = 0;
    while y < field.y {
        let mut x = 0.0;
        let mut i = 0;
        while x < field.x {
            let col = if (i + j) % 2 == 0 { Color::new(0.3, 0.12, 0.1, 1.0) } else { Color::new(0.26, 0.1, 0.08, 1.0) };
            draw_rectangle(x, y, cell.min(field.x - x), cell.min(field.y - y), col);
            x += cell;
            i += 1;
        }
        y += cell;
        j += 1;
    }
    draw_rectangle(0.0, floor - ts * 0.15, field.x, ts * 0.15, Color::new(0.45, 0.2, 0.15, 1.0));
}

/// Картинка к вопросу (вверху): пожарный в каске.
pub fn draw_fireman(c: Vec2, s: f32, happy: bool) {
    draw_kid(c, s, false, if happy { 1 } else { 0 }, 0.0, false, Color::new(0.25, 0.25, 0.3, 1.0), Color::new(0.98, 0.8, 0.65, 1.0));
    let h = c + vec2(0.0, -s * 0.36);
    let red = Color::new(0.9, 0.12, 0.1, 1.0);
    draw_circle(h.x, h.y, s * 0.11, red);
    draw_rectangle(h.x - s * 0.17, h.y, s * 0.34, s * 0.04, red);
    draw_rectangle(h.x - s * 0.02, h.y - s * 0.1, s * 0.04, s * 0.1, Color::new(1.0, 0.85, 0.2, 1.0));
    for k in [-0.1f32, 0.0, 0.1] {
        draw_rectangle(c.x + k * s - s * 0.03, c.y + s * 0.02, s * 0.06, s * 0.02, Color::new(1.0, 0.9, 0.2, 1.0));
    }
}
