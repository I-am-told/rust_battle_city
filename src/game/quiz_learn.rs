//! Ещё задания для ракеты (см. quiz.rs):
//! - чтение: короткое предложение — интересный факт; ребёнок читает
//!   (с помощью взрослого), «прочитано» засчитывает родитель своим
//!   выстрелом;
//! - «Выбери хищника / травоядное» — 4 картинки животных;
//! - «Выбери фрукт / овощ» — 4 картинки.

use macroquad::prelude::*;
use super::quiz::{draw_counter, draw_item, Counter, Item, Topic};
use super::quiz_more::draw_count;

/// Предложения для чтения: короткие, правдивые и интересные.
pub const READ: [&str; 34] = [
    "Во сне дети растут.",
    "Кит — самое большое животное.",
    "Пчёлы делают мёд.",
    "Солнце — это звезда.",
    "Луна светит светом Солнца.",
    "Сова хорошо видит ночью.",
    "Морковь растёт в земле.",
    "Дельфины дышат воздухом.",
    "Земля шарообразная, как мяч.",
    "Цветам нужны свет и вода.",
    "Зубы чистят утром и вечером.",
    "Руки моют с мылом.",
    "Бабочка была гусеницей.",
    "Лёд — это замёрзшая вода.",
    "Осьминог умеет менять цвет.",
    "Муравей очень сильный.",
    "Радуга бывает после дождя.",
    "Сердце стучит всю жизнь.",
    "Кошки много спят.",
    "Белка запасает орехи на зиму.",
    "У жирафа длинная шея.",
    "Снег — это маленькие льдинки.",
    // Физический мир.
    "Горячая вода превращается в пар.",
    "Лёд тает, когда тепло.",
    "Магнит притягивает железо.",
    "Мяч падает, потому что его тянет Земля.",
    "Звук — это дрожание воздуха.",
    "Свет летит быстрее звука.",
    "Тень там, куда не попадает свет.",
    "Дерево плавает, а камень тонет.",
    "Ветер — это движение воздуха.",
    "Облака состоят из капелек воды.",
    "Гром — это звук молнии.",
    "Воздух есть везде вокруг нас.",
];

/// Картинка для заданий «выбери»: из английских слов, из «Сколько?» или
/// своя (жираф, слон, овощи, фрукты).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pic {
    Item(Item),
    Count(usize),
    Own(usize),
}

/// Животные: картинка, название, хищник ли.
pub const ANIMALS: [(Pic, &str, bool); 13] = [
    (Pic::Item(Item { topic: Topic::Animals, i: 8 }), "лев", true),
    (Pic::Count(2), "кошка", true),
    (Pic::Count(0), "паук", true),
    (Pic::Count(4), "змея", true),
    (Pic::Count(6), "осьминог", true),
    (Pic::Item(Item { topic: Topic::Animals, i: 4 }), "лягушка", true),
    (Pic::Own(0), "волк", true),
    (Pic::Item(Item { topic: Topic::Animals, i: 6 }), "корова", false),
    (Pic::Count(7), "заяц", false),
    (Pic::Count(8), "верблюд", false),
    (Pic::Own(1), "жираф", false),
    (Pic::Own(2), "слон", false),
    (Pic::Own(3), "овечка", false),
];

/// Еда: картинка, название, фрукт ли.
pub const FOODS: [(Pic, &str, bool); 10] = [
    (Pic::Own(10), "яблоко", true),
    (Pic::Own(11), "груша", true),
    (Pic::Own(12), "банан", true),
    (Pic::Own(13), "апельсин", true),
    (Pic::Own(14), "лимон", true),
    (Pic::Own(20), "морковь", false),
    (Pic::Own(21), "картошка", false),
    (Pic::Own(22), "капуста", false),
    (Pic::Own(23), "лук", false),
    (Pic::Own(24), "огурец", false),
];

/// Один нужного вида и три — другого (индексы в списке), верный — первый.
pub fn pick_one_of(list: &[(Pic, &str, bool)], want: bool) -> Vec<usize> {
    let mut yes: Vec<usize> = (0..list.len()).filter(|i| list[*i].2 == want).collect();
    let mut no: Vec<usize> = (0..list.len()).filter(|i| list[*i].2 != want).collect();
    shuffle(&mut yes);
    shuffle(&mut no);
    let mut v = vec![yes[0]];
    v.extend(no.into_iter().take(3));
    v
}

fn shuffle<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, rand::gen_range(0, i + 1));
    }
}

/// Нарисовать картинку (центр `c`, размер `s`).
pub fn draw_pic(p: Pic, c: Vec2, s: f32, t: f32) {
    match p {
        Pic::Item(it) => draw_item(it, c, s, t),
        Pic::Count(i) => draw_count(i, 5, c, s, t),
        Pic::Own(i) => own(i, c, s, t),
    }
}

fn eyes(c: Vec2, r: f32, gap: f32) {
    for k in [-1.0, 1.0] {
        draw_circle(c.x + k * gap, c.y, r, WHITE);
        draw_circle(c.x + k * gap + r * 0.15, c.y + r * 0.1, r * 0.55, BLACK);
    }
}

fn own(i: usize, c: Vec2, s: f32, t: f32) {
    let p = |x: f32, y: f32| c + vec2(x, y) * s;
    match i {
        0 => {
            // Волк: серая морда, острые уши, светлая пасть.
            let g = Color::new(0.5, 0.52, 0.58, 1.0);
            draw_triangle(p(-0.3, -0.05), p(-0.1, -0.22), p(-0.28, -0.45), g);
            draw_triangle(p(0.3, -0.05), p(0.1, -0.22), p(0.28, -0.45), g);
            draw_circle(c.x, c.y, s * 0.28, g);
            draw_triangle(p(-0.14, 0.05), p(0.14, 0.05), p(0.0, 0.36), Color::new(0.85, 0.85, 0.88, 1.0));
            draw_circle(c.x, c.y + s * 0.3, s * 0.05, BLACK);
            eyes(p(0.0, -0.07), s * 0.05, s * 0.11);
            draw_triangle(p(-0.05, 0.36), p(-0.02, 0.36), p(-0.035, 0.42), WHITE);
            draw_triangle(p(0.05, 0.36), p(0.02, 0.36), p(0.035, 0.42), WHITE);
        }
        1 => {
            // Жираф: длинная шея, пятна.
            let y = Color::new(1.0, 0.8, 0.3, 1.0);
            let spot = Color::new(0.7, 0.4, 0.15, 1.0);
            for x in [-0.2, -0.1, 0.1, 0.2] {
                draw_rectangle(c.x + x * s - s * 0.02, c.y + s * 0.15, s * 0.04, s * 0.28, y);
            }
            draw_ellipse(c.x - s * 0.02, c.y + s * 0.12, s * 0.25, s * 0.1, 0.0, y);
            draw_line(c.x + s * 0.16, c.y + s * 0.1, c.x + s * 0.24, c.y - s * 0.32, s * 0.08, y);
            draw_ellipse(c.x + s * 0.3, c.y - s * 0.36, s * 0.1, s * 0.06, 20.0, y);
            draw_line(c.x + s * 0.24, c.y - s * 0.4, c.x + s * 0.24, c.y - s * 0.47, s * 0.02, spot);
            draw_circle(c.x + s * 0.3, c.y - s * 0.38, s * 0.018, BLACK);
            for (x, yy) in [(-0.12, 0.1), (0.0, 0.14), (0.1, 0.08), (0.19, -0.05), (0.22, -0.2)] {
                draw_circle(c.x + x * s, c.y + yy * s, s * 0.035, spot);
            }
        }
        2 => {
            // Слон: большие уши, хобот.
            let g = Color::new(0.62, 0.65, 0.72, 1.0);
            draw_ellipse(c.x - s * 0.24, c.y - s * 0.05, s * 0.17, s * 0.22, 0.0, g);
            draw_ellipse(c.x + s * 0.24, c.y - s * 0.05, s * 0.17, s * 0.22, 0.0, g);
            draw_ellipse(c.x - s * 0.24, c.y - s * 0.05, s * 0.11, s * 0.15, 0.0, Color::new(0.85, 0.65, 0.7, 1.0));
            draw_ellipse(c.x + s * 0.24, c.y - s * 0.05, s * 0.11, s * 0.15, 0.0, Color::new(0.85, 0.65, 0.7, 1.0));
            draw_circle(c.x, c.y - s * 0.05, s * 0.2, g);
            let sw = (t * 2.0).sin() * 0.05;
            draw_line(c.x, c.y + s * 0.05, c.x + s * sw, c.y + s * 0.38, s * 0.08, g);
            eyes(p(0.0, -0.1), s * 0.035, s * 0.08);
        }
        3 => {
            // Овечка: кудрявое облачко, тёмная мордочка.
            for k in 0..9 {
                let a = k as f32 / 9.0 * std::f32::consts::TAU;
                draw_circle(c.x + a.cos() * s * 0.2, c.y + a.sin() * s * 0.15, s * 0.12, WHITE);
            }
            draw_circle(c.x, c.y, s * 0.18, WHITE);
            draw_ellipse(c.x + s * 0.28, c.y - s * 0.05, s * 0.1, s * 0.12, 0.0, Color::new(0.25, 0.22, 0.25, 1.0));
            eyes(p(0.28, -0.08), s * 0.025, s * 0.04);
            for x in [-0.12, 0.12] {
                draw_rectangle(c.x + x * s - s * 0.02, c.y + s * 0.18, s * 0.04, s * 0.18, Color::new(0.25, 0.22, 0.25, 1.0));
            }
        }
        10 => draw_counter(Counter::Apple, c, s * 0.9, 1.0),
        11 => draw_counter(Counter::Pear, c, s * 0.9, 1.0),
        12 => {
            // Банан: жёлтый полумесяц.
            let y = Color::new(1.0, 0.88, 0.2, 1.0);
            for k in 0..16 {
                let u = k as f32 / 15.0;
                let a = 0.4 + u * 2.3;
                let q = c + vec2(a.cos(), a.sin()) * s * 0.3 - vec2(0.0, s * 0.15);
                draw_circle(q.x, q.y, s * (0.05 + 0.04 * (u * std::f32::consts::PI).sin()), y);
            }
            let tip = c + vec2(0.4f32.cos(), 0.4f32.sin()) * s * 0.3 - vec2(0.0, s * 0.15);
            draw_circle(tip.x, tip.y, s * 0.03, Color::new(0.4, 0.3, 0.1, 1.0));
        }
        13 => {
            // Апельсин.
            draw_circle(c.x, c.y, s * 0.32, Color::new(1.0, 0.55, 0.1, 1.0));
            draw_circle(c.x - s * 0.1, c.y - s * 0.1, s * 0.07, Color::new(1.0, 0.75, 0.4, 1.0));
            draw_ellipse(c.x + s * 0.06, c.y - s * 0.33, s * 0.1, s * 0.05, -20.0, Color::new(0.2, 0.6, 0.2, 1.0));
        }
        14 => {
            // Лимон: жёлтый овал с кончиками.
            let y = Color::new(1.0, 0.95, 0.25, 1.0);
            draw_ellipse(c.x, c.y, s * 0.34, s * 0.24, 0.0, y);
            draw_circle(c.x - s * 0.34, c.y, s * 0.05, y);
            draw_circle(c.x + s * 0.34, c.y, s * 0.05, y);
            draw_circle(c.x - s * 0.1, c.y - s * 0.08, s * 0.06, Color::new(1.0, 1.0, 0.7, 1.0));
        }
        20 => {
            // Морковь: оранжевый конус и ботва.
            draw_triangle(p(-0.13, -0.18), p(0.13, -0.18), p(0.0, 0.42), Color::new(1.0, 0.5, 0.1, 1.0));
            for k in 0..3 {
                let x = (k as f32 - 1.0) * 0.07;
                draw_line(c.x + x * s, c.y - s * 0.18, c.x + x * s * 2.0, c.y - s * 0.42, s * 0.04, Color::new(0.2, 0.7, 0.25, 1.0));
            }
            for y in [-0.05, 0.1, 0.25] {
                draw_line(c.x - s * 0.06, c.y + y * s, c.x + s * 0.02, c.y + y * s, s * 0.015, Color::new(0.8, 0.35, 0.05, 1.0));
            }
        }
        21 => {
            // Картошка: бурый комок с глазками.
            let b = Color::new(0.75, 0.58, 0.35, 1.0);
            draw_ellipse(c.x, c.y, s * 0.34, s * 0.24, 10.0, b);
            for (x, y) in [(-0.15, -0.05), (0.1, 0.08), (0.18, -0.1), (-0.05, 0.12)] {
                draw_circle(c.x + x * s, c.y + y * s, s * 0.02, Color::new(0.45, 0.32, 0.18, 1.0));
            }
        }
        22 => {
            // Капуста: зелёный кочан из листьев.
            for (k, col) in [(0.34, Color::new(0.45, 0.75, 0.35, 1.0)), (0.27, Color::new(0.6, 0.85, 0.45, 1.0)), (0.18, Color::new(0.75, 0.92, 0.6, 1.0))] {
                draw_circle(c.x, c.y, s * k, col);
            }
            for a in [-0.6f32, 0.0, 0.6] {
                let q = c + vec2(a.sin(), -a.cos()) * s * 0.25;
                draw_line(c.x, c.y, q.x, q.y, s * 0.015, Color::new(0.35, 0.6, 0.3, 1.0));
            }
        }
        23 => {
            // Лук: луковица с перьями.
            draw_line(c.x, c.y - s * 0.15, c.x - s * 0.08, c.y - s * 0.45, s * 0.04, Color::new(0.3, 0.7, 0.3, 1.0));
            draw_line(c.x, c.y - s * 0.15, c.x + s * 0.06, c.y - s * 0.45, s * 0.04, Color::new(0.3, 0.7, 0.3, 1.0));
            draw_circle(c.x, c.y + s * 0.08, s * 0.26, Color::new(0.85, 0.6, 0.3, 1.0));
            draw_triangle(p(-0.12, -0.1), p(0.12, -0.1), p(0.0, -0.25), Color::new(0.85, 0.6, 0.3, 1.0));
            draw_line(c.x, c.y - s * 0.1, c.x, c.y + s * 0.3, s * 0.012, Color::new(0.65, 0.4, 0.15, 1.0));
        }
        _ => {
            // Огурец: длинный, с пупырышками.
            let g = Color::new(0.2, 0.6, 0.25, 1.0);
            draw_ellipse(c.x, c.y, s * 0.4, s * 0.13, -20.0, g);
            for k in 0..6 {
                let u = (k as f32 - 2.5) * 0.11;
                draw_circle(c.x + u * s, c.y - u * s * 0.36 - s * 0.02, s * 0.015, Color::new(0.6, 0.85, 0.5, 1.0));
            }
        }
    }
}
