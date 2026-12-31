//! Бонус «Зверята» — колесо и салки «кошка и мышка» (лёгкий режим).
//!
//! Сначала колесо (как волчок в настольной игре): ребёнок жмёт выстрел —
//! колесо крутится, жмёт ещё раз — плавно тормозит (сам не нажал — само).
//! Где остановилось, тем он и играет: большая картинка «Ты — кошка!
//! Догони папу!», «Ты — мышка! Убегай от папы!» или «Ты — ёжик!» (тогда
//! не салки, а «Ёжик идёт домой» — hedgehog.rs), «Ты — утёнок!»
//! («Утёнок догоняет маму» — duck.rs), «Ты — мышка-воришка!» («Мышка-
//! воришка сыра» — cheese.rs), «Ты — пчёлка!» («Пчёлка и дождь» —
//! bee.rs), «Ты — рыбка!» («Рыбка и большая рыба» — fish.rs).
//!
//! На время забега с поля пропадают все танки (и игроков, и врагов),
//! пули, бонусы и звёздочки — остаются только стены. Ребёнок управляет
//! своим зверьком стрелками, второго ведёт родитель (своими стрелками) или
//! компьютер — выбор в меню (MOUSE). Оба бегают по клеткам (как в
//! «Пакмане»): поворот можно нажать заранее — свернёт на ближайшем
//! перекрёстке; отпустил кнопку — остановится на клетке. Кошка быстрее
//! мышки (`cat_speed`, `mouse_speed`); кошка за компьютер иногда
//! присаживается передохнуть — иначе от неё не убежать.
//!
//! Кошкой: догнал за `chase_time` секунд — награда (щит, «граната» —
//! бонусные танки замирают, «лопата», +1 жизнь); нет — мышка в норке.
//! Мышкой: продержался `chase_time` секунд — та же награда; поймали —
//! «В другой раз убежишь!», ничего не будет.
//!
//! Пока идёт забег, враги стоят и не стреляют, танки игроков стоят.

use std::collections::VecDeque;
use macroquad::prelude::*;
use crate::config::RunnerChoice;
use crate::entities::bonus::BonusKind;
use crate::entities::direction::Direction;
use crate::entities::runners::{draw_cat, draw_mouse};
use crate::map::Tile;
use crate::sound::Sfx;
use crate::ui_text::{draw_text_nice, measure_text_nice};
use super::show::Show;
use super::{session, wallet};
use super::bee::{draw_bee, Bee};
use super::fish::{draw_fish, Fish};
use super::cheese::{draw_cheese, Cheese};
use super::duck::{draw_duck, Duck};
use super::hedgehog::{draw_hedgehog, Hedge};
use super::state::{player_color, Game};

/// «Приготовились»: сколько секунд оба стоят и видна надпись.
const READY: f32 = 1.5;
/// Колесо: секторов (зверьки по кругу повторяются).
const SECTORS: usize = 14;
/// Колесо само начинает крутиться через столько секунд.
const WHEEL_AUTO: f32 = 6.0;
/// Колесо само тормозит через столько секунд кручения.
const SPIN_AUTO: f32 = 5.0;
/// Сколько показываем «Ты — кошка!».
const RESULT: f32 = 2.5;
/// Кошка за компьютер: бежит столько секунд, потом сидит `CAT_REST`.
const CAT_RUN: f32 = 2.3;
const CAT_REST: f32 = 1.2;

/// Кем играет ребёнок.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Animal {
    Cat,
    Mouse,
    /// «Ёжик идёт домой» (hedgehog.rs).
    Hedgehog,
    /// «Утёнок догоняет маму» (duck.rs).
    Duckling,
    /// «Мышка-воришка сыра» (cheese.rs).
    CheeseMouse,
    /// «Пчёлка и дождь» (bee.rs).
    Bee,
    /// «Рыбка и большая рыба» (fish.rs).
    Fish,
}

/// Сколько разных зверят на колесе.
pub const ANIMALS: usize = 7;

/// Зверёк номер `i` (по кругу, как на колесе).
fn animal(i: usize) -> Animal {
    [Animal::Cat, Animal::Mouse, Animal::Hedgehog, Animal::Duckling, Animal::CheeseMouse, Animal::Bee, Animal::Fish][i % ANIMALS]
}

/// Зверёк в секторе `k` колеса.
fn sector_animal(k: usize) -> Animal {
    animal(k)
}

/// Голос зверька: ёжик пыхтит, пчёлка жужжит, рыбка пускает пузырьки,
/// мышки пищат, утёнок пипикает, кошка мяукает.
fn voice(a: Animal) -> Sfx {
    match a {
        Animal::Cat => Sfx::Meow,
        Animal::Mouse | Animal::CheeseMouse => Sfx::Squeak,
        Animal::Hedgehog => Sfx::Snuffle,
        Animal::Duckling => Sfx::Peep,
        Animal::Bee => Sfx::Buzz,
        Animal::Fish => Sfx::Bubble,
    }
}

/// Раз в сколько секунд зверёк подаёт голос, пока идёт.
fn voice_every(a: Animal) -> f32 {
    match a {
        Animal::Cat => 2.6,
        Animal::Mouse | Animal::CheeseMouse => 1.4,
        Animal::Hedgehog => 1.6,
        Animal::Duckling => 1.2,
        Animal::Bee => 0.9,
        Animal::Fish => 1.5,
    }
}

/// Колесо под конец «доползает» с этой скоростью до нужного зверька.
const CREEP: f32 = 1.2;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// Ждём первого нажатия.
    Wait,
    /// Крутится (сколько секунд).
    Spin(f32),
    /// Тормозит.
    Stop,
    /// Остановилось: кем играем (сколько секунд показываем).
    Result(Animal, f32),
}

/// Колесо выбора зверька.
#[derive(Clone, Copy)]
struct Wheel {
    angle: f32,
    speed: f32,
    /// Как быстро тормозит.
    brake: f32,
    stage: Stage,
    t: f32,
}

impl Wheel {
    /// Кадр торможения (угол уже повёрнут на `speed * dt`): тормозит как
    /// обычно, под конец доползает до сектора со зверьком `want` и плавно
    /// встаёт на нём. Вернуть: остановилось.
    fn brake_to(&mut self, want: Animal, dt: f32) -> bool {
        let k = self.under_pointer();
        if self.speed > CREEP {
            self.speed = (self.speed * (-self.brake * dt).exp()).max(CREEP);
        } else if sector_animal(k) != want {
            self.speed = CREEP;
        } else {
            // Нужный сектор: встать, не доезжая его края.
            let width = std::f32::consts::TAU / SECTORS as f32;
            let a = (-std::f32::consts::FRAC_PI_2 - self.angle).rem_euclid(std::f32::consts::TAU);
            let left = a - k as f32 * width - width * 0.2;
            self.speed = if left <= 0.01 { 0.0 } else { (self.speed - self.speed * self.speed / (2.0 * left) * dt).max(0.0) };
        }
        self.speed <= 0.0
    }

    /// Сектор под стрелкой (стрелка сверху).
    fn under_pointer(&self) -> usize {
        let a = (-std::f32::consts::FRAC_PI_2 - self.angle).rem_euclid(std::f32::consts::TAU);
        ((a / (std::f32::consts::TAU / SECTORS as f32)) as usize).min(SECTORS - 1)
    }
}
/// После поимки (или побега) — сколько ещё длится представление.
const AFTER: f32 = 1.2;

/// Бегун по клеткам: из клетки `from` в соседнюю `to`, пройдено `u` (0..1).
/// Им же бегает воришка у полицейского (police.rs).
#[derive(Clone, Copy)]
pub(crate) struct Mover {
    pub(crate) from: IVec2,
    pub(crate) to: IVec2,
    pub(crate) u: f32,
    pub(crate) dir: Direction,
    /// Смотрит влево (для рисунка).
    pub(crate) left: bool,
}

impl Mover {
    pub(crate) fn new(at: IVec2) -> Self {
        Self { from: at, to: at, u: 0.0, dir: Direction::Right, left: false }
    }

    pub(crate) fn moving(&self) -> bool {
        self.from != self.to
    }

    /// Центр, пиксели.
    pub(crate) fn pos(&self, ts: f32) -> Vec2 {
        let a = (self.from.as_vec2() + 0.5) * ts;
        let b = (self.to.as_vec2() + 0.5) * ts;
        a.lerp(b, self.u)
    }

    /// Шаг: `want` — куда хотят (None — остановиться на клетке);
    /// `turn_back` — можно ли развернуться посреди клетки.
    pub(crate) fn step(&mut self, want: Option<Direction>, speed: f32, dt: f32, turn_back: bool, free: &impl Fn(IVec2) -> bool) {
        if let Some(d) = want {
            if !self.moving() {
                self.go(self.from, d, free);
            } else if turn_back && d == self.dir.opposite() {
                std::mem::swap(&mut self.from, &mut self.to);
                self.u = 1.0 - self.u;
                self.set_dir(d);
            }
        }
        if !self.moving() {
            return;
        }
        self.u += speed * dt;
        while self.u >= 1.0 {
            self.u -= 1.0;
            self.from = self.to;
            // На клетке: свернуть, куда просят; нельзя — дальше прямо,
            // пока кнопку держат; отпустили — стоп.
            let dir = self.dir;
            let ok = match want {
                Some(d) => self.go(self.from, d, free) || self.go(self.from, dir, free),
                None => false,
            };
            if !ok {
                self.to = self.from;
                self.u = 0.0;
                break;
            }
        }
    }

    fn go(&mut self, at: IVec2, d: Direction, free: &impl Fn(IVec2) -> bool) -> bool {
        let n = at + d.vector();
        if free(n) {
            self.from = at;
            self.to = n;
            self.set_dir(d);
            true
        } else {
            false
        }
    }

    fn set_dir(&mut self, d: Direction) {
        self.dir = d;
        match d {
            Direction::Left => self.left = true,
            Direction::Right => self.left = false,
            _ => {}
        }
    }
}

/// Чем кончилось.
#[derive(Clone, Copy, PartialEq)]
enum End {
    Caught(Vec2),
    Escaped(Vec2),
}

/// Идущие салки.
pub struct RunShow {
    /// Прошло реальных секунд забега (пока колесо — 0).
    pub t: f32,
    cat: Mover,
    mouse: Mover,
    /// Индекс игрока-родителя, если второго зверька ведёт он.
    parent: Option<usize>,
    /// Колесо (пока не выбрали зверька) — потом None.
    wheel: Option<Wheel>,
    /// Кем играет ребёнок.
    child: Animal,
    /// Где начинают: ребёнок и второй зверёк.
    start: (IVec2, IVec2),
    /// Ёжик идёт домой (если выпал ёжик).
    hedge: Option<Box<Hedge>>,
    /// Утёнок догоняет маму (если выпал утёнок).
    duck: Option<Box<Duck>>,
    /// Мышка-воришка сыра (если выпала она).
    cheese: Option<Box<Cheese>>,
    /// Пчёлка и дождь (если выпала пчёлка).
    bee: Option<Box<Bee>>,
    /// Рыбка и большая рыба (если выпала рыбка).
    fish: Option<Box<Fish>>,
    /// Конец и сколько прошло после него.
    end: Option<(End, f32)>,
    /// Через сколько секунд зверёк снова подаст голос (пока идёт).
    voice: f32,
}

impl RunShow {
    /// Ребёнок играет зверьком `a`: его зверёк — у ребёнка, второй — далеко.
    fn place(&mut self, a: Animal) {
        self.child = a;
        let (me, other) = self.start;
        let (cat_at, mouse_at) = if a == Animal::Cat { (me, other) } else { (other, me) };
        self.cat = Mover::new(cat_at);
        self.cat.left = mouse_at.x < cat_at.x;
        self.mouse = Mover::new(mouse_at);
        self.mouse.left = cat_at.x > mouse_at.x;
    }
}

impl Game {
    /// Идёт забег (танки спрятаны и стоят).
    pub fn run_active(&self) -> bool {
        matches!(self.show, Some(Show::Run(_)))
    }

    /// Можно ли коту или мышке в клетку: не стена, не вода, не штаб.
    fn chase_free(&self, t: IVec2) -> bool {
        let (w, h) = (self.map.width, self.map.height);
        t.x >= 0 && t.y >= 0 && t.x < w && t.y < h && !matches!(self.map.get_tile(t.x, t.y), Tile::Brick | Tile::Steel | Tile::Water | Tile::Eagle)
    }

    /// Расстояния по клеткам от `from` до всех клеток (-1 — не дойти).
    fn chase_dist(&self, from: IVec2) -> Vec<i32> {
        let (w, h) = (self.map.width, self.map.height);
        let idx = |t: IVec2| (t.x + t.y * w) as usize;
        let mut d = vec![-1; (w * h) as usize];
        if !self.chase_free(from) {
            return d;
        }
        let mut q = VecDeque::new();
        d[idx(from)] = 0;
        q.push_back(from);
        while let Some(c) = q.pop_front() {
            for dir in Direction::all() {
                let n = c + dir.vector();
                if self.chase_free(n) && d[idx(n)] < 0 {
                    d[idx(n)] = d[idx(c)] + 1;
                    q.push_back(n);
                }
            }
        }
        d
    }

    /// Бонус «Бегун»: начать салки.
    pub(crate) fn start_run_show(&mut self) {
        let ts = self.tile_size;
        let (w, h) = (self.map.width, self.map.height);
        // Кот — там, где ребёнок (или где он появится), в ближайшей
        // свободной клетке.
        let child_at = self
            .players
            .get(self.child)
            .map(|p| if p.tank.alive { p.tank.pos } else { p.spawn })
            .map(|p| ((p + vec2(ts, ts) * 0.5) / ts).floor().as_ivec2())
            .unwrap_or(ivec2(w / 2, h - 3));
        let all: Vec<IVec2> = (0..w).flat_map(|x| (0..h).map(move |y| ivec2(x, y))).filter(|t| self.chase_free(*t)).collect();
        let Some(cat_at) = all.iter().copied().min_by_key(|t| (*t - child_at).abs().element_sum()) else { return };
        // Второй зверёк — далеко от ребёнка (по пути 10–16 клеток, а если
        // таких нет — самая дальняя достижимая).
        let dist = self.chase_dist(cat_at);
        let reach: Vec<(IVec2, i32)> = all.iter().map(|t| (*t, dist[(t.x + t.y * w) as usize])).filter(|(_, d)| *d > 0).collect();
        let good: Vec<IVec2> = reach.iter().filter(|(_, d)| (10..=16).contains(d)).map(|(t, _)| *t).collect();
        let mouse_at = if good.is_empty() {
            reach.iter().max_by_key(|(_, d)| *d).map(|(t, _)| *t).unwrap_or(cat_at)
        } else {
            good[rand::gen_range(0, good.len())]
        };
        let parent = match self.runner {
            RunnerChoice::Parent if self.players.len() > 1 => Some(1 - self.child.min(1)),
            _ => None,
        };
        self.quiet_enemy_bullets();
        self.bullets.clear();
        let wheel = Wheel { angle: rand::gen_range(0.0, std::f32::consts::TAU), speed: 0.0, brake: 1.0, stage: Stage::Wait, t: 0.0 };
        let mut r = RunShow { t: 0.0, cat: Mover::new(cat_at), mouse: Mover::new(mouse_at), parent, wheel: Some(wheel), child: Animal::Cat, start: (cat_at, mouse_at), hedge: None, duck: None, cheese: None, bee: None, fish: None, end: None, voice: 0.0 };
        r.place(Animal::Cat);
        self.show = Some(Show::Run(r));
    }

    /// Колесо: кадр. Выстрел ребёнка — крутить, ещё раз — тормозить.
    /// Вернуть выбранного зверька, когда показали «Ты — …!».
    fn wheel_tick(&mut self, dt: f32) -> Option<Animal> {
        let fire = self.players.get(self.child).is_some_and(|p| p.keys.fire_pressed());
        let Some(Show::Run(r)) = &mut self.show else { return None };
        let w = r.wheel.as_mut()?;
        w.t += dt;
        w.angle += w.speed * dt;
        let mut done = None;
        match w.stage {
            Stage::Wait => {
                if fire || w.t >= WHEEL_AUTO {
                    w.stage = Stage::Spin(0.0);
                    w.speed = rand::gen_range(8.0, 11.0);
                }
            }
            Stage::Spin(s) => {
                let s = s + dt;
                w.stage = Stage::Spin(s);
                if (fire && s > 0.4) || s >= SPIN_AUTO {
                    w.stage = Stage::Stop;
                    // Тормозит не сразу: 2–3 секунды.
                    w.brake = rand::gen_range(0.9, 1.3);
                }
            }
            Stage::Stop => {
                // Очерёдность: пока не выпадут все зверята, тот же не
                // выпадает. Колесо тормозит как обычно, а под конец медленно
                // доползает до зверька по очереди и останавливается на нём.
                let want = animal(session::with(|s| s.animals.peek()));
                if w.brake_to(want, dt) {
                    session::with(|s| s.animals.take());
                    w.stage = Stage::Result(sector_animal(w.under_pointer()), 0.0);
                }
            }
            Stage::Result(a, s) => {
                w.stage = Stage::Result(a, s + dt);
                if s + dt >= RESULT {
                    done = Some(a);
                }
            }
        }
        let stopped = match w.stage {
            Stage::Result(a, 0.0) => Some(a),
            _ => None,
        };
        if let Some(a) = stopped {
            // Выпал зверёк — он сразу «здоровается» своим голосом.
            self.sfx.push(Sfx::LifeUp);
            self.sfx.push(voice(a));
        }
        done
    }

    /// Компьютер за мышку: в соседнюю клетку, где дальше всего от кота
    /// (из равных — случайно).
    fn mouse_ai(&self, r: &RunShow) -> Option<Direction> {
        let w = self.map.width;
        let dist = self.chase_dist(r.cat.to);
        let at = r.mouse.to;
        let mut best: Vec<(Direction, i32)> = Vec::new();
        for d in Direction::all() {
            let n = at + d.vector();
            if !self.chase_free(n) {
                continue;
            }
            let v = dist[(n.x + n.y * w) as usize];
            // Не бежать назад, если есть куда ещё (меньше метаний).
            let v = if d == r.mouse.dir.opposite() && r.mouse.moving() { v - 1 } else { v };
            best.push((d, v));
        }
        let top = best.iter().map(|(_, v)| *v).max()?;
        let opts: Vec<Direction> = best.into_iter().filter(|(_, v)| *v == top).map(|(d, _)| d).collect();
        // Держим направление, если оно среди лучших.
        if opts.contains(&r.mouse.dir) {
            return Some(r.mouse.dir);
        }
        Some(opts[rand::gen_range(0, opts.len())])
    }

    /// Кадр «Ёжик идёт домой»: стрелки ребёнка, кнопка родителя — как
    /// будто дошёл; дома — награда и монетка, сова поймала — без награды;
    /// чуть погодя — конец.
    fn hedge_tick(&mut self, dt: f32) {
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
    fn duck_tick(&mut self, dt: f32) {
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
    fn cheese_tick(&mut self, dt: f32) {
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
    fn bee_tick(&mut self, dt: f32) {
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
    fn fish_tick(&mut self, dt: f32) {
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

    /// Компьютер за кошку: по кратчайшему пути к мышке, но иногда
    /// присаживается передохнуть (None — сидит).
    fn cat_ai(&self, r: &RunShow) -> Option<Direction> {
        let run = (r.t - READY).max(0.0);
        if run % (CAT_RUN + CAT_REST) > CAT_RUN {
            return None;
        }
        let w = self.map.width;
        let dist = self.chase_dist(r.mouse.to);
        let at = r.cat.to;
        Direction::all()
            .into_iter()
            .filter(|d| self.chase_free(at + d.vector()))
            .map(|d| {
                let n = at + d.vector();
                (d, dist[(n.x + n.y * w) as usize])
            })
            .filter(|(_, v)| *v >= 0)
            .min_by_key(|(_, v)| *v)
            .map(|(d, _)| d)
    }

    /// Кошка за компьютер сейчас отдыхает.
    fn cat_resting(&self, r: &RunShow) -> bool {
        r.parent.is_none() && r.child == Animal::Mouse && r.end.is_none() && r.t >= READY && (r.t - READY) % (CAT_RUN + CAT_REST) > CAT_RUN
    }

    /// Кадр салок (сначала — колесо).
    pub(crate) fn run_tick(&mut self, dt: f32) {
        if matches!(&self.show, Some(Show::Run(r)) if r.wheel.is_some()) {
            // Стрелки читаем, чтобы зажатые не сработали потом разом.
            if let Some(p) = self.players.get_mut(self.child) {
                p.dir_input.update(&p.keys);
            }
            if let Some(a) = self.wheel_tick(dt) {
                if let Some(Show::Run(r)) = &mut self.show {
                    r.wheel = None;
                    r.place(a);
                    match a {
                        Animal::Hedgehog => r.hedge = Some(Box::new(Hedge::new())),
                        Animal::Duckling => r.duck = Some(Box::new(Duck::new())),
                        Animal::CheeseMouse => r.cheese = Some(Box::new(Cheese::new())),
                        Animal::Bee => r.bee = Some(Box::new(Bee::new())),
                        Animal::Fish => r.fish = Some(Box::new(Fish::new())),
                        _ => {}
                    }
                }
            }
            return;
        }
        if matches!(&self.show, Some(Show::Run(r)) if r.hedge.is_some()) {
            self.hedge_tick(dt);
            return;
        }
        if matches!(&self.show, Some(Show::Run(r)) if r.duck.is_some()) {
            self.duck_tick(dt);
            return;
        }
        if matches!(&self.show, Some(Show::Run(r)) if r.cheese.is_some()) {
            self.cheese_tick(dt);
            return;
        }
        if matches!(&self.show, Some(Show::Run(r)) if r.bee.is_some()) {
            self.bee_tick(dt);
            return;
        }
        if matches!(&self.show, Some(Show::Run(r)) if r.fish.is_some()) {
            self.fish_tick(dt);
            return;
        }
        let ts = self.tile_size;
        let child = self.child;
        let (cat_v, mouse_v, limit) = (self.tuning.cat_speed, self.tuning.mouse_speed, self.tuning.chase_time);
        let Some(Show::Run(r)) = &self.show else { return };
        let ready = r.t < READY;
        let parent = r.parent;
        let child_cat = r.child == Animal::Cat;
        let ai = if parent.is_none() && !ready && r.end.is_none() {
            if child_cat { self.mouse_ai(r) } else { self.cat_ai(r) }
        } else {
            None
        };
        // Кнопки (читаем всегда — чтобы зажатые заранее сработали сразу).
        let mut want_child = None;
        if let Some(p) = self.players.get_mut(child) {
            want_child = p.dir_input.update(&p.keys);
        }
        let mut want_other = ai;
        if let Some(pi) = parent {
            if let Some(p) = self.players.get_mut(pi) {
                want_other = p.dir_input.update(&p.keys);
            }
        }
        let (want_cat, want_mouse) = if child_cat { (want_child, want_other) } else { (want_other, want_child) };
        // Ведут люди — стоп, когда отпустили кнопку; компьютер — нет.
        let (cat_human, mouse_human) = if child_cat { (true, parent.is_some()) } else { (parent.is_some(), true) };
        let free = |t: IVec2| self.chase_free(t);
        let Some(Show::Run(r)) = &self.show else { return };
        let mut cat = r.cat;
        let mut mouse = r.mouse;
        let mut end = r.end;
        let t = r.t + dt;
        if let Some((_, after)) = &mut end {
            *after += dt;
        } else if !ready {
            cat.step(want_cat, cat_v, dt, cat_human, &free);
            mouse.step(want_mouse, mouse_v, dt, mouse_human, &free);
            let (cp, mp) = (cat.pos(ts), mouse.pos(ts));
            if (cp - mp).length() < ts * 1.1 {
                end = Some((End::Caught(mp), 0.0));
            } else if t >= READY + limit {
                end = Some((End::Escaped(mp), 0.0));
            }
        }
        let finished = end.is_some_and(|(_, a)| a >= AFTER);
        // Награда: кошкой — поймал, мышкой — убежала.
        let win_now = match end {
            Some((End::Caught(at), a)) if a == 0.0 && child_cat => Some(at),
            Some((End::Escaped(at), a)) if a == 0.0 && !child_cat => Some(at),
            _ => None,
        };
        if let Some(Show::Run(r)) = &mut self.show {
            r.t = t;
            r.cat = cat;
            r.mouse = mouse;
            r.end = end;
        }
        let me_moving = if child_cat { cat.moving() } else { mouse.moving() };
        self.voice_step(me_moving && !ready && end.is_none(), dt);
        if let Some(at) = win_now {
            self.run_won(at);
        }
        if finished {
            self.show = None;
        }
    }

    /// Зверёк ребёнка, пока идёт (`on` — держат стрелку и игра идёт),
    /// время от времени подаёт голос; остановился — замолкает, а тронулся
    /// — почти сразу снова.
    fn voice_step(&mut self, on: bool, dt: f32) {
        let Some(Show::Run(r)) = &mut self.show else { return };
        if !on {
            r.voice = r.voice.min(0.25);
            return;
        }
        r.voice -= dt;
        if r.voice > 0.0 {
            return;
        }
        r.voice = voice_every(r.child);
        let s = voice(r.child);
        self.sfx.push(s);
    }

    /// Ребёнок выиграл (кошкой поймал, мышкой убежал, зверёк дошёл домой
    /// по правилам): звёздочки и награда — щит, граната (бонусные танки
    /// замирают, а не взрываются), лопата, +1 жизнь — и монетка.
    fn run_won(&mut self, at: Vec2) {
        let child = self.child;
        self.wallet_fx.push(wallet::change(1));
        // Без взрыва (это же игра в салки) — только звёздочки (draw_run).
        self.sfx.push(Sfx::LifeUp);
        for k in [BonusKind::Helmet, BonusKind::Grenade, BonusKind::Timer, BonusKind::Shovel, BonusKind::Life] {
            self.apply_bonus(child, k);
        }
        let points = self.tuning.bonus_points;
        self.award(child, points, at);
    }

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
            let cam = super::hud::game_camera(ts, self.map.width, self.map.height);
            super::worlds::clip_to_field(&cam, field);
            d.draw(ts);
            super::worlds::unclip();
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
            let cam = super::hud::game_camera(ts, self.map.width, self.map.height);
            super::worlds::clip_to_field(&cam, field);
            b.draw(ts);
            super::worlds::unclip();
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
    fn draw_run_msg(&self, msg: &[&str], field: Vec2) {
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
    fn draw_chase(&self, r: &RunShow, field: Vec2) {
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
    fn draw_wheel(&self, w: &Wheel, field: Vec2) {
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

    /// Второго зверька ведёт родитель.
    fn runner_parent(&self) -> bool {
        matches!(self.runner, RunnerChoice::Parent) && self.players.len() > 1
    }

    /// Нарисовать героя, отражённого по горизонтали, если он смотрит
    /// влево (рисунки — мордой вправо).
    fn mirrored(&self, c: Vec2, left: bool, draw: impl FnOnce()) {
        if !left {
            draw();
            return;
        }
        let ts = self.tile_size;
        let cam = super::hud::game_camera(ts, self.map.width, self.map.height);
        let mut m = super::hud::game_camera(ts, self.map.width, self.map.height);
        m.target.x = 2.0 * c.x - cam.target.x;
        m.zoom.x = -cam.zoom.x;
        set_camera(&m);
        draw();
        set_camera(&cam);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Колесо всегда встаёт на зверька по очереди, откуда бы ни
    /// тормозило, и встаёт внутри его сектора.
    #[test]
    fn wheel_stops_on_wanted_animal() {
        for i in 0..200 {
            let want = animal(i % ANIMALS);
            let mut w = Wheel { angle: rand::gen_range(0.0, std::f32::consts::TAU), speed: rand::gen_range(8.0, 11.0), brake: rand::gen_range(0.9, 1.3), stage: Stage::Stop, t: 0.0 };
            let dt = 1.0 / 60.0;
            let mut t = 0.0;
            loop {
                w.angle += w.speed * dt;
                if w.brake_to(want, dt) {
                    break;
                }
                t += dt;
                assert!(t < 20.0, "колесо не остановилось");
            }
            assert_eq!(sector_animal(w.under_pointer()), want);
        }
    }

    /// Колода зверят: за круг — все по разу.
    #[test]
    fn animals_all_before_repeat() {
        let mut d = session::Deck::new(ANIMALS);
        let mut last = None;
        for _ in 0..5 {
            let mut got: Vec<usize> = (0..ANIMALS).map(|_| d.take()).collect();
            assert_ne!(Some(got[0]), last, "подряд один и тот же");
            last = got.last().copied();
            got.sort();
            assert_eq!(got, (0..ANIMALS).collect::<Vec<_>>());
        }
    }
}
