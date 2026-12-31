//! То, что живёт, пока игра запущена (и в новой игре тоже), а после
//! выхода — с нуля:
//! - какие вопросы уже были (ракета и профессии) — не повторяются, пока не
//!   кончатся;
//! - «колоды» для очерёдности: поездки (ракета, врач, пожарный,
//!   полицейский), миры ракеты (космос, небо, море, под землёй) и виды
//!   планет идут по кругу в случайном порядке, и одно и то же не бывает
//!   два раза подряд (даже на стыке кругов);
//! - зверята на колесе: пока не выпадут все, один и тот же не повторяется;
//! - виды пожара у пожарного и сюжеты полицейского — по очереди.

use std::sync::Mutex;
use macroquad::rand;

/// Колода из `n` вариантов: каждый круг — все по разу в случайном порядке.
pub struct Deck {
    n: usize,
    left: Vec<usize>,
    last: Option<usize>,
}

impl Deck {
    pub const fn new(n: usize) -> Self {
        Self { n, left: Vec::new(), last: None }
    }

    fn refill(&mut self) {
        let mut v: Vec<usize> = (0..self.n).collect();
        for i in (1..v.len()).rev() {
            v.swap(i, rand::gen_range(0, i + 1));
        }
        // Первым в новом круге не должен быть тот, что был последним.
        // (вынимаем с конца — значит, проверяем последний элемент).
        let n = v.len();
        if n > 1 && Some(v[n - 1]) == self.last {
            v.swap(0, n - 1);
        }
        self.left = v;
    }

    /// Что будет следующим (не вынимая).
    pub fn peek(&mut self) -> usize {
        if self.left.is_empty() {
            self.refill();
        }
        self.left[self.left.len() - 1]
    }

    /// Вынуть следующее.
    pub fn take(&mut self) -> usize {
        let i = self.peek();
        self.left.pop();
        self.last = Some(i);
        i
    }

    /// Вариант `i` выпал вне очереди (например, «ракета за погибшего»):
    /// убрать его из текущего круга и запомнить как последний.
    pub fn used(&mut self, i: usize) {
        if self.left.is_empty() {
            self.refill();
        }
        self.left.retain(|x| *x != i);
        self.last = Some(i);
    }
}

pub struct Session {
    pub quiz_seen: Vec<String>,
    pub trips: Deck,
    pub places: Deck,
    pub planets: Deck,
    pub animals: Deck,
    pub fire_scenes: Deck,
    pub crimes: Deck,
}

static SESSION: Mutex<Session> = Mutex::new(Session {
    quiz_seen: Vec::new(),
    trips: Deck::new(4),
    places: Deck::new(4),
    planets: Deck::new(super::rocket::PLANET_KINDS),
    animals: Deck::new(super::runner_show::ANIMALS),
    fire_scenes: Deck::new(super::fire::SCENES),
    crimes: Deck::new(super::police::CRIMES),
});

/// Сделать что-то с сессией.
pub fn with<R>(f: impl FnOnce(&mut Session) -> R) -> R {
    let mut s = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut s)
}
