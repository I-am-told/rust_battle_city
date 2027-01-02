//! Память между играми (файл session.txt рядом с config.ron, сохраняется
//! при каждом изменении — даже если игру просто закрыли):
//! - какие вопросы уже были (ракета и профессии) — не повторяются, пока не
//!   кончатся;
//! - «колоды» для очерёдности: поездки (ракета, врач, пожарный,
//!   полицейский), миры ракеты (космос, небо, море, под землёй) и виды
//!   планет идут по кругу в случайном порядке, и одно и то же не бывает
//!   два раза подряд (даже на стыке кругов);
//! - зверята на колесе: пока не выпадут все, один и тот же не повторяется;
//! - виды пожара у пожарного, сюжеты полицейского и виды «Беды» — по
//!   очереди.
//!
//! Так сюжет из прошлой игры не повторится сразу и в следующей: колода
//! продолжается с того места, где остановились. Файла нет или он
//! испорчен — просто начинаем с нуля. Если в новой версии игры вариантов
//! стало больше (новый сюжет), текущий круг начинается заново — со всеми.

use std::path::{Path, PathBuf};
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

    /// Строка для файла: «сколько последний осталось», например
    /// `9 4 7,1,3` (последний «-», если не было; осталось пусто — «-»).
    fn dump(&self) -> String {
        let last = self.last.map_or("-".to_string(), |l| l.to_string());
        let left = if self.left.is_empty() {
            "-".to_string()
        } else {
            self.left.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
        };
        format!("{} {last} {left}", self.n)
    }

    /// Прочитать строку из `dump`. Непонятное — пропускаем. Вариантов
    /// стало другое число — круг заново (последний помним, если он есть).
    fn restore(&mut self, text: &str) {
        let mut it = text.split_whitespace();
        let (Some(n), Some(last), Some(left)) = (it.next(), it.next(), it.next()) else { return };
        let Ok(n) = n.parse::<usize>() else { return };
        self.last = last.parse::<usize>().ok().filter(|&l| l < self.n);
        let left: Vec<usize> = left.split(',').filter_map(|x| x.parse().ok()).collect();
        let mut seen = vec![false; self.n];
        let ok = n == self.n && left.iter().all(|&x| x < self.n && !std::mem::replace(&mut seen[x], true));
        self.left = if ok { left } else { Vec::new() };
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
    pub disasters: Deck,
    /// «Спасатели»: кто выпадет на колесе (пожарный, врач, полиция, «Беда»).
    pub jobs: Deck,
}

static SESSION: Mutex<Session> = Mutex::new(Session {
    quiz_seen: Vec::new(),
    trips: Deck::new(3),
    places: Deck::new(4),
    planets: Deck::new(super::rocket::PLANET_KINDS),
    animals: Deck::new(super::runner_show::ANIMALS),
    fire_scenes: Deck::new(super::fire::SCENES),
    crimes: Deck::new(super::police::CRIMES),
    disasters: Deck::new(super::disaster::DISASTERS),
    jobs: Deck::new(4),
});

/// Куда сохранять (задаёт `load` при запуске игры; в тестах — никуда) и
/// что сохранили в последний раз (чтобы не писать файл без изменений).
static FILE: Mutex<Option<(PathBuf, String)>> = Mutex::new(None);

/// Сделать что-то с сессией (и сохранить, если что-то поменялось).
pub fn with<R>(f: impl FnOnce(&mut Session) -> R) -> R {
    let mut s = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    let r = f(&mut s);
    let mut file = FILE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((path, saved)) = file.as_mut() {
        let text = dump(&s);
        if text != *saved {
            write(path, &text);
            *saved = text;
        }
    }
    r
}

/// Файл памяти рядом с config.ron.
pub fn path(dir: &Path) -> PathBuf {
    let p = dir.join("session.txt");
    p.strip_prefix(".").map(|x| x.to_path_buf()).unwrap_or(p)
}

/// При запуске: прочитать память из файла и дальше сохранять туда же.
pub fn load(path: PathBuf) {
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mut s = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    restore(&mut s, &text);
    let saved = dump(&s);
    *FILE.lock().unwrap_or_else(|e| e.into_inner()) = Some((path, saved));
}

/// Записать через временный файл (чтобы при выключении не остался
/// обрывок). Не вышло — не страшно, игра идёт дальше.
fn write(path: &Path, text: &str) {
    let tmp = path.with_extension("txt.tmp");
    if let Err(e) = std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, path)) {
        eprintln!("Не удалось сохранить {}: {e}", path.display());
    }
}

/// Колоды по именам (для файла).
macro_rules! decks {
    ($s:expr) => {
        [
            ("trips", &$s.trips),
            ("places", &$s.places),
            ("planets", &$s.planets),
            ("animals", &$s.animals),
            ("fire", &$s.fire_scenes),
            ("crimes", &$s.crimes),
            ("disasters", &$s.disasters),
            ("jobs", &$s.jobs),
        ]
    };
}

/// Текст файла: по строке на колоду (`fire 9 4 7,1,3`), потом по строке
/// на каждый уже заданный вопрос (`seen m3+4`).
fn dump(s: &Session) -> String {
    let mut out = String::new();
    for (name, d) in decks!(s) {
        out += &format!("{name} {}\n", d.dump());
    }
    for k in &s.quiz_seen {
        out += &format!("seen {k}\n");
    }
    out
}

/// Прочитать текст из `dump` (непонятные строки пропускаем).
fn restore(s: &mut Session, text: &str) {
    for line in text.lines() {
        let Some((name, rest)) = line.split_once(' ') else { continue };
        let rest = rest.trim();
        if name == "seen" {
            if !rest.is_empty() && !s.quiz_seen.iter().any(|k| k == rest) {
                s.quiz_seen.push(rest.to_string());
            }
            continue;
        }
        let deck = match name {
            "trips" => &mut s.trips,
            "places" => &mut s.places,
            "planets" => &mut s.planets,
            "animals" => &mut s.animals,
            "fire" => &mut s.fire_scenes,
            "crimes" => &mut s.crimes,
            "disasters" => &mut s.disasters,
            "jobs" => &mut s.jobs,
            _ => continue,
        };
        deck.restore(rest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Session {
        Session {
            quiz_seen: Vec::new(),
            trips: Deck::new(4),
            places: Deck::new(4),
            planets: Deck::new(5),
            animals: Deck::new(6),
            fire_scenes: Deck::new(9),
            crimes: Deck::new(3),
            disasters: Deck::new(4),
            jobs: Deck::new(4),
        }
    }

    /// Сохранили посреди круга, загрузили в «новой игре» — остаток круга
    /// тот же, что был бы без перезапуска, и вопросы помнятся.
    #[test]
    fn session_survives_restart() {
        let mut a = fresh();
        for _ in 0..4 {
            a.fire_scenes.take();
            a.crimes.take();
        }
        a.trips.used(2);
        a.quiz_seen.push("m3+4".into());
        a.quiz_seen.push("fire18".into());
        let text = dump(&a);
        let mut b = fresh();
        restore(&mut b, &text);
        assert_eq!(dump(&b), text);
        // Остаток круга — тот же самый (дальше круги случайные).
        while !a.fire_scenes.left.is_empty() {
            assert_eq!(a.fire_scenes.take(), b.fire_scenes.take());
        }
        while !a.crimes.left.is_empty() {
            assert_eq!(a.crimes.take(), b.crimes.take());
        }
        assert!(b.fire_scenes.left.is_empty() && b.crimes.left.is_empty());
        assert_eq!(b.quiz_seen, vec!["m3+4".to_string(), "fire18".to_string()]);
    }

    /// Испорченный файл или колода, в которой вариантов стало больше
    /// (новый сюжет), — круг заново, все варианты по разу, а последний
    /// сыгранный первым не выпадает.
    #[test]
    fn session_bad_or_grown_file() {
        let mut b = fresh();
        restore(&mut b, "fire 9 2 1,1,5\ncrimes 2 1 0\nплохо\nanimals x y z\n");
        assert_eq!(b.fire_scenes.last, Some(2));
        assert!(b.fire_scenes.left.is_empty());
        assert_eq!(b.crimes.last, Some(1));
        assert!(b.crimes.left.is_empty());
        let first = b.crimes.take();
        assert_ne!(first, 1);
        let mut got = vec![first, b.crimes.take(), b.crimes.take()];
        got.sort();
        assert_eq!(got, vec![0, 1, 2]);
        let mut f: Vec<usize> = (0..9).map(|_| b.fire_scenes.take()).collect();
        assert_ne!(f[0], 2);
        f.sort();
        assert_eq!(f, (0..9).collect::<Vec<_>>());
    }
}
