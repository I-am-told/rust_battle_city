//! Текст без «чёрных квадратиков».
//!
//! macroquad растеризует каждый символ отдельно для каждого размера шрифта
//! и складывает в общий атлас. Когда атлас переполняется, он пересоздаётся
//! (старая текстура удаляется), и на части видеодрайверов уже нарисованные
//! надписи превращаются в чёрные квадраты. Так было с панелью после паузы:
//! надпись PAUSE впервые запрашивала новый размер шрифта.
//!
//! Поэтому весь текст рисуется только в нескольких фиксированных размерах
//! растра (BASE_SIZES) с масштабированием, а все символы этих размеров
//! кладутся в атлас один раз при запуске (`warm_up`). После этого атлас
//! больше не растёт.
//!
//! Функции повторяют сигнатуры macroquad: достаточно
//! `use crate::ui_text::{draw_text, measure_text};` — явный импорт
//! перекрывает одноимённые функции из `macroquad::prelude::*`.

use std::cell::RefCell;
use macroquad::prelude::{Color, Font};
use macroquad::text::{self, get_default_font, load_ttf_font_from_bytes, TextDimensions, TextParams};

/// Шрифт с русскими буквами — для заданий в ракете (Nunito ExtraBold,
/// лицензия SIL OFL 1.1, см. assets/fonts/OFL.txt). Вшит в игру.
const NICE_TTF: &[u8] = include_bytes!("../assets/fonts/Nunito-ExtraBold.ttf");
/// Его размеры растра (крупный текст заданий — до 128 без размытия).
const NICE_SIZES: [u16; 3] = [32, 64, 128];

thread_local! {
    static NICE: RefCell<Option<Font>> = const { RefCell::new(None) };
}

fn nice_base(size: f32) -> u16 {
    NICE_SIZES.iter().copied().find(|b| *b as f32 >= size).unwrap_or(NICE_SIZES[NICE_SIZES.len() - 1])
}

fn nice_font() -> Option<Font> {
    NICE.with(|f| f.borrow().clone())
}

/// Текст шрифтом с кириллицей (задания в ракете). Сигнатура как у
/// `draw_text`; если шрифт не загрузился — обычным шрифтом.
pub fn draw_text_nice(t: impl AsRef<str>, x: f32, y: f32, font_size: f32, color: Color) -> TextDimensions {
    let Some(font) = nice_font() else { return draw_text(t, x, y, font_size, color) };
    let base = nice_base(font_size);
    text::draw_text_ex(
        t,
        x,
        y,
        TextParams { font: Some(&font), font_size: base, font_scale: font_size / base as f32, color, ..Default::default() },
    )
}

/// Размер текста шрифтом с кириллицей (параметр `font` не используется —
/// сигнатура как у `measure_text`).
pub fn measure_text_nice(t: impl AsRef<str>, _font: Option<&Font>, font_size: u16, font_scale: f32) -> TextDimensions {
    let Some(font) = nice_font() else { return measure_text(t, None, font_size, font_scale) };
    let size = font_size as f32 * font_scale;
    let base = nice_base(size);
    text::measure_text(t, Some(&font), base, size / base as f32)
}

/// Размеры растра. Нужный размер берётся ближайшим сверху и уменьшается
/// (крупнее 64 — увеличивается из 64).
const BASE_SIZES: [u16; 3] = [16, 32, 64];

fn base_for(size: f32) -> u16 {
    BASE_SIZES
        .iter()
        .copied()
        .find(|b| *b as f32 >= size)
        .unwrap_or(BASE_SIZES[BASE_SIZES.len() - 1])
}

/// Положить в атлас все печатные ASCII-символы всех базовых размеров.
/// Вызывать один раз при запуске, до первой отрисовки.
pub fn warm_up() {
    let chars: Vec<char> = (32u8..=126).map(|c| c as char).collect();
    // Шрифт с кириллицей: латиница, русские буквы, ё и пара знаков.
    if let Ok(font) = load_ttf_font_from_bytes(NICE_TTF) {
        let mut nice: Vec<char> = chars.clone();
        nice.extend(('А'..='я').chain(['Ё', 'ё', '—', '«', '»']));
        for size in NICE_SIZES {
            font.populate_font_cache(&nice, size);
        }
        NICE.with(|f| *f.borrow_mut() = Some(font));
    } else {
        eprintln!("Не удалось загрузить шрифт с русскими буквами");
    }
    let font = get_default_font();
    for size in BASE_SIZES {
        font.populate_font_cache(&chars, size);
    }
}

pub fn draw_text(t: impl AsRef<str>, x: f32, y: f32, font_size: f32, color: Color) -> TextDimensions {
    let base = base_for(font_size);
    text::draw_text_ex(
        t,
        x,
        y,
        TextParams {
            font_size: base,
            font_scale: font_size / base as f32,
            color,
            ..Default::default()
        },
    )
}

pub fn measure_text(t: impl AsRef<str>, font: Option<&Font>, font_size: u16, font_scale: f32) -> TextDimensions {
    let size = font_size as f32 * font_scale;
    let base = base_for(size);
    text::measure_text(t, font, base, size / base as f32)
}
