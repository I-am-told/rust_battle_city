//! Зверята: кадр каждой мини-игры — ёжик, утёнок, мышка с сыром,
//! пчёлка, рыбка (вынесено из runner_show.rs без изменений).

use super::*;

impl Game {
    /// Кадр «Ёжик идёт домой»: стрелки ребёнка, кнопка родителя — как
    /// будто дошёл; дома — награда и монетка, сова поймала — без награды;
    /// чуть погодя — конец.
    pub(super) fn hedge_tick(&mut self, dt: f32) {
        let ts = self.tile_size;
        let want = self.players.get_mut(self.child).and_then(|p| p.dir_input.update(&p.keys));
        let skip = self.parent_pressed();
        let Some(Show::Run(r)) = &mut self.show else { return };
        r.t += dt;
        let ready = r.t < READY;
        let Some(h) = r.hedge.as_mut() else { return };
        let arrived = h.tick(dt, want, skip, ready);
        let picked = std::mem::take(&mut h.picked);
        let at = h.me.pos(ts);
        let lost_now = h.lost == Some(0.0);
        let finished = h.home_t.or(h.lost).is_some_and(|a| a >= AFTER * 2.0);
        let on = want.is_some() && !ready && h.home_t.is_none() && h.lost.is_none();
        self.voice_step(on, dt);
        if lost_now {
            self.sfx.push(Sfx::Caught);
        }
        if picked {
            self.sfx.push(Sfx::BonusPickup);
        }
        if arrived {
            self.run_won(at);
        }
        if finished {
            self.show = None;
        }
    }

    /// Кадр «Утёнок догоняет маму»: как у ёжика; бибикнули — звук; дошёл —
    /// «кря-кря» и награда.
    pub(super) fn duck_tick(&mut self, dt: f32) {
        let ts = self.tile_size;
        let want = self.players.get_mut(self.child).and_then(|p| p.dir_input.update(&p.keys));
        let skip = self.parent_pressed();
        let Some(Show::Run(r)) = &mut self.show else { return };
        r.t += dt;
        let ready = r.t < READY;
        let Some(d) = r.duck.as_mut() else { return };
        let arrived = d.tick(dt, want, skip, ready);
        let honk = std::mem::take(&mut d.honked);
        let at = d.me.pos(ts);
        let lost_now = d.lost == Some(0.0);
        let finished = d.home_t.or(d.lost).is_some_and(|a| a >= AFTER * 2.0);
        let on = want.is_some() && !ready && d.home_t.is_none() && d.lost.is_none();
        self.voice_step(on, dt);
        if lost_now {
            self.sfx.push(Sfx::Caught);
        }
        if honk {
            self.sfx.push(Sfx::Honk);
        }
        if arrived {
            self.sfx.push(Sfx::Quack);
            self.run_won(at);
        }
        if finished {
            self.show = None;
        }
    }

    /// Кадр «Мышка-воришка сыра»: взяла кусочек — «дзинь», разбудила кота —
    /// «мяу»; со всем сыром дома — награда.
    pub(super) fn cheese_tick(&mut self, dt: f32) {
        let ts = self.tile_size;
        let want = self.players.get_mut(self.child).and_then(|p| p.dir_input.update(&p.keys));
        let skip = self.parent_pressed();
        let Some(Show::Run(r)) = &mut self.show else { return };
        r.t += dt;
        let ready = r.t < READY;
        let Some(c) = r.cheese.as_mut() else { return };
        let arrived = c.tick(dt, want, skip, ready);
        let picked = std::mem::take(&mut c.picked);
        let meow = std::mem::take(&mut c.meowed);
        let at = c.me.pos(ts);
        let lost_now = c.lost == Some(0.0);
        let finished = c.home_t.or(c.lost).is_some_and(|a| a >= AFTER * 2.0);
        let on = want.is_some() && !ready && c.home_t.is_none() && c.lost.is_none();
        self.voice_step(on, dt);
        if lost_now {
            self.sfx.push(Sfx::Caught);
        }
        if picked {
            self.sfx.push(Sfx::BonusPickup);
        }
        if meow {
            self.sfx.push(Sfx::Meow);
        }
        if arrived {
            self.run_won(at);
        }
        if finished {
            self.show = None;
        }
    }

    /// Кадр «Пчёлка и дождь»: пыльца — «дзинь», намокла — «плюх»; дома —
    /// награда.
    pub(super) fn bee_tick(&mut self, dt: f32) {
        let ts = self.tile_size;
        let want = self.players.get_mut(self.child).and_then(|p| p.dir_input.update(&p.keys));
        let skip = self.parent_pressed();
        let Some(Show::Run(r)) = &mut self.show else { return };
        r.t += dt;
        let ready = r.t < READY;
        let Some(b) = r.bee.as_mut() else { return };
        let arrived = b.tick(dt, want, skip, ready);
        let picked = std::mem::take(&mut b.picked);
        let splashed = std::mem::take(&mut b.splashed);
        let at = b.pos * ts;
        let lost_now = b.lost == Some(0.0);
        let finished = b.home_t.or(b.lost).is_some_and(|a| a >= AFTER * 2.0);
        let on = want.is_some() && !ready && b.home_t.is_none() && b.lost.is_none();
        self.voice_step(on, dt);
        if lost_now {
            self.sfx.push(Sfx::Caught);
        }
        if picked {
            self.sfx.push(Sfx::BonusPickup);
        }
        if splashed {
            self.sfx.push(Sfx::Splash);
        }
        if arrived {
            self.run_won(at);
        }
        if finished {
            self.show = None;
        }
    }

    /// Кадр «Рыбка и большая рыба»: корм — «дзинь», испугалась — «плюх»;
    /// дома — награда.
    pub(super) fn fish_tick(&mut self, dt: f32) {
        let ts = self.tile_size;
        let want = self.players.get_mut(self.child).and_then(|p| p.dir_input.update(&p.keys));
        let skip = self.parent_pressed();
        let Some(Show::Run(r)) = &mut self.show else { return };
        r.t += dt;
        let ready = r.t < READY;
        let Some(f) = r.fish.as_mut() else { return };
        let arrived = f.tick(dt, want, skip, ready);
        let ate = std::mem::take(&mut f.ate);
        let fright = std::mem::take(&mut f.fright);
        let at = f.pos * ts;
        let lost_now = f.lost == Some(0.0);
        let finished = f.home_t.or(f.lost).is_some_and(|a| a >= AFTER * 2.0);
        let on = want.is_some() && !ready && f.home_t.is_none() && f.lost.is_none();
        self.voice_step(on, dt);
        if lost_now {
            self.sfx.push(Sfx::Caught);
        }
        if ate {
            self.sfx.push(Sfx::BonusPickup);
        }
        if fright {
            self.sfx.push(Sfx::Splash);
        }
        if arrived {
            self.run_won(at);
        }
        if finished {
            self.show = None;
        }
    }
}
