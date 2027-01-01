//! Чтение по слогам (вопросы ракеты, см. quiz.rs). Ребёнок знает буквы
//! и читает слова целиком «на узнавание»; чтобы читать незнакомые слова,
//! учимся складывать слоги.
//!
//! Идут парой:
//! 1. «Выбери гласную букву» — одна гласная и три согласные (или наоборот:
//!    «Выбери согласную букву» — одна согласная и три гласные). Ответил
//!    верно про гласную — на экране все гласные буквы.
//! 2. Сразу за ним — слог с этой буквой: согласная бежит к гласной,
//!    «М → А = МА». Читает ребёнок вслух, засчитывает родитель кнопкой Ctrl+«1»
//!    (выбирать из вариантов было бы слишком легко — видно, какая буква к
//!    какой бежит, а учимся именно читать).
//!
//! Слоги простые, 40 штук: 8 согласных × 5 гласных, без Й, Ь, Ъ и без
//! слогов, которые пишутся не так, как слышатся. Гласные — красные,
//! согласные — синие (как в школьных прописях); в пузырях-ответах буквы
//! белые, чтобы цвет не подсказывал.

use macroquad::prelude::*;
use crate::ui_text::{draw_text_nice, measure_text_nice};

/// Гласные для слогов.
pub const VOWELS: [&str; 5] = ["А", "О", "У", "Ы", "И"];
/// Согласные для слогов.
pub const CONSONANTS: [&str; 8] = ["М", "П", "Т", "Н", "Л", "С", "Б", "Д"];
/// Все гласные буквы русского алфавита — показываем после верного ответа.
pub const ALL_VOWELS: [&str; 10] = ["А", "О", "У", "Ы", "Э", "Я", "Ё", "Ю", "Е", "И"];

/// Слог: согласная `c` (номер в `CONSONANTS`) и гласная `v` (в `VOWELS`).
#[cfg(test)]
pub fn syllable(c: usize, v: usize) -> String {
    format!("{}{}", CONSONANTS[c], VOWELS[v])
}

/// Ключ слога (для «не повторять»).
pub fn syll_key(c: usize, v: usize) -> String {
    format!("sy{c}_{v}")
}

/// Вопрос «Выбери гласную» (`vowel`) или «согласную»: верная буква
/// (номер) и три другие — из противоположной группы, все разные.
/// Вернуть номер верной и четыре буквы с пометкой «верно».
pub fn letter_options(vowel: bool) -> (usize, Vec<(&'static str, bool)>) {
    let (right_set, other): (&[&str], &[&str]) = if vowel { (&VOWELS, &CONSONANTS) } else { (&CONSONANTS, &VOWELS) };
    let right = rand::gen_range(0, right_set.len());
    let mut rest: Vec<usize> = (0..other.len()).collect();
    for i in (1..rest.len()).rev() {
        rest.swap(i, rand::gen_range(0, i + 1));
    }
    let mut v = vec![(right_set[right], true)];
    v.extend(rest.into_iter().take(3).map(|i| (other[i], false)));
    (right, v)
}

/// Слог после вопроса про букву: с этой гласной (`vowel`) или согласной;
/// вторая буква — из тех, что дают слог, которого ещё не было (если все
/// были — любая).
pub fn next_syllable(vowel: bool, letter: usize, seen: &[String]) -> (usize, usize) {
    let all: Vec<(usize, usize)> = if vowel { (0..CONSONANTS.len()).map(|c| (c, letter)).collect() } else { (0..VOWELS.len()).map(|v| (letter, v)).collect() };
    let fresh: Vec<(usize, usize)> = all.iter().copied().filter(|(c, v)| !seen.contains(&syll_key(*c, *v))).collect();
    let pool = if fresh.is_empty() { &all } else { &fresh };
    pool[rand::gen_range(0, pool.len())]
}

const RED: Color = Color::new(1.0, 0.42, 0.38, 1.0);
const BLUE: Color = Color::new(0.45, 0.68, 1.0, 1.0);

fn text_at(s: &str, c: Vec2, size: f32, col: Color) {
    let d = measure_text_nice(s, None, size as u16, 1.0);
    draw_text_nice(s, c.x - d.width / 2.0, c.y + d.height / 2.0 - d.offset_y * 0.1, size, col);
}

/// После верного ответа «Выбери гласную»: все гласные строкой, выбранная
/// крупнее.
pub fn draw_all_vowels(chosen: &str, field: Vec2, t: f32) {
    let y = field.y * 0.3;
    let label = "Все гласные буквы:";
    text_at(label, vec2(field.x / 2.0, y - field.y * 0.08), 40.0, Color::new(0.75, 0.8, 1.0, 1.0));
    let n = ALL_VOWELS.len() as f32;
    let step = field.x * 0.86 / n;
    for (i, l) in ALL_VOWELS.iter().enumerate() {
        // Появляются по одной.
        let a = ((t - i as f32 * 0.12) / 0.2).clamp(0.0, 1.0);
        if a <= 0.0 {
            continue;
        }
        let x = field.x * 0.07 + step * (i as f32 + 0.5);
        let big = *l == chosen;
        let size = if big { 88.0 } else { 66.0 };
        text_at(l, vec2(x, y), size * (0.6 + 0.4 * a), Color::new(RED.r, RED.g, RED.b, a));
    }
}

/// Слог: сверху «М → А», копия согласной бежит к гласной; добежала —
/// «=» и слог крупно. `t` — сколько прошло с начала вопроса.
pub fn draw_syllable(c: usize, v: usize, solved: bool, field: Vec2, t: f32) {
    let (cl, vl) = (CONSONANTS[c], VOWELS[v]);
    let y = field.y * 0.2;
    let (xc, xv) = (field.x * 0.32, field.x * 0.68);
    let size = 110.0;
    // Верхняя строка: согласная, стрелка, гласная.
    let show = (t / 0.4).clamp(0.0, 1.0);
    let fade = |col: Color, a: f32| Color::new(col.r, col.g, col.b, a);
    text_at(cl, vec2(xc, y), size, fade(BLUE, show));
    text_at(vl, vec2(xv, y), size, fade(RED, show));
    let arrow_a = show * 0.9;
    let (ax0, ax1) = (field.x * 0.42, field.x * 0.58);
    draw_line(ax0, y, ax1, y, 6.0, fade(WHITE, arrow_a));
    draw_triangle(vec2(ax1 + 14.0, y), vec2(ax1 - 6.0, y - 14.0), vec2(ax1 - 6.0, y + 14.0), fade(WHITE, arrow_a));
    // Бег: с 0.8 до 2.0 с копия согласной бежит к гласной (прыжками).
    let run = ((t - 0.8) / 1.2).clamp(0.0, 1.0);
    if run > 0.0 && run < 1.0 {
        let e = run * run * (3.0 - 2.0 * run);
        let x = xc + (xv - xc - field.x * 0.08) * e;
        let hop = (run * std::f32::consts::PI * 3.0).sin().abs() * 30.0;
        text_at(cl, vec2(x, y + field.y * 0.1 - hop), size * 0.9, BLUE);
    }
    // Добежала: «=» и слог.
    if t >= 2.0 {
        let pop = 1.0 + 0.25 * (1.0 - ((t - 2.0) / 0.3).min(1.0));
        text_at("=", vec2(field.x / 2.0, field.y * 0.36), 90.0, WHITE);
        let s = size * 1.5 * pop;
        let dc = measure_text_nice(cl, None, s as u16, 1.0).width;
        let dv = measure_text_nice(vl, None, s as u16, 1.0).width;
        let x0 = field.x / 2.0 - (dc + dv) / 2.0;
        let yy = field.y * 0.55;
        let (cc, vc) = if solved { (GREEN, GREEN) } else { (BLUE, RED) };
        draw_text_nice(cl, x0, yy, s, cc);
        draw_text_nice(vl, x0 + dc, yy, s, vc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Слогов ровно 40, все разные; буквы в группах не повторяются и не
    /// пересекаются.
    #[test]
    fn forty_simple_syllables() {
        let mut all: Vec<String> = Vec::new();
        for c in 0..CONSONANTS.len() {
            for v in 0..VOWELS.len() {
                all.push(syllable(c, v));
            }
        }
        assert_eq!(all.len(), 40);
        let mut u = all.clone();
        u.sort();
        u.dedup();
        assert_eq!(u.len(), 40);
        assert!(CONSONANTS.iter().all(|c| !VOWELS.contains(c) && !ALL_VOWELS.contains(c)));
        assert!(VOWELS.iter().all(|v| ALL_VOWELS.contains(v)));
        for bad in ["Й", "Ь", "Ъ"] {
            assert!(!CONSONANTS.contains(&bad));
        }
    }

    /// В вопросе про букву: одна верная, остальные — из другой группы, все
    /// разные. Слог после него — с этой буквой и сначала новый.
    #[test]
    fn letter_question_and_follow_up() {
        for _ in 0..2000 {
            let vowel = rand::gen_range(0, 2) == 0;
            let (right, opts) = letter_options(vowel);
            assert_eq!(opts.len(), 4);
            assert_eq!(opts.iter().filter(|o| o.1).count(), 1);
            for (l, ok) in &opts {
                assert_eq!(*ok, if vowel { VOWELS.contains(l) } else { CONSONANTS.contains(l) });
            }
            let mut u: Vec<&str> = opts.iter().map(|o| o.0).collect();
            u.sort();
            u.dedup();
            assert_eq!(u.len(), 4);
            let (c, v) = next_syllable(vowel, right, &[]);
            assert_eq!(if vowel { v } else { c }, right);
        }
        // Почти всё было — выпадает то, чего не было.
        let seen: Vec<String> = (0..CONSONANTS.len()).filter(|c| *c != 3).map(|c| syll_key(c, 0)).collect();
        assert_eq!(next_syllable(true, 0, &seen), (3, 0));
    }
}
