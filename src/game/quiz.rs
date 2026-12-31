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
    (0..fire::QUESTIONS.len()).filter(|i| !seen.contains(&format!("fire{i}"))).count()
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
pub fn fire_quiz(seen: &[String]) -> (Question, Vec<(View, bool)>) {
    let mut i = rand::gen_range(0, fire::QUESTIONS.len());
    for _ in 0..40 {
        if !seen.contains(&key(&Question::Fire(i))) {
            break;
        }
        i = rand::gen_range(0, fire::QUESTIONS.len());
    }
    let mut answers: Vec<(View, bool)> = fire::QUESTIONS[i].1.iter().enumerate().map(|(k, ic)| (View::Fire(*ic), k == 0)).collect();
    shuffle(&mut answers);
    (Question::Fire(i), answers)
}

/// Полицейский: вопрос, которого ещё не было в `seen`.
pub fn police_quiz(seen: &[String]) -> (Question, Vec<(View, bool)>) {
    let mut i = rand::gen_range(0, police::QUESTIONS.len());
    for _ in 0..40 {
        if !seen.contains(&key(&Question::Police(i))) {
            break;
        }
        i = rand::gen_range(0, police::QUESTIONS.len());
    }
    let mut answers: Vec<(View, bool)> = police::QUESTIONS[i].1.iter().enumerate().map(|(k, p)| (View::Police(*p), k == 0)).collect();
    shuffle(&mut answers);
    (Question::Police(i), answers)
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

/// Текст по центру `c`, ужатый до ширины `max_w` (шрифт не больше `fs`).
fn text_fit(text: &str, c: Vec2, max_w: f32, fs: f32, col: Color) {
    let w = measure_text(text, None, fs as u16, 1.0).width.max(1.0);
    let fs = (fs * max_w / w).min(fs);
    let d = measure_text(text, None, fs as u16, 1.0);
    draw_text(text, c.x - d.width / 2.0, c.y + d.height / 2.0, fs, col);
}

/// Где стоят `n` штук по 5 в ряд под точкой `top` (центр первого ряда).
fn grid(n: u32, top: Vec2, step: f32) -> Vec<Vec2> {
    (0..n)
        .map(|k| {
            let (row, colm) = ((k / 5) as f32, (k % 5) as f32);
            let in_row = (n - (k / 5) * 5).min(5) as f32;
            vec2(top.x + (colm - (in_row - 1.0) / 2.0) * step, top.y + row * step)
        })
        .collect()
}

/// Пример: где стоят числа и предметы.
struct MathLayout {
    /// Части текста (a, +, b, =, ?) и их левый край.
    xs: [f32; 5],
    y: f32,
    /// Предметы строкой под примером: сначала a штук, «+», потом b штук.
    a_items: Vec<Vec2>,
    b_items: Vec<Vec2>,
    plus: Vec2,
    /// Размер предмета.
    item: f32,
}

const MATH_FS: f32 = 110.0;

fn math_layout(a: u32, b: u32, answer: &str, field: Vec2, ts: f32) -> MathLayout {
    let parts = [format!("{a}"), "+".to_string(), format!("{b}"), "=".to_string(), answer.to_string()];
    let gap = ts * 0.8;
    let widths: Vec<f32> = parts.iter().map(|p| measure_text(p, None, MATH_FS as u16, 1.0).width).collect();
    let total: f32 = widths.iter().sum::<f32>() + gap * 4.0;
    let mut xs = [0.0; 5];
    let mut x = field.x / 2.0 - total / 2.0;
    for (i, w) in widths.iter().enumerate() {
        xs[i] = x;
        x += w + gap;
    }
    let y = ts * 4.6;
    // Строка предметов: шаг 1.5 тайла, при больших числах — плотнее.
    let step = (ts * 1.5).min(field.x * 0.85 / (a + b) as f32 + 2.0);
    let width = step * (a + b + 1) as f32;
    let x0 = field.x / 2.0 - width / 2.0 + step / 2.0;
    let row = y + ts * 1.8;
    let a_items = (0..a).map(|k| vec2(x0 + k as f32 * step, row)).collect();
    let plus = vec2(x0 + a as f32 * step, row);
    let b_items = (0..b).map(|k| vec2(x0 + (a + 1 + k) as f32 * step, row)).collect();
    MathLayout { xs, y, a_items, b_items, plus, item: step * 0.9 }
}

/// Шаг и размер предметов в пузыре-ответе.
const BUBBLE_STEP: f32 = 1.0;
const BUBBLE_ITEM: f32 = 0.95;

/// Где стоят предметы в пузыре-ответе с числом `n` (центр пузыря `c`).
fn bubble_items(n: u32, c: Vec2, ts: f32) -> Vec<Vec2> {
    grid(n, c + vec2(0.0, ts * 0.6), ts * BUBBLE_STEP)
}

/// Предмет для счёта: центр `c`, размер `s`.
pub fn draw_counter(obj: Counter, c: Vec2, s: f32, alpha: f32) {
    let a = |col: Color| Color::new(col.r, col.g, col.b, col.a * alpha);
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    match obj {
        Counter::Apple => {
            draw_circle(c.x - s * 0.12, c.y + s * 0.05, s * 0.3, a(Color::new(0.9, 0.15, 0.15, 1.0)));
            draw_circle(c.x + s * 0.12, c.y + s * 0.05, s * 0.3, a(Color::new(0.9, 0.15, 0.15, 1.0)));
            draw_line(c.x, c.y - s * 0.2, c.x + s * 0.05, c.y - s * 0.42, s * 0.06, a(Color::new(0.4, 0.25, 0.1, 1.0)));
            draw_ellipse(c.x + s * 0.16, c.y - s * 0.34, s * 0.13, s * 0.06, -30.0, a(Color::new(0.2, 0.7, 0.2, 1.0)));
            draw_circle(c.x - s * 0.18, c.y - s * 0.05, s * 0.07, a(Color::new(1.0, 1.0, 1.0, 0.5)));
        }
        Counter::Poop => {
            let brown = a(Color::new(0.5, 0.3, 0.12, 1.0));
            draw_ellipse(c.x, c.y + s * 0.25, s * 0.42, s * 0.16, 0.0, brown);
            draw_ellipse(c.x, c.y + s * 0.05, s * 0.32, s * 0.14, 0.0, brown);
            draw_ellipse(c.x, c.y - s * 0.13, s * 0.22, s * 0.12, 0.0, brown);
            draw_triangle(p(-0.1, -0.2), p(0.1, -0.2), p(0.04, -0.42), brown);
            draw_circle(c.x - s * 0.12, c.y + s * 0.05, s * 0.07, a(WHITE));
            draw_circle(c.x + s * 0.12, c.y + s * 0.05, s * 0.07, a(WHITE));
            draw_circle(c.x - s * 0.11, c.y + s * 0.06, s * 0.035, a(BLACK));
            draw_circle(c.x + s * 0.13, c.y + s * 0.06, s * 0.035, a(BLACK));
            draw_line(c.x - s * 0.12, c.y + s * 0.22, c.x + s * 0.12, c.y + s * 0.22, s * 0.04, a(Color::new(0.25, 0.12, 0.05, 1.0)));
        }
        Counter::Kitten => {
            let fur = a(Color::new(0.95, 0.95, 0.95, 1.0));
            draw_triangle(p(-0.36, -0.05), p(-0.12, -0.28), p(-0.34, -0.45), fur);
            draw_triangle(p(0.36, -0.05), p(0.12, -0.28), p(0.34, -0.45), fur);
            draw_circle(c.x, c.y + s * 0.03, s * 0.36, fur);
            draw_circle(c.x - s * 0.13, c.y - s * 0.02, s * 0.06, a(BLACK));
            draw_circle(c.x + s * 0.13, c.y - s * 0.02, s * 0.06, a(BLACK));
            draw_triangle(p(-0.05, 0.1), p(0.05, 0.1), p(0.0, 0.16), a(PINK));
        }
        Counter::Pear => {
            let g = a(Color::new(0.75, 0.85, 0.25, 1.0));
            draw_circle(c.x, c.y + s * 0.16, s * 0.3, g);
            draw_circle(c.x, c.y - s * 0.12, s * 0.18, g);
            draw_line(c.x, c.y - s * 0.28, c.x + s * 0.04, c.y - s * 0.45, s * 0.06, a(Color::new(0.4, 0.25, 0.1, 1.0)));
            draw_ellipse(c.x + s * 0.15, c.y - s * 0.38, s * 0.11, s * 0.05, -30.0, a(Color::new(0.2, 0.6, 0.2, 1.0)));
        }
        Counter::Strawberry => {
            let red = a(Color::new(0.95, 0.2, 0.3, 1.0));
            draw_triangle(p(-0.36, -0.12), p(0.36, -0.12), p(0.0, 0.45), red);
            draw_circle(c.x - s * 0.18, c.y - s * 0.08, s * 0.19, red);
            draw_circle(c.x + s * 0.18, c.y - s * 0.08, s * 0.19, red);
            for (x, y) in [(-0.15, 0.0), (0.12, -0.02), (0.0, 0.15), (-0.06, 0.28), (0.1, 0.2)] {
                draw_circle(c.x + x * s, c.y + y * s, s * 0.03, a(Color::new(1.0, 0.9, 0.4, 1.0)));
            }
            draw_triangle(p(-0.25, -0.25), p(0.25, -0.25), p(0.0, -0.1), a(Color::new(0.2, 0.7, 0.2, 1.0)));
        }
        Counter::Flower => {
            for k in 0..5 {
                let ang = k as f32 / 5.0 * std::f32::consts::TAU;
                draw_circle(c.x + ang.cos() * s * 0.24, c.y + ang.sin() * s * 0.24, s * 0.18, a(Color::new(1.0, 0.5, 0.8, 1.0)));
            }
            draw_circle(c.x, c.y, s * 0.16, a(Color::new(1.0, 0.85, 0.2, 1.0)));
        }
        Counter::Ball => {
            draw_circle(c.x, c.y, s * 0.4, a(Color::new(0.2, 0.5, 1.0, 1.0)));
            draw_rectangle(c.x - s * 0.4, c.y - s * 0.06, s * 0.8, s * 0.12, a(Color::new(1.0, 0.9, 0.2, 1.0)));
            draw_circle(c.x - s * 0.15, c.y - s * 0.2, s * 0.08, a(Color::new(1.0, 1.0, 1.0, 0.5)));
        }
        Counter::Duckling => {
            let y = a(Color::new(1.0, 0.88, 0.15, 1.0));
            draw_ellipse(c.x + s * 0.06, c.y + s * 0.15, s * 0.34, s * 0.22, 0.0, y);
            draw_circle(c.x - s * 0.14, c.y - s * 0.15, s * 0.2, y);
            draw_triangle(p(-0.3, -0.16), p(-0.3, -0.08), p(-0.46, -0.12), a(ORANGE));
            draw_circle(c.x - s * 0.17, c.y - s * 0.2, s * 0.04, a(BLACK));
        }
        Counter::Dot => draw_circle(c.x, c.y, s * 0.28, a(Color::new(1.0, 0.85, 0.3, 1.0))),
    }
}

/// Предметы по точкам.
fn draw_counters(obj: Counter, at: &[Vec2], s: f32, alpha: f32) {
    for p in at {
        draw_counter(obj, *p, s, alpha);
    }
}

/// Задание сверху экрана. После верного ответа вместо «?» — ответ (зелёным
/// числом или словом, или картинкой).
pub fn draw_question(q: &Question, solved: bool, hint: bool, field: Vec2, ts: f32, t: f32) {
    match *q {
        Question::Math { a, b, obj, minus: true } => {
            // a − b: a предметов строкой, последние b перечёркнуты.
            // Подсказка: перечёркнутые улетают вверх и тают.
            let answer = if solved { format!("{}", a - b) } else { "?".to_string() };
            let l = math_layout(a, 0, &answer, field, ts);
            let parts = [format!("{a}"), "−".to_string(), format!("{b}"), "=".to_string(), answer];
            let widths: Vec<f32> = parts.iter().map(|p| measure_text(p, None, MATH_FS as u16, 1.0).width).collect();
            let gap = ts * 0.8;
            let mut x = field.x / 2.0 - (widths.iter().sum::<f32>() + gap * 4.0) / 2.0;
            for (i, p) in parts.iter().enumerate() {
                let col = if i == 4 && solved { GREEN } else { WHITE };
                draw_text(p, x, l.y, MATH_FS, col);
                x += widths[i] + gap;
            }
            let k = if hint && !solved { join_phase(t) } else { 0.0 };
            // Раскладка оставляет место под «+» — сдвигаем строку к центру.
            let shift = vec2(l.item / 0.9 / 2.0, 0.0);
            let row: Vec<Vec2> = l.a_items.iter().map(|p| *p + shift).collect();
            let stay: Vec<Vec2> = row[..(a - b) as usize].to_vec();
            draw_counters(obj, &stay, l.item, 1.0);
            let gone: Vec<Vec2> = row[(a - b) as usize..].iter().map(|p| *p - vec2(0.0, ts * 2.5 * k)).collect();
            draw_counters(obj, &gone, l.item, 1.0 - k);
            if k < 0.5 {
                for p in &gone {
                    let h = l.item * 0.45;
                    let col = Color::new(1.0, 0.2, 0.2, 1.0 - k * 2.0);
                    draw_line(p.x - h, p.y - h, p.x + h, p.y + h, ts * 0.12, col);
                    draw_line(p.x - h, p.y + h, p.x + h, p.y - h, ts * 0.12, col);
                }
            }
        }
        Question::Math { a, b, obj, .. } => {
            let answer = if solved { format!("{}", a + b) } else { "?".to_string() };
            let l = math_layout(a, b, &answer, field, ts);
            let parts = [format!("{a}"), "+".to_string(), format!("{b}"), "=".to_string(), answer];
            for (i, p) in parts.iter().enumerate() {
                let col = if i == 4 && solved { GREEN } else { WHITE };
                draw_text(p, l.xs[i], l.y, MATH_FS, col);
            }
            // Под примером — предметы строкой: a штук «+» b штук.
            // Подсказка: «+» тает, предметы съезжаются в одну кучку.
            let k = if hint && !solved { join_phase(t) } else { 0.0 };
            let n = a + b;
            let step = l.item / 0.9;
            let x0 = field.x / 2.0 - step * (n as f32 - 1.0) / 2.0;
            let items: Vec<Vec2> = l.a_items.iter().chain(l.b_items.iter()).enumerate().map(|(i, p)| p.lerp(vec2(x0 + i as f32 * step, p.y), k)).collect();
            draw_counters(obj, &items, l.item, 1.0);
            let w = ts * 0.12;
            let (px, py, h) = (l.plus.x, l.plus.y, l.item * 0.32 * (1.0 - k));
            if k < 1.0 {
                let col = Color::new(1.0, 1.0, 1.0, 1.0 - k);
                draw_line(px - h, py, px + h, py, w, col);
                draw_line(px, py - h, px, py + h, w, col);
            }
        }
        Question::Picture(it) => {
            // Картинка, справа «?» (после ответа — слово и перевод).
            caption(if solved { None } else { Some("Как это по-английски?") }, it, solved, field, ts);
            let c = vec2(field.x / 2.0 - ts * 3.0, ts * 4.0);
            draw_item(it, c, ts * 5.0, t);
            let right = vec2(field.x / 2.0 + ts * 4.5, ts * 4.0);
            if solved {
                text_fit(it.word(), right, ts * 8.0, 100.0, GREEN);
            } else {
                text_fit("?", right, ts * 4.0, 120.0, WHITE);
            }
        }
        Question::Word(it) => {
            // Слово, справа «?» (после ответа — картинка и перевод).
            caption(if solved { None } else { Some("Что значит это слово?") }, it, solved, field, ts);
            let left = vec2(field.x / 2.0 - ts * 3.5, ts * 4.0);
            text_fit(it.word(), left, ts * 11.0, 110.0, WHITE);
            let right = vec2(field.x / 2.0 + ts * 6.5, ts * 4.0);
            if solved {
                draw_item(it, right, ts * 4.5, t);
            } else {
                text_fit("?", right, ts * 4.0, 120.0, WHITE);
            }
        }
        Question::Count { which, n } => {
            // Вопрос, картинка (на ней всё видно — можно посчитать), «?»
            // (после ответа — число).
            title(COUNT[which].0, field, ts);
            draw_count(which, n, vec2(field.x / 2.0 - ts * 3.0, ts * 4.6), ts * 5.4, t);
            let right = vec2(field.x / 2.0 + ts * 4.5, ts * 4.6);
            if solved {
                text_fit(&format!("{n}"), right, ts * 4.0, 120.0, GREEN);
            } else {
                text_fit("?", right, ts * 4.0, 120.0, WHITE);
            }
        }
        Question::Season(season) => {
            // «Выбери летний месяц», значок времени года; после ответа —
            // какие месяцы летние.
            title(&format!("Выбери {} месяц", SEASON_ADJ[season]), field, ts);
            draw_season(season, vec2(field.x / 2.0, ts * 4.3), ts * 4.6, t);
            if solved {
                let months: Vec<&str> = (0..12).filter(|m| season_of(*m) == season).map(|m| MONTHS[m]).collect();
                text_fit(&months.join(", "), vec2(field.x / 2.0, ts * 7.4), field.x * 0.9, 48.0, GREEN);
            }
        }
        Question::After(m) => {
            // «Какой месяц идёт после марта?»; значок времени года; после
            // ответа — «март, потом апрель».
            title(&format!("Какой месяц идёт после {}?", MONTHS_GEN[m]), field, ts);
            draw_season(season_of(m), vec2(field.x / 2.0 - ts * 5.0, ts * 4.3), ts * 3.6, t);
            let line = if solved { format!("{}, потом {}", MONTHS[m], MONTHS[(m + 1) % 12]) } else { format!("{}, потом ?", MONTHS[m]) };
            text_fit(&line, vec2(field.x / 2.0 + ts * 3.5, ts * 4.3), ts * 12.0, 72.0, if solved { GREEN } else { WHITE });
        }
        Question::Read(i) => {
            // Предложение крупно, по строкам; снизу — подсказка для взрослого.
            title("Прочитай", field, ts);
            let lines = wrap(READ[i], 16);
            let fs = 84.0;
            let y0 = field.y * 0.3 - (lines.len() as f32 - 1.0) * fs * 0.6;
            for (k, l) in lines.iter().enumerate() {
                let col = if solved { GREEN } else { WHITE };
                text_fit(l, vec2(field.x / 2.0, y0 + k as f32 * fs * 1.2), field.x * 0.94, fs, col);
            }
            if !solved {
                text_fit("Прочитал? Скажи взрослому", vec2(field.x / 2.0, field.y * 0.86), field.x * 0.9, 34.0, Color::new(0.7, 0.75, 0.95, 1.0));
            }
        }
        Question::Letter { vowel, right } => {
            title(if vowel { "Выбери гласную букву" } else { "Выбери согласную букву" }, field, ts);
            if solved {
                if vowel {
                    quiz_syll::draw_all_vowels(VOWELS[right], field, t);
                } else {
                    text_fit(&format!("{} — согласная", CONSONANTS[right]), vec2(field.x / 2.0, field.y * 0.3), field.x * 0.9, 80.0, GREEN);
                }
            }
        }
        Question::Syllable { c, v } => {
            title("Читаем по слогам", field, ts);
            quiz_syll::draw_syllable(c, v, solved, field, t);
            if !solved && t >= 2.0 {
                text_fit("Прочитал? Скажи взрослому", vec2(field.x / 2.0, field.y * 0.86), field.x * 0.9, 34.0, Color::new(0.7, 0.75, 0.95, 1.0));
            }
        }
        Question::Diet { predator, right } => {
            title(if predator { "Выбери хищника" } else { "Выбери травоядное" }, field, ts);
            if solved {
                let (_, name, pred) = ANIMALS[right];
                let line = format!("{name} — {}", if pred { "хищник" } else { "травоядное" });
                text_fit(&line, vec2(field.x / 2.0, ts * 4.5), field.x * 0.9, 64.0, GREEN);
            }
        }
        Question::Doctor { case, step: 0 } => {
            // «Что болит у мальчика?»: большой больной. Больное место не
            // обводим, пока не ответил: ребёнок отвечал по кружку, а не по
            // тому, что случилось. Что случилось — из истории перед вызовом;
            // у случаев без истории — загадка в самом вопросе. Ни там, ни
            // там ответ не называется (проверяет тест в doctor.rs).
            let c = &CASES[case];
            let ask = if c.girl { "Что болит у девочки?" } else { "Что болит у мальчика?" };
            match doctor::riddle(case) {
                Some(r) if super::story::for_case(case).is_none() => title(&format!("{r} Что болит?"), field, ts),
                _ => title(ask, field, ts),
            }
            doctor::draw_patient(case, vec2(field.x / 2.0, ts * 6.6), ts * 10.0, false, solved, t);
            if solved {
                let w = c.part.map(|p| p.word()).unwrap_or("");
                text_fit(w, vec2(field.x / 2.0 + ts * 7.5, ts * 4.8), ts * 6.0, 72.0, GREEN);
            }
        }
        Question::Doctor { case, .. } => {
            // «<что случилось>. Что делать?»; после ответа — что сделали.
            let c = &CASES[case];
            title(c.text, field, ts);
            doctor::draw_patient(case, vec2(field.x / 2.0 - ts * 3.5, ts * 5.4), ts * 7.5, solved, false, t);
            let right = vec2(field.x / 2.0 + ts * 4.5, ts * 4.8);
            if solved {
                text_fit(c.ok[0].word(), right, ts * 10.0, 60.0, GREEN);
            } else {
                text_fit("Что делать?", right, ts * 10.0, 72.0, YELLOW);
            }
        }
        Question::Fire(i) => {
            // Вопрос, пожарный слева; справа «?» (после ответа — ответ).
            let (text, icons) = fire::QUESTIONS[i];
            title(text, field, ts);
            fire::draw_fireman(vec2(field.x / 2.0 - ts * 3.5, ts * 5.4), ts * 7.5, solved);
            let right = vec2(field.x / 2.0 + ts * 4.5, ts * 4.8);
            if solved {
                text_fit(icons[0].word(), right, ts * 10.0, 72.0, GREEN);
            } else {
                text_fit("?", right, ts * 4.0, 120.0, YELLOW);
            }
        }
        Question::Police(i) => {
            let (text, pics) = police::QUESTIONS[i];
            title(text, field, ts);
            police::draw_officer(vec2(field.x / 2.0 - ts * 3.5, ts * 5.4), ts * 7.5, solved);
            let right = vec2(field.x / 2.0 + ts * 4.5, ts * 4.8);
            if solved {
                text_fit(pics[0].word(), right, ts * 10.0, 72.0, GREEN);
            } else {
                text_fit("?", right, ts * 4.0, 120.0, YELLOW);
            }
        }
        Question::Geo(i) => geometry::draw_task(i, solved, field, ts, &|q| title(q, field, ts)),
        // Точки, след и отрезки рисует ракета (там видно, куда доехал танк).
        Question::Draw(_) => {}
        Question::Food { fruit, right } => {
            title(if fruit { "Выбери фрукт" } else { "Выбери овощ" }, field, ts);
            if solved {
                let (_, name, f) = FOODS[right];
                let line = format!("{name} — {}", if f { "фрукт" } else { "овощ" });
                text_fit(&line, vec2(field.x / 2.0, ts * 4.5), field.x * 0.9, 64.0, GREEN);
            }
        }
    }
}

/// Разбить текст на строки не длиннее `max` букв (по словам).
fn wrap(text: &str, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for w in text.split_whitespace() {
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + w.chars().count() <= max => {
                l.push(' ');
                l.push_str(w);
            }
            _ => lines.push(w.to_string()),
        }
    }
    lines
}

/// Вопрос сверху (по-русски).
fn title(q: &str, field: Vec2, ts: f32) {
    text_fit(q, vec2(field.x / 2.0, ts * 1.0), field.x * 0.92, 48.0, WHITE);
}

/// Подсказка для взрослого сверху (пока не ответили) и перевод снизу
/// (после ответа): «YELLOW — жёлтый».
fn caption(top: Option<&str>, it: Item, solved: bool, field: Vec2, ts: f32) {
    if let Some(q) = top {
        text_fit(q, vec2(field.x / 2.0, ts * 1.0), field.x * 0.9, 40.0, Color::new(0.75, 0.8, 1.0, 1.0));
    }
    if solved {
        let line = format!("{} — {}", it.word(), it.russian());
        text_fit(&line, vec2(field.x / 2.0, ts * 7.4), field.x * 0.9, 52.0, GREEN);
    }
}

/// Подсказка: 0 — врозь с «+», 1 — вместе. Первые 4 с ничего не
/// происходит (пусть сначала посчитает сам), потом: 0.6 с съезжаются, 1 с
/// вместе, 0.6 с расходятся, и снова через 10 с.
fn join_phase(t: f32) -> f32 {
    if t < 4.0 {
        return 0.0;
    }
    let k = (t - 4.0) % 12.2;
    let u = if k < 0.6 {
        k / 0.6
    } else if k < 1.6 {
        1.0
    } else if k < 2.2 {
        (2.2 - k) / 0.6
    } else {
        0.0
    };
    u * u * (3.0 - 2.0 * u)
}

/// Пузырь с картинкой — тёмный (на синем не видно синий цвет), остальные — синие.
pub fn bubble_color(v: &View) -> Color {
    match v {
        View::Picture(_) | View::Pic(_) | View::Part(_) | View::Aid(_) | View::Fire(_) | View::Police(_) => Color::new(0.08, 0.1, 0.22, 1.0),
        View::Geo(a) if geometry::is_picture(*a) => Color::new(0.08, 0.1, 0.22, 1.0),
        _ => Color::new(0.2, 0.3, 0.75, 1.0),
    }
}

/// Содержимое пузыря-ответа (центр `c`, радиус пузыря `r`).
pub fn draw_view(v: &View, c: Vec2, r: f32, alpha: f32, ts: f32, t: f32) {
    match *v {
        View::Number(n, obj) => {
            // Число сверху, под ним предметы — столько же, чтобы посчитать.
            let text = format!("{n}");
            let d = measure_text(&text, None, 64, 1.0);
            draw_text(&text, c.x - d.width / 2.0, c.y - ts * 0.55, 64.0, Color::new(1.0, 1.0, 1.0, alpha));
            draw_counters(obj, &bubble_items(n, c, ts), ts * BUBBLE_ITEM, alpha);
        }
        View::Word(it) => text_fit(it.word(), c, r * 1.7, 64.0, Color::new(1.0, 1.0, 1.0, alpha)),
        View::Month(m) => text_fit(MONTHS[m], c, r * 1.75, 56.0, Color::new(1.0, 1.0, 1.0, alpha)),
        View::Pic(p) => {
            if alpha >= 0.99 {
                draw_pic(p, c, r * 1.35, t);
            }
        }
        View::Picture(it) => {
            if alpha >= 0.99 {
                draw_item(it, c, r * 1.35, t);
            }
        }
        // Врач: картинка и подпись снизу (читает родитель).
        View::Part(p) => {
            if alpha >= 0.99 {
                doctor::draw_part(p, c, r * 1.3, t);
            }
            doctor::caption(p.word(), c + vec2(0.0, r * 0.8), r * 2.1, alpha);
        }
        View::Aid(a) => {
            if alpha >= 0.99 {
                doctor::draw_aid(a, c, r * 1.7, t);
            }
            doctor::caption(a.word(), c + vec2(0.0, r * 0.8), r * 2.1, alpha);
        }
        View::Fire(ic) => {
            if alpha >= 0.99 {
                fire::draw_icon(ic, c, r * 1.7, t);
            }
            fire::icon_caption(ic, c + vec2(0.0, r * 0.8), r * 2.1, alpha);
        }
        View::Geo(a) => geometry::draw_ans(a, c, r, alpha),
        View::Letter(l) => text_fit(l, c, r * 1.5, 120.0, Color::new(1.0, 1.0, 1.0, alpha)),
        View::Police(p) => {
            if alpha >= 0.99 {
                police::draw_pic(p, c, r * 1.7, t);
            }
            police::pic_caption(p, c + vec2(0.0, r * 0.8), r * 2.1, alpha);
        }
    }
}

const COLORS: [(f32, f32, f32); 10] = [
    (0.92, 0.15, 0.15),
    (1.0, 0.9, 0.1),
    (0.2, 0.75, 0.25),
    (0.2, 0.4, 0.95),
    (1.0, 0.55, 0.1),
    (1.0, 0.5, 0.75),
    (0.6, 0.3, 0.85),
    (0.55, 0.33, 0.15),
    (0.97, 0.97, 0.97),
    (0.04, 0.04, 0.04),
];

/// Картинка к слову: центр `c`, размер `s` (квадрат).
pub fn draw_item(it: Item, c: Vec2, s: f32, t: f32) {
    match it.topic {
        Topic::Colors => {
            let (r, g, b) = COLORS[it.i];
            splash(c, s, Color::new(r, g, b, 1.0));
        }
        // Новые звери, еда — рисунки из «выбери» (quiz_learn).
        Topic::Animals if it.i >= 10 => draw_pic(Pic::Own([0, 1, 2, 3, 4, 5, 6, 7, 30, 34][it.i - 10]), c, s, t),
        Topic::Animals => animal(it.i, c, s, t),
        Topic::Verbs => verb(it.i, c, s, t),
        Topic::Food => draw_pic(Pic::Own([10, 11, 12, 13, 14, 20, 21, 22, 23, 24][it.i]), c, s, t),
        Topic::Numbers => {
            // Столько кружочков, сколько говорит число.
            let n = it.i as u32 + 1;
            let step = s * 0.2;
            let rows = n.div_ceil(5) as f32;
            let at = grid(n, c - vec2(0.0, (rows - 1.0) * step / 2.0), step);
            draw_counters(Counter::Dot, &at, s * 0.17, 1.0);
        }
    }
}

/// Клякса краски с белой обводкой (чтобы видно было и чёрную).
fn splash(c: Vec2, s: f32, col: Color) {
    let blobs = [(0.0, 0.0, 0.3), (0.26, -0.12, 0.12), (-0.24, 0.16, 0.13), (0.14, 0.27, 0.09), (-0.18, -0.26, 0.1), (0.33, 0.18, 0.06), (-0.35, -0.05, 0.06)];
    let w = s * 0.03;
    for (x, y, r) in blobs {
        draw_circle(c.x + x * s, c.y + y * s, r * s + w, WHITE);
    }
    for (x, y, r) in blobs {
        draw_circle(c.x + x * s, c.y + y * s, r * s, col);
    }
    draw_circle(c.x - s * 0.1, c.y - s * 0.1, s * 0.06, Color::new(1.0, 1.0, 1.0, 0.35));
}

fn eye(p: Vec2, r: f32) {
    draw_circle(p.x, p.y, r, WHITE);
    draw_circle(p.x + r * 0.15, p.y + r * 0.1, r * 0.55, BLACK);
    draw_circle(p.x + r * 0.35, p.y - r * 0.2, r * 0.18, WHITE);
}

fn animal(i: usize, c: Vec2, s: f32, t: f32) {
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    match i {
        0 => {
            // Кот: рыжая голова, уши, усы.
            let fur = Color::new(1.0, 0.6, 0.2, 1.0);
            draw_triangle(p(-0.3, -0.1), p(-0.1, -0.25), p(-0.28, -0.42), fur);
            draw_triangle(p(0.3, -0.1), p(0.1, -0.25), p(0.28, -0.42), fur);
            draw_triangle(p(-0.25, -0.15), p(-0.15, -0.24), p(-0.25, -0.34), PINK);
            draw_triangle(p(0.25, -0.15), p(0.15, -0.24), p(0.25, -0.34), PINK);
            draw_circle(c.x, c.y, s * 0.32, fur);
            eye(p(-0.12, -0.05), s * 0.07);
            eye(p(0.12, -0.05), s * 0.07);
            draw_triangle(p(-0.04, 0.07), p(0.04, 0.07), p(0.0, 0.12), PINK);
            for (dy, k) in [(0.1, -0.03), (0.15, 0.03)] {
                draw_line(c.x - s * 0.08, c.y + s * dy, c.x - s * 0.4, c.y + s * (dy + k), s * 0.015, WHITE);
                draw_line(c.x + s * 0.08, c.y + s * dy, c.x + s * 0.4, c.y + s * (dy + k), s * 0.015, WHITE);
            }
        }
        1 => {
            // Собака: висячие уши, язык.
            let fur = Color::new(0.75, 0.55, 0.3, 1.0);
            let ear = Color::new(0.45, 0.28, 0.12, 1.0);
            draw_circle(c.x, c.y, s * 0.3, fur);
            draw_ellipse(c.x - s * 0.3, c.y + s * 0.02, s * 0.09, s * 0.2, 15.0, ear);
            draw_ellipse(c.x + s * 0.3, c.y + s * 0.02, s * 0.09, s * 0.2, -15.0, ear);
            draw_ellipse(c.x, c.y + s * 0.12, s * 0.16, s * 0.12, 0.0, Color::new(0.95, 0.85, 0.7, 1.0));
            eye(p(-0.11, -0.07), s * 0.065);
            eye(p(0.11, -0.07), s * 0.065);
            draw_circle(c.x, c.y + s * 0.07, s * 0.05, BLACK);
            draw_ellipse(c.x, c.y + s * 0.22, s * 0.05, s * 0.07, 0.0, Color::new(0.95, 0.4, 0.5, 1.0));
        }
        2 => {
            // Рыбка с хвостом и пузырьками.
            let body = Color::new(1.0, 0.55, 0.15, 1.0);
            draw_triangle(p(0.15, 0.0), p(0.42, -0.2), p(0.42, 0.2), body);
            draw_ellipse(c.x - s * 0.05, c.y, s * 0.3, s * 0.2, 0.0, body);
            draw_triangle(p(-0.05, -0.18), p(0.1, -0.18), p(0.02, -0.3), body);
            eye(p(-0.2, -0.04), s * 0.06);
            for k in 0..3 {
                let y = ((t * 0.6 + k as f32 * 0.33) % 1.0) * 0.4;
                draw_circle_lines(c.x - s * 0.38, c.y - s * (0.1 + y), s * (0.03 + k as f32 * 0.01), s * 0.012, SKYBLUE);
            }
        }
        3 => {
            // Птичка: круглая, клюв, крыло, лапки.
            let body = Color::new(0.3, 0.6, 1.0, 1.0);
            draw_line(c.x - s * 0.06, c.y + s * 0.25, c.x - s * 0.06, c.y + s * 0.38, s * 0.025, ORANGE);
            draw_line(c.x + s * 0.06, c.y + s * 0.25, c.x + s * 0.06, c.y + s * 0.38, s * 0.025, ORANGE);
            draw_circle(c.x, c.y, s * 0.28, body);
            draw_ellipse(c.x + s * 0.05, c.y + s * 0.08, s * 0.16, s * 0.1, -20.0, Color::new(0.2, 0.45, 0.85, 1.0));
            draw_triangle(p(-0.26, -0.05), p(-0.26, 0.05), p(-0.42, 0.0), ORANGE);
            eye(p(-0.12, -0.08), s * 0.06);
        }
        4 => {
            // Лягушка: глаза-шишки, широкая улыбка.
            let g = Color::new(0.3, 0.75, 0.3, 1.0);
            draw_circle(c.x - s * 0.17, c.y - s * 0.2, s * 0.11, g);
            draw_circle(c.x + s * 0.17, c.y - s * 0.2, s * 0.11, g);
            draw_ellipse(c.x, c.y + s * 0.02, s * 0.36, s * 0.24, 0.0, g);
            eye(p(-0.17, -0.21), s * 0.07);
            eye(p(0.17, -0.21), s * 0.07);
            draw_ellipse(c.x, c.y + s * 0.07, s * 0.2, s * 0.05, 0.0, Color::new(0.15, 0.4, 0.15, 1.0));
            draw_circle(c.x - s * 0.08, c.y - s * 0.03, s * 0.015, BLACK);
            draw_circle(c.x + s * 0.08, c.y - s * 0.03, s * 0.015, BLACK);
        }
        5 => {
            // Свинка: пятачок с дырочками, ушки.
            let pink = Color::new(1.0, 0.65, 0.75, 1.0);
            draw_triangle(p(-0.28, -0.15), p(-0.1, -0.27), p(-0.32, -0.38), pink);
            draw_triangle(p(0.28, -0.15), p(0.1, -0.27), p(0.32, -0.38), pink);
            draw_circle(c.x, c.y, s * 0.32, pink);
            draw_ellipse(c.x, c.y + s * 0.08, s * 0.13, s * 0.09, 0.0, Color::new(1.0, 0.5, 0.62, 1.0));
            draw_circle(c.x - s * 0.05, c.y + s * 0.08, s * 0.025, Color::new(0.6, 0.2, 0.3, 1.0));
            draw_circle(c.x + s * 0.05, c.y + s * 0.08, s * 0.025, Color::new(0.6, 0.2, 0.3, 1.0));
            eye(p(-0.13, -0.1), s * 0.055);
            eye(p(0.13, -0.1), s * 0.055);
        }
        6 => {
            // Корова: белая в чёрных пятнах, рожки, розовая морда.
            draw_triangle(p(-0.2, -0.25), p(-0.12, -0.28), p(-0.26, -0.42), Color::new(0.9, 0.85, 0.7, 1.0));
            draw_triangle(p(0.2, -0.25), p(0.12, -0.28), p(0.26, -0.42), Color::new(0.9, 0.85, 0.7, 1.0));
            draw_ellipse(c.x - s * 0.33, c.y - s * 0.12, s * 0.12, s * 0.06, 20.0, WHITE);
            draw_ellipse(c.x + s * 0.33, c.y - s * 0.12, s * 0.12, s * 0.06, -20.0, WHITE);
            draw_ellipse(c.x, c.y - s * 0.02, s * 0.27, s * 0.3, 0.0, WHITE);
            draw_circle(c.x - s * 0.13, c.y - s * 0.18, s * 0.08, BLACK);
            draw_circle(c.x + s * 0.16, c.y - s * 0.02, s * 0.06, BLACK);
            draw_ellipse(c.x, c.y + s * 0.18, s * 0.2, s * 0.13, 0.0, Color::new(1.0, 0.7, 0.75, 1.0));
            draw_circle(c.x - s * 0.07, c.y + s * 0.18, s * 0.025, Color::new(0.5, 0.2, 0.25, 1.0));
            draw_circle(c.x + s * 0.07, c.y + s * 0.18, s * 0.025, Color::new(0.5, 0.2, 0.25, 1.0));
            eye(p(-0.1, -0.06), s * 0.055);
            eye(p(0.1, -0.06), s * 0.055);
        }
        7 => {
            // Утка на воде.
            let y = Color::new(1.0, 0.88, 0.15, 1.0);
            draw_ellipse(c.x + s * 0.05, c.y + s * 0.12, s * 0.3, s * 0.17, 0.0, y);
            draw_triangle(p(0.3, 0.05), p(0.4, -0.05), p(0.38, 0.12), y);
            draw_circle(c.x - s * 0.18, c.y - s * 0.12, s * 0.15, y);
            draw_triangle(p(-0.3, -0.12), p(-0.3, -0.05), p(-0.45, -0.08), ORANGE);
            eye(p(-0.2, -0.16), s * 0.045);
            draw_ellipse(c.x + s * 0.08, c.y + s * 0.1, s * 0.13, s * 0.07, -10.0, Color::new(0.95, 0.75, 0.1, 1.0));
            let wave = (t * 3.0).sin() * s * 0.01;
            draw_rectangle(c.x - s * 0.45, c.y + s * 0.26 + wave, s * 0.9, s * 0.06, Color::new(0.3, 0.6, 1.0, 0.9));
        }
        8 => {
            // Лев: грива вокруг лица.
            let mane = Color::new(0.85, 0.45, 0.1, 1.0);
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU;
                draw_circle(c.x + a.cos() * s * 0.28, c.y + a.sin() * s * 0.28, s * 0.12, mane);
            }
            draw_circle(c.x, c.y, s * 0.27, Color::new(1.0, 0.8, 0.35, 1.0));
            eye(p(-0.1, -0.06), s * 0.055);
            eye(p(0.1, -0.06), s * 0.055);
            draw_triangle(p(-0.06, 0.06), p(0.06, 0.06), p(0.0, 0.13), Color::new(0.4, 0.2, 0.1, 1.0));
            draw_line(c.x, c.y + s * 0.13, c.x, c.y + s * 0.18, s * 0.015, Color::new(0.4, 0.2, 0.1, 1.0));
        }
        _ => {
            // Медведь: круглые ушки, светлая морда.
            let fur = Color::new(0.5, 0.3, 0.15, 1.0);
            draw_circle(c.x - s * 0.24, c.y - s * 0.24, s * 0.1, fur);
            draw_circle(c.x + s * 0.24, c.y - s * 0.24, s * 0.1, fur);
            draw_circle(c.x, c.y, s * 0.31, fur);
            draw_ellipse(c.x, c.y + s * 0.1, s * 0.14, s * 0.11, 0.0, Color::new(0.85, 0.7, 0.5, 1.0));
            draw_circle(c.x, c.y + s * 0.05, s * 0.045, BLACK);
            eye(p(-0.12, -0.07), s * 0.055);
            eye(p(0.12, -0.07), s * 0.055);
        }
    }
}

/// Человечек для глаголов: голова и «палочки» по точкам (в долях `s`).
struct Pose {
    head: (f32, f32),
    neck: (f32, f32),
    hip: (f32, f32),
    hands: [(f32, f32); 2],
    elbows: [(f32, f32); 2],
    feet: [(f32, f32); 2],
    knees: [(f32, f32); 2],
}

fn stickman(c: Vec2, s: f32, pose: &Pose) {
    let p = |q: (f32, f32)| c + vec2(q.0, q.1) * s;
    let body = Color::new(1.0, 0.85, 0.3, 1.0);
    let w = s * 0.045;
    let line = |a: (f32, f32), b: (f32, f32)| {
        let (a, b) = (p(a), p(b));
        draw_line(a.x, a.y, b.x, b.y, w, body);
    };
    line(pose.neck, pose.hip);
    for k in 0..2 {
        line(pose.neck, pose.elbows[k]);
        line(pose.elbows[k], pose.hands[k]);
        line(pose.hip, pose.knees[k]);
        line(pose.knees[k], pose.feet[k]);
    }
    let h = p(pose.head);
    draw_circle(h.x, h.y, s * 0.09, body);
    draw_circle(h.x + s * 0.03, h.y - s * 0.01, s * 0.014, BLACK);
}

/// Нота (для «танцевать»).
fn note(p: Vec2, s: f32, col: Color) {
    draw_circle(p.x, p.y, s * 0.04, col);
    draw_line(p.x + s * 0.035, p.y, p.x + s * 0.035, p.y - s * 0.14, s * 0.015, col);
    draw_line(p.x + s * 0.035, p.y - s * 0.14, p.x + s * 0.09, p.y - s * 0.1, s * 0.015, col);
}

fn verb(i: usize, c: Vec2, s: f32, t: f32) {
    let ground = Color::new(0.5, 0.55, 0.65, 1.0);
    let wave = (t * 6.0).sin() * 0.04;
    match i {
        0 => {
            // Бежать: наклон вперёд, ноги врозь, полоски скорости.
            stickman(c, s, &Pose {
                head: (0.08, -0.3),
                neck: (0.04, -0.2),
                hip: (-0.04, 0.05),
                elbows: [(0.14, -0.12), (-0.1, -0.1)],
                hands: [(0.2, -0.2), (-0.18, -0.02)],
                knees: [(0.1, 0.15), (-0.12, 0.18)],
                feet: [(0.06, 0.32), (-0.28, 0.22)],
            });
            for k in 0..3 {
                let y = c.y + s * (-0.15 + k as f32 * 0.12);
                draw_line(c.x - s * 0.45, y, c.x - s * 0.28, y, s * 0.02, WHITE);
            }
            draw_line(c.x - s * 0.45, c.y + s * 0.34, c.x + s * 0.45, c.y + s * 0.34, s * 0.02, ground);
        }
        1 => {
            // Прыгать: руки вверх, над землёй, дуги под ногами.
            let up = 0.05 + wave;
            stickman(c, s, &Pose {
                head: (0.0, -0.32 - up),
                neck: (0.0, -0.22 - up),
                hip: (0.0, 0.02 - up),
                elbows: [(-0.12, -0.32 - up), (0.12, -0.32 - up)],
                hands: [(-0.16, -0.42 - up), (0.16, -0.42 - up)],
                knees: [(-0.1, 0.1 - up), (0.1, 0.1 - up)],
                feet: [(-0.06, 0.2 - up), (0.06, 0.2 - up)],
            });
            draw_line(c.x - s * 0.4, c.y + s * 0.38, c.x + s * 0.4, c.y + s * 0.38, s * 0.02, ground);
            draw_line(c.x - s * 0.12, c.y + s * 0.3, c.x - s * 0.18, c.y + s * 0.24, s * 0.015, WHITE);
            draw_line(c.x + s * 0.12, c.y + s * 0.3, c.x + s * 0.18, c.y + s * 0.24, s * 0.015, WHITE);
        }
        2 => {
            // Плавать: голова и рука над волнами.
            stickman(c, s, &Pose {
                head: (-0.12, -0.02),
                neck: (-0.04, 0.02),
                hip: (0.2, 0.08),
                elbows: [(0.0, -0.14), (-0.1, 0.12)],
                hands: [(-0.14, -0.18), (-0.22, 0.12)],
                knees: [(0.3, 0.06), (0.3, 0.12)],
                feet: [(0.4, 0.02), (0.4, 0.14)],
            });
            let water = Color::new(0.2, 0.5, 1.0, 0.85);
            draw_rectangle(c.x - s * 0.45, c.y + s * 0.05, s * 0.9, s * 0.3, water);
            for k in 0..5 {
                let x = c.x - s * 0.4 + k as f32 * s * 0.2 + wave * s;
                draw_circle(x, c.y + s * 0.05, s * 0.06, water);
            }
        }
        3 => {
            // Спать: лежит на кровати, «Z z».
            let bed = Color::new(0.6, 0.4, 0.25, 1.0);
            draw_rectangle(c.x - s * 0.42, c.y + s * 0.05, s * 0.84, s * 0.08, bed);
            draw_rectangle(c.x - s * 0.42, c.y - s * 0.12, s * 0.05, s * 0.32, bed);
            draw_rectangle(c.x + s * 0.37, c.y - s * 0.02, s * 0.05, s * 0.22, bed);
            draw_ellipse(c.x - s * 0.28, c.y - s * 0.0, s * 0.1, s * 0.05, 0.0, WHITE);
            draw_circle(c.x - s * 0.26, c.y - s * 0.08, s * 0.09, Color::new(1.0, 0.85, 0.3, 1.0));
            draw_line(c.x - s * 0.24, c.y - s * 0.08, c.x - s * 0.2, c.y - s * 0.08, s * 0.012, BLACK);
            draw_rectangle(c.x - s * 0.18, c.y - s * 0.06, s * 0.55, s * 0.11, Color::new(0.3, 0.45, 0.9, 1.0));
            let k = (t * 1.5) % 1.0;
            draw_text("Z", c.x - s * 0.05, c.y - s * (0.2 + k * 0.1), s * 0.2, WHITE);
            draw_text("z", c.x + s * 0.12, c.y - s * (0.3 + k * 0.1), s * 0.16, WHITE);
        }
        4 => {
            // Есть: яблоко у рта.
            stickman(c, s, &Pose {
                head: (0.0, -0.28),
                neck: (0.0, -0.18),
                hip: (0.0, 0.1),
                elbows: [(0.16, -0.06), (-0.14, -0.02)],
                hands: [(0.1, -0.24), (-0.2, 0.1)],
                knees: [(-0.06, 0.24), (0.06, 0.24)],
                feet: [(-0.1, 0.38), (0.1, 0.38)],
            });
            draw_circle(c.x + s * 0.13, c.y - s * 0.27, s * 0.07, Color::new(0.9, 0.15, 0.15, 1.0));
            draw_line(c.x + s * 0.13, c.y - s * 0.34, c.x + s * 0.15, c.y - s * 0.39, s * 0.015, Color::new(0.4, 0.25, 0.1, 1.0));
            draw_circle(c.x + s * 0.03, c.y - s * 0.24, s * 0.025, Color::new(0.6, 0.15, 0.15, 1.0));
        }
        5 => {
            // Пить: стакан у рта.
            stickman(c, s, &Pose {
                head: (0.0, -0.28),
                neck: (0.0, -0.18),
                hip: (0.0, 0.1),
                elbows: [(0.16, -0.06), (-0.14, -0.02)],
                hands: [(0.12, -0.24), (-0.2, 0.1)],
                knees: [(-0.06, 0.24), (0.06, 0.24)],
                feet: [(-0.1, 0.38), (0.1, 0.38)],
            });
            let g = c + vec2(0.14, -0.3) * s;
            draw_rectangle(g.x - s * 0.04, g.y - s * 0.08, s * 0.09, s * 0.16, Color::new(0.85, 0.95, 1.0, 0.6));
            draw_rectangle(g.x - s * 0.04, g.y - s * 0.02, s * 0.09, s * 0.1, Color::new(0.3, 0.6, 1.0, 0.9));
        }
        6 => {
            // Сидеть: на стуле.
            let chair = Color::new(0.6, 0.4, 0.25, 1.0);
            draw_rectangle(c.x - s * 0.22, c.y + s * 0.05, s * 0.3, s * 0.05, chair);
            draw_rectangle(c.x - s * 0.22, c.y - s * 0.25, s * 0.04, s * 0.45, chair);
            draw_rectangle(c.x + s * 0.04, c.y + s * 0.05, s * 0.04, s * 0.32, chair);
            draw_rectangle(c.x - s * 0.22, c.y + s * 0.05, s * 0.04, s * 0.32, chair);
            stickman(c, s, &Pose {
                head: (-0.08, -0.32),
                neck: (-0.08, -0.22),
                hip: (-0.08, 0.02),
                elbows: [(0.04, -0.08), (-0.02, -0.06)],
                hands: [(0.12, -0.02), (0.06, 0.0)],
                knees: [(0.2, 0.02), (0.22, 0.04)],
                feet: [(0.22, 0.34), (0.26, 0.34)],
            });
        }
        7 => {
            // Читать: держит открытую книгу.
            stickman(c, s, &Pose {
                head: (0.0, -0.3),
                neck: (0.0, -0.2),
                hip: (0.0, 0.1),
                elbows: [(-0.14, -0.06), (0.14, -0.06)],
                hands: [(-0.1, -0.12), (0.1, -0.12)],
                knees: [(-0.06, 0.24), (0.06, 0.24)],
                feet: [(-0.1, 0.38), (0.1, 0.38)],
            });
            let b = c + vec2(0.0, -0.13) * s;
            draw_triangle(b, b + vec2(-0.2, -0.04) * s, b + vec2(-0.2, 0.1) * s, Color::new(0.9, 0.3, 0.3, 1.0));
            draw_triangle(b, b + vec2(-0.2, 0.1) * s, b + vec2(0.0, 0.14) * s, Color::new(0.9, 0.3, 0.3, 1.0));
            draw_triangle(b, b + vec2(0.2, -0.04) * s, b + vec2(0.2, 0.1) * s, Color::new(0.3, 0.5, 0.9, 1.0));
            draw_triangle(b, b + vec2(0.2, 0.1) * s, b + vec2(0.0, 0.14) * s, Color::new(0.3, 0.5, 0.9, 1.0));
            for k in 0..3 {
                let y = b.y + s * (0.01 + k as f32 * 0.03);
                draw_line(b.x - s * 0.17, y, b.x - s * 0.04, y + s * 0.01, s * 0.01, WHITE);
                draw_line(b.x + s * 0.04, y + s * 0.01, b.x + s * 0.17, y, s * 0.01, WHITE);
            }
        }
        _ => {
            // Танцевать: руки вверх, нога в сторону, ноты.
            let sw = wave;
            stickman(c, s, &Pose {
                head: (sw, -0.3),
                neck: (sw, -0.2),
                hip: (0.0, 0.08),
                elbows: [(-0.16, -0.3), (0.12, -0.12)],
                hands: [(-0.2, -0.42), (0.24, -0.18)],
                knees: [(-0.08, 0.22), (0.16, 0.16)],
                feet: [(-0.1, 0.38), (0.3, 0.22)],
            });
            note(c + vec2(0.3, -0.3) * s, s, Color::new(1.0, 0.5, 0.8, 1.0));
            note(c + vec2(-0.35, -0.1) * s, s, Color::new(0.5, 0.9, 1.0, 1.0));
        }
    }
}

/// Проверки, что у каждого вопроса ровно один верный ответ — и по флажку,
/// и по смыслу (сумма, время года, хищник, фрукт…). Запуск: `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;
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
