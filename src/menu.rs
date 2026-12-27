use std::path::{Path, PathBuf};
use macroquad::prelude::*;
use crate::ui_text::{draw_text, measure_text};
use crate::config::{BuilderChoice, Difficulty, HelperChoice, PlaySettings, RunnerChoice};
use crate::entities::runners::{draw_cat, draw_mouse};
use crate::entities::builders::{draw_builder, BuilderKind, Pose};
use crate::entities::monkey::{HelperKind, Monkey};
use crate::controls::{ControlsResult, ControlsScreen};
use crate::input::{any_pressed, KeyBindings, SystemBindings};

/// Что выбрали в меню.
pub enum MenuAction {
    /// Начать игру на N игроков.
    Start(usize),
}

/// Пункты меню (в порядке отображения).
const ITEMS: [&str; 10] = ["1 PLAYER", "2 PLAYERS", "MODE", "STAGE", "HELPER", "BUILDERS", "MOUSE", "CHILD", "HINT", "CONTROLS"];
const ITEM_MODE: usize = 2;
const ITEM_STAGE: usize = 3;
const ITEM_HELPER: usize = 4;
const ITEM_BUILDERS: usize = 5;
const ITEM_RUNNER: usize = 6;
const ITEM_CHILD: usize = 7;
const ITEM_HINT: usize = 8;
const ITEM_CONTROLS: usize = 9;

/// Титульный экран: выбор числа игроков, как в оригинале,
/// и переход к настройке клавиш.
pub struct Menu {
    pub selected: usize,
    /// Открыт экран CONTROLS.
    controls: Option<ControlsScreen>,
    keys_path: PathBuf,
    hiscore: u32,
    /// Выбранная сложность (переключается пунктом MODE).
    pub difficulty: Difficulty,
    /// С какого уровня начинать (пункт STAGE). По умолчанию — где остановились.
    pub stage: u32,
    /// Сколько карт в папке levels (0 — встроенная тестовая).
    maps: u32,
    /// Помощник из бонуса «мама» (пункт HELPER).
    pub helper: HelperChoice,
    /// Кто строит в бонусе «Стройка» (пункт BUILDERS).
    pub builders: BuilderChoice,
    /// Кто бежит в бонусе «Бегун» (пункт RUNNER).
    pub runner: RunnerChoice,
    /// Каким игроком играет ребёнок (пункт CHILD): 0 — P1, 1 — P2.
    pub child: usize,
    /// Подсказка в примерах ракеты (пункт HINT).
    pub hint: bool,
}

impl Menu {
    pub fn new(selected: usize, keys_path: &Path, hiscore: u32, stage: u32, maps: u32, settings: PlaySettings) -> Self {
        let PlaySettings { difficulty, helper, builders, runner, child, hint } = settings;
        let mut m = Self { selected, controls: None, keys_path: keys_path.to_path_buf(), hiscore, difficulty, stage, maps, helper, builders, runner, child, hint };
        m.stage = stage.clamp(1, m.max_stage());
        m
    }

    /// Выбрать можно все карты по два круга (второй — с умными врагами).
    fn max_stage(&self) -> u32 {
        let maps = if self.maps == 0 { 15 } else { self.maps };
        maps * 2
    }

    /// Уровень — уже второй круг карт (враги умнее).
    fn stage_is_smart(&self) -> bool {
        let maps = if self.maps == 0 { 15 } else { self.maps };
        self.stage > maps
    }

    fn change_stage(&mut self, delta: i32) {
        let max = self.max_stage() as i32;
        self.stage = ((self.stage as i32 - 1 + delta).rem_euclid(max) + 1) as u32;
    }

    /// Вверх/вниз — клавиши любого игрока или стрелки; выбор — Start
    /// (Enter/P) или огонь любого игрока.
    /// `players` — текущие клавиши (на экране CONTROLS меняются),
    /// `base` — клавиши из config.ron (для RESET).
    pub fn update(
        &mut self,
        players: &mut [KeyBindings],
        base: &[KeyBindings],
        sys: &SystemBindings,
    ) -> Option<MenuAction> {
        if let Some(c) = &mut self.controls {
            if let ControlsResult::Back = c.update(players, base, sys) {
                self.controls = None;
            }
            return None;
        }

        let up = players.iter().any(|k| k.up_pressed()) || is_key_pressed(KeyCode::Up);
        let down = players.iter().any(|k| k.down_pressed()) || is_key_pressed(KeyCode::Down);
        if up {
            self.selected = (self.selected + ITEMS.len() - 1) % ITEMS.len();
        }
        if down {
            self.selected = (self.selected + 1) % ITEMS.len();
        }
        let left = players.iter().any(|k| k.left_pressed()) || is_key_pressed(KeyCode::Left);
        let right = players.iter().any(|k| k.right_pressed()) || is_key_pressed(KeyCode::Right);
        // На пункте MODE влево/вправо тоже переключают сложность.
        if self.selected == ITEM_MODE && (left || right) {
            self.difficulty = self.difficulty.toggled();
        }
        // STAGE: влево/вправо — уровень (по кругу).
        if self.selected == ITEM_STAGE {
            if left { self.change_stage(-1); }
            if right { self.change_stage(1); }
        }
        // HELPER: влево/вправо — кто прилетает по бонусу «мама».
        if self.selected == ITEM_HELPER {
            if left { self.helper = self.helper.step(-1); }
            if right { self.helper = self.helper.step(1); }
        }
        // BUILDERS: влево/вправо — кто строит в бонусе «Стройка».
        if self.selected == ITEM_BUILDERS {
            if left { self.builders = self.builders.step(-1); }
            if right { self.builders = self.builders.step(1); }
        }
        // MOUSE: влево/вправо — кто управляет мышкой в салках («Бегун»).
        if self.selected == ITEM_RUNNER {
            if left { self.runner = self.runner.step(-1); }
            if right { self.runner = self.runner.step(1); }
        }
        // CHILD: влево/вправо — каким игроком играет ребёнок.
        if self.selected == ITEM_CHILD && (left || right) {
            self.child = 1 - self.child;
        }
        // HINT: подсказка в примерах ракеты — вкл/выкл.
        if self.selected == ITEM_HINT && (left || right) {
            self.hint = !self.hint;
        }
        if any_pressed(&sys.start) || players.iter().any(|k| k.fire_pressed()) {
            if self.selected == ITEM_MODE {
                self.difficulty = self.difficulty.toggled();
                return None;
            }
            if self.selected == ITEM_STAGE {
                self.change_stage(1);
                return None;
            }
            if self.selected == ITEM_HELPER {
                self.helper = self.helper.step(1);
                return None;
            }
            if self.selected == ITEM_BUILDERS {
                self.builders = self.builders.step(1);
                return None;
            }
            if self.selected == ITEM_RUNNER {
                self.runner = self.runner.step(1);
                return None;
            }
            if self.selected == ITEM_CHILD {
                self.child = 1 - self.child;
                return None;
            }
            if self.selected == ITEM_HINT {
                self.hint = !self.hint;
                return None;
            }
            if self.selected == ITEM_CONTROLS {
                self.controls = Some(ControlsScreen::new(&self.keys_path));
                return None;
            }
            return Some(MenuAction::Start(self.selected + 1));
        }
        None
    }

    pub fn draw(&self, players: &[KeyBindings]) {
        if let Some(c) = &self.controls {
            c.draw(players);
            return;
        }
        clear_background(BLACK);
        let w = screen_width();
        let h = screen_height();

        let center_text = |text: &str, y: f32, size: f32, color: Color| {
            let dims = measure_text(text, None, size as u16, 1.0);
            draw_text(text, w / 2.0 - dims.width / 2.0, y, size, color);
        };

        center_text(&format!("HI-SCORE  {}", self.hiscore), h * 0.12, 28.0, LIGHTGRAY);
        center_text("BATTLE CITY", h * 0.28, 72.0, ORANGE);

        // Пункты — между заголовком и подсказкой внизу; в маленьком окне
        // шаг и шрифт ужимаются, чтобы ничего не наезжало.
        let first_y = h * 0.4;
        let step = ((h * 0.8 - 40.0 - first_y) / (ITEMS.len() - 1) as f32).min(44.0);
        let item_size = (step * 0.9).min(40.0);
        for (i, item) in ITEMS.iter().enumerate() {
            let y = first_y + i as f32 * step;
            if i == ITEM_MODE {
                let color = if self.difficulty == Difficulty::Easy { GREEN } else { ORANGE };
                center_text(&format!("MODE: {}", self.difficulty.label()), y, item_size, color);
            } else if i == ITEM_STAGE {
                let color = if self.stage_is_smart() { ORANGE } else { WHITE };
                center_text(&format!("STAGE < {} >", self.stage), y, item_size, color);
                if self.stage_is_smart() {
                    center_text("SMART ENEMIES", y + 20.0, 16.0, ORANGE);
                }
            } else if i == ITEM_HELPER {
                let text = format!("HELPER: {}", self.helper.label());
                center_text(&text, y, item_size, PINK);
                // Картинка помощника справа; у RANDOM — все по очереди.
                let kind = match self.helper {
                    HelperChoice::Fixed(k) => k,
                    HelperChoice::Random => HelperKind::ALL[(get_time() / 0.7) as usize % HelperKind::ALL.len()],
                };
                let dims = measure_text(&text, None, item_size as u16, 1.0);
                let icon = item_size * 1.1;
                Monkey::new(kind, vec2(w / 2.0 + dims.width / 2.0 + icon * 0.9, y - icon * 0.35), icon, 1.0).draw();
            } else if i == ITEM_BUILDERS {
                let text = format!("BUILDERS: {}", self.builders.label());
                center_text(&text, y, item_size, ORANGE);
                // Строитель справа; у RANDOM — все по очереди.
                let kind = match self.builders {
                    BuilderChoice::Fixed(k) => k,
                    BuilderChoice::Random => BuilderKind::ALL[(get_time() / 0.7) as usize % BuilderKind::ALL.len()],
                };
                let dims = measure_text(&text, None, item_size as u16, 1.0);
                let icon = item_size * 1.1;
                draw_builder(kind, vec2(w / 2.0 + dims.width / 2.0 + icon * 0.8, y - icon * 0.35), icon, get_time() as f32, Pose::Hammer, false);
            } else if i == ITEM_RUNNER {
                // Кто управляет мышкой в салках бонуса «Бегун».
                let text = format!("MOUSE: {}", self.runner.label());
                center_text(&text, y, item_size, SKYBLUE);
                // Справа — мышка и кот за ней.
                let dims = measure_text(&text, None, item_size as u16, 1.0);
                let icon = item_size * 1.3;
                let x = w / 2.0 + dims.width / 2.0 + icon * 0.6;
                let t = get_time() as f32;
                let mouse_col = if self.runner == RunnerChoice::Parent {
                    crate::game::state::player_color(1 - self.child.min(1))
                } else {
                    GRAY
                };
                draw_mouse(vec2(x + icon * 0.9, y - icon * 0.2), icon * 0.8, t, true, mouse_col);
                draw_cat(vec2(x, y - icon * 0.3), icon, t, true, crate::game::state::player_color(self.child));
            } else if i == ITEM_CHILD {
                // Цветом игрока: P1 жёлтый, P2 зелёный.
                let color = crate::game::state::player_color(self.child);
                center_text(&format!("CHILD: P{}", self.child + 1), y, item_size, color);
            } else if i == ITEM_HINT {
                let (text, color) = if self.hint { ("HINT: ON", GREEN) } else { ("HINT: OFF", GRAY) };
                center_text(text, y, item_size, color);
            } else {
                center_text(item, y, item_size, WHITE);
            }
            if i == self.selected {
                // Курсор — маленький танк слева от пункта.
                // По самой широкой надписи — чтобы курсор не наезжал на текст.
                let dims = measure_text("RUNNER: SPRING BOT", None, item_size as u16, 1.0);
                let s = item_size * 0.7;
                let x = w / 2.0 - dims.width / 2.0 - s - 24.0;
                let ty = y - s + 4.0;
                draw_rectangle(x, ty, s, s, YELLOW);
                draw_rectangle_lines(x, ty, s, s, 2.0, WHITE);
                draw_line(x + s / 2.0, ty + s / 2.0, x + s, ty + s / 2.0, s * 0.2, WHITE);
            }
        }

        // Подсказка по управлению (берётся из конфига).
        let hint_y = h * 0.80;
        for (i, k) in players.iter().enumerate() {
            center_text(&format!("P{}: {}", i + 1, k.describe()), hint_y + i as f32 * 24.0, 18.0, GRAY);
        }
        center_text("ENTER / fire - start", hint_y + players.len() as f32 * 24.0 + 12.0, 18.0, GRAY);
    }
}
