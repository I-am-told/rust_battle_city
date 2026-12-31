//! Звук. Все звуки синтезируются при запуске (8-битный стиль:
//! квадратная и треугольная волна, шум) — внешних файлов нет,
//! мелодии свои.
//!
//! Игра не играет звуки сама: она складывает события `Sfx` в список
//! (`Game::sfx`), а `main` раз в кадр отдаёт их сюда. Так логика игры
//! не зависит от звука.

use std::collections::HashMap;
use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};

/// Звуковые события игры.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sfx {
    /// Выстрел игрока.
    Shot,
    /// Пуля игрока попала в кирпич.
    HitBrick,
    /// Пуля игрока попала в сталь или край поля.
    HitSteel,
    /// Попадание в бронированный танк (не убит).
    HitArmor,
    /// Уничтожен враг.
    EnemyBoom,
    /// Уничтожен игрок.
    PlayerBoom,
    /// Уничтожен штаб.
    BaseBoom,
    /// Появился бонус.
    BonusAppear,
    /// Подобран бонус.
    BonusPickup,
    /// Подобрана жизнь.
    LifeUp,
    /// Пауза.
    Pause,
    /// Начало уровня.
    LevelStart,
    /// Конец игры.
    GameOver,
    /// Телепорт-защитник (ранг 6).
    Teleport,
    /// Обезьянка пукает (бонус «мама»).
    Fart,
    /// Русалка брызгает водой.
    Splash,
    /// Фея колдует.
    Magic,
    /// Щенок лает.
    Bark,
    /// Ребёнок взял ракету: гул взлёта.
    RocketLaunch,
    /// Сирены профессий: скорая («уи-уу»), пожарная (протяжный вой),
    /// полиция (быстрые «уи-уи-уи»).
    SirenAmbulance,
    SirenFire,
    SirenPolice,
    /// Пожарный потушил дом: «пшшш» пара и выдох.
    Extinguish,
    /// Полицейский поймал воришку: свисток и щелчок наручников.
    Caught,
    /// Машина бибикает (утёнок не по зебре).
    Honk,
    /// Утка крякает (утёнок пришёл к маме).
    Quack,
    /// Кот проснулся: «мя-а-у».
    Meow,
    /// Ремень пристегнулся: «клац».
    Buckle,
    /// Ёжик пыхтит: «фр-фр-фр».
    Snuffle,
    /// Пчёлка жужжит: «ж-ж-ж».
    Buzz,
    /// Рыбка: пузырьки «буль-буль».
    Bubble,
    /// Мышка пищит: «пи-пи».
    Squeak,
    /// Утёнок: «пип-пип».
    Peep,
}

const RATE: u32 = 22_050;

// ---------- синтез ----------

#[derive(Clone, Copy)]
enum Wave {
    /// Квадратная с заданной скважностью (0.125, 0.25, 0.5).
    Square(f32),
    Triangle,
    /// Шум: новое случайное значение `rate` раз в секунду
    /// (чем ниже — тем «глуше»).
    Noise,
}

/// Один звук: частота плавно меняется от `f0` до `f1`,
/// громкость — от 1 до 0 по кривой `decay` (1 — линейно, больше — резче).
struct Tone {
    wave: Wave,
    f0: f32,
    f1: f32,
    dur: f32,
    vol: f32,
    decay: f32,
}

fn render(tones: &[Tone], out: &mut Vec<f32>) {
    // Простой генератор шума (xorshift), одинаковый при каждом запуске.
    let mut seed: u32 = 0x1234_5678;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    };
    for t in tones {
        let n = (t.dur * RATE as f32) as usize;
        let mut phase = 0.0f32;
        let mut noise_val = 0.0f32;
        let mut noise_acc = 1.0f32;
        for i in 0..n {
            let k = i as f32 / n as f32;
            let f = t.f0 + (t.f1 - t.f0) * k;
            phase = (phase + f / RATE as f32).fract();
            let v = match t.wave {
                Wave::Square(duty) => if phase < duty { 1.0 } else { -1.0 },
                Wave::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
                Wave::Noise => {
                    noise_acc += f / RATE as f32;
                    if noise_acc >= 1.0 {
                        noise_acc -= 1.0;
                        noise_val = rnd();
                    }
                    noise_val
                }
            };
            // Короткая атака (2 мс), чтобы не щёлкало.
            let attack = (i as f32 / (RATE as f32 * 0.002)).min(1.0);
            let env = (1.0 - k).powf(t.decay) * attack;
            out.push(v * env * t.vol);
        }
    }
}

/// Мелодия: ноты (частота, длительность) квадратной волной.
fn melody(notes: &[(f32, f32)], duty: f32, vol: f32) -> Vec<Tone> {
    notes
        .iter()
        .map(|&(f, d)| Tone { wave: Wave::Square(duty), f0: f, f1: f, dur: d, vol, decay: 0.6 })
        .collect()
}

/// Две дорожки (мелодия + бас) — смешать.
fn mix(a: Vec<f32>, b: Vec<f32>) -> Vec<f32> {
    let n = a.len().max(b.len());
    (0..n)
        .map(|i| a.get(i).copied().unwrap_or(0.0) + b.get(i).copied().unwrap_or(0.0))
        .collect()
}

fn tones(t: &[Tone]) -> Vec<f32> {
    let mut v = Vec::new();
    render(t, &mut v);
    v
}

// Ноты (Гц).
const C4: f32 = 261.6;
const E4: f32 = 329.6;
const G4: f32 = 392.0;
const A4: f32 = 440.0;
const C5: f32 = 523.3;
const D5: f32 = 587.3;
const E5: f32 = 659.3;
const G5: f32 = 784.0;
const A5: f32 = 880.0;
const C6: f32 = 1046.5;
const E6: f32 = 1318.5;
const G6: f32 = 1568.0;
const C7: f32 = 2093.0;

/// Сэмплы для каждого звука.
fn samples(s: Sfx) -> Vec<f32> {
    use Wave::*;
    let t = |wave, f0, f1, dur, vol, decay| Tone { wave, f0, f1, dur, vol, decay };
    match s {
        // «Пиу»: быстрый спад частоты.
        Sfx::Shot => tones(&[t(Square(0.25), 950.0, 260.0, 0.09, 0.35, 1.0)]),
        // Глухой «тук» шумом.
        Sfx::HitBrick => tones(&[t(Noise, 2500.0, 900.0, 0.09, 0.5, 1.5)]),
        // Звонкое «дзинь».
        Sfx::HitSteel => tones(&[
            t(Square(0.5), 1900.0, 1700.0, 0.03, 0.25, 0.5),
            t(Square(0.5), 2400.0, 2200.0, 0.06, 0.2, 1.5),
        ]),
        Sfx::HitArmor => mix(
            tones(&[t(Square(0.125), 700.0, 500.0, 0.08, 0.3, 1.0)]),
            tones(&[t(Noise, 4000.0, 2000.0, 0.06, 0.25, 1.0)]),
        ),
        // Взрыв: шум, который «опускается» и затихает.
        Sfx::EnemyBoom => tones(&[t(Noise, 3500.0, 250.0, 0.45, 0.6, 1.4)]),
        Sfx::PlayerBoom => mix(
            tones(&[t(Noise, 2500.0, 150.0, 0.7, 0.55, 1.2)]),
            tones(&[t(Triangle, 140.0, 40.0, 0.5, 0.4, 1.0)]),
        ),
        Sfx::BaseBoom => mix(
            tones(&[t(Noise, 1800.0, 80.0, 1.3, 0.55, 1.1)]),
            tones(&[t(Triangle, 90.0, 30.0, 1.0, 0.4, 0.8)]),
        ),
        Sfx::BonusAppear => tones(&[
            t(Triangle, A5, A5, 0.05, 0.4, 0.3),
            t(Triangle, E6, E6, 0.07, 0.4, 0.8),
        ]),
        Sfx::BonusPickup => tones(&melody(&[(C6, 0.05), (E6, 0.05), (G6, 0.05), (C7, 0.1)], 0.5, 0.25)),
        Sfx::LifeUp => tones(&melody(
            &[(G5, 0.06), (C6, 0.06), (E6, 0.06), (G6, 0.06), (E6, 0.06), (G6, 0.06), (C7, 0.16)],
            0.25,
            0.25,
        )),
        Sfx::Pause => tones(&melody(&[(C6, 0.07), (G5, 0.07), (C6, 0.07), (G5, 0.12)], 0.5, 0.22)),
        // Своя короткая фанфара + бас.
        Sfx::LevelStart => mix(
            tones(&melody(
                &[(C5, 0.12), (E5, 0.12), (G5, 0.12), (C6, 0.24), (A5, 0.12), (C6, 0.36)],
                0.25,
                0.22,
            )),
            tones(&[
                t(Triangle, C4, C4, 0.36, 0.35, 0.3),
                t(Triangle, G4, G4, 0.36, 0.35, 0.3),
                t(Triangle, C4, C4, 0.36, 0.35, 0.6),
            ]),
        ),
        // Телепорт: быстрый «вжух» вверх и звон.
        Sfx::Teleport => tones(&[
            t(Triangle, 300.0, 1800.0, 0.12, 0.45, 0.2),
            t(Square(0.25), 2093.0, 2093.0, 0.08, 0.15, 1.0),
        ]),
        // Пук: низкое «пррр» с дрожанием высоты — шум + квадрат.
        Sfx::Fart => mix(
            {
                let mut v = Vec::new();
                let n = (0.38 * RATE as f32) as usize;
                let mut ph = 0.0f32;
                for i in 0..n {
                    let k = i as f32 / n as f32;
                    // Частота «булькает» вокруг 90 Гц и уходит вниз.
                    let f = 95.0 - 30.0 * k + 18.0 * (i as f32 / RATE as f32 * 38.0).sin();
                    ph = (ph + f / RATE as f32).fract();
                    let sq = if ph < 0.35 { 1.0 } else { -1.0 };
                    let env = (1.0 - k).powf(0.7) * (i as f32 / (RATE as f32 * 0.01)).min(1.0);
                    v.push(sq * env * 0.45);
                }
                v
            },
            tones(&[t(Noise, 400.0, 150.0, 0.38, 0.25, 0.8)]),
        ),
        // Брызги: «плюх» вниз шумом, «бульк» и пара пузырьков.
        Sfx::Splash => mix(
            tones(&[t(Noise, 6000.0, 900.0, 0.3, 0.35, 1.3)]),
            tones(&[
                t(Triangle, 700.0, 180.0, 0.09, 0.45, 0.8),
                t(Triangle, 900.0, 1500.0, 0.04, 0.2, 0.5),
                t(Triangle, 1100.0, 1800.0, 0.04, 0.15, 0.5),
            ]),
        ),
        // Волшебство: быстрое звонкое арпеджио вверх и «дзынь».
        Sfx::Magic => mix(
            tones(&melody(&[(C6, 0.04), (E6, 0.04), (G6, 0.04), (C7, 0.04), (E6, 0.04), (G6, 0.04), (C7, 0.12)], 0.125, 0.14)),
            tones(&[t(Triangle, 2637.0, 2637.0, 0.4, 0.15, 1.5)]),
        ),
        // Гав: короткий рык вверх, потом вниз — квадрат + шум.
        Sfx::Bark => mix(
            tones(&[
                t(Square(0.4), 330.0, 560.0, 0.035, 0.4, 0.0),
                t(Square(0.4), 560.0, 240.0, 0.13, 0.4, 1.2),
            ]),
            tones(&[t(Noise, 1800.0, 700.0, 0.16, 0.22, 1.0)]),
        ),
        // Взлёт: нарастающий рёв (шум всё выше) и гул двигателя вверх.
        Sfx::RocketLaunch => mix(
            tones(&[t(Noise, 300.0, 3000.0, 1.8, 0.4, 0.4)]),
            tones(&[t(Triangle, 70.0, 260.0, 1.8, 0.35, 0.5)]),
        ),
        // Скорая: два тона по очереди.
        Sfx::SirenAmbulance => {
            let mut v = Vec::new();
            for _ in 0..4 {
                v.push(t(Square(0.5), 960.0, 960.0, 0.25, 0.14, 0.0));
                v.push(t(Square(0.5), 770.0, 770.0, 0.25, 0.14, 0.0));
            }
            tones(&v)
        }
        // Пожарная: протяжный вой вверх-вниз.
        Sfx::SirenFire => tones(&[
            t(Triangle, 450.0, 1100.0, 0.7, 0.4, 0.0),
            t(Triangle, 1100.0, 450.0, 0.7, 0.4, 0.0),
            t(Triangle, 450.0, 1100.0, 0.6, 0.4, 1.0),
        ]),
        // Полиция: быстрые взвизги.
        Sfx::SirenPolice => {
            let v: Vec<Tone> = (0..9).map(|i| t(Triangle, 650.0, 1400.0, 0.17, 0.4, if i == 8 { 1.0 } else { 0.0 })).collect();
            tones(&v)
        }
        // Пар над потушенным домом: долгое «пшшш» сверху вниз и мягкий выдох.
        Sfx::Extinguish => mix(
            tones(&[t(Noise, 9000.0, 2500.0, 0.8, 0.28, 1.3)]),
            tones(&[t(Triangle, 520.0, 200.0, 0.3, 0.15, 1.0)]),
        ),
        // Свисток-трель и два щелчка наручников.
        Sfx::Caught => {
            let mut v: Vec<Tone> = (0..10).map(|i| t(Triangle, if i % 2 == 0 { 2700.0 } else { 3150.0 }, if i % 2 == 0 { 2750.0 } else { 3100.0 }, 0.035, 0.32, 0.0)).collect();
            v.push(t(Triangle, 2900.0, 2600.0, 0.18, 0.3, 1.0));
            v.push(t(Noise, 100.0, 100.0, 0.08, 0.0, 1.0));
            v.push(t(Noise, 7000.0, 4000.0, 0.03, 0.45, 2.0));
            v.push(t(Noise, 100.0, 100.0, 0.05, 0.0, 1.0));
            v.push(t(Noise, 7000.0, 4000.0, 0.035, 0.45, 2.0));
            tones(&v)
        }
        // Би-би: два коротких аккорда клаксона.
        Sfx::Honk => {
            let beep = |gap: bool| {
                if gap {
                    vec![t(Square(0.5), 100.0, 100.0, 0.07, 0.0, 1.0)]
                } else {
                    vec![t(Square(0.5), 415.0, 415.0, 0.14, 0.16, 0.2)]
                }
            };
            let mut a = beep(false);
            a.extend(beep(true));
            a.extend(beep(false));
            let b: Vec<Tone> = vec![
                t(Square(0.5), 523.0, 523.0, 0.14, 0.12, 0.2),
                t(Square(0.5), 100.0, 100.0, 0.07, 0.0, 1.0),
                t(Square(0.5), 523.0, 523.0, 0.14, 0.12, 0.2),
            ];
            mix(tones(&a), tones(&b))
        }
        // Кря-кря: гнусавый спуск два раза.
        Sfx::Quack => mix(
            tones(&[
                t(Square(0.3), 720.0, 460.0, 0.13, 0.25, 0.8),
                t(Square(0.3), 100.0, 100.0, 0.06, 0.0, 1.0),
                t(Square(0.3), 760.0, 480.0, 0.15, 0.25, 0.8),
            ]),
            tones(&[t(Noise, 2500.0, 1200.0, 0.34, 0.08, 0.6)]),
        ),
        // Пряжка ремня: два металлических щелчка.
        Sfx::Buckle => tones(&[
            t(Square(0.5), 2400.0, 1800.0, 0.025, 0.35, 1.5),
            t(Noise, 100.0, 100.0, 0.05, 0.0, 1.0),
            t(Noise, 6000.0, 3000.0, 0.04, 0.4, 2.0),
        ]),
        // «Мя-а-у»: вверх, потом вниз, с лёгкой гнусавостью.
        Sfx::Meow => mix(
            tones(&[
                t(Triangle, 520.0, 900.0, 0.18, 0.35, 0.0),
                t(Triangle, 900.0, 430.0, 0.42, 0.35, 1.0),
            ]),
            tones(&[
                t(Square(0.25), 520.0, 900.0, 0.18, 0.08, 0.0),
                t(Square(0.25), 900.0, 430.0, 0.42, 0.08, 1.0),
            ]),
        ),
        // Ёжик: три коротких пыхтения — глухой шум и низкое «ворчание».
        Sfx::Snuffle => {
            let mut a = Vec::new();
            let mut b = Vec::new();
            for k in 0..3 {
                let f = 1100.0 - k as f32 * 120.0;
                a.push(t(Noise, f, f * 0.5, 0.09, 0.4, 1.2));
                a.push(t(Noise, 100.0, 100.0, 0.06, 0.0, 1.0));
                b.push(t(Square(0.25), 95.0, 80.0, 0.09, 0.12, 1.0));
                b.push(t(Square(0.25), 100.0, 100.0, 0.06, 0.0, 1.0));
            }
            mix(tones(&a), tones(&b))
        }
        // Пчёлка: низкое жужжание, чуть «плавает» по высоте.
        Sfx::Buzz => mix(
            tones(&[
                t(Square(0.5), 175.0, 205.0, 0.16, 0.16, 0.0),
                t(Square(0.5), 205.0, 180.0, 0.16, 0.16, 0.0),
                t(Square(0.5), 180.0, 195.0, 0.14, 0.16, 1.0),
            ]),
            tones(&[t(Triangle, 360.0, 390.0, 0.46, 0.08, 1.0)]),
        ),
        // Рыбка: три пузырька, каждый выше.
        Sfx::Bubble => tones(&[
            t(Triangle, 450.0, 1100.0, 0.06, 0.32, 1.2),
            t(Triangle, 100.0, 100.0, 0.07, 0.0, 1.0),
            t(Triangle, 550.0, 1300.0, 0.055, 0.3, 1.2),
            t(Triangle, 100.0, 100.0, 0.06, 0.0, 1.0),
            t(Triangle, 650.0, 1500.0, 0.05, 0.28, 1.2),
        ]),
        // Мышка: тоненькое «пи-пи».
        Sfx::Squeak => tones(&[
            t(Triangle, 2300.0, 2900.0, 0.08, 0.28, 0.6),
            t(Triangle, 100.0, 100.0, 0.05, 0.0, 1.0),
            t(Triangle, 2450.0, 3050.0, 0.07, 0.26, 0.8),
        ]),
        // Утёнок: «пип-пип».
        Sfx::Peep => tones(&[
            t(Triangle, 1500.0, 1900.0, 0.09, 0.3, 0.5),
            t(Triangle, 100.0, 100.0, 0.06, 0.0, 1.0),
            t(Triangle, 1600.0, 2000.0, 0.09, 0.3, 0.8),
        ]),
        // Грустный спуск.
        Sfx::GameOver => mix(
            tones(&melody(&[(G5, 0.22), (E5, 0.22), (D5, 0.22), (C5, 0.6)], 0.5, 0.22)),
            tones(&[t(Triangle, A4, A4, 0.44, 0.3, 0.3), t(Triangle, E4, C4, 0.82, 0.3, 0.8)]),
        ),
    }
}

/// Гул мотора (зацикленный): низкий «квадрат» с лёгким дрожанием.
/// Длина — ровно целое число периодов, чтобы на стыке не щёлкало.
fn engine_samples() -> Vec<f32> {
    let f = 55.0;
    let periods = 22.0;
    let n = (periods / f * RATE as f32) as usize;
    (0..n)
        .map(|i| {
            let tt = i as f32 / RATE as f32;
            let ph = (tt * f).fract();
            let sq = if ph < 0.3 { 1.0 } else { -1.0 };
            let wobble = (tt * f * 2.0).fract();
            let tri = 4.0 * (wobble - 0.5).abs() - 1.0;
            (sq * 0.6 + tri * 0.4) * 0.25
        })
        .collect()
}

/// Сирена в дороге (зацикленная): 0 — скорая, 1 — пожарная, 2 — полиция.
/// Частоты подобраны так, чтобы за круг укладывалось целое число
/// периодов — на стыке не щёлкает.
pub const SIREN_LOOPS: usize = 3;

fn siren_loop_samples(kind: usize) -> Vec<f32> {
    let rate = RATE as f32;
    // Частота в момент t (секунды) и длина круга.
    let (len, f): (f32, Box<dyn Fn(f32) -> f32>) = match kind {
        // Скорая: «уи-уу» — 960 и 770 Гц по полсекунды.
        0 => (1.0, Box::new(|t: f32| if t < 0.5 { 960.0 } else { 770.0 })),
        // Пожарная: плавный вой 450↔1100 Гц за 2 секунды.
        1 => (2.0, Box::new(|t: f32| 450.0 + 650.0 * (0.5 - 0.5 * (t / 2.0 * std::f32::consts::TAU).cos()))),
        // Полиция: быстрые «уи» 650→1400 Гц по 0.24 с.
        _ => (0.96, Box::new(|t: f32| 650.0 + 750.0 * ((t % 0.24) / 0.24))),
    };
    let n = (len * rate) as usize;
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            phase = (phase + f(i as f32 / rate) / rate).fract();
            let tri = 4.0 * (phase - 0.5).abs() - 1.0;
            tri * 0.3
        })
        .collect()
}

/// WAV (PCM 16 бит, моно) из сэмплов -1..1.
pub fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data_len as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // моно
    b.extend_from_slice(&RATE.to_le_bytes());
    b.extend_from_slice(&(RATE * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        b.extend_from_slice(&v.to_le_bytes());
    }
    b
}

pub const ALL_SFX: [Sfx; 33] = [
    Sfx::Shot, Sfx::HitBrick, Sfx::HitSteel, Sfx::HitArmor, Sfx::EnemyBoom,
    Sfx::PlayerBoom, Sfx::BaseBoom, Sfx::BonusAppear, Sfx::BonusPickup,
    Sfx::LifeUp, Sfx::Pause, Sfx::LevelStart, Sfx::GameOver, Sfx::Teleport,
    Sfx::Fart, Sfx::Splash, Sfx::Magic, Sfx::Bark,
    Sfx::RocketLaunch, Sfx::SirenAmbulance, Sfx::SirenFire, Sfx::SirenPolice,
    Sfx::Extinguish, Sfx::Caught, Sfx::Honk, Sfx::Quack, Sfx::Meow, Sfx::Buckle,
    Sfx::Snuffle, Sfx::Buzz, Sfx::Bubble, Sfx::Squeak, Sfx::Peep,
];

// ---------- воспроизведение ----------

pub struct Audio {
    sounds: HashMap<Sfx, Sound>,
    engine: Option<Sound>,
    engine_on: bool,
    /// Сирены в дороге (зацикленные) и какая сейчас играет.
    sirens: Vec<Sound>,
    siren_on: Option<usize>,
    volume: f32,
}

impl Audio {
    /// `volume` 0..1 (0 — звук выключен, ничего не загружается),
    /// `engine` — играть ли гул мотора.
    pub async fn load(volume: f32, engine: bool) -> Self {
        let volume = volume.clamp(0.0, 1.0);
        let mut sounds = HashMap::new();
        let mut engine_sound = None;
        let mut sirens = Vec::new();
        if volume > 0.0 {
            for s in ALL_SFX {
                match load_sound_from_bytes(&wav_bytes(&samples(s))).await {
                    Ok(snd) => {
                        sounds.insert(s, snd);
                    }
                    Err(e) => eprintln!("Звук {s:?} не загрузился: {e}"),
                }
            }
            if engine {
                engine_sound = load_sound_from_bytes(&wav_bytes(&engine_samples())).await.ok();
            }
            for k in 0..SIREN_LOOPS {
                if let Ok(snd) = load_sound_from_bytes(&wav_bytes(&siren_loop_samples(k))).await {
                    sirens.push(snd);
                }
            }
        }
        Self { sounds, engine: engine_sound, engine_on: false, sirens, siren_on: None, volume }
    }

    pub fn play(&self, s: Sfx) {
        if let Some(snd) = self.sounds.get(&s) {
            play_sound(snd, PlaySoundParams { looped: false, volume: self.volume });
        }
    }

    /// Сирена в дороге: `Some(k)` — играть сирену `k` по кругу, None — тихо.
    pub fn set_siren(&mut self, kind: Option<usize>) {
        if kind == self.siren_on {
            return;
        }
        if let Some(old) = self.siren_on.and_then(|k| self.sirens.get(k)) {
            stop_sound(old);
        }
        self.siren_on = kind;
        if let Some(snd) = kind.and_then(|k| self.sirens.get(k)) {
            play_sound(snd, PlaySoundParams { looped: true, volume: self.volume * 0.35 });
        }
    }

    /// Включить/выключить гул мотора (едет ли кто-то из игроков).
    pub fn set_engine(&mut self, on: bool) {
        let Some(snd) = &self.engine else { return };
        if on == self.engine_on {
            return;
        }
        self.engine_on = on;
        if on {
            play_sound(snd, PlaySoundParams { looped: true, volume: self.volume * 0.5 });
            set_sound_volume(snd, self.volume * 0.5);
        } else {
            stop_sound(snd);
        }
    }
}
