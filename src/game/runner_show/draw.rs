//! Зверята: рисование — игры, подсказки, салки, колесо (вынесено из
//! runner_show.rs без изменений).

use super::*;

impl Game {
    /// Нарисовать салки (поверх карты; танков в это время не видно).
    pub(crate) fn draw_run(&self, r: &RunShow) {
        let ts = self.tile_size;
        let field = vec2(self.map.width as f32, self.map.height as f32) * ts;
        if let Some(w) = &r.wheel {
            self.draw_wheel(w, field);
            return;
        }
        if let Some(h) = &r.hedge {
            h.draw(ts);
            let msg: Vec<&str> = if r.t < READY {
                vec!["Собери жучков и иди домой!", "Замри или спрячься в листьях"]
            } else if h.home_t.is_some() {
                vec!["Ёжик дома!", "Сова не заметила — молодец!"]
            } else if h.lost.is_some_and(|l| l > 0.6) {
                vec!["Сова поймала ёжика!", "Замри, когда свет рядом"]
            } else {
                vec![]
            };
            self.draw_run_msg(&msg, field);
            return;
        }
        if let Some(d) = &r.duck {
            // Машины заезжают за край — обрезаем по полю.
            let cam = super::super::hud::game_camera(ts, self.map.width, self.map.height);
            super::super::worlds::clip_to_field(&cam, field);
            d.draw(ts);
            super::super::worlds::unclip();
            let msg: Vec<&str> = if r.t < READY {
                vec!["Догони маму, утёнок!", "Переходи дорогу по зебре"]
            } else if d.home_t.is_some() {
                vec!["Утёнок с мамой!", "Только по зебре — молодец!"]
            } else if d.lost.is_some_and(|l| l > 0.6) {
                vec!["Машина сбила утёнка!", "Переходи только по зебре"]
            } else {
                vec![]
            };
            self.draw_run_msg(&msg, field);
            return;
        }
        if let Some(c) = &r.cheese {
            c.draw(ts, r.t);
            let msg: Vec<&str> = if r.t < READY {
                vec!["Собери сыр, пока кот спит!", "Около кота — шажок и замри"]
            } else if c.home_t.is_some() {
                vec!["Мышка дома с сыром!", "Кот даже не проснулся!"]
            } else if c.lost.is_some_and(|l| l > 0.6) {
                vec!["Кот проснулся и поймал мышку!", "Около кота — шажок и замри"]
            } else {
                vec![]
            };
            self.draw_run_msg(&msg, field);
            return;
        }
        if let Some(b) = &r.bee {
            // Тучки выплывают из-за края — обрезаем по полю.
            let cam = super::super::hud::game_camera(ts, self.map.width, self.map.height);
            super::super::worlds::clip_to_field(&cam, field);
            b.draw(ts);
            super::super::worlds::unclip();
            let msg: Vec<&str> = if r.t < READY {
                vec!["Собери пыльцу и лети в улей!", "От капель прячься под листьями"]
            } else if b.home_t.is_some() {
                if b.hits == 0 { vec!["Пчёлка дома!", "Ни одна капля не попала!"] } else { vec!["Пчёлка дома!"] }
            } else if b.lost.is_some_and(|l| l > 0.6) {
                vec!["Пчёлка совсем промокла!", "От капель прячься под листьями"]
            } else {
                vec![]
            };
            self.draw_run_msg(&msg, field);
            return;
        }
        if let Some(f) = &r.fish {
            f.draw(ts);
            let msg: Vec<&str> = if r.t < READY {
                vec!["Собери корм и плыви домой!", "Прячься в водорослях"]
            } else if f.home_t.is_some() {
                vec!["Рыбка дома!", "Большая рыба не догнала!"]
            } else if f.lost.is_some_and(|l| l > 0.6) {
                vec!["Большая рыба поймала рыбку!", "Прячься в водорослях"]
            } else {
                vec![]
            };
            self.draw_run_msg(&msg, field);
            return;
        }
        self.draw_chase(r, field);
    }

    /// Заголовок (жёлтый, крупно) и подсказка (белым) посередине поля.
    pub(super) fn draw_run_msg(&self, msg: &[&str], field: Vec2) {
        let ts = self.tile_size;
        {
            for (k, m) in msg.iter().enumerate() {
                let size = if k == 0 { ts * 1.6 } else { ts * 1.0 };
                let d = measure_text_nice(m, None, size as u16, 1.0);
                let (x, y) = (field.x / 2.0 - d.width / 2.0, field.y * 0.45 + k as f32 * ts * 1.8);
                draw_rectangle(x - ts * 0.5, y - d.offset_y - ts * 0.3, d.width + ts, d.height + ts * 0.6, Color::new(0.0, 0.0, 0.0, 0.6));
                draw_text_nice(m, x, y, size, if k == 0 { YELLOW } else { WHITE });
            }
        }
    }

    /// Салки: кошка и мышка, звёздочки, надписи, полоска времени.
    pub(super) fn draw_chase(&self, r: &RunShow, field: Vec2) {
        let ts = self.tile_size;
        let child_col = player_color(self.child);
        let other_col = match r.parent {
            Some(p) => player_color(p),
            None => Color::new(0.7, 0.7, 0.7, 1.0),
        };
        let child_cat = r.child == Animal::Cat;
        let (cat_col, mouse_col) = if child_cat { (child_col, other_col) } else { (other_col, child_col) };
        let playing = r.end.is_none() && r.t >= READY;
        let cp = r.cat.pos(ts);
        let mp = r.mouse.pos(ts);
        // Мышка (пока не поймали и не убежала в норку).
        if r.end.is_none() || (!child_cat && matches!(r.end, Some((End::Escaped(_), _)))) {
            self.mirrored(mp, r.mouse.left, || draw_mouse(mp, ts * 2.6, r.t, playing && r.mouse.moving(), mouse_col));
        }
        if let (Some((End::Escaped(at), a)), true) = (r.end, child_cat) {
            // Убежала: норка на месте мышки.
            let k = (a / AFTER).min(1.0);
            draw_ellipse(at.x, at.y + ts * 0.3, ts * 0.5, ts * 0.25, 0.0, Color::new(0.1, 0.06, 0.03, 1.0 - k));
        }
        self.mirrored(cp, r.cat.left, || draw_cat(cp, ts * 3.2, r.t, playing && r.cat.moving(), cat_col));
        if self.cat_resting(r) {
            // Кошка присела передохнуть.
            draw_text_nice("z z", cp.x + ts * 0.8, cp.y - ts * 1.2, ts * 0.9, Color::new(0.9, 0.9, 1.0, 0.9));
        }
        if let Some((End::Caught(at), a)) = r.end {
            for k in 0..10 {
                let ang = k as f32 / 10.0 * std::f32::consts::TAU;
                let p = at + vec2(ang.cos(), ang.sin()) * ts * 3.0 * a;
                draw_circle(p.x, p.y, ts * 0.2 * (1.0 - a / AFTER).max(0.0), YELLOW);
            }
        }
        // Надпись и полоска времени.
        let msg = match (r.end, child_cat) {
            (_, true) if r.t < READY => Some("Лови мышку!"),
            (_, false) if r.t < READY => Some("Убегай от кошки!"),
            (Some((End::Caught(_), _)), true) => Some("Поймал!"),
            (Some((End::Escaped(_), _)), true) => Some("Убежала в норку!"),
            (Some((End::Caught(_), _)), false) => Some("Поймала! В другой раз убежишь"),
            (Some((End::Escaped(_), _)), false) => Some("Убежала! Молодец!"),
            (None, _) => None,
        };
        if let Some(m) = msg {
            let size = ts * 1.6;
            let d = measure_text_nice(m, None, size as u16, 1.0);
            let (x, y) = (field.x / 2.0 - d.width / 2.0, field.y * 0.45);
            draw_rectangle(x - ts * 0.5, y - d.offset_y - ts * 0.3, d.width + ts, d.height + ts * 0.6, Color::new(0.0, 0.0, 0.0, 0.6));
            draw_text_nice(m, x, y, size, YELLOW);
        }
        if r.end.is_none() {
            let left = 1.0 - ((r.t - READY).max(0.0) / self.tuning.chase_time.max(1.0)).min(1.0);
            draw_rectangle(0.0, 0.0, field.x * left, ts * 0.3, Color::new(1.0, 0.8, 0.2, 0.9));
        }
    }

    /// Колесо: пастельные сектора со зверьками, стрелка сверху; внизу —
    /// что нажимать. Остановилось — большая картинка «Ты — …!».
    pub(super) fn draw_wheel(&self, w: &Wheel, field: Vec2) {
        let ts = self.tile_size;
        draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.1, 0.12, 0.18, 0.85));
        let c = vec2(field.x / 2.0, field.y * 0.46);
        let rad = ts * 8.0;
        let step = std::f32::consts::TAU / SECTORS as f32;
        let tint = |a: Animal| match a {
            Animal::Cat => Color::new(0.98, 0.84, 0.66, 1.0),
            Animal::Mouse => Color::new(0.8, 0.84, 0.92, 1.0),
            Animal::Hedgehog => Color::new(0.8, 0.9, 0.76, 1.0),
            Animal::Duckling => Color::new(0.98, 0.93, 0.7, 1.0),
            Animal::CheeseMouse => Color::new(0.95, 0.88, 0.95, 1.0),
            Animal::Bee => Color::new(0.82, 0.9, 0.98, 1.0),
            Animal::Fish => Color::new(0.76, 0.92, 0.9, 1.0),
        };
        if let Stage::Result(a, _) = w.stage {
            // Итог: зверёк крупно и что делать.
            let who = if self.runner_parent() { "папы" } else { "кошки" };
            let (pic, title, task) = match a {
                Animal::Cat => (Animal::Cat, "Ты — кошка!", if self.runner_parent() { "Догони папу!".to_string() } else { "Догони мышку!".to_string() }),
                Animal::Mouse => (Animal::Mouse, "Ты — мышка!", format!("Убегай от {who}!")),
                Animal::Hedgehog => (Animal::Hedgehog, "Ты — ёжик!", "Собери жучков, прячься от совы!".to_string()),
                Animal::Duckling => (Animal::Duckling, "Ты — утёнок!", "Догони маму, переходи по зебре!".to_string()),
                Animal::CheeseMouse => (Animal::CheeseMouse, "Ты — мышка-воришка!", "Собери сыр, пока кот спит!".to_string()),
                Animal::Bee => (Animal::Bee, "Ты — пчёлка!", "Собери пыльцу, спрячься от дождя!".to_string()),
                Animal::Fish => (Animal::Fish, "Ты — рыбка!", "Собери корм, прячься в водорослях!".to_string()),
            };
            draw_circle(c.x, c.y, rad * 0.75, tint(pic));
            match pic {
                Animal::Cat => draw_cat(c, ts * 8.0, w.t, false, player_color(self.child)),
                Animal::Mouse => draw_mouse(c, ts * 7.0, w.t, false, player_color(self.child)),
                Animal::Hedgehog => draw_hedgehog(c, ts * 7.0, false, false),
                Animal::Duckling => draw_duck(c, ts * 7.5, false, w.t, false),
                Animal::CheeseMouse => {
                    draw_mouse(c, ts * 7.0, w.t, false, player_color(self.child));
                    draw_cheese(c + vec2(ts * 3.0, ts * 1.5), ts * 3.0);
                }
                Animal::Bee => draw_bee(c, ts * 8.0, w.t, false, false),
                Animal::Fish => draw_fish(c, ts * 8.0, Color::new(1.0, 0.6, 0.2, 1.0), false, w.t),
            }
            for (k, (text, size)) in [(title, 1.8), (task.as_str(), 1.3)].iter().enumerate() {
                let fs = ts * size;
                let d = measure_text_nice(text, None, fs as u16, 1.0);
                let y = c.y + rad * 0.85 + ts * 1.2 + k as f32 * ts * 2.0;
                draw_text_nice(text, field.x / 2.0 - d.width / 2.0, y, fs, if k == 0 { YELLOW } else { WHITE });
            }
            return;
        }
        for k in 0..SECTORS {
            let a0 = w.angle + k as f32 * step;
            let col = tint(sector_animal(k));
            let n = 16;
            for j in 0..n {
                let t0 = a0 + step * j as f32 / n as f32;
                let t1 = a0 + step * (j + 1) as f32 / n as f32;
                draw_triangle(c, c + Vec2::from_angle(t0) * rad, c + Vec2::from_angle(t1) * rad, col);
            }
            let e = c + Vec2::from_angle(a0) * rad;
            draw_line(c.x, c.y, e.x, e.y, 3.0, Color::new(0.35, 0.35, 0.4, 1.0));
            let m = c + Vec2::from_angle(a0 + step / 2.0) * rad * 0.62;
            match sector_animal(k) {
                Animal::Cat => draw_cat(m, ts * 3.0, 0.0, false, Color::new(0.6, 0.6, 0.65, 1.0)),
                Animal::Mouse => draw_mouse(m, ts * 2.6, 0.0, false, Color::new(0.6, 0.6, 0.65, 1.0)),
                Animal::Hedgehog => draw_hedgehog(m, ts * 2.4, false, false),
                Animal::Duckling => draw_duck(m, ts * 2.4, false, 0.0, false),
                Animal::CheeseMouse => {
                    draw_mouse(m, ts * 2.2, 0.0, false, Color::new(0.6, 0.6, 0.65, 1.0));
                    draw_cheese(m + vec2(ts * 0.9, ts * 0.5), ts * 1.0);
                }
                Animal::Bee => draw_bee(m, ts * 2.6, 0.0, false, false),
                Animal::Fish => draw_fish(m, ts * 2.6, Color::new(1.0, 0.6, 0.2, 1.0), false, 0.0),
            }
        }
        draw_circle_lines(c.x, c.y, rad, 4.0, Color::new(0.35, 0.35, 0.4, 1.0));
        draw_circle(c.x, c.y, ts * 0.7, Color::new(0.35, 0.35, 0.4, 1.0));
        // Стрелка сверху — показывает вниз, на сектор.
        let tip = c - vec2(0.0, rad - ts * 0.6);
        draw_triangle(tip, tip + vec2(-ts * 0.8, -ts * 1.6), tip + vec2(ts * 0.8, -ts * 1.6), Color::new(0.9, 0.3, 0.25, 1.0));
        let hint = match w.stage {
            Stage::Wait => "Нажми выстрел — крути!",
            Stage::Spin(_) => "Нажми ещё раз — стоп!",
            _ => "",
        };
        if !hint.is_empty() {
            let fs = ts * 1.2;
            let d = measure_text_nice(hint, None, fs as u16, 1.0);
            draw_text_nice(hint, field.x / 2.0 - d.width / 2.0, c.y + rad + ts * 2.2, fs, WHITE);
        }
    }
}
