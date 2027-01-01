//! Задания в ракете: математика и английский (цвета, животные, глаголы).
//!
//! Каждый полёт — случайно: пример `a + b = ?`, английское слово,
//! «Сколько лапок у паука?», «Выбери летний месяц» (см. quiz_more.rs),
//! чтение, «Выбери хищника / травоядное», «Выбери фрукт / овощ» (см.
//! quiz_learn.rs), геометрия и измерения (см. geometry.rs).
//! В примерах вместо точек — предметы для счёта (яблоки, какашки, котята,
//! груши…), каждый раз другие; по желанию (пункт меню HINT) — подсказка:
//! через 4 секунды «+» исчезает и предметы на секунду съезжаются в одну
//! кучку, потом расходятся; повтор через 10 секунд.
//! Английский бывает двух видов, тоже случайно:
//! - сверху картинка — в пузырях 4 английских слова, найти, как она
//!   называется;
//! - сверху английское слово — в пузырях 4 картинки, найти, что оно значит.
//!
//! Неверные варианты — из той же темы (цвет к цвету, животное к животному).
//! Озвучки нет, все картинки нарисованы примитивами. Надписи — шрифтом с
//! русскими буквами: сверху подсказка для взрослого («Как это
//! по-английски?»), после ответа — перевод («YELLOW — жёлтый»).
//!
//! Новую тему добавлять так: вариант в `Topic`, список слов в `words` и
//! рисунок в `draw_item`.

use macroquad::prelude::*;
// Все надписи заданий — шрифтом с русскими буквами (Nunito).
use crate::ui_text::{draw_text_nice as draw_text, measure_text_nice as measure_text};
use super::quiz_more::{draw_count, draw_season, season_of, COUNT, MONTHS, RANDOM_N, SEASON_ADJ};
use super::quiz_learn::{draw_pic, pick_one_of, Pic, ANIMALS, FOODS, READ};
use super::quiz_syll::{self, CONSONANTS, VOWELS};
use super::doctor::{self, Aid, Part, CASES};
use super::fire::{self, Icon};
use super::police;
use super::geometry::{self, Ans};

mod draw;
mod pictures;
pub use draw::*;
pub use pictures::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Topic {
    Colors,
    Animals,
    Verbs,
    Food,
    Numbers,
}

impl Topic {
    pub const ALL: [Topic; 5] = [Topic::Colors, Topic::Animals, Topic::Verbs, Topic::Food, Topic::Numbers];

    fn words(self) -> &'static [&'static str] {
        match self {
            Topic::Colors => &["RED", "YELLOW", "GREEN", "BLUE", "ORANGE", "PINK", "PURPLE", "BROWN", "WHITE", "BLACK"],
            Topic::Animals => &[
                "CAT", "DOG", "FISH", "BIRD", "FROG", "PIG", "COW", "DUCK", "LION", "BEAR", "WOLF", "GIRAFFE", "ELEPHANT", "SHEEP", "FOX", "TIGER", "OWL", "SHARK", "HORSE",
                "ZEBRA",
            ],
            Topic::Food => &["APPLE", "PEAR", "BANANA", "ORANGE", "LEMON", "CARROT", "POTATO", "CABBAGE", "ONION", "CUCUMBER"],
            Topic::Numbers => &["ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE"],
            Topic::Verbs => &["RUN", "JUMP", "SWIM", "SLEEP", "EAT", "DRINK", "SIT", "READ", "DANCE"],
        }
    }

    /// Перевод — в том же порядке, что `words`.
    fn russian(self) -> &'static [&'static str] {
        match self {
            Topic::Colors => &["красный", "жёлтый", "зелёный", "синий", "оранжевый", "розовый", "фиолетовый", "коричневый", "белый", "чёрный"],
            Topic::Animals => &[
                "кошка", "собака", "рыба", "птица", "лягушка", "свинья", "корова", "утка", "лев", "медведь", "волк", "жираф", "слон", "овечка", "лиса", "тигр", "сова",
                "акула", "лошадь", "зебра",
            ],
            Topic::Food => &["яблоко", "груша", "банан", "апельсин", "лимон", "морковь", "картошка", "капуста", "лук", "огурец"],
            Topic::Numbers => &["один", "два", "три", "четыре", "пять", "шесть", "семь", "восемь", "девять"],
            Topic::Verbs => &["бежать", "прыгать", "плавать", "спать", "есть", "пить", "сидеть", "читать", "танцевать"],
        }
    }
}

/// Слово из темы.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Item {
    pub topic: Topic,
    pub i: usize,
}

impl Item {
    pub fn word(self) -> &'static str {
        self.topic.words()[self.i]
    }

    pub fn russian(self) -> &'static str {
        self.topic.russian()[self.i]
    }
}

/// Чем считать в примерах (вместо точек) — каждый раз случайно.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Counter {
    Apple,
    Poop,
    Kitten,
    Pear,
    Strawberry,
    Flower,
    Ball,
    Duckling,
    /// Просто точка (для «Сколько?» — считать по картинке).
    Dot,
}

impl Counter {
    pub const ALL: [Counter; 8] = [
        Counter::Apple,
        Counter::Poop,
        Counter::Kitten,
        Counter::Pear,
        Counter::Strawberry,
        Counter::Flower,
        Counter::Ball,
        Counter::Duckling,
    ];
}

/// Что спрашиваем (сверху экрана).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Question {
    /// `minus` — вычитание (a − b), иначе сложение.
    Math { a: u32, b: u32, obj: Counter, minus: bool },
    /// Картинка — найти слово.
    Picture(Item),
    /// Слово — найти картинку.
    Word(Item),
    /// «Сколько лапок у паука?» — номер вопроса из `COUNT` и ответ.
    Count { which: usize, n: u32 },
    /// «Выбери летний месяц» — время года (0 зима … 3 осень).
    Season(usize),
    /// «Какой месяц идёт после марта?» — номер месяца (0 — январь).
    After(usize),
    /// Чтение: предложение из `READ`; «прочитано» — кнопка родителя.
    Read(usize),
    /// «Выбери хищника» (true) / «травоядное» (false); `right` — верное
    /// животное (номер в `ANIMALS`).
    Diet { predator: bool, right: usize },
    /// «Выбери фрукт» (true) / «овощ» (false); `right` — номер в `FOODS`.
    Food { fruit: bool, right: usize },
    /// Врач (бонус «Скорая»): случай из `doctor::CASES`; шаг 0 — «Где
    /// болит?», шаг 1 — «Что делать?».
    Doctor { case: usize, step: u8 },
    /// Пожарный (бонус «Пожарная»): номер вопроса из `fire::QUESTIONS`.
    Fire(usize),
    /// Полицейский (бонус «Полиция»): номер из `police::QUESTIONS`.
    Police(usize),
    /// Врач: «Какой номер у скорой?» (112) — раз за круг вопросов, после
    /// «Что делать?».
    Ambulance112,
    /// Геометрия и измерения: номер из `geometry::TASKS`.
    Geo(usize),
    /// «Проведи танком»: номер из `geometry::DRAWINGS` (ответов нет —
    /// надо объехать точки по порядку; рисует rocket.rs).
    Draw(usize),
    /// «Выбери гласную букву» (`vowel`) / «согласную»: `right` — номер
    /// верной в `quiz_syll::VOWELS` / `CONSONANTS`. За ним — слог.
    Letter { vowel: bool, right: usize },
    /// Слог по буквам: согласная `c` бежит к гласной `v` (quiz_syll.rs);
    /// читает ребёнок, засчитывает родитель (ответов нет).
    Syllable { c: usize, v: usize },
}

/// Что нарисовано в пузыре-ответе.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Number(u32, Counter),
    /// Название месяца (0 — январь).
    Month(usize),
    Word(Item),
    Picture(Item),
    /// Картинка из заданий «выбери».
    Pic(Pic),
    /// Врач: человечек с подсвеченной частью тела / что делать.
    Part(Part),
    Aid(Aid),
    /// Пожарный: картинка-ответ.
    Fire(Icon),
    /// Полицейский: картинка-ответ.
    Police(police::Pic),
    /// Геометрия: фигура, число или длина.
    Geo(Ans),
    /// Буква (вопросы про гласные и согласные).
    Letter(&'static str),
}

/// Чем вопрос отличается от других (для «не повторять за игру»).
pub fn key(q: &Question) -> String {
    match q {
        Question::Math { a, b, minus: false, .. } => format!("m{a}+{b}"),
        Question::Math { a, b, minus: true, .. } => format!("m{a}-{b}"),
        Question::Picture(it) | Question::Word(it) => format!("e{:?}{}", it.topic, it.i),
        Question::Count { which, .. } => format!("c{which}"),
        Question::Season(s) => format!("s{s}"),
        Question::After(m) => format!("n{m}"),
        Question::Read(i) => format!("r{i}"),
        Question::Diet { right, .. } => format!("d{right}"),
        Question::Food { right, .. } => format!("f{right}"),
        Question::Doctor { case, .. } => format!("doc{case}"),
        Question::Fire(i) => format!("fire{i}"),
        Question::Police(i) => format!("pol{i}"),
        Question::Ambulance112 => "amb112".to_string(),
        Question::Geo(i) => format!("g{i}"),
        Question::Draw(i) => format!("p{i}"),
        Question::Letter { vowel: true, right } => format!("lv{right}"),
        Question::Letter { vowel: false, right } => format!("lc{right}"),
        Question::Syllable { c, v } => quiz_syll::syll_key(*c, *v),
    }
}

/// Все вопросы ракеты (их ключи) — чтобы знать, кончились ли.
pub fn rocket_keys(math_max: u32) -> Vec<String> {
    let max = math_max.clamp(2, 20);
    let mut v = Vec::new();
    for sum in 2..=max {
        for a in 1..sum {
            v.push(format!("m{a}+{}", sum - a));
        }
    }
    for a in 2..=MINUS_MAX {
        for b in 1..=a {
            v.push(format!("m{a}-{b}"));
        }
    }
    for topic in Topic::ALL {
        for i in 0..topic.words().len() {
            v.push(key(&Question::Word(Item { topic, i })));
        }
    }
    v.extend((0..COUNT.len()).map(|i| format!("c{i}")));
    v.extend((0..4).map(|i| format!("s{i}")));
    v.extend((0..12).map(|i| format!("n{i}")));
    v.extend((0..READ.len()).map(|i| format!("r{i}")));
    v.extend((0..ANIMALS.len()).map(|i| format!("d{i}")));
    v.extend((0..FOODS.len()).map(|i| format!("f{i}")));
    v.extend((0..geometry::TASKS.len()).map(|i| format!("g{i}")));
    v.extend((0..geometry::DRAWINGS.len()).map(|i| format!("p{i}")));
    v.extend((0..VOWELS.len()).map(|i| format!("lv{i}")));
    v.extend((0..CONSONANTS.len()).map(|i| format!("lc{i}")));
    v
}

/// Вопрос про букву: «Выбери гласную» или «согласную» (поровну).
fn letter() -> (Question, Vec<(View, bool)>) {
    let vowel = rand::gen_range(0, 2) == 0;
    let (right, opts) = quiz_syll::letter_options(vowel);
    (Question::Letter { vowel, right }, opts.into_iter().map(|(l, ok)| (View::Letter(l), ok)).collect())
}

/// Слог после вопроса про букву `q` (если это он).
pub fn syllable_after(q: &Question, seen: &[String]) -> Option<Question> {
    let Question::Letter { vowel, right } = *q else { return None };
    let (c, v) = quiz_syll::next_syllable(vowel, right, seen);
    Some(Question::Syllable { c, v })
}

/// Сколько ещё не было вопросов ракеты.
pub fn rocket_left(math_max: u32, seen: &[String]) -> usize {
    rocket_keys(math_max).iter().filter(|k| !seen.contains(k)).count()
}

/// Сколько ещё не было вопросов врача / пожарного / полицейского.
pub fn doctor_left(seen: &[String]) -> usize {
    (0..CASES.len()).filter(|c| !seen.contains(&format!("doc{c}"))).count()
}

pub fn fire_left(seen: &[String]) -> usize {
    (0..fire::GENERIC_QUESTIONS).filter(|i| !seen.contains(&format!("fire{i}"))).count()
}

pub fn police_left(seen: &[String]) -> usize {
    (0..police::QUESTIONS.len()).filter(|i| !seen.contains(&format!("pol{i}"))).count()
}

/// Новое задание, которого ещё не было в `seen` (если все варианты уже
/// были — какое выпадет).
pub fn new_quiz(math_max: u32, seen: &[String]) -> (Question, Vec<(View, bool)>) {
    let mut last = one_quiz(math_max);
    for _ in 0..80 {
        if !seen.contains(&key(&last.0)) {
            break;
        }
        last = one_quiz(math_max);
    }
    last
}

/// Врач: новый случай, которого ещё не было в `seen`. Если «где болит»
/// не спросить (человек без сознания) — сразу «Что делать?».
pub fn doctor_quiz(seen: &[String]) -> (Question, Vec<(View, bool)>) {
    let mut case = rand::gen_range(0, CASES.len());
    for _ in 0..60 {
        if !seen.contains(&key(&Question::Doctor { case, step: 0 })) {
            break;
        }
        case = rand::gen_range(0, CASES.len());
    }
    let step = if CASES[case].part.is_some() { 0 } else { 1 };
    doctor_step(case, step)
}

/// Пожарный: вопрос, которого ещё не было в `seen`.
/// Вопрос пожарного: `forced` — свой вопрос вида пожара; иначе любой из
/// общих, которого ещё не было.
pub fn fire_quiz(seen: &[String], forced: Option<usize>) -> (Question, Vec<(View, bool)>) {
    let n = fire::GENERIC_QUESTIONS;
    let mut i = rand::gen_range(0, n);
    for _ in 0..40 {
        if !seen.contains(&key(&Question::Fire(i))) {
            break;
        }
        i = rand::gen_range(0, n);
    }
    let i = forced.unwrap_or(i);
    let mut answers: Vec<(View, bool)> = fire::QUESTIONS[i].1.iter().enumerate().map(|(k, ic)| (View::Fire(*ic), k == 0)).collect();
    shuffle(&mut answers);
    (Question::Fire(i), answers)
}

/// Полицейский: вопрос, которого ещё не было в `seen`.
/// Вопрос полицейского: `forced` — свой вопрос сюжета; иначе любой,
/// которого ещё не было.
pub fn police_quiz(seen: &[String], forced: Option<usize>) -> (Question, Vec<(View, bool)>) {
    let mut i = rand::gen_range(0, police::QUESTIONS.len());
    for _ in 0..40 {
        if !seen.contains(&key(&Question::Police(i))) {
            break;
        }
        i = rand::gen_range(0, police::QUESTIONS.len());
    }
    let i = forced.unwrap_or(i);
    let mut answers: Vec<(View, bool)> = police::QUESTIONS[i].1.iter().enumerate().map(|(k, p)| (View::Police(*p), k == 0)).collect();
    shuffle(&mut answers);
    (Question::Police(i), answers)
}

/// Врач: «Какой номер у скорой?» — номера, правильный 112.
pub fn ambulance_quiz() -> (Question, Vec<(View, bool)>) {
    let mut answers: Vec<(View, bool)> = [Icon::N112, Icon::N5, Icon::N33, Icon::N777].iter().enumerate().map(|(k, ic)| (View::Fire(*ic), k == 0)).collect();
    shuffle(&mut answers);
    (Question::Ambulance112, answers)
}

/// Врач: вопрос шага `step` для случая `case`.
pub fn doctor_step(case: usize, step: u8) -> (Question, Vec<(View, bool)>) {
    let answers = if step == 0 {
        doctor::part_answers(case).into_iter().map(|(p, ok)| (View::Part(p), ok)).collect()
    } else {
        doctor::aid_answers(case).into_iter().map(|(a, ok)| (View::Aid(a), ok)).collect()
    };
    (Question::Doctor { case, step }, answers)
}

/// Новое задание и 4 ответа (вид, верный ли) в случайном порядке.
fn one_quiz(math_max: u32) -> (Question, Vec<(View, bool)>) {
    // Примерно поровну математика, английский, «Сколько?», чтение,
    // геометрия, буквы со слогами; чуть реже месяцы и «Проведи танком».
    let (q, mut answers) = match rand::gen_range(0, 17) {
        0..=1 => math(math_max),
        2..=3 => english(),
        4..=5 => count(),
        6 => {
            if rand::gen_range(0, 2) == 0 {
                season()
            } else {
                after()
            }
        }
        7..=8 => (Question::Read(rand::gen_range(0, READ.len())), Vec::new()),
        9..=10 => choose(true),
        11 => choose(false),
        12..=13 => geo(),
        14 => (Question::Draw(rand::gen_range(0, geometry::DRAWINGS.len())), Vec::new()),
        _ => letter(),
    };
    shuffle(&mut answers);
    (q, answers)
}

/// Верный ответ и три неверных — ближайшие к нему числа из `lo..=hi`
/// (кто именно — случайно среди ближних). Без «тяни, пока не выпадет»:
/// `rand::gen_range` с отрицательным началом почти никогда не выдаёт
/// нижнее число, и такой цикл мог крутиться минутами — игра «зависала»
/// на взлёте ракеты.
fn with_near(right: u32, lo: u32, hi: u32) -> Vec<u32> {
    let mut others: Vec<(f32, u32)> = (lo..=hi)
        .filter(|v| *v != right)
        .map(|v| ((v as f32 - right as f32).abs() + rand::gen_range(0.0, 1.5), v))
        .collect();
    others.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut values = vec![right];
    values.extend(others.into_iter().take(3).map(|(_, v)| v));
    values
}

/// Перемешать (Фишер — Йейтс).
fn shuffle<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, rand::gen_range(0, i + 1));
    }
}

/// Вычитание — числа до стольких.
pub const MINUS_MAX: u32 = 4;

/// Пример: a + b (все числа не больше `max`) или, примерно каждый третий,
/// a − b (числа до `MINUS_MAX`).
fn math(max: u32) -> (Question, Vec<(View, bool)>) {
    let obj = Counter::ALL[rand::gen_range(0, Counter::ALL.len())];
    if rand::gen_range(0, 3) == 0 {
        let a = rand::gen_range(2, MINUS_MAX + 1);
        let b = rand::gen_range(1, a + 1);
        let values = with_near(a - b, 0, MINUS_MAX);
        let answers = values.into_iter().map(|v| (View::Number(v, obj), v == a - b)).collect();
        return (Question::Math { a, b, obj, minus: true }, answers);
    }
    let max = max.clamp(2, 20);
    let sum = rand::gen_range(2, max + 1);
    let a = rand::gen_range(1, sum);
    let values = with_near(sum, 0, max);
    let answers = values.into_iter().map(|v| (View::Number(v, obj), v == sum)).collect();
    (Question::Math { a, b: sum - a, obj, minus: false }, answers)
}

/// «Сколько?»: вопрос и 4 числа от 0 до 8 рядом с ответом.
fn count() -> (Question, Vec<(View, bool)>) {
    let which = rand::gen_range(0, COUNT.len());
    let n = match RANDOM_N.iter().find(|r| r.0 == which) {
        Some((_, lo, hi)) => rand::gen_range(*lo, *hi + 1),
        None => COUNT[which].1,
    };
    let values = with_near(n, 0, 8);
    let answers = values.into_iter().map(|v| (View::Number(v, Counter::Dot), v == n)).collect();
    (Question::Count { which, n }, answers)
}

/// «Выбери хищника / травоядное» (`animals`) или «фрукт / овощ».
fn choose(animals: bool) -> (Question, Vec<(View, bool)>) {
    let want = rand::gen_range(0, 2) == 0;
    let list: &[(Pic, &str, bool)] = if animals { &ANIMALS } else { &FOODS };
    let picks = pick_one_of(list, want);
    let answers = picks.iter().enumerate().map(|(k, &i)| (View::Pic(list[i].0), k == 0)).collect();
    let q = if animals { Question::Diet { predator: want, right: picks[0] } } else { Question::Food { fruit: want, right: picks[0] } };
    (q, answers)
}

/// Месяцы: один из нужного времени года, три — из трёх других.
fn season() -> (Question, Vec<(View, bool)>) {
    let s = rand::gen_range(0, 4);
    let pick = |season: usize| {
        let months: Vec<usize> = (0..12).filter(|m| season_of(*m) == season).collect();
        months[rand::gen_range(0, months.len())]
    };
    let answers = (0..4).map(|k| (View::Month(pick(k)), k == s)).collect();
    (Question::Season(s), answers)
}

/// «Какой месяц идёт после …?»: верный — следующий, неверные — предыдущий,
/// через один и напротив (все разные).
fn after() -> (Question, Vec<(View, bool)>) {
    let m = rand::gen_range(0, 12);
    let answers = [(m + 1) % 12, (m + 11) % 12, (m + 2) % 12, (m + 6) % 12].iter().enumerate().map(|(k, x)| (View::Month(*x), k == 0)).collect();
    (Question::After(m), answers)
}

/// Геометрия и измерения: случайное задание из `geometry::TASKS`.
fn geo() -> (Question, Vec<(View, bool)>) {
    let i = rand::gen_range(0, geometry::TASKS.len());
    let answers = geometry::answers(i).into_iter().map(|(a, ok)| (View::Geo(a), ok)).collect();
    (Question::Geo(i), answers)
}

/// Месяц в родительном падеже («после марта»).
const MONTHS_GEN: [&str; 12] = ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"];

/// Английский: тема, слово и три других слова из той же темы.
fn english() -> (Question, Vec<(View, bool)>) {
    let topic = Topic::ALL[rand::gen_range(0, Topic::ALL.len())];
    let n = topic.words().len();
    let mut picks: Vec<usize> = (0..n).collect();
    shuffle(&mut picks);
    picks.truncate(4);
    let right = Item { topic, i: picks[0] };
    let pictures = rand::gen_range(0, 2) == 0;
    let answers = picks
        .iter()
        .map(|&i| {
            let it = Item { topic, i };
            (if pictures { View::Picture(it) } else { View::Word(it) }, i == right.i)
        })
        .collect();
    let q = if pictures { Question::Word(right) } else { Question::Picture(right) };
    (q, answers)
}

/// Проверки, что у каждого вопроса ровно один верный ответ — и по флажку,
/// и по смыслу (сумма, время года, хищник, фрукт…). Запуск: `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;

    /// Номер 112: у скорой и у полиции один правильный ответ — 112; у
    /// воришки вопрос полицейского — как раз этот.
    #[test]
    fn number_112_everywhere() {
        let (q, a) = ambulance_quiz();
        assert!(matches!(q, Question::Ambulance112));
        assert_eq!(a.iter().filter(|(_, ok)| *ok).count(), 1);
        assert!(a.iter().any(|(v, ok)| *ok && matches!(v, View::Fire(Icon::N112))));
        let (text, pics) = police::QUESTIONS[police::NUMBER_QUESTION];
        assert!(text.contains("номер"));
        assert_eq!(pics[0], police::Pic::Fire(Icon::N112));
        assert_eq!(police::Crime::Thief.question(), Some(police::NUMBER_QUESTION));
    }
    use crate::game::quiz_learn::{ANIMALS, FOODS};
    use crate::game::quiz_more::season_of;

    fn number(v: &View) -> u32 {
        match v {
            View::Number(n, _) => *n,
            _ => panic!("ожидалось число: {v:?}"),
        }
    }

    #[test]
    fn rocket_one_right_answer() {
        for _ in 0..20000 {
            let (q, a) = one_quiz(7);
            if matches!(q, Question::Read(_) | Question::Draw(_)) {
                assert!(a.is_empty());
                continue;
            }
            assert_eq!(a.len(), 4, "{q:?}");
            assert_eq!(a.iter().filter(|x| x.1).count(), 1, "{q:?}");
            for i in 0..4 {
                for j in i + 1..4 {
                    assert_ne!(a[i].0, a[j].0, "одинаковые ответы: {q:?}");
                }
            }
            // По смыслу: верным отмечено ровно то, что подходит, и
            // никакой другой вариант не подходит.
            let fits = |v: &View| -> bool {
                match q {
                    Question::Math { a, b, minus: false, .. } => number(v) == a + b,
                    Question::Math { a, b, minus: true, .. } => number(v) == a - b,
                    Question::Count { n, .. } => number(v) == n,
                    Question::Season(s) => matches!(v, View::Month(m) if season_of(*m) == s),
                    Question::After(m) => matches!(v, View::Month(x) if *x == (m + 1) % 12),
                    Question::Diet { predator, .. } => matches!(v, View::Pic(p) if ANIMALS.iter().any(|x| x.0 == *p && x.2 == predator)),
                    Question::Food { fruit, .. } => matches!(v, View::Pic(p) if FOODS.iter().any(|x| x.0 == *p && x.2 == fruit)),
                    Question::Picture(it) | Question::Word(it) => matches!(v, View::Word(x) | View::Picture(x) if *x == it),
                    Question::Geo(i) => matches!(v, View::Geo(x) if geometry::fits(i, *x)),
                    Question::Letter { vowel, .. } => matches!(v, View::Letter(l) if if vowel { VOWELS.contains(l) } else { CONSONANTS.contains(l) }),
                    _ => unreachable!(),
                }
            };
            for (v, ok) in &a {
                assert_eq!(fits(v), *ok, "{q:?}: {v:?}");
            }
            if let Question::Math { a: x, b: y, minus: true, .. } = q {
                assert!(x <= MINUS_MAX && y <= x);
            }
        }
    }

    #[test]
    #[allow(clippy::needless_range_loop)]
    fn professions_one_right_answer() {
        for case in 0..CASES.len() {
            for _ in 0..300 {
                for step in [0u8, 1] {
                    if step == 0 && CASES[case].part.is_none() {
                        continue;
                    }
                    let (_, a) = doctor_step(case, step);
                    assert_eq!(a.len(), 4);
                    assert_eq!(a.iter().filter(|x| x.1).count(), 1, "врач {case}");
                    for (v, ok) in &a {
                        if let View::Aid(x) = v {
                            // Безопасное и уместное — никогда не «неверно».
                            assert!(*ok || !(matches!(x, Aid::Adult | Aid::Call112 | Aid::Doctor) || CASES[case].ok.contains(x)), "врач {case}: {x:?}");
                        }
                        if let View::Part(p) = v {
                            assert_eq!(*ok, CASES[case].part == Some(*p));
                        }
                    }
                }
            }
        }
        for (i, (_, icons)) in fire::QUESTIONS.iter().enumerate() {
            for x in 0..4 {
                for y in x + 1..4 {
                    assert_ne!(icons[x], icons[y], "пожарный {i}");
                }
            }
        }
        for (i, (_, pics)) in police::QUESTIONS.iter().enumerate() {
            for x in 0..4 {
                for y in x + 1..4 {
                    assert_ne!(pics[x], pics[y], "полицейский {i}");
                }
            }
            // Вопрос про знак: все ответы — знаки, и у правильного форма
            // не такая, как у неправильных (не спутать издали).
            if pics[0].is_sign() {
                for p in &pics[1..] {
                    assert!(p.is_sign(), "полицейский {i}: не знак");
                    if i >= 16 {
                        assert_ne!(p.shape(), pics[0].shape(), "полицейский {i}: похожие знаки");
                    }
                }
            }
        }
    }

    #[test]
    fn keys_cover_all_questions() {
        let all = rocket_keys(7);
        for _ in 0..20000 {
            let (q, _) = one_quiz(7);
            assert!(all.contains(&key(&q)), "нет ключа {}", key(&q));
        }
    }
}
