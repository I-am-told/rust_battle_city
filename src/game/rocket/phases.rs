//! Ракета: шаг каждой фазы поездки — взлёт, задание, планета, пожар,
//! вызов скорой, погоня (вынесено из `trip_update` без изменений логики).

use super::*;

impl Game {
    /// Взлёт: долетели — городок (пожар, погоня, вызов) или задание ракеты.
    pub(super) fn launch_step(&mut self, trip: &mut Trip, st: &mut Step) {
        let Step { ts, field, .. } = *st;
        if trip.t >= LAUNCH {
            trip.map = open_map(self.map.width, self.map.height);
            place_tank_center(&mut trip.tank, field);
            // Городок (каждый выезд новый): здания — препятствия
            // для машины (и воришки); на улицах машинки.
            let town = match trip.job {
                Job::Fire => {
                    // Вид пожара — по очереди.
                    let scene = fire::Scene::ALL[super::super::session::with(|s| s.fire_scenes.take())];
                    Some(Town::new(self.tuning.fire_time, scene))
                }
                Job::Police | Job::Doctor => Some(Town::quiet()),
                // «Беда»: вид — по очереди; сначала пожарный.
                Job::Disaster => {
                    let d = Disaster::ALL[super::super::session::with(|s| s.disasters.take())];
                    trip.disaster = Some(d);
                    Some(d.town(self.tuning.fire_time))
                }
                Job::Rocket => None,
            };
            if let Some(town) = &town {
                trip.map = self.town_map(&town.layout);
                // Горит машина — улица перекрыта, машинок нет. Наводнение —
                // машинки стоят (улицы залиты), светофоры горят.
                if town.flood.is_some() {
                    trip.traffic = Some(Traffic::lights_only(&town.layout));
                } else if town.car.is_none() {
                    trip.traffic = Some(Traffic::new(&town.layout));
                }
            }
            match (trip.job, town) {
                (Job::Doctor, Some(town)) => {
                    // Скорая: к дому больного (вопрос выбран сразу —
                    // мальчик или девочка лежит у дома).
                    let homes: Vec<usize> = (0..town.houses.len()).filter(|&i| town.houses[i].lot() == super::super::town::Lot::Home).collect();
                    let target = homes[rand::gen_range(0, homes.len())];
                    let mut task = self.new_task(field, Job::Doctor);
                // Есть история про этот случай — сначала она.
                if let Question::Doctor { case, .. } = task.question {
                    task.story = story::for_case(case).map(|i| (i, 0, 0.0));
                }
                    let girl = match task.question {
                        Question::Doctor { case, .. } => doctor::CASES[case].girl,
                        _ => false,
                    };
                    st.next = Some(Phase::Call(Box::new(Call { town, target, to_hospital: false, left: CALL_TIME, arrived: None, pending: Some(task), girl, car: trip.tank.pos })));
                }
                (_, Some(town)) => {
                    if matches!(trip.job, Job::Fire | Job::Disaster) {
                        st.next = Some(Phase::Fire(Box::new(town)));
                    } else {
                        let (w, h) = (self.map.width, self.map.height);
                        let map = &trip.map;
                        let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && map.get_tile(t.x, t.y) == Tile::Empty;
                        let car = ((trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0) / ts).floor().as_ivec2();
                        let crime = police::Crime::ALL[super::super::session::with(|s| s.crimes.take())];
                        let ch = Chase::new(w, h, car, self.tuning.police_time, town, &free, crime);
                        // Регулировщик: машинки не ездят (все стоят у
                        // сломанного светофора), остальные светофоры горят.
                        if ch.ctrl.is_some() {
                            trip.traffic = Some(Traffic::lights_only(&ch.town.layout));
                        }
                        st.next = Some(Phase::Police(Box::new(ch)));
                    }
                }
                (_, None) => st.next = Some(Phase::Task(self.new_task(field, trip.job))),
            }
        }
    }

    /// Задание: танк едет к пузырям, ответ, «прочитано» родителем, рисование «проведи танком».
    pub(super) fn task_step(&mut self, trip: &mut Trip, task: &mut Task, st: &mut Step) {
        let Step { dt, ts, field, desired, fire, parent_fire, .. } = *st;
        for ans in task.answers.iter_mut() {
            if let Some(p) = &mut ans.popped {
                *p += dt;
            }
        }
        if let Some(s) = &mut task.solved {
            // Танк затягивает в чёрную дыру — он больше не едет.
            *s += dt;
            let pause = if trip.job == Job::Rocket { SOLVED_PAUSE } else { DOCTOR_PAUSE };
            if *s >= pause {
                st.to_planet = true;
            }
        } else {
            trip.tank.update(dt, desired, &trip.map, &[], ts);
            let tc = trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0;
            let bubble = ts * BUBBLE;
            task.over = task
                .answers
                .iter()
                .position(|a| a.popped.is_none() && (a.pos - tc).length() < bubble + trip.tank.size * 0.3);
            // Ответ — только выстрелом, стоя на пузыре.
            if let (Some(i), true) = (task.over, fire) {
                let ans = &mut task.answers[i];
                if ans.correct {
                    task.solved = Some(0.0);
                    task.hole = ans.pos;
                    task.from = tc;
                    self.sfx.push(Sfx::LifeUp);
                    // Верно — плюс монетка.
                    self.wallet_fx.push(wallet::change(1));
                } else {
                    ans.popped = Some(0.0);
                    self.sfx.push(Sfx::HitArmor);
                    // Неверно — штраф (десятая часть копилки):
                    // торопиться не стоит, сначала прочитай вопрос.
                    self.wallet_fx.push(wallet::fine());
                }
                task.over = None;
            }
            // «Проведи танком»: доехал до следующей точки — отрезок
            // готов; всё — 2 с любуемся рисунком, потом дыра.
            if let Question::Draw(i) = task.question {
                if task.trail.last().is_none_or(|p| (*p - tc).length() > ts * 0.3) && task.trail.len() < 2000 {
                    task.trail.push(tc);
                }
                let route = geometry::DRAWINGS[i].route(ts);
                if task.done < route.len() && (route[task.done] - tc).length() < ts * 1.1 {
                    task.done += 1;
                    self.sfx.push(if task.done == route.len() { Sfx::LifeUp } else { Sfx::BonusPickup });
                    if task.done == route.len() {
                        task.admire = Some(0.0);
                        self.wallet_fx.push(wallet::change(1));
                    }
                }
                if let Some(a) = &mut task.admire {
                    *a += dt;
                    if *a >= DRAW_ADMIRE {
                        task.solved = Some(0.0);
                        task.hole = route[route.len() - 1];
                        task.from = tc;
                    }
                }
            }
            // Чтение и слоги: засчитывает родитель своей кнопкой.
            if matches!(task.question, Question::Read(_) | Question::Syllable { .. }) && parent_fire {
                task.solved = Some(0.0);
                task.hole = field / 2.0;
                task.from = tc;
                self.sfx.push(Sfx::LifeUp);
                self.wallet_fx.push(wallet::change(1));
            }
        }
    }

    /// Планета: танк ездит, пришельцы, монетки, бонус, время вышло — домой.
    pub(super) fn planet_step(&mut self, trip: &mut Trip, pl: &mut Planet, st: &mut Step) {
        let Step { dt, ts, field, child, desired, fire, .. } = *st;
        pl.left -= dt;
        worlds::move_decor(&mut pl.decor, field, ts, dt);
        trip.tank.update(dt, desired, &trip.map, &[], ts);
        if pl.place == Place::Underground {
            // Бур роет тоннель; в TUNNEL тайлах позади земля обваливается.
            let head = trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0;
            if pl.tunnel.last().is_none_or(|p| (*p - head).length() >= ts) {
                pl.tunnel.push(head);
                if pl.tunnel.len() > TUNNEL {
                    let old = pl.tunnel.remove(0);
                    pl.crumbs.push((old, 0.0));
                }
            }
            for c in pl.crumbs.iter_mut() {
                c.1 += dt;
            }
            pl.crumbs.retain(|c| c.1 < 0.6);
        }
        // Ураганы дрейфуют (просто для красоты — танку не мешают).
        for s in pl.storms.iter_mut() {
            s.pos += s.vel * dt;
            let off = s.pos - pl.c;
            if off.length() > pl.r - s.r * 0.6 {
                let n = off.normalize_or_zero();
                s.vel -= 2.0 * s.vel.dot(n) * n;
                s.pos = pl.c + n * (pl.r - s.r * 0.6);
            }
        }
        // Выстрел ребёнка (не больше двух пуль сразу).
        if fire && pl.shots.len() < 2 {
            let d = trip.tank.direction.vector().as_vec2();
            let c = trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0;
            pl.shots.push((c + d * trip.tank.size * 0.55, d * ts * 12.0));
            self.sfx.push(Sfx::Shot);
        }
        for sh in pl.shots.iter_mut() {
            sh.0 += sh.1 * dt;
        }
        pl.shots.retain(|(p, _)| p.x > -ts && p.y > -ts && p.x < field.x + ts && p.y < field.y + ts);
        // Инопланетяне бродят по планете.
        for a in pl.aliens.iter_mut() {
            a.turn -= dt;
            if a.turn <= 0.0 {
                let ang = rand::gen_range(0.0, std::f32::consts::TAU);
                a.vel = vec2(ang.cos(), ang.sin()) * ts * rand::gen_range(1.2, 2.6);
                a.turn = rand::gen_range(0.8, 2.2);
            }
            a.pos += a.vel * dt;
            keep_inside(pl.place, pl.c, pl.r, pl.field, a, ts);
        }
        // Попадания: инопланетянин хлопает, на его месте — бонус
        // (если ещё есть что дать), прилетает новый.
        let hit_r = ts * 1.1;
        let mut hits: Vec<Vec2> = Vec::new();
        pl.shots.retain(|(p, _)| {
            if let Some(i) = pl.aliens.iter().position(|a| (a.pos - *p).length() < hit_r) {
                hits.push(pl.aliens[i].pos);
                pl.aliens.swap_remove(i);
                false
            } else {
                true
            }
        });
        for at in hits {
            pl.pops.push((at, 0.0));
            self.sfx.push(Sfx::EnemyBoom);
            if let Some(k) = self.planet_drop(pl) {
                let size = self.tank_size;
                let p = (at - vec2(size, size) / 2.0).clamp(vec2(0.0, 0.0), field - vec2(size, size));
                pl.bonuses.push((k, p));
            } else {
                // Бонусов больше не положено — монетка с очками.
                pl.coins.push(at.clamp(vec2(ts, ts), field - vec2(ts, ts)));
            }
            let a = new_alien(pl, trip.tank.pos, ts);
            pl.aliens.push(a);
        }
        for pop in pl.pops.iter_mut() {
            pop.1 += dt;
        }
        pl.pops.retain(|p| p.1 < 0.6);
        // Бонусы: взял — действует.
        let (tp, tsz) = (trip.tank.pos, trip.tank.size);
        let mut got: Vec<BonusKind> = Vec::new();
        pl.bonuses.retain(|(k, p)| {
            let hit = tp.x < p.x + tsz && tp.x + tsz > p.x && tp.y < p.y + tsz && tp.y + tsz > p.y;
            if hit {
                got.push(*k);
            }
            !hit
        });
        for k in got {
            self.sfx.push(if k == BonusKind::Life { Sfx::LifeUp } else { Sfx::BonusPickup });
            self.apply_bonus(child, k);
        }
        // Монетки: наехал — очки.
        let tc = tp + vec2(tsz, tsz) / 2.0;
        let mut coins_got: Vec<Vec2> = Vec::new();
        pl.coins.retain(|c| {
            let hit = (*c - tc).length() < tsz * 0.75;
            if hit {
                coins_got.push(*c);
            }
            !hit
        });
        for c in coins_got {
            self.sfx.push(Sfx::BonusPickup);
            self.award(child, COIN_POINTS, c);
            // Монетка — в копилку.
            self.wallet_fx.push(wallet::change(1));
        }
        if pl.left <= 0.0 {
            st.next = Some(Phase::Land);
        }
    }

    /// Пожар в городке: струя, гидранты, штрафы, конец — вопрос пожарного.
    pub(super) fn fire_step(&mut self, trip: &mut Trip, town: &mut Town, st: &mut Step) {
        let Step { dt, ts, field, desired, fire_held, parent_fire, .. } = *st;
        trip.tank.update(dt, desired, &trip.map, &[], ts);
        let c = trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0;
        let was_full = town.water >= 1.0;
        // Высокий дом: у стены выстрел сначала поднимает лестницу.
        let raising = town.ladder_step(c, fire_held, dt, ts);
        // Дым в доме: у дома выстрел — зовём людей (струи нет).
        let (calling, came_out) = town.smoke_step(c, fire_held, dt, ts);
        if came_out {
            self.sfx.push(Sfx::BonusPickup);
        }
        // Наводнение: у лужи выстрел — качаем воду (струи нет).
        let mut pumping = false;
        if let Some(f) = town.flood.as_mut() {
            let (p, emptied) = f.step(c / ts, fire_held && town.done.is_none(), dt);
            pumping = p;
            if emptied {
                self.sfx.push(Sfx::BonusPickup);
            }
        }
        let raising = raising || calling || pumping;
        // Лес: вертолёт сбрасывает воду рядом с машиной.
        if let Some(f) = town.field.as_mut() {
            if town.done.is_none() && f.heli_step(c, dt, ts) {
                self.sfx.push(Sfx::Extinguish);
            }
        }
        // Спасти ребёнка: по лестнице — в машину, из машины — к маме.
        match town.rescue_step(c, dt, ts) {
            Some(fire::RescueEvent::InCar) => self.sfx.push(if town.scene == fire::Scene::Kitten { Sfx::Meow } else { Sfx::BonusPickup }),
            Some(fire::RescueEvent::Home) => self.sfx.push(Sfx::LifeUp),
            None => {}
        }
        // Бак: льём, пока есть вода; у гидранта — заправка. С лестницы —
        // прямо в верхний этаж.
        if town.tank(c, fire_held && town.done.is_none() && !raising, dt, ts) {
            if town.ladder_up() {
                town.hose_top(dt, ts);
            } else {
                let d = trip.tank.direction.vector().as_vec2();
                town.spray(c + d * trip.tank.size * 0.6, d, dt, ts);
            }
        }
        if !was_full && town.water >= 1.0 {
            self.sfx.push(Sfx::BonusPickup);
        }
        let saved = town.houses.iter().filter(|h| h.out.is_some()).count();
        let missed = town.missed;
        if town.step(dt, ts) {
            // Новый пожар.
            self.sfx.push(Sfx::HitSteel);
        }
        if town.houses.iter().filter(|h| h.out.is_some()).count() > saved {
            self.sfx.push(Sfx::Extinguish);
        }
        town.left -= dt;
        // Родитель нажал свою кнопку — как будто всё потушили сами.
        if parent_fire && town.done.is_none() {
            town.finish();
        }
        // Время вышло — приехала подмога, всё гаснет.
        if town.left <= 0.0 && town.done.is_none() {
            town.help();
        }
        // Домик сгорел или его потушила подмога — штраф за каждый.
        if town.missed > missed {
            self.sfx.push(Sfx::HitArmor);
            for _ in missed..town.missed {
                self.wallet_fx.push(wallet::fine());
            }
        }
        // «Беда»: всё потушили — монетка, и теперь ты врач (тот же
        // городок, к пострадавшему у пожара).
        if trip.job == Job::Disaster && town.done.is_some_and(|d| d > 1.8) {
            self.wallet_fx.push(wallet::change(1));
            let mut town = std::mem::replace(town, Town::quiet());
            town.after = true;
            let target = disaster::doctor_target(&town);
            let girl = rand::gen_range(0, 2) == 0;
            st.next = Some(Phase::Call(Box::new(Call { town, target, to_hospital: false, left: CALL_TIME, arrived: None, pending: None, girl, car: trip.tank.pos })));
            return;
        }
        // Всё потушили (полюбовались) — вопрос.
        if town.done.is_some_and(|d| d > 1.8) {
            // Вопрос — про этот пожар (если у вида он свой).
            st.next = Some(Phase::Task(self.new_task_with(field, Job::Fire, town.scene.question())));
            trip.map = open_map(self.map.width, self.map.height);
            place_tank_center(&mut trip.tank, field);
        }
    }

    /// Вызов скорой: доехать до больного / до больницы.
    pub(super) fn call_step(&mut self, trip: &mut Trip, call: &mut Call, st: &mut Step) {
        let Step { dt, ts, child, desired, parent_fire, .. } = *st;
        trip.tank.update(dt, desired, &trip.map, &[], ts);
        let tk = &trip.tank;
        let goal = call.target_rect(ts);
        // Зазор между машиной и зданием (0 — вплотную).
        let gap_x = (goal.x - (tk.pos.x + tk.size)).max(tk.pos.x - (goal.x + goal.w));
        let gap_y = (goal.y - (tk.pos.y + tk.size)).max(tk.pos.y - (goal.y + goal.h));
        match &mut call.arrived {
            None => {
                call.left -= dt;
                // Родитель нажал свою кнопку — как будто доехали сами.
                if gap_x.max(gap_y) <= ts * 0.3 || parent_fire {
                    call.arrived = Some(0.0);
                    self.sfx.push(Sfx::LifeUp);
                    // Успели, пока бьётся сердечко, — очки.
                    if call.left > 0.0 && child < self.players.len() {
                        let at = tk.pos;
                        self.award(child, COIN_POINTS, at);
                    }
                }
            }
            Some(a) => {
                *a += dt;
                if *a >= CALL_ARRIVE {
                    st.call_done = true;
                }
            }
        }
    }

    /// Погоня: воришки, поймали или время вышло — вопрос полицейского.
    pub(super) fn police_step(&mut self, trip: &mut Trip, ch: &mut Chase, st: &mut Step) {
        let Step { dt, ts, field, desired, fire, parent_fire, .. } = *st;
        trip.tank.update(dt, desired, &trip.map, &[], ts);
        let (w, h) = (self.map.width, self.map.height);
        let map = &trip.map;
        let free = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && map.get_tile(t.x, t.y) == Tile::Empty;
        // Регулировщик: полицейский вышел — машина стоит.
        if let Some((at, _)) = ch.ctrl.as_ref().and_then(|c| c.out) {
            trip.tank.pos = at * ts - vec2(trip.tank.size, trip.tank.size) / 2.0;
        }
        let cc = trip.tank.pos + vec2(trip.tank.size, trip.tank.size) / 2.0;
        // «Найди знак»: подъехал к знаку — тот подпрыгивает; нужный — нашёл.
        // «Потерялся»: подъехал к малышу — сел в машину; к маме — дома.
        if ch.no_thieves() {
            if let Some(c) = &mut ch.caught {
                *c += dt;
            } else if parent_fire || (ch.lost.is_some() && ch.left <= dt) {
                // Кнопка родителя (или время вышло, а малыш не у мамы —
                // мама находит его сама).
                if let Some(l) = &mut ch.lost {
                    l.picked |= parent_fire;
                    l.home = true;
                }
                // Конусы встают сами, машины у светофора проезжают.
                if let Some(c) = &mut ch.cones {
                    for s in c.spots.iter_mut().filter(|s| s.1.is_none()) {
                        s.1 = Some(1.0);
                    }
                }
                if let Some(c) = &mut ch.ctrl {
                    c.waiting.clear();
                }
                ch.caught = Some(0.0);
                self.sfx.push(Sfx::LifeUp);
            } else if let Some(c) = &mut ch.cones {
                match c.step(cc / ts, dt) {
                    police::ConeEvent::Placed => self.sfx.push(Sfx::BonusPickup),
                    police::ConeEvent::Done => {
                        ch.caught = Some(0.0);
                        self.sfx.push(Sfx::LifeUp);
                    }
                    police::ConeEvent::Nothing => {}
                }
            } else if let Some(c) = &mut ch.ctrl {
                match c.step(cc / ts, dt, fire) {
                    police::CtrlEvent::Stopped => self.sfx.push(Sfx::HitSteel),
                    police::CtrlEvent::Wave => self.sfx.push(Sfx::BonusPickup),
                    police::CtrlEvent::Done => {
                        ch.caught = Some(0.0);
                        self.sfx.push(Sfx::LifeUp);
                    }
                    police::CtrlEvent::Nothing => {}
                }
            } else if let Some(l) = &mut ch.lost {
                match l.step(cc / ts) {
                    police::LostEvent::Picked => self.sfx.push(Sfx::BonusPickup),
                    police::LostEvent::Home => {
                        ch.caught = Some(0.0);
                        self.sfx.push(Sfx::LifeUp);
                    }
                    police::LostEvent::Nothing => {}
                }
            } else {
                match ch.find_step(cc, ts, dt) {
                    police::FindEvent::Found => {
                        ch.caught = Some(0.0);
                        self.sfx.push(Sfx::LifeUp);
                    }
                    police::FindEvent::Wrong => self.sfx.push(Sfx::BonusAppear),
                    police::FindEvent::Nothing => {}
                }
            }
        }
        // Родитель нажал свою кнопку — как будто поймали всех сами.
        if parent_fire && ch.caught.is_none() {
            for th in ch.thieves.iter_mut().filter(|t| t.caught.is_none()) {
                th.caught = Some(0.0);
            }
            self.sfx.push(Sfx::Caught);
        }
        // Грабитель в ювелирном: подъехал — выбегает (сигнализация).
        ch.alarm = (ch.alarm - dt).max(0.0);
        if ch.release(cc, ts) {
            self.sfx.push(Sfx::HitSteel);
        }
        if ch.no_thieves() {
            // Воришек нет — шаг сюжета выше.
        } else if ch.caught.is_none() {
            let car = (cc / ts).floor().as_ivec2();
            let speed = self.tuning.thief_speed;
            // Угонщик и нарушитель — только по улицам (в скверы не заезжают).
            let hides = ch.town.layout.hide_cells();
            let road = |t: IVec2| free(t) && !hides.contains(&t);
            for k in 0..ch.thieves.len() {
                if ch.thieves[k].caught.is_some() || ch.thieves[k].waiting {
                    continue;
                }
                if matches!(ch.crime, police::Crime::StolenCar | police::Crime::Speeder) {
                    let want = ch.stolen_want(k, w, h, car, &free);
                    let k_speed = if ch.crime == police::Crime::Speeder { police::SPEEDER_SPEED } else { police::CAR_SPEED };
                    ch.thieves[k].m.step(want, speed * k_speed, dt, false, &road);
                } else {
                    let want = ch.want(k, w, h, car, &free);
                    ch.thieves[k].m.step(want, speed, dt, false, &free);
                }
            }
            // Воришка из магазина роняет вещи, машина их подбирает.
            if ch.bag_step(dt, cc / ts) > 0 {
                self.sfx.push(Sfx::BonusPickup);
            }
            // Сетка: одна за раз, летит недалеко.
            if fire && ch.nets.is_empty() {
                let d = trip.tank.direction.vector().as_vec2();
                ch.nets.push((cc + d * trip.tank.size * 0.6, d * ts * 12.0, 0.7));
                self.sfx.push(Sfx::Shot);
            }
            for n in ch.nets.iter_mut() {
                n.0 += n.1 * dt;
                n.2 -= dt;
            }
            for th in ch.thieves.iter_mut().filter(|t| t.caught.is_none() && !t.waiting) {
                let tp = th.m.pos(ts);
                let mut hit = (tp - cc).length() < ts * 1.5;
                for n in ch.nets.iter_mut() {
                    if n.2 > 0.0 && (n.0 - tp).length() < ts * 1.1 {
                        hit = true;
                        n.2 = 0.0;
                    }
                }
                if hit {
                    th.caught = Some(0.0);
                    self.sfx.push(Sfx::Caught);
                }
            }
            ch.nets.retain(|n| n.2 > 0.0);
            for th in ch.thieves.iter_mut() {
                if let Some(c) = &mut th.caught {
                    *c += dt;
                }
            }
            if ch.thieves.iter().all(|t| t.caught.is_some()) {
                ch.caught = Some(0.0);
                ch.nets.clear();
            }
        } else if let Some(c) = &mut ch.caught {
            *c += dt;
        }
        ch.left -= dt;
        if ch.caught.is_some_and(|c| c > 1.8) || (ch.caught.is_none() && ch.left <= 0.0) {
            // «Беда»: монетка за последнее дело и общий вопрос (112).
            st.next = Some(Phase::Task(if trip.job == Job::Disaster {
                self.wallet_fx.push(wallet::change(1));
                self.new_task_with(field, Job::Disaster, Some(disaster::QUESTION))
            } else {
                self.new_task_with(field, Job::Police, ch.question())
            }));
            trip.map = open_map(self.map.width, self.map.height);
            place_tank_center(&mut trip.tank, field);
        }
    }
}
