//! Рисование вопросов и пузырей-ответов (вынесено из quiz.rs без
//! изменений): пример по математике, предметы для счёта, заголовки,
//! подписи, сами вопросы, ответы в пузырях.

use super::*;

/// Текст по центру `c`, ужатый до ширины `max_w` (шрифт не больше `fs`).
pub(super) fn text_fit(text: &str, c: Vec2, max_w: f32, fs: f32, col: Color) {
    let w = measure_text(text, None, fs as u16, 1.0).width.max(1.0);
    let fs = (fs * max_w / w).min(fs);
    let d = measure_text(text, None, fs as u16, 1.0);
    draw_text(text, c.x - d.width / 2.0, c.y + d.height / 2.0, fs, col);
}

/// Где стоят `n` штук по 5 в ряд под точкой `top` (центр первого ряда).
pub(super) fn grid(n: u32, top: Vec2, step: f32) -> Vec<Vec2> {
    (0..n)
        .map(|k| {
            let (row, colm) = ((k / 5) as f32, (k % 5) as f32);
            let in_row = (n - (k / 5) * 5).min(5) as f32;
            vec2(top.x + (colm - (in_row - 1.0) / 2.0) * step, top.y + row * step)
        })
        .collect()
}

/// Пример: где стоят числа и предметы.
pub(super) struct MathLayout {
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

pub(super) const MATH_FS: f32 = 110.0;

pub(super) fn math_layout(a: u32, b: u32, answer: &str, field: Vec2, ts: f32) -> MathLayout {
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
pub(super) const BUBBLE_STEP: f32 = 1.0;

pub(super) const BUBBLE_ITEM: f32 = 0.95;

/// Где стоят предметы в пузыре-ответе с числом `n` (центр пузыря `c`).
pub(super) fn bubble_items(n: u32, c: Vec2, ts: f32) -> Vec<Vec2> {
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
pub(super) fn draw_counters(obj: Counter, at: &[Vec2], s: f32, alpha: f32) {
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
                Some(r) if super::super::story::for_case(case).is_none() => title(&format!("{r} Что болит?"), field, ts),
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
        Question::Ambulance112 => {
            // Слева скорая; справа «?» (после ответа — 112).
            title("Какой номер у скорой?", field, ts);
            doctor::draw_ambulance(vec2(field.x / 2.0 - ts * 3.5, ts * 5.4), ts * 6.5, 0.0, t);
            let right = vec2(field.x / 2.0 + ts * 4.5, ts * 4.8);
            if solved {
                text_fit("112", right, ts * 10.0, 72.0, GREEN);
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
pub(super) fn wrap(text: &str, max: usize) -> Vec<String> {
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
pub(super) fn title(q: &str, field: Vec2, ts: f32) {
    text_fit(q, vec2(field.x / 2.0, ts * 1.0), field.x * 0.92, 48.0, WHITE);
}

/// Подсказка для взрослого сверху (пока не ответили) и перевод снизу
/// (после ответа): «YELLOW — жёлтый».
pub(super) fn caption(top: Option<&str>, it: Item, solved: bool, field: Vec2, ts: f32) {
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
pub(super) fn join_phase(t: f32) -> f32 {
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
