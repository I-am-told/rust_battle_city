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

mod draw;
mod games;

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
