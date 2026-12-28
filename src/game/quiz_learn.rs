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
pub const READ: [&str; 68] = [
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
    // Ещё 34: природа, тело, космос, вещи вокруг.
    "Рыбы дышат жабрами.",
    "Летучая мышь спит вниз головой.",
    "У паука восемь ног.",
    "Пингвин — птица, но не летает.",
    "Верблюд долго может не пить.",
    "Ёж спит всю зиму.",
    "Медведь зимой спит в берлоге.",
    "Курица несёт яйца.",
    "Корова даёт молоко.",
    "Лягушка была головастиком.",
    "Деревья растут из семян.",
    "Листья осенью желтеют.",
    "Кактус живёт в пустыне.",
    "Подсолнух поворачивается к солнцу.",
    "Яблоки растут на яблоне.",
    "Сердце качает кровь.",
    "Мы видим глазами и слышим ушами.",
    "Кости держат наше тело.",
    "Когда бегаешь, сердце стучит быстрее.",
    "Чтобы расти, нужно хорошо есть.",
    "Земля крутится вокруг Солнца.",
    "Луна крутится вокруг Земли.",
    "Ночью на небе видно звёзды.",
    "Космонавты летают в ракете.",
    "На Луне нет воздуха.",
    "Вода бывает жидкой, твёрдой и паром.",
    "Зимой день короткий, а летом длинный.",
    "Молния — это большая искра.",
    "Колесо помогает ехать.",
    "Самолёт летит, потому что у него крылья.",
    "Зеркало отражает свет.",
    "Лупа делает маленькое большим.",
    "Градусник показывает, тепло или холодно.",
    "Часы показывают время.",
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
pub const ANIMALS: [(Pic, &str, bool); 26] = [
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
    (Pic::Own(4), "лиса", true),
    (Pic::Own(5), "тигр", true),
    (Pic::Own(6), "сова", true),
    (Pic::Own(7), "акула", true),
    (Pic::Own(8), "крокодил", true),
    (Pic::Own(9), "орёл", true),
    (Pic::Count(15), "собака", true),
    (Pic::Own(30), "лошадь", false),
    (Pic::Own(31), "коза", false),
    (Pic::Own(32), "олень", false),
    (Pic::Own(33), "бегемот", false),
    (Pic::Own(34), "зебра", false),
    (Pic::Own(35), "носорог", false),
];

/// Еда: картинка, название, фрукт ли.
pub const FOODS: [(Pic, &str, bool); 20] = [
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
    (Pic::Own(15), "персик", true),
    (Pic::Own(16), "слива", true),
    (Pic::Own(17), "ананас", true),
    (Pic::Own(18), "мандарин", true),
    (Pic::Own(19), "киви", true),
    (Pic::Own(25), "свёкла", false),
    (Pic::Own(26), "редиска", false),
    (Pic::Own(27), "чеснок", false),
    (Pic::Own(28), "брокколи", false),
    (Pic::Own(29), "репа", false),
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
        24 => {
            // Огурец: длинный, с пупырышками.
            let g = Color::new(0.2, 0.6, 0.25, 1.0);
            draw_ellipse(c.x, c.y, s * 0.4, s * 0.13, -20.0, g);
            for k in 0..6 {
                let u = (k as f32 - 2.5) * 0.11;
                draw_circle(c.x + u * s, c.y - u * s * 0.36 - s * 0.02, s * 0.015, Color::new(0.6, 0.85, 0.5, 1.0));
            }
        }
        4 => {
            // Лиса: рыжая морда, белые щёки, острые уши.
            let f = Color::new(0.95, 0.5, 0.15, 1.0);
            draw_triangle(p(-0.3, -0.05), p(-0.1, -0.2), p(-0.3, -0.45), f);
            draw_triangle(p(0.3, -0.05), p(0.1, -0.2), p(0.3, -0.45), f);
            draw_triangle(p(-0.34, -0.1), p(0.34, -0.1), p(0.0, 0.35), f);
            draw_triangle(p(-0.3, 0.0), p(0.0, 0.08), p(0.0, 0.33), WHITE);
            draw_triangle(p(0.3, 0.0), p(0.0, 0.08), p(0.0, 0.33), WHITE);
            draw_circle(c.x, c.y + s * 0.33, s * 0.04, BLACK);
            eyes(p(0.0, -0.04), s * 0.04, s * 0.12);
        }
        5 => {
            // Тигр: оранжевая морда в полоску.
            let o = Color::new(1.0, 0.6, 0.15, 1.0);
            for k in [-1.0f32, 1.0] {
                draw_circle(c.x + k * s * 0.24, c.y - s * 0.24, s * 0.08, o);
            }
            draw_circle(c.x, c.y, s * 0.32, o);
            for (x, y, a) in [(-0.2f32, -0.15f32, 0.3f32), (0.2, -0.15, -0.3), (-0.26, 0.05, 0.0), (0.26, 0.05, 0.0), (0.0, -0.26, 1.57)] {
                let d = Vec2::from_angle(a) * s * 0.08;
                draw_line(c.x + x * s - d.x, c.y + y * s - d.y, c.x + x * s + d.x, c.y + y * s + d.y, s * 0.04, BLACK);
            }
            draw_ellipse(c.x, c.y + s * 0.13, s * 0.15, s * 0.1, 0.0, WHITE);
            draw_circle(c.x, c.y + s * 0.07, s * 0.04, Color::new(0.9, 0.4, 0.5, 1.0));
            eyes(p(0.0, -0.06), s * 0.045, s * 0.11);
        }
        6 => {
            // Сова: большие глаза, клюв, ушки.
            let b = Color::new(0.6, 0.42, 0.25, 1.0);
            draw_ellipse(c.x, c.y + s * 0.05, s * 0.26, s * 0.34, 0.0, b);
            draw_triangle(p(-0.22, -0.2), p(-0.08, -0.25), p(-0.2, -0.38), b);
            draw_triangle(p(0.22, -0.2), p(0.08, -0.25), p(0.2, -0.38), b);
            draw_ellipse(c.x, c.y + s * 0.15, s * 0.16, s * 0.18, 0.0, Color::new(0.85, 0.75, 0.6, 1.0));
            for k in [-1.0f32, 1.0] {
                draw_circle(c.x + k * s * 0.1, c.y - s * 0.1, s * 0.09, WHITE);
                draw_circle(c.x + k * s * 0.1, c.y - s * 0.1, s * 0.05, Color::new(1.0, 0.7, 0.1, 1.0));
                draw_circle(c.x + k * s * 0.1, c.y - s * 0.1, s * 0.025, BLACK);
            }
            draw_triangle(p(-0.03, -0.02), p(0.03, -0.02), p(0.0, 0.05), Color::new(1.0, 0.6, 0.1, 1.0));
        }
        7 => {
            // Акула сбоку: серая, плавник, зубки.
            let g = Color::new(0.5, 0.6, 0.7, 1.0);
            draw_ellipse(c.x, c.y, s * 0.38, s * 0.13, 0.0, g);
            draw_triangle(p(-0.05, -0.1), p(0.12, -0.1), p(-0.02, -0.35), g);
            draw_triangle(p(-0.35, 0.0), p(-0.5, -0.2), p(-0.5, 0.15), g);
            draw_ellipse(c.x + s * 0.05, c.y + s * 0.05, s * 0.28, s * 0.06, 0.0, WHITE);
            for k in 0..4 {
                let x = c.x + s * (0.2 + k as f32 * 0.035);
                draw_triangle(vec2(x, c.y + s * 0.03), vec2(x + s * 0.03, c.y + s * 0.03), vec2(x + s * 0.015, c.y + s * 0.07), WHITE);
            }
            draw_circle(c.x + s * 0.25, c.y - s * 0.04, s * 0.025, BLACK);
        }
        8 => {
            // Крокодил сбоку: длинная зелёная пасть с зубами.
            let g = Color::new(0.3, 0.6, 0.3, 1.0);
            draw_ellipse(c.x - s * 0.08, c.y + s * 0.05, s * 0.3, s * 0.1, 0.0, g);
            draw_rectangle(c.x + s * 0.12, c.y - s * 0.02, s * 0.3, s * 0.1, g);
            draw_triangle(p(-0.38, 0.05), p(-0.5, 0.1), p(-0.36, 0.12), g);
            for k in 0..5 {
                let x = c.x + s * (0.15 + k as f32 * 0.055);
                draw_triangle(vec2(x, c.y + s * 0.08), vec2(x + s * 0.03, c.y + s * 0.08), vec2(x + s * 0.015, c.y + s * 0.12), WHITE);
            }
            for x in [-0.25f32, 0.05] {
                draw_rectangle(c.x + x * s, c.y + s * 0.12, s * 0.05, s * 0.1, g);
            }
            draw_circle(c.x + s * 0.15, c.y - s * 0.05, s * 0.04, Color::new(1.0, 0.9, 0.3, 1.0));
            draw_circle(c.x + s * 0.15, c.y - s * 0.05, s * 0.018, BLACK);
        }
        9 => {
            // Орёл: тёмные крылья, белая голова, жёлтый клюв.
            let b = Color::new(0.4, 0.25, 0.15, 1.0);
            for k in [-1.0f32, 1.0] {
                draw_triangle(p(k * 0.05, -0.05), p(k * 0.45, -0.2), p(k * 0.35, 0.12), b);
            }
            draw_ellipse(c.x, c.y + s * 0.08, s * 0.1, s * 0.2, 0.0, b);
            draw_circle(c.x, c.y - s * 0.15, s * 0.1, WHITE);
            draw_triangle(p(0.05, -0.16), p(0.18, -0.12), p(0.05, -0.1), Color::new(1.0, 0.8, 0.1, 1.0));
            draw_circle(c.x + s * 0.03, c.y - s * 0.18, s * 0.02, BLACK);
        }
        15 => {
            // Персик.
            draw_circle(c.x, c.y + s * 0.03, s * 0.28, Color::new(1.0, 0.65, 0.45, 1.0));
            draw_circle(c.x + s * 0.08, c.y + s * 0.06, s * 0.18, Color::new(1.0, 0.45, 0.4, 0.7));
            draw_ellipse(c.x - s * 0.08, c.y - s * 0.28, s * 0.1, s * 0.05, -20.0, Color::new(0.3, 0.65, 0.3, 1.0));
        }
        16 => {
            // Слива.
            draw_ellipse(c.x, c.y + s * 0.03, s * 0.22, s * 0.28, 0.0, Color::new(0.45, 0.2, 0.55, 1.0));
            draw_line(c.x, c.y - s * 0.24, c.x + s * 0.04, c.y - s * 0.36, s * 0.03, Color::new(0.4, 0.25, 0.1, 1.0));
            draw_circle(c.x - s * 0.08, c.y - s * 0.08, s * 0.05, Color::new(0.7, 0.5, 0.8, 0.6));
        }
        17 => {
            // Ананас.
            draw_ellipse(c.x, c.y + s * 0.1, s * 0.2, s * 0.28, 0.0, Color::new(0.95, 0.75, 0.2, 1.0));
            for k in -2..=2 {
                let x = c.x + k as f32 * s * 0.08;
                draw_line(x - s * 0.08, c.y - s * 0.1, x + s * 0.08, c.y + s * 0.3, 1.5, Color::new(0.75, 0.5, 0.1, 1.0));
            }
            for k in -2..=2 {
                draw_triangle(p(k as f32 * 0.05 - 0.04, -0.15), p(k as f32 * 0.05 + 0.04, -0.15), p(k as f32 * 0.09, -0.45), Color::new(0.3, 0.65, 0.3, 1.0));
            }
        }
        18 => {
            // Мандарин: маленький, с листиком.
            draw_ellipse(c.x, c.y + s * 0.05, s * 0.27, s * 0.22, 0.0, Color::new(1.0, 0.55, 0.1, 1.0));
            draw_ellipse(c.x + s * 0.08, c.y - s * 0.2, s * 0.1, s * 0.05, 20.0, Color::new(0.3, 0.65, 0.3, 1.0));
            draw_circle(c.x - s * 0.08, c.y - s * 0.03, s * 0.04, Color::new(1.0, 0.75, 0.4, 0.7));
        }
        19 => {
            // Киви в разрезе.
            draw_circle(c.x, c.y, s * 0.3, Color::new(0.5, 0.35, 0.2, 1.0));
            draw_circle(c.x, c.y, s * 0.26, Color::new(0.5, 0.8, 0.25, 1.0));
            draw_circle(c.x, c.y, s * 0.08, Color::new(0.95, 0.95, 0.8, 1.0));
            for k in 0..10 {
                let a = k as f32 / 10.0 * std::f32::consts::TAU;
                let q = c + Vec2::from_angle(a) * s * 0.13;
                draw_circle(q.x, q.y, s * 0.015, BLACK);
            }
        }
        25 => {
            // Свёкла.
            draw_circle(c.x, c.y + s * 0.05, s * 0.24, Color::new(0.55, 0.1, 0.25, 1.0));
            draw_triangle(p(-0.05, 0.25), p(0.05, 0.25), p(0.0, 0.42), Color::new(0.55, 0.1, 0.25, 1.0));
            for a in [-0.4f32, 0.0, 0.4] {
                let q = c + vec2(a.sin(), -a.cos()) * s * 0.4 - vec2(0.0, s * 0.1);
                draw_line(c.x, c.y - s * 0.15, q.x, q.y, s * 0.05, Color::new(0.3, 0.6, 0.3, 1.0));
            }
        }
        26 => {
            // Редиска.
            draw_circle(c.x, c.y + s * 0.05, s * 0.2, Color::new(0.9, 0.2, 0.35, 1.0));
            draw_ellipse(c.x, c.y + s * 0.18, s * 0.12, s * 0.07, 0.0, WHITE);
            draw_line(c.x, c.y + s * 0.25, c.x, c.y + s * 0.42, s * 0.015, WHITE);
            for a in [-0.3f32, 0.3] {
                let q = c + vec2(a.sin(), -a.cos()) * s * 0.4 - vec2(0.0, s * 0.1);
                draw_line(c.x, c.y - s * 0.12, q.x, q.y, s * 0.06, Color::new(0.3, 0.6, 0.3, 1.0));
            }
        }
        27 => {
            // Чеснок: белая головка с дольками.
            let w = Color::new(0.95, 0.93, 0.88, 1.0);
            for k in [-1.0f32, 0.0, 1.0] {
                draw_ellipse(c.x + k * s * 0.12, c.y + s * 0.08, s * 0.12, s * 0.2, k * 10.0, w);
            }
            draw_triangle(p(-0.06, -0.1), p(0.06, -0.1), p(0.0, -0.38), w);
            for k in [-1.0f32, 1.0] {
                draw_line(c.x + k * s * 0.06, c.y - s * 0.05, c.x + k * s * 0.06, c.y + s * 0.25, 1.0, Color::new(0.8, 0.75, 0.7, 1.0));
            }
        }
        28 => {
            // Брокколи: зелёное «деревце».
            draw_rectangle(c.x - s * 0.06, c.y + s * 0.05, s * 0.12, s * 0.3, Color::new(0.55, 0.75, 0.4, 1.0));
            for (x, y, r) in [(0.0f32, -0.12f32, 0.16f32), (-0.16, -0.02, 0.12), (0.16, -0.02, 0.12), (-0.1, -0.24, 0.1), (0.1, -0.24, 0.1)] {
                draw_circle(c.x + x * s, c.y + y * s, r * s, Color::new(0.2, 0.55, 0.2, 1.0));
            }
        }
        29 => {
            // Репа: светлая, с фиолетовым верхом.
            draw_circle(c.x, c.y + s * 0.08, s * 0.24, Color::new(0.97, 0.95, 0.85, 1.0));
            draw_ellipse(c.x, c.y - s * 0.06, s * 0.2, s * 0.09, 0.0, Color::new(0.65, 0.35, 0.7, 1.0));
            for a in [-0.4f32, 0.0, 0.4] {
                let q = c + vec2(a.sin(), -a.cos()) * s * 0.38 - vec2(0.0, s * 0.1);
                draw_line(c.x, c.y - s * 0.12, q.x, q.y, s * 0.05, Color::new(0.3, 0.6, 0.3, 1.0));
            }
        }
        30 => {
            // Лошадь: морда сбоку, грива.
            let b = Color::new(0.6, 0.4, 0.25, 1.0);
            draw_line(c.x - s * 0.1, c.y + s * 0.35, c.x - s * 0.05, c.y - s * 0.15, s * 0.22, b);
            draw_ellipse(c.x + s * 0.12, c.y - s * 0.12, s * 0.25, s * 0.12, 25.0, b);
            draw_triangle(p(-0.12, -0.35), p(-0.02, -0.3), p(-0.06, -0.45), b);
            for k in 0..5 {
                draw_circle(c.x - s * 0.17, c.y - s * 0.3 + k as f32 * s * 0.12, s * 0.06, Color::new(0.25, 0.15, 0.1, 1.0));
            }
            draw_circle(c.x + s * 0.3, c.y - s * 0.02, s * 0.025, BLACK);
            draw_circle(c.x + s * 0.03, c.y - s * 0.2, s * 0.03, BLACK);
        }
        31 => {
            // Коза: рожки и бородка.
            let g = Color::new(0.92, 0.9, 0.85, 1.0);
            draw_line(c.x - s * 0.08, c.y - s * 0.25, c.x - s * 0.2, c.y - s * 0.45, s * 0.04, Color::new(0.6, 0.55, 0.45, 1.0));
            draw_line(c.x + s * 0.08, c.y - s * 0.25, c.x + s * 0.2, c.y - s * 0.45, s * 0.04, Color::new(0.6, 0.55, 0.45, 1.0));
            draw_ellipse(c.x, c.y, s * 0.18, s * 0.28, 0.0, g);
            for k in [-1.0f32, 1.0] {
                draw_ellipse(c.x + k * s * 0.24, c.y - s * 0.12, s * 0.1, s * 0.04, k * 20.0, g);
            }
            draw_triangle(p(-0.05, 0.25), p(0.05, 0.25), p(0.0, 0.42), g);
            eyes(p(0.0, -0.08), s * 0.035, s * 0.08);
            draw_circle(c.x, c.y + s * 0.15, s * 0.03, Color::new(0.6, 0.4, 0.4, 1.0));
        }
        32 => {
            // Олень: рога-веточки.
            let b = Color::new(0.65, 0.42, 0.22, 1.0);
            let horn = Color::new(0.5, 0.35, 0.2, 1.0);
            for k in [-1.0f32, 1.0] {
                draw_line(c.x + k * s * 0.08, c.y - s * 0.22, c.x + k * s * 0.25, c.y - s * 0.48, s * 0.03, horn);
                draw_line(c.x + k * s * 0.17, c.y - s * 0.36, c.x + k * s * 0.08, c.y - s * 0.48, s * 0.03, horn);
                draw_line(c.x + k * s * 0.22, c.y - s * 0.43, c.x + k * s * 0.35, c.y - s * 0.45, s * 0.03, horn);
            }
            draw_ellipse(c.x, c.y, s * 0.18, s * 0.27, 0.0, b);
            draw_circle(c.x, c.y + s * 0.2, s * 0.05, BLACK);
            eyes(p(0.0, -0.08), s * 0.035, s * 0.08);
        }
        33 => {
            // Бегемот: большая серая морда.
            let g = Color::new(0.6, 0.55, 0.7, 1.0);
            for k in [-1.0f32, 1.0] {
                draw_circle(c.x + k * s * 0.18, c.y - s * 0.3, s * 0.06, g);
            }
            draw_circle(c.x, c.y - s * 0.12, s * 0.22, g);
            draw_ellipse(c.x, c.y + s * 0.15, s * 0.3, s * 0.2, 0.0, g);
            for k in [-1.0f32, 1.0] {
                draw_circle(c.x + k * s * 0.1, c.y + s * 0.1, s * 0.03, Color::new(0.35, 0.3, 0.4, 1.0));
            }
            eyes(p(0.0, -0.18), s * 0.04, s * 0.09);
        }
        34 => {
            // Зебра: белая морда в чёрную полоску.
            draw_ellipse(c.x, c.y, s * 0.2, s * 0.32, 0.0, WHITE);
            for k in 0..5 {
                let y = c.y - s * 0.22 + k as f32 * s * 0.09;
                draw_line(c.x - s * 0.18, y, c.x - s * 0.05, y + s * 0.03, s * 0.03, BLACK);
                draw_line(c.x + s * 0.18, y, c.x + s * 0.05, y + s * 0.03, s * 0.03, BLACK);
            }
            draw_ellipse(c.x, c.y + s * 0.24, s * 0.12, s * 0.08, 0.0, Color::new(0.3, 0.3, 0.32, 1.0));
            for k in [-1.0f32, 1.0] {
                draw_triangle(p(k * 0.08, -0.28), p(k * 0.18, -0.25), p(k * 0.15, -0.45), WHITE);
            }
            draw_rectangle(c.x - s * 0.03, c.y - s * 0.5, s * 0.06, s * 0.2, BLACK);
            eyes(p(0.0, -0.1), s * 0.035, s * 0.1);
        }
        35 => {
            // Носорог: рог на носу.
            let g = Color::new(0.6, 0.6, 0.62, 1.0);
            draw_ellipse(c.x, c.y + s * 0.05, s * 0.3, s * 0.22, 0.0, g);
            draw_triangle(p(-0.05, -0.1), p(0.08, -0.1), p(0.02, -0.38), Color::new(0.85, 0.82, 0.75, 1.0));
            draw_triangle(p(0.1, -0.12), p(0.18, -0.12), p(0.15, -0.25), Color::new(0.85, 0.82, 0.75, 1.0));
            for k in [-1.0f32, 1.0] {
                draw_triangle(p(k * 0.2, -0.1), p(k * 0.28, -0.08), p(k * 0.26, -0.25), g);
            }
            eyes(p(0.0, 0.0), s * 0.03, s * 0.14);
            draw_circle(c.x, c.y + s * 0.18, s * 0.03, Color::new(0.35, 0.35, 0.38, 1.0));
        }
        _ => {}
    }
}
