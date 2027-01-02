//! Ракета: рисование — сцена поездки, задание и пузыри, чёрная дыра,
//! оценка, ремень, вызов скорой, копилка, сама ракета (вынесено из
//! rocket.rs без изменений).

use super::*;

impl Game {
    /// Нарисовать сцену космоса или планеты вместо карты. true — нарисовали
    /// (основную карту и панель тогда не рисуем).
    pub(crate) fn draw_trip_scene(&self) -> bool {
        let Some(trip) = &self.trip else { return false };
        let ts = self.tile_size;
        let field = vec2(self.map.width as f32, self.map.height as f32) * ts;
        // Землетрясение: в начале пожара экран мягко трясётся (затухая).
        let shake = trip.disaster.map_or(0.0, |d| d.shake());
        let shaking = matches!(trip.phase, Phase::Fire(_)) && trip.t < shake;
        if shaking {
            let mut cam = super::super::hud::game_camera(ts, self.map.width, self.map.height);
            let k = (1.0 - trip.t / shake) * 0.012;
            let t = trip.t * 40.0;
            cam.offset += vec2(t.sin(), (t * 1.3).cos()) * k;
            set_camera(&cam);
        }
        let drawn = match &trip.phase {
            Phase::Task(task) if task.story.is_some() => {
                if let Some((i, k, t)) = task.story {
                    story::draw(i, k, t, field, ts);
                }
                true
            }
            Phase::Fire(town) => {
                let now = get_time() as f32;
                let cam = super::super::hud::game_camera(ts, self.map.width, self.map.height);
                worlds::clip_to_field(&cam, field);
                fire::draw_town(town, field, ts, now);
                let tank = &trip.tank;
                let c = tank.pos + vec2(tank.size, tank.size) / 2.0;
                if let Some(tr) = &trip.traffic {
                    tr.draw(ts);
                }
                fire::draw_firetruck(c, tank.size * 1.1, dir_angle(tank.direction), now);
                // Наводнение: шланг к луже; не качаем — стрелка к ближайшей.
                if let Some(f) = &town.flood {
                    fire::draw_hose(f, c, ts, now);
                    if f.pumping.is_none() {
                        if let Some(p) = f.nearest(c, ts) {
                            fire::draw_arrow(c, p, ts, now);
                        }
                    }
                }
                fire::draw_ladder(town, c, ts, now);
                fire::draw_rescue(town, c, ts, now);
                if let Some(f) = &town.field {
                    fire::draw_field_heli(f, field, ts, now);
                }
                fire::draw_hint_arrow(town, c, ts, now);
                if town.done.is_none() {
                    fire::draw_water(town, c, ts, now);
                }
                worlds::unclip();
                let k = (town.left / self.tuning.fire_time.max(0.01)).clamp(0.0, 1.0);
                draw_rectangle(ts, ts * 0.2, (field.x - 2.0 * ts) * k, ts * 0.3, Color::new(1.0, 0.6, 0.2, 0.9));
                true
            }
            Phase::Call(call) => {
                let now = get_time() as f32;
                let cam = super::super::hud::game_camera(ts, self.map.width, self.map.height);
                worlds::clip_to_field(&cam, field);
                fire::draw_town(&call.town, field, ts, now);
                if let Some(tr) = &trip.traffic {
                    tr.draw(ts);
                }
                // Куда ехать: мигающая рамка; у дома — больной.
                let g = call.target_rect(ts);
                let pulse = 0.5 + 0.5 * (now * 5.0).sin();
                let col = if call.to_hospital { Color::new(0.3, 1.0, 0.4, 0.5 + 0.4 * pulse) } else { Color::new(1.0, 0.9, 0.2, 0.5 + 0.4 * pulse) };
                draw_rectangle_lines(g.x - ts * 0.35, g.y - ts * 0.35, g.w + ts * 0.7, g.h + ts * 0.7, ts * (0.15 + 0.1 * pulse), col);
                if !call.to_hospital && call.arrived.is_none() {
                    // Больной лежит на коврике, над ним мигает красный крест.
                    let m = g.center() + vec2(0.0, ts * 0.35);
                    draw_rectangle(m.x - ts * 1.2, m.y - ts * 0.55, ts * 2.4, ts * 1.1, Color::new(0.95, 0.95, 1.0, 0.95));
                    doctor::draw_kid(m, ts * 2.2, call.girl, -1, std::f32::consts::FRAC_PI_2, false, Color::new(0.95, 0.5, 0.2, 1.0), Color::new(0.98, 0.8, 0.65, 1.0));
                    // Ураган: рядом сломанная ветка.
                    if trip.disaster == Some(disaster::Disaster::Hurricane) {
                        let b = m + vec2(ts * 1.4, ts * 0.2);
                        draw_line(b.x - ts * 0.5, b.y + ts * 0.2, b.x + ts * 0.5, b.y - ts * 0.2, ts * 0.14, Color::new(0.5, 0.33, 0.18, 1.0));
                        draw_circle(b.x + ts * 0.55, b.y - ts * 0.25, ts * 0.25, Color::new(0.35, 0.6, 0.3, 1.0));
                    }
                    // Наводнение: замёрз — укрыт клетчатым пледом.
                    if trip.disaster == Some(disaster::Disaster::Flood) {
                        let (x0, y0) = (m.x - ts * 0.55, m.y - ts * 0.45);
                        for i in 0..4 {
                            for j in 0..3 {
                                let col = if (i + j) % 2 == 0 { Color::new(0.8, 0.25, 0.25, 1.0) } else { Color::new(0.95, 0.85, 0.6, 1.0) };
                                draw_rectangle(x0 + i as f32 * ts * 0.3, y0 + j as f32 * ts * 0.3, ts * 0.3, ts * 0.3, col);
                            }
                        }
                    }
                    let q = g.center() - vec2(0.0, ts * (0.9 + 0.15 * pulse));
                    let red = Color::new(0.95, 0.15, 0.15, 1.0);
                    draw_circle(q.x, q.y, ts * 0.55, WHITE);
                    draw_rectangle(q.x - ts * 0.12, q.y - ts * 0.38, ts * 0.24, ts * 0.76, red);
                    draw_rectangle(q.x - ts * 0.38, q.y - ts * 0.12, ts * 0.76, ts * 0.24, red);
                }
                let tank = &trip.tank;
                let c = tank.pos + vec2(tank.size, tank.size) / 2.0;
                doctor::draw_ambulance(c, tank.size * 1.1, dir_angle(tank.direction), now);
                if call.arrived.is_none() {
                    fire::draw_arrow(c, g.center(), ts, now);
                }
                worlds::unclip();
                draw_call_hud(call, field, ts, now);
                true
            }
            Phase::Police(ch) => {
                let now = get_time() as f32;
                let cam = super::super::hud::game_camera(ts, self.map.width, self.map.height);
                worlds::clip_to_field(&cam, field);
                fire::draw_town(&ch.town, field, ts, now);
                if let Some(tr) = &trip.traffic {
                    tr.draw(ts);
                }
                let tank = &trip.tank;
                let c = tank.pos + vec2(tank.size, tank.size) / 2.0;
                if ch.crime == police::Crime::Kindergarten {
                    police::draw_kindergarten(ch, ts);
                } else {
                    police::draw_jewelry(ch, ts, now);
                }
                police::draw_find(ch, ts);
                police::draw_shop_bag(ch, ts, now);
                if let Some(cn) = &ch.cones {
                    police::draw_cones(cn, ts, now);
                }
                if let Some(l) = &ch.lost {
                    police::draw_lost(l, ts, now);
                }

                for (k, th) in ch.thieves.iter().enumerate() {
                    if th.waiting {
                        continue;
                    }
                    if ch.hidden(k, c, ts) {
                        police::draw_bush(th.m.pos(ts), ts, now + k as f32);
                    } else if ch.crime == police::Crime::Kindergarten {
                        police::draw_stranger(th.m.pos(ts), ts * 2.6, now, th.caught.is_some());
                    } else if ch.crime == police::Crime::StolenCar {
                        police::draw_stolen_car(th.m.pos(ts), th.m.dir, ts, now, th.caught.is_some());
                    } else if ch.crime == police::Crime::Speeder {
                        police::draw_speeder(th.m.pos(ts), th.m.dir, ts, now, th.caught.is_some());
                    } else {
                        police::draw_thief(th.m.pos(ts), ts * 2.6, now, th.caught.is_some());
                    }
                }
                for n in &ch.nets {
                    police::draw_net(n.0, ts);
                }
                police::draw_police_car(c, tank.size * 1.1, dir_angle(tank.direction), now);
                if ch.lost.as_ref().is_some_and(|l| l.picked && !l.home) {
                    police::draw_kid_in_car(ch.lost.as_ref().unwrap(), c, ts);
                }
                // Регулировщик — поверх машины полиции.
                if let Some(rc) = &ch.ctrl {
                    police::draw_control(rc, ts, now, ch.caught.is_some());
                    if rc.out.is_none() {
                        fire::draw_arrow(c, rc.mid() * ts, ts, now);
                    }
                }
                // Хозяин угнанной машины — поверх машины, чтобы слова читались.
                if let Some(o) = ch.owner {
                    police::draw_owner(o * ts, ts, ch.caught.is_some(), now);
                }
                // Ювелирный: пока грабитель внутри — стрелка к магазину.
                if let Some(th) = ch.thieves.iter().find(|t| t.waiting) {
                    fire::draw_arrow(c, th.m.pos(ts), ts, now);
                }
                // «Потерялся»: стрелка к малышу, потом к маме.
                if let Some(p) = ch.lost.as_ref().and_then(|l| l.goal(ts)) {
                    fire::draw_arrow(c, p, ts, now);
                }
                // «Беда»: стрелка к ближайшему месту для конуса.
                if let Some(p) = ch.cones.as_ref().and_then(|cn| cn.next_spot(c, ts)) {
                    fire::draw_arrow(c, p, ts, now);
                }
                // «Найди знак»: прошла половина времени — стрелка-подсказка.
                if ch.caught.is_none() && ch.left < ch.time * 0.5 {
                    if let Some(p) = ch.find_target(c, ts) {
                        fire::draw_arrow(c, p, ts, now);
                    }
                }
                worlds::unclip();
                police::draw_minimap(ch, c, field, ts, now);
                let kg = ch.crime == police::Crime::Kindergarten;
                if let (Some(f), None) = (&ch.find, ch.caught) {
                    police::find_hint(f.kind, field, ts);
                } else if let Some(l) = &ch.lost {
                    police::lost_hint(l, field, ts);
                } else if let (Some(cn), None) = (&ch.cones, ch.caught) {
                    police::cones_hint(cn, field, ts);
                } else if let (Some(rc), None) = (&ch.ctrl, ch.caught) {
                    police::control_hint(rc, field, ts);
                } else if ch.thieves.iter().any(|t| t.waiting) {
                    police::hint(if kg { "У детского сада незнакомец зовёт малыша! Скорее туда" } else { "Ограбили ювелирный магазин! Едь туда" }, field, ts);
                } else if ch.alarm > 0.0 && ch.caught.is_none() && ch.crime == police::Crime::StolenCar {
                    police::hint("Угнали машину! Догони красную машину", field, ts);
                } else if ch.alarm > 0.0 && ch.caught.is_none() && ch.crime == police::Crime::ShopThief {
                    police::hint("Воришка унёс сумку из магазина! Ищи его по вещам", field, ts);
                } else if ch.alarm > 0.0 && ch.caught.is_none() && ch.crime == police::Crime::Speeder {
                    police::hint("Жёлтая машина едет слишком быстро! Догони её", field, ts);
                } else if ch.alarm > 0.0 && ch.caught.is_none() {
                    police::hint(if kg { "Незнакомец убегает — догони! Малыш у воспитательницы" } else { "Грабитель убегает — догони!" }, field, ts);
                }
                if ch.caught.is_some() {
                    let msg = if ch.find.is_some() {
                        "Нашёл знак! Молодец!"
                    } else if ch.ctrl.is_some() {
                        "Молодец, регулировщик!"
                    } else if ch.cones.is_some() {
                        "Улица перекрыта! Молодец!"
                    } else if let Some(l) = ch.lost.as_ref().filter(|l| l.roof.is_some()) {
                        if l.picked { "Семья в безопасности! Молодец!" } else { "Семья в безопасности" }
                    } else if let Some(l) = &ch.lost {
                        match (l.rails.is_some(), l.picked) {
                            (false, true) => "Малыш с мамой! Молодец!",
                            (false, false) => "Мама нашла малыша",
                            (true, true) => "Собачка дома! Молодец!",
                            (true, false) => "Хозяйка нашла собачку",
                        }
                    } else if ch.crime == police::Crime::Jewelry {
                        "Поймал грабителя!"
                    } else if ch.crime == police::Crime::StolenCar {
                        "Поймал угонщика! Машина вернётся хозяину"
                    } else if ch.crime == police::Crime::Speeder {
                        "Остановил! Водитель получил штраф"
                    } else if ch.crime == police::Crime::ShopThief {
                        "Поймал воришку! Вещи вернутся в магазин"
                    } else if kg {
                        "Поймал! Малыш в безопасности"
                    } else if ch.thieves.len() > 1 {
                        "Поймал обоих!"
                    } else {
                        "Поймал!"
                    };
                    // Встреча с мамой посередине поля — надпись ниже, чтобы
                    // её не закрывать.
                    match &ch.lost {
                        Some(l) if (l.mom.y * ts - field.y * 0.45).abs() < ts * 4.0 => {
                            crate::ui_text::draw_banner(msg, field.x, field.y * 0.8, 90.0, ts * 1.5, Color::new(0.5, 0.8, 1.0, 1.0), 0.5);
                        }
                        _ => police::banner(msg, field, ts, Color::new(0.5, 0.8, 1.0, 1.0)),
                    }
                } else {
                    let k = (ch.left / ch.time.max(0.01)).clamp(0.0, 1.0);
                    draw_rectangle(ts, ts * 0.4, (field.x - 2.0 * ts) * k, ts * 0.35, Color::new(0.4, 0.6, 1.0, 0.9));
                }
                true
            }
            Phase::Task(task) if trip.job != Job::Rocket => {
                // Больница (врач) или пожарная часть: вопрос, ответы, машина
                // (верный ответ светится зелёным).
                match trip.job {
                    Job::Fire | Job::Disaster => fire::draw_station(field, ts),
                    Job::Police => police::draw_station(field, ts),
                    _ => doctor::draw_hospital(field, ts),
                }
                draw_task(task, trip.t, field, ts, self.hint, true);
                let tank = &trip.tank;
                let c = tank.pos + vec2(tank.size, tank.size) / 2.0;
                let angle = dir_angle(tank.direction);
                match trip.job {
                    Job::Fire | Job::Disaster => fire::draw_firetruck(c, tank.size * 1.1, angle, get_time() as f32),
                    Job::Police => police::draw_police_car(c, tank.size * 1.1, angle, get_time() as f32),
                    _ => doctor::draw_ambulance(c, tank.size * 1.1, angle, get_time() as f32),
                }
                if let Some(s) = task.solved {
                    draw_grade(task, s, field, ts);
                }
                true
            }
            Phase::Task(task) => {
                draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.02, 0.02, 0.08, 1.0));
                // Планета вдали растёт и уходит в сторону — пролетаем мимо.
                let (fp, fr, fc) = trip.flyby;
                if fp.z < 1.6 {
                    let c = warp_project(fp, field);
                    let rr = fr / fp.z * field.x * 0.15;
                    let a = ((1.6 - fp.z) / 0.4).min(1.0);
                    draw_circle(c.x, c.y, rr, Color::new(fc.r, fc.g, fc.b, a));
                    draw_circle(c.x - rr * 0.3, c.y - rr * 0.3, rr * 0.6, Color::new(1.0, 1.0, 1.0, 0.12 * a));
                }
                // Звёзды летят навстречу: из глубины к краям, ближе — крупнее.
                for st in &trip.warp {
                    let p = warp_project(*st, field);
                    let tail = warp_project(vec3(st.x, st.y, st.z + 0.06), field);
                    let b = (1.2 - st.z).clamp(0.0, 1.0);
                    let sz = (1.0 / st.z).clamp(0.8, 4.0);
                    draw_line(tail.x, tail.y, p.x, p.y, sz * 0.8, Color::new(0.8, 0.88, 1.0, 0.5 * b));
                    draw_circle(p.x, p.y, sz * 0.6, Color::new(1.0, 1.0, 1.0, b));
                }
                draw_task(task, trip.t, field, ts, self.hint, false);
                if let Question::Draw(i) = task.question {
                    geometry::draw_drawing(i, task.done, &task.trail, task.admire.is_some(), field, ts, trip.t);
                }
                match task.solved {
                    None => trip.tank.draw(),
                    Some(s) => {
                        draw_black_hole(task, &trip.tank, s, field, ts);
                        if s < SUCK {
                            draw_grade(task, s, field, ts);
                        }
                    }
                }
                true
            }
            Phase::Planet(pl) => {
                let now = get_time() as f32;
                let cam = super::super::hud::game_camera(ts, self.map.width, self.map.height);
                worlds::clip_to_field(&cam, field);
                match pl.place {
                    Place::Space => {
                        draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.01, 0.01, 0.04, 1.0));
                        for (p, sp, sz) in &trip.sky {
                            let q = *p * field;
                            draw_circle(q.x, q.y, sz * 0.6, Color::new(1.0, 1.0, 1.0, 0.3 + sp * 0.5));
                        }
                        draw_planet(pl, ts);
                    }
                    Place::Sky => worlds::draw_sky(&pl.decor, field, ts, now),
                    Place::Sea => worlds::draw_sea(&pl.decor, field, ts, now),
                    Place::Underground => {
                        let t = &trip.tank;
                        let head = t.pos + vec2(t.size, t.size) / 2.0;
                        worlds::draw_underground(&pl.decor, &pl.tunnel, head, t.size * 1.05, field, ts, now);
                    }
                }
                for c in &pl.coins {
                    draw_coin(*c, ts * 1.8, now);
                }
                for (k, p) in &pl.bonuses {
                    let s = self.tank_size;
                    let blink = 0.75 + 0.25 * (get_time() as f32 * 6.0).sin();
                    draw_rectangle(p.x, p.y, s, s, Color::new(0.05, 0.05, 0.1, 0.85));
                    let ac = k.accent_color();
                    draw_rectangle_lines(p.x + 1.0, p.y + 1.0, s - 2.0, s - 2.0, s * 0.05, Color::new(ac.r, ac.g, ac.b, blink));
                    draw_bonus_icon(*k, p.x + s * 0.12, p.y + s * 0.12, s * 0.76);
                }
                let tank = &trip.tank;
                let tc = tank.pos + vec2(tank.size, tank.size) / 2.0;
                let body = player_color(tank.player_slot as usize);
                for a in &pl.aliens {
                    let left = a.vel.x < 0.0;
                    match pl.place {
                        Place::Space => draw_alien(a, ts, now),
                        Place::Sky => worlds::draw_bird(a.pos, ts * 2.0, a.seed, now, left),
                        Place::Sea => worlds::draw_fish(a.pos, ts * 2.0, a.seed, now, left),
                        Place::Underground => worlds::draw_mole(a.pos, ts * 2.0, a.seed, now, left),
                    }
                }
                match pl.place {
                    Place::Space => tank.draw(),
                    Place::Sky => worlds::draw_plane(tc, tank.size * 1.15, tank.direction, body, now),
                    Place::Sea => worlds::draw_sub(tc, tank.size * 1.1, tank.direction, body, now),
                    Place::Underground => {
                        let moving = (tank.pos - tank.prev_pos).length_squared() > 0.0001;
                        worlds::draw_drill(tc, tank.size * 1.05, tank.direction, body, now, moving);
                    }
                }
                worlds::draw_crumbs(&pl.crumbs, ts);
                for (p, _) in &pl.shots {
                    draw_circle(p.x, p.y, ts * 0.16, Color::new(1.0, 1.0, 0.6, 1.0));
                }
                // Хлопок: зелёные искры, белые пёрышки или пузыри.
                let pop = match pl.place {
                    Place::Space => Color::new(0.6, 1.0, 0.4, 1.0),
                    Place::Sky => Color::new(1.0, 1.0, 1.0, 1.0),
                    Place::Sea => Color::new(0.7, 0.9, 1.0, 1.0),
                    Place::Underground => Color::new(0.5, 0.33, 0.2, 1.0),
                };
                for (p, t) in &pl.pops {
                    let k = t / 0.6;
                    for j in 0..8 {
                        let ang = j as f32 / 8.0 * std::f32::consts::TAU;
                        let q = *p + vec2(ang.cos(), ang.sin()) * ts * 1.5 * k;
                        let c = Color::new(pop.r, pop.g, pop.b, 1.0 - k);
                        if pl.place == Place::Sea {
                            draw_circle_lines(q.x, q.y, ts * 0.25 * (0.5 + k), 2.0, c);
                        } else {
                            draw_circle(q.x, q.y, ts * 0.18 * (1.0 - k), c);
                        }
                    }
                }
                for s in &pl.storms {
                    draw_storm(s, now);
                }
                worlds::unclip();
                // Сколько времени осталось — полоска сверху (без цифр).
                let k = (pl.left / self.tuning.planet_time.max(0.01)).clamp(0.0, 1.0);
                let col = if k > 0.3 { Color::new(0.4, 0.9, 1.0, 0.9) } else { Color::new(1.0, 0.4, 0.3, 0.9) };
                draw_rectangle(ts, ts * 0.4, (field.x - 2.0 * ts) * k, ts * 0.35, col);
                true
            }
            Phase::Launch | Phase::Land | Phase::Wheel(_) => false,
        };
        if matches!(trip.phase, Phase::Fire(_) | Phase::Police(_) | Phase::Call(_)) {
            draw_belt(trip, field, ts, get_time() as f32);
        }
        if shaking {
            set_camera(&super::super::hud::game_camera(ts, self.map.width, self.map.height));
        }
        // Ураган: у пожарного дует ветер, летят листья (к концу стихает).
        if let (Some(d), Phase::Fire(_)) = (trip.disaster, &trip.phase) {
            let wind = d.wind();
            if trip.t < wind {
                disaster::draw_wind(field, ts, get_time() as f32, (wind - trip.t) / 2.0);
            }
        }
        // «Беда»: в начале каждого дела — кем ты теперь.
        if let (Some(d), true) = (trip.disaster, trip.t < disaster::INTRO) {
            let stage = match trip.phase {
                Phase::Fire(_) => Some(0),
                Phase::Call(ref call) if !call.to_hospital => Some(1),
                Phase::Police(_) => Some(2),
                _ => None,
            };
            if let Some(k) = stage {
                let a = (1.0 - (trip.t - disaster::INTRO + 0.5).max(0.0) / 0.5).clamp(0.0, 1.0);
                for (i, line) in d.intro(k).iter().enumerate() {
                    crate::ui_text::draw_banner(line, field.x, field.y * 0.66 + i as f32 * 92.0, 80.0, ts * 1.5, Color::new(1.0, 0.9, 0.4, a), 0.55 * a);
                }
            }
        }
        drawn
    }

    /// Взлёт и посадка: поверх основной карты — затемнение и ракета.
    pub(crate) fn draw_trip_overlay(&self) {
        let Some(trip) = &self.trip else { return };
        let field = vec2(self.map.width as f32, self.map.height as f32) * self.tile_size;
        let (dark, path, u) = match &trip.phase {
            // «Спасатели»: колесо поверх карты.
            Phase::Wheel(w) => {
                wheel::draw_wheel(w, field, self.tile_size);
                return;
            }
            Phase::Launch => {
                let u = (trip.t / LAUNCH).clamp(0.0, 1.0);
                // Сначала карта темнеет, ракета разгоняется.
                ((trip.t / 0.8).min(1.0) * DARK, trip.up, u * u)
            }
            Phase::Land => {
                let u = (trip.t / LAND).clamp(0.0, 1.0);
                ((1.0 - u) * DARK, trip.down, 1.0 - (1.0 - u) * (1.0 - u))
            }
            _ => return,
        };
        draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.0, 0.0, 0.03, dark));
        let p = bezier(path, u);
        let ahead = bezier(path, (u + 0.02).min(1.0)) - bezier(path, (u - 0.02).max(0.0));
        let angle = ahead.y.atan2(ahead.x) + std::f32::consts::FRAC_PI_2;
        match trip.job {
            Job::Doctor => doctor::draw_ambulance(p, self.tank_size * 1.3, angle, trip.t),
            Job::Fire => fire::draw_firetruck(p, self.tank_size * 1.3, angle, trip.t),
            Job::Police => police::draw_police_car(p, self.tank_size * 1.3, angle, trip.t),
            // «Беда»: уезжает пожарная, возвращается полиция.
            Job::Disaster if matches!(trip.phase, Phase::Launch) => fire::draw_firetruck(p, self.tank_size * 1.3, angle, trip.t),
            Job::Disaster => police::draw_police_car(p, self.tank_size * 1.3, angle, trip.t),
            Job::Rocket => draw_rocket(p, self.tank_size * 1.4, angle, player_color(self.child), trip.t),
        }
    }
}

/// Чёрная дыра на месте верного ответа: растёт, вокруг крутится светящийся
/// диск, танк по спирали уменьшается и исчезает в ней, потом всё темнеет.
/// С какой попытки ответили (1 — с первой): лопнувшие неверные + 1.
/// Ремень безопасности: пока не пристегнулся — «Пристегни ремень!» с
/// картинкой (ремень и пряжка мигают); потом — «Клац! Молодец» или
/// «Штраф: не пристегнулся».
pub(super) fn draw_belt(trip: &Trip, field: Vec2, ts: f32, t: f32) {
    let text = |m: &str, y: f32, fs: f32, col: Color| {
        let d = crate::ui_text::measure_text_nice(m, None, fs as u16, 1.0);
        crate::ui_text::draw_text_nice(m, field.x / 2.0 - d.width / 2.0, y, fs, col);
    };
    if !trip.belt {
        draw_rectangle(0.0, 0.0, field.x, field.y, Color::new(0.0, 0.0, 0.0, 0.55));
        // Сиденье и ремень через грудь, пряжка мигает.
        let c = vec2(field.x / 2.0, field.y * 0.42);
        draw_rectangle(c.x - ts * 3.0, c.y - ts * 4.0, ts * 6.0, ts * 8.0, Color::new(0.35, 0.35, 0.4, 1.0));
        draw_circle(c.x, c.y - ts * 2.6, ts * 1.2, Color::new(0.98, 0.8, 0.65, 1.0));
        draw_rectangle(c.x - ts * 1.8, c.y - ts * 1.3, ts * 3.6, ts * 4.0, Color::new(0.35, 0.55, 0.95, 1.0));
        let blink = (t * 3.0).fract() < 0.6;
        let belt = if blink { Color::new(1.0, 0.85, 0.2, 1.0) } else { Color::new(0.2, 0.2, 0.2, 1.0) };
        draw_line(c.x - ts * 2.6, c.y - ts * 2.0, c.x + ts * 2.0, c.y + ts * 2.6, ts * 0.5, belt);
        draw_rectangle(c.x + ts * 1.6, c.y + ts * 2.2, ts * 1.0, ts * 0.8, Color::new(0.7, 0.7, 0.75, 1.0));
        text("Пристегни ремень!", field.y * 0.76, ts * 1.6, YELLOW);
        text("Нажми выстрел", field.y * 0.84, ts * 1.1, WHITE);
        return;
    }
    if let Some((good, s)) = trip.belt_msg {
        let a = (1.0 - (s - BELT_MSG + 0.4).max(0.0) / 0.4).clamp(0.0, 1.0);
        let (m, col) = if good { ("Клац! Пристегнулся — молодец!", Color::new(0.5, 1.0, 0.55, a)) } else { ("Штраф: не пристегнулся!", Color::new(1.0, 0.5, 0.45, a)) };
        let fs = ts * 1.2;
        let d = crate::ui_text::measure_text_nice(m, None, fs as u16, 1.0);
        draw_rectangle(field.x / 2.0 - d.width / 2.0 - ts * 0.5, field.y * 0.5 - ts * 1.4, d.width + ts, ts * 2.0, Color::new(0.0, 0.0, 0.0, 0.6 * a));
        text(m, field.y * 0.5, fs, col);
    }
}

/// Сердечко срочности и куда едем — сверху; «Приехали!» на месте.
pub(super) fn draw_call_hud(call: &Call, field: Vec2, ts: f32, t: f32) {
    let k = (call.left / CALL_TIME).clamp(0.0, 1.0);
    let text = if call.to_hospital { "Везём в больницу!" } else { "Едем к больному!" };
    let d = crate::ui_text::measure_text_nice(text, None, 40, 1.0);
    let w = d.width + ts * 3.2;
    // Сверху; если цель в верхнем ряду — снизу, чтобы её не закрывать.
    let top = call.hud_on_top(ts);
    let (x0, y0) = (field.x / 2.0 - w / 2.0, if top { ts * 0.15 } else { field.y - ts * 1.85 });
    draw_rectangle(x0, y0, w, ts * 1.7, Color::new(0.0, 0.0, 0.0, 0.55));
    // Сердечко: меньше и чаще бьётся, когда время на исходе; кончилось —
    // серое.
    let beat = 1.0 + 0.15 * (t * (5.0 + 9.0 * (1.0 - k))).sin().max(0.0);
    let size = ts * (0.35 + 0.35 * k) * beat;
    let hc = vec2(x0 + ts * 1.3, y0 + ts * 0.85);
    let col = if call.left > 0.0 { Color::new(0.95, 0.15, 0.25, 1.0) } else { Color::new(0.55, 0.55, 0.6, 1.0) };
    draw_circle(hc.x - size * 0.5, hc.y - size * 0.25, size * 0.55, col);
    draw_circle(hc.x + size * 0.5, hc.y - size * 0.25, size * 0.55, col);
    draw_triangle(hc + vec2(-size * 1.02, -size * 0.05), hc + vec2(size * 1.02, -size * 0.05), hc + vec2(0.0, size * 1.1), col);
    crate::ui_text::draw_text_nice(text, x0 + ts * 2.6, y0 + ts * 0.85 + d.height / 2.0 - ts * 0.1, 40.0, WHITE);
    if call.arrived.is_some() {
        let msg = if call.to_hospital { "В больнице!" } else if call.left > 0.0 { "Успели!" } else { "Приехали!" };
        police::banner(msg, field, ts, Color::new(0.5, 1.0, 0.6, 1.0));
    }
}

pub(super) fn tries(task: &Task) -> usize {
    task.answers.iter().filter(|a| !a.correct && a.popped.is_some()).count() + 1
}

/// Похвала по попытке: с первой — «Молодец!», со второй — «Хорошо!», с
/// третьей — «Можешь лучше!», дальше — «В следующий раз получится с
/// первого раза!».
pub(super) fn draw_grade(task: &Task, s: f32, field: Vec2, ts: f32) {
    let (msg, col) = match tries(task) {
        1 => ("Молодец!", Color::new(0.4, 1.0, 0.5, 1.0)),
        2 => ("Хорошо!", Color::new(0.6, 0.9, 1.0, 1.0)),
        3 => ("Можешь лучше!", Color::new(1.0, 0.85, 0.3, 1.0)),
        _ => ("В следующий раз получится с первого раза!", Color::new(1.0, 0.75, 0.4, 1.0)),
    };
    let a = (s / 0.4).min(1.0);
    let room = field.x - ts * 2.0;
    // Длинная — в две строки.
    let w = |t: &str, f: f32| crate::ui_text::measure_text_nice(t, None, f as u16, 1.0).width;
    let lines: Vec<&str> = if w(msg, 90.0) > room && msg.contains(' ') {
        let spaces: Vec<usize> = msg.char_indices().filter(|(_, c)| *c == ' ').map(|(i, _)| i).collect();
        let cut = *spaces.iter().min_by(|x, y| w(&msg[..**x], 80.0).max(w(&msg[**x + 1..], 80.0)).total_cmp(&w(&msg[..**y], 80.0).max(w(&msg[**y + 1..], 80.0)))).unwrap_or(&spaces[0]);
        vec![&msg[..cut], &msg[cut + 1..]]
    } else {
        vec![msg]
    };
    let widest = lines.iter().map(|l| w(l, 90.0)).fold(0.0, f32::max);
    let fs = 90.0 * (room / widest).min(1.0);
    let n = lines.len() as f32;
    let y0 = field.y * 0.62 - (n - 1.0) * fs * 0.55;
    let bw = widest * fs / 90.0;
    draw_rectangle(field.x / 2.0 - bw / 2.0 - ts * 0.5, y0 - fs * 0.85, bw + ts, fs * (n * 1.1) + ts * 0.3, Color::new(0.0, 0.0, 0.0, 0.45 * a));
    for (i, l) in lines.iter().enumerate() {
        let lw = w(l, fs);
        crate::ui_text::draw_text_nice(l, field.x / 2.0 - lw / 2.0, y0 + i as f32 * fs * 1.1, fs, Color::new(col.r, col.g, col.b, a));
    }
}

impl Game {
    /// Примеры копилки — по одному.
    pub(crate) fn wallet_step(&mut self, dt: f32) {
        if let Some(c) = self.wallet_fx.first_mut() {
            c.t += dt;
            if c.t >= wallet::SHOW {
                self.wallet_fx.remove(0);
            }
        }
    }

    /// Копилка на рамке и текущий пример. В поездках (ракета, профессии)
    /// пример внизу поля — сверху там подсказки заданий, чтобы не
    /// налезали; если внизу полоска скорой — сверху. В бою — сверху, как
    /// раньше (внизу штаб).
    pub(crate) fn draw_wallet(&self) {
        let ts = self.tile_size;
        wallet::draw(ts, self.wallet_fx.first());
        if let Some(c) = self.wallet_fx.first() {
            let field = vec2(self.map.width as f32, self.map.height as f32) * ts;
            let top = self.trip.as_ref().is_none_or(|t| matches!(&t.phase, Phase::Call(call) if !call.hud_on_top(ts)));
            wallet::draw_example(c, field, ts, top);
        }
    }
}

pub(super) fn draw_black_hole(task: &Task, tank: &Tank, s: f32, field: Vec2, ts: f32) {
    let appear = (s / 0.5).min(1.0);
    // Дыра сползает к середине.
    let h = task.hole.lerp(field / 2.0, (s / SUCK).min(1.0));
    // Сначала небольшая, после того как танк затянуло — растёт, пока не
    // закроет всё окно игры (с рамкой).
    let cover = field.length() * 1.2;
    let g = ((s - SUCK) / (FILL - SUCK)).clamp(0.0, 1.0);
    let r = ts * 2.2 * appear + (cover - ts * 2.2) * g * g;
    // Светящийся диск — кольца из точек, крутятся быстрее к центру.
    for ring in 0..5 {
        let rr = r * (1.3 + ring as f32 * 0.25);
        let n = 36;
        for j in 0..n {
            let a = j as f32 / n as f32 * std::f32::consts::TAU + s * (6.0 - ring as f32);
            let p = h + vec2(a.cos(), a.sin() * 0.45) * rr;
            let col = if ring % 2 == 0 { Color::new(1.0, 0.6, 0.2, 0.7) } else { Color::new(0.8, 0.4, 1.0, 0.6) };
            draw_circle(p.x, p.y, ts * 0.12 * (1.0 + ring as f32 * 0.2) * (1.0 + g * 3.0), col);
        }
    }
    draw_circle(h.x, h.y, r * 1.12, Color::new(1.0, 0.75, 0.4, 0.5));
    draw_circle(h.x, h.y, r, BLACK);
    // Спагеттификация: танк по спирали летит в дыру, вытягиваясь вдоль
    // направления на неё и становясь всё тоньше; за ним — «макаронины».
    let u = (s / SUCK).min(1.0);
    if u < 1.0 {
        let off = task.from - h;
        let a0 = off.y.atan2(off.x);
        let pos_at = |u: f32| {
            let d = off.length().max(ts * 2.5) * (1.0 - u).powf(1.4);
            let a = a0 + u * 6.0;
            h + vec2(a.cos(), a.sin()) * d
        };
        let c = pos_at(u);
        // Нити из танка: по его следу к дыре.
        let body = player_color(tank.player_slot as usize);
        for (k, col) in [(-0.25f32, Color::new(0.2, 0.2, 0.2, 0.9)), (0.0, body), (0.25, Color::new(0.2, 0.2, 0.2, 0.9))] {
            let n = 24;
            let mut prev = c;
            for i in 1..=n {
                let v = (u + (1.0 - u) * i as f32 / n as f32).min(1.0);
                let p = pos_at(v);
                let dir = (p - prev).normalize_or_zero();
                let side = vec2(-dir.y, dir.x) * k * tank.size * (1.0 - v) * 0.5;
                let w = tank.size * 0.12 * (1.0 - v) * (1.0 - u * 0.5);
                draw_line(prev.x + side.x, prev.y + side.y, p.x + side.x, p.y + side.y, w.max(0.5), col);
                prev = p;
            }
        }
        let to_hole = (h - c).normalize_or(vec2(1.0, 0.0));
        let stretch = 1.0 + u * 3.0;
        let thin = (1.0 - u * 0.85).max(0.1);
        draw_stretched_tank(tank, c, tank.size * stretch, tank.size * thin, to_hole.y.atan2(to_hole.x), field, ts);
    }
    // В самом конце — полная темнота (и сразу планета).
    let dark = ((s - FILL) / (SOLVED_PAUSE - FILL)).clamp(0.0, 1.0);
    if dark > 0.0 {
        draw_rectangle(-field.x, -field.y, field.x * 3.0, field.y * 3.0, Color::new(0.0, 0.0, 0.0, dark));
    }
}

/// Нарисовать танк вытянутым: длина `len` вдоль угла `angle`, толщина
/// `width`. Танк рисуется в маленькую текстуру, а она — растянутой.
pub(super) fn draw_stretched_tank(tank: &Tank, c: Vec2, len: f32, width: f32, angle: f32, field: Vec2, ts: f32) {
    let px = 64.0;
    let rt = render_target(px as u32, px as u32);
    rt.texture.set_filter(FilterMode::Nearest);
    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, px, px));
    cam.render_target = Some(rt.clone());
    set_camera(&cam);
    clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
    let mut t = tank.clone();
    t.pos = vec2(0.0, 0.0);
    t.size = px;
    t.invulnerable = false;
    t.draw();
    // Обратно в камеру игры.
    let (w, h) = ((field.x / ts).round() as i32, (field.y / ts).round() as i32);
    set_camera(&super::super::hud::game_camera(ts, w, h));
    draw_texture_ex(
        &rt.texture,
        c.x - len / 2.0,
        c.y - width / 2.0,
        WHITE,
        DrawTextureParams { dest_size: Some(vec2(len, width)), rotation: angle, ..Default::default() },
    );
}

/// Задание сверху и пузыри-ответы.
pub(super) fn draw_task(task: &Task, t: f32, field: Vec2, ts: f32, hint: bool, doctor: bool) {
    quiz::draw_question(&task.question, task.solved.is_some(), hint, field, ts, t);
    let r = ts * BUBBLE;
    for ans in &task.answers {
        let (scale, alpha, col) = match (ans.popped, task.solved) {
            (Some(p), _) => {
                let k = (p / 0.4).min(1.0);
                (1.0 + k * 0.4, 1.0 - k, Color::new(0.9, 0.2, 0.2, 1.0))
            }
            // Верный стал чёрной дырой (у врача — светится зелёным),
            // остальные тают.
            (None, Some(_)) if ans.correct && doctor => (1.0, 1.0, Color::new(0.15, 0.6, 0.25, 1.0)),
            (None, Some(_)) if ans.correct => (1.0, 0.0, WHITE),
            (None, Some(s)) => (1.0, 1.0 - (s / 0.4).min(1.0), quiz::bubble_color(&ans.view)),
            _ => (1.0 + 0.04 * (t * 3.0 + ans.pos.x).sin(), 1.0, quiz::bubble_color(&ans.view)),
        };
        if alpha <= 0.0 {
            continue;
        }
        let rr = r * scale;
        // Танк на пузыре — пузырь светится ярче: «теперь стреляй».
        let i = task.answers.iter().position(|a| std::ptr::eq(a, ans));
        if i.is_some() && i == task.over {
            let pulse = 0.5 + 0.5 * (t * 8.0).sin();
            draw_circle(ans.pos.x, ans.pos.y, rr + ts * (0.35 + 0.15 * pulse), Color::new(1.0, 1.0, 0.6, 0.55));
        }
        draw_circle(ans.pos.x, ans.pos.y, rr + ts * 0.15, Color::new(0.6, 0.8, 1.0, 0.35 * alpha));
        draw_circle(ans.pos.x, ans.pos.y, rr, Color::new(col.r, col.g, col.b, 0.9 * alpha));
        draw_circle(ans.pos.x - rr * 0.55, ans.pos.y - rr * 0.5, rr * 0.16, Color::new(1.0, 1.0, 1.0, 0.25 * alpha));
        quiz::draw_view(&ans.view, ans.pos, rr, alpha, ts, t);
    }
}

/// Ракета: `c` — центр, `len` — длина, `angle` — поворот (0 — носом вверх).
pub fn draw_rocket(c: Vec2, len: f32, angle: f32, window: Color, t: f32) {
    let (s, co) = angle.sin_cos();
    let p = |x: f32, y: f32| c + vec2(x * co - y * s, x * s + y * co) * len;
    let body = Color::new(0.93, 0.93, 0.96, 1.0);
    let red = Color::new(0.9, 0.2, 0.2, 1.0);
    // Пламя.
    let fl = 0.25 + 0.08 * (t * 40.0).sin().abs();
    draw_triangle(p(-0.12, 0.3), p(0.12, 0.3), p(0.0, 0.3 + fl), ORANGE);
    draw_triangle(p(-0.07, 0.3), p(0.07, 0.3), p(0.0, 0.3 + fl * 0.6), YELLOW);
    // Крылья.
    draw_triangle(p(-0.13, 0.05), p(-0.13, 0.3), p(-0.3, 0.34), red);
    draw_triangle(p(0.13, 0.05), p(0.13, 0.3), p(0.3, 0.34), red);
    // Корпус.
    draw_triangle(p(-0.14, -0.25), p(0.14, -0.25), p(0.14, 0.3), body);
    draw_triangle(p(-0.14, -0.25), p(0.14, 0.3), p(-0.14, 0.3), body);
    // Нос.
    draw_triangle(p(-0.14, -0.25), p(0.14, -0.25), p(0.0, -0.5), red);
    // Иллюминатор — цвета танка ребёнка.
    let w = p(0.0, -0.08);
    draw_circle(w.x, w.y, len * 0.09, Color::new(0.3, 0.35, 0.45, 1.0));
    draw_circle(w.x, w.y, len * 0.065, window);
}
