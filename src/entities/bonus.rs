use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BonusKind {
    /// Звезда — ранг танка +1.
    Star,
    /// Танк — +1 жизнь.
    Life,
    /// Граната — взрывает всех врагов на поле.
    Grenade,
    /// Часы — враги замирают.
    Timer,
    /// Лопата — сталь вокруг штаба.
    Shovel,
    /// Каска — защитное поле на время.
    Helmet,
    /// «Мама» (только лёгкий режим): прилетает помощник (обезьянка, русалка,
    /// фея или щенок — выбор в меню) и «усыпляет» врагов — они навсегда
    /// замирают в дымке.
    Mama,
    /// «Стройка» (только лёгкий режим, когда у кого-то 5 звёзд): строители
    /// готовят поле для бегуна — ступеньки и блоки для головы; 7 секунд
    /// игра затихает (замедлена, враги не стреляют).
    Build,
    /// «Зверята» (лёгкий режим): колесо выбирает, кем играет ребёнок —
    /// кошкой (догоняет) или мышкой (убегает), потом салки (runner_show.rs).
    Run,
    /// «Ракета» (только ребёнок, лёгкий режим): пример по математике в
    /// космосе, потом 10 секунд на планете собирать звёзды и бонусы.
    Rocket,
    /// «Вертолёт» (лёгкий режим, когда врагов на поле много): пролетает
    /// снизу вверх и самонаводящимися ракетами разом сбивает всех врагов.
    Heli,
    /// «Скорая» (лёгкий режим, только ребёнку): профессия «Врач» — едет к
    /// больному и отвечает на два вопроса (см. game/doctor.rs).
    Doctor,
    /// «Пожарная» (лёгкий режим, только ребёнку): профессия «Пожарный» —
    /// тушит городок и отвечает на вопрос (см. game/fire.rs).
    Fire,
    /// «Полиция» (лёгкий режим, только ребёнку): профессия «Полицейский» —
    /// ловит воришку и отвечает на вопрос (см. game/police.rs).
    Police,
    /// «Беда» (лёгкий режим, только ребёнку): стихийное бедствие — все три
    /// профессии по очереди в одном городке (см. game/disaster.rs).
    Disaster,
}

impl BonusKind {
    pub fn random() -> Self {
        match rand::gen_range(0, 6) {
            0 => BonusKind::Star,
            1 => BonusKind::Life,
            2 => BonusKind::Grenade,
            3 => BonusKind::Timer,
            4 => BonusKind::Shovel,
            _ => BonusKind::Helmet,
        }
    }

    /// Цвет рамки значка.
    pub fn accent_color(self) -> Color {
        match self {
            BonusKind::Star    => YELLOW,
            BonusKind::Life    => GREEN,
            BonusKind::Grenade => RED,
            BonusKind::Timer   => SKYBLUE,
            BonusKind::Shovel  => ORANGE,
            BonusKind::Helmet  => WHITE,
            BonusKind::Mama    => PINK,
            BonusKind::Build   => ORANGE,
            BonusKind::Run     => SKYBLUE,
            BonusKind::Rocket  => VIOLET,
            BonusKind::Heli    => RED,
            BonusKind::Doctor  => WHITE,
            BonusKind::Fire    => ORANGE,
            BonusKind::Police  => BLUE,
            BonusKind::Disaster => RED,
        }
    }
}

pub struct Bonus {
    pub pos: Vec2,
    pub size: f32,
    pub kind: BonusKind,
    pub lifetime: f32,
    pub alive: bool,
}

impl Bonus {
    pub fn new(pos: Vec2, size: f32, lifetime: f32) -> Self {
        Self {
            pos,
            size,
            kind: BonusKind::random(),
            lifetime,
            alive: true,
        }
    }

    pub fn update(&mut self, dt: f32) {
        if !self.alive { return; }
        self.lifetime -= dt;
        if self.lifetime <= 0.0 {
            self.alive = false;
        }
    }

    pub fn try_pickup(&mut self, tank_pos: Vec2, tank_size: f32) -> bool {
        if !self.alive { return false; }
        if tank_pos.x < self.pos.x + self.size
            && tank_pos.x + tank_size > self.pos.x
            && tank_pos.y < self.pos.y + self.size
            && tank_pos.y + tank_size > self.pos.y
        {
            self.alive = false;
            true
        } else {
            false
        }
    }

    pub fn draw(&self) {
        if !self.alive { return; }

        // Мигание: 3 раза в секунду; за 3 секунды до исчезновения — чаще.
        // «Мама» не мигает (чтобы сын успел прочитать), только в конце.
        let rate = if self.lifetime < 3.0 { 8.0 } else if self.kind == BonusKind::Mama { 0.0 } else { 3.0 };
        if rate > 0.0 && ((get_time() * rate) as i32) % 2 != 0 { return; }

        let (x, y, s) = (self.pos.x, self.pos.y, self.size);
        if self.kind == BonusKind::Mama {
            draw_mama(x, y, s);
            return;
        }
        draw_rectangle(x, y, s, s, Color::new(0.05, 0.05, 0.1, 0.9));
        draw_rectangle_lines(x + 1.0, y + 1.0, s - 2.0, s - 2.0, s * 0.05, self.kind.accent_color());
        draw_bonus_icon(self.kind, x + s * 0.12, y + s * 0.12, s * 0.76);
    }
}

/// Картинка бонуса в квадрате (x, y, s).
pub fn draw_bonus_icon(kind: BonusKind, x: f32, y: f32, s: f32) {
    let p = |u: f32, v: f32| vec2(x + u * s, y + v * s);
    let white = Color::new(0.95, 0.95, 0.95, 1.0);
    let grey = Color::new(0.6, 0.6, 0.65, 1.0);
    let dark = Color::new(0.3, 0.3, 0.35, 1.0);
    match kind {
        BonusKind::Star => {
            // Пятиконечная звезда: центр + 5 треугольников-лучей.
            let c = p(0.5, 0.54);
            let (r_out, r_in) = (s * 0.48, s * 0.2);
            let pt = |i: i32, r: f32| {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                c + vec2(a.cos(), a.sin()) * r
            };
            for i in 0..5 {
                let tip = pt(i * 2, r_out);
                draw_triangle(pt(i * 2 - 1, r_in), pt(i * 2 + 1, r_in), tip, YELLOW);
                draw_triangle(c, pt(i * 2 - 1, r_in), pt(i * 2 + 1, r_in), YELLOW);
            }
            draw_circle(c.x - s * 0.06, c.y - s * 0.06, s * 0.06, Color::new(1.0, 1.0, 0.8, 1.0));
        }
        BonusKind::Life => {
            // Маленький танк.
            let g = GREEN;
            let gd = Color::new(0.0, 0.45, 0.15, 1.0);
            draw_rectangle(x + 0.08 * s, y + 0.2 * s, 0.2 * s, 0.72 * s, gd);
            draw_rectangle(x + 0.72 * s, y + 0.2 * s, 0.2 * s, 0.72 * s, gd);
            draw_rectangle(x + 0.24 * s, y + 0.3 * s, 0.52 * s, 0.56 * s, g);
            draw_rectangle(x + 0.45 * s, y + 0.02 * s, 0.1 * s, 0.42 * s, gd);
            draw_circle(x + 0.5 * s, y + 0.58 * s, 0.17 * s, gd);
            draw_circle(x + 0.5 * s, y + 0.58 * s, 0.13 * s, g);
        }
        BonusKind::Grenade => {
            // Граната: ребристый корпус, скоба и кольцо.
            let body = Color::new(0.35, 0.5, 0.25, 1.0);
            draw_circle(x + 0.5 * s, y + 0.62 * s, 0.33 * s, body);
            for k in [0.45, 0.62, 0.79] {
                draw_rectangle(x + 0.2 * s, y + k * s, 0.6 * s, 0.035 * s, Color::new(0.2, 0.3, 0.15, 1.0));
            }
            draw_rectangle(x + 0.4 * s, y + 0.18 * s, 0.2 * s, 0.14 * s, grey);
            draw_rectangle(x + 0.56 * s, y + 0.14 * s, 0.26 * s, 0.07 * s, grey);
            draw_circle_lines(x + 0.3 * s, y + 0.16 * s, 0.1 * s, s * 0.04, white);
        }
        BonusKind::Timer => {
            // Часы: циферблат со стрелками и кнопкой сверху.
            let c = p(0.5, 0.56);
            draw_rectangle(x + 0.42 * s, y + 0.02 * s, 0.16 * s, 0.1 * s, grey);
            draw_circle(c.x, c.y, 0.42 * s, grey);
            draw_circle(c.x, c.y, 0.34 * s, white);
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.0;
                let d = vec2(a.cos(), a.sin());
                let q = c + d * 0.29 * s;
                draw_circle(q.x, q.y, s * 0.02, dark);
            }
            draw_line(c.x, c.y, c.x, c.y - 0.24 * s, s * 0.05, BLACK);
            draw_line(c.x, c.y, c.x + 0.17 * s, c.y + 0.05 * s, s * 0.05, RED);
            draw_circle(c.x, c.y, s * 0.04, BLACK);
        }
        BonusKind::Shovel => {
            // Лопата: ручка, черенок и штык.
            let wood = Color::new(0.7, 0.45, 0.2, 1.0);
            draw_rectangle(x + 0.36 * s, y + 0.02 * s, 0.28 * s, 0.08 * s, wood);
            draw_rectangle(x + 0.45 * s, y + 0.02 * s, 0.1 * s, 0.5 * s, wood);
            draw_rectangle(x + 0.28 * s, y + 0.5 * s, 0.44 * s, 0.3 * s, grey);
            draw_triangle(p(0.28, 0.8), p(0.72, 0.8), p(0.5, 0.98), grey);
            draw_rectangle(x + 0.32 * s, y + 0.52 * s, 0.08 * s, 0.26 * s, white);
        }
        // «Мама» рисуется отдельно (draw_mama) — здесь значок для мелких мест.
        BonusKind::Mama => {
            draw_rectangle(x, y, s, s, PINK);
            draw_mama_word(x + s * 0.05, y + s * 0.3, s * 0.9, s * 0.4, WHITE);
        }
        BonusKind::Police => {
            crate::game::police::draw_badge(p(0.5, 0.5), s * 0.95);
        }
        BonusKind::Disaster => {
            crate::game::disaster::draw_icon(p(0.5, 0.5), s, get_time() as f32);
        }
        BonusKind::Fire => {
            crate::game::fire::draw_fire_icon(p(0.5, 0.45), s * 0.9, get_time() as f32);
        }
        BonusKind::Doctor => {
            crate::game::doctor::draw_red_cross(p(0.5, 0.5), s * 0.95);
        }
        BonusKind::Heli => {
            crate::game::heli::draw_helicopter(p(0.5, 0.5), s * 0.9, get_time() as f32);
        }
        BonusKind::Rocket => {
            crate::game::rocket::draw_rocket(p(0.5, 0.48), s * 0.95, 0.5, SKYBLUE, get_time() as f32);
        }
        BonusKind::Run => {
            // «Зверята»: колесо с разноцветными секторами и стрелкой.
            let c = p(0.5, 0.56);
            let rad = s * 0.38;
            let cols = [Color::new(0.98, 0.78, 0.5, 1.0), Color::new(0.7, 0.8, 0.95, 1.0)];
            let step = std::f32::consts::TAU / 6.0;
            let spin = get_time() as f32 * 0.6;
            for k in 0..6 {
                for j in 0..6 {
                    let t0 = spin + k as f32 * step + step * j as f32 / 6.0;
                    let t1 = t0 + step / 6.0;
                    draw_triangle(c, c + Vec2::from_angle(t0) * rad, c + Vec2::from_angle(t1) * rad, cols[k % 2]);
                }
            }
            draw_circle_lines(c.x, c.y, rad, 2.0, Color::new(0.3, 0.3, 0.35, 1.0));
            draw_circle(c.x, c.y, rad * 0.15, Color::new(0.3, 0.3, 0.35, 1.0));
            let tip = c - vec2(0.0, rad * 0.75);
            draw_triangle(tip, tip + vec2(-rad * 0.3, -rad * 0.55), tip + vec2(rad * 0.3, -rad * 0.55), Color::new(0.9, 0.3, 0.25, 1.0));
        }
        BonusKind::Build => {
            // Стройка: кирпичная стенка и жёлтая строительная каска над ней.
            let brick = Color::new(0.8, 0.38, 0.12, 1.0);
            let mortar = Color::new(0.95, 0.8, 0.6, 1.0);
            draw_rectangle(x + 0.06 * s, y + 0.52 * s, 0.88 * s, 0.44 * s, brick);
            for k in [0.66, 0.81] {
                draw_rectangle(x + 0.06 * s, y + k * s, 0.88 * s, 0.03 * s, mortar);
            }
            for (u, v) in [(0.35, 0.52), (0.65, 0.52), (0.2, 0.67), (0.5, 0.67), (0.8, 0.67), (0.35, 0.82), (0.65, 0.82)] {
                draw_rectangle(x + u * s, y + v * s, 0.03 * s, 0.15 * s, mortar);
            }
            let hat = Color::new(1.0, 0.82, 0.1, 1.0);
            draw_circle(x + 0.5 * s, y + 0.4 * s, 0.26 * s, hat);
            draw_rectangle(x + 0.18 * s, y + 0.4 * s, 0.64 * s, 0.1 * s, Color::new(0.05, 0.05, 0.1, 0.9));
            draw_rectangle(x + 0.12 * s, y + 0.38 * s, 0.76 * s, 0.07 * s, hat);
            draw_rectangle(x + 0.47 * s, y + 0.15 * s, 0.06 * s, 0.24 * s, Color::new(0.85, 0.65, 0.05, 1.0));
        }
        BonusKind::Helmet => {
            // Каска: купол, козырёк и звёздочка.
            let shell = Color::new(0.3, 0.55, 0.3, 1.0);
            draw_circle(x + 0.5 * s, y + 0.62 * s, 0.4 * s, shell);
            draw_rectangle(x + 0.08 * s, y + 0.62 * s, 0.84 * s, 0.36 * s, Color::new(0.05, 0.05, 0.1, 0.9));
            draw_rectangle(x + 0.04 * s, y + 0.6 * s, 0.92 * s, 0.1 * s, Color::new(0.2, 0.4, 0.2, 1.0));
            draw_circle(x + 0.36 * s, y + 0.4 * s, 0.07 * s, Color::new(0.5, 0.75, 0.5, 1.0));
            // Звёздочка на лбу.
            let c = p(0.5, 0.44);
            for i in 0..5 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / 5.0;
                let tip = c + vec2(a.cos(), a.sin()) * 0.12 * s;
                draw_triangle(c, tip, c + vec2((a + 1.2).cos(), (a + 1.2).sin()) * 0.05 * s, RED);
                draw_triangle(c, tip, c + vec2((a - 1.2).cos(), (a - 1.2).sin()) * 0.05 * s, RED);
            }
        }
    }
}

/// Бонус «мама» (2×2 тайла, как остальные): розовая табличка с сердечком и надписью МАМА.
fn draw_mama(x: f32, y: f32, s: f32) {
    let pulse = 1.0 + 0.04 * (get_time() as f32 * 4.0).sin();
    let pink = Color::new(1.0, 0.45, 0.7, 0.95);
    let deep = Color::new(0.75, 0.15, 0.45, 1.0);
    let r = s * 0.12;
    // Скруглённая табличка.
    draw_rectangle(x + r, y, s - 2.0 * r, s, pink);
    draw_rectangle(x, y + r, s, s - 2.0 * r, pink);
    for (cx, cy) in [(x + r, y + r), (x + s - r, y + r), (x + r, y + s - r), (x + s - r, y + s - r)] {
        draw_circle(cx, cy, r, pink);
    }
    draw_rectangle_lines(x + s * 0.03, y + s * 0.03, s * 0.94, s * 0.94, s * 0.025, WHITE);
    // Сердечко сверху.
    let hc = vec2(x + s * 0.5, y + s * 0.27);
    let hr = s * 0.09 * pulse;
    draw_circle(hc.x - hr * 0.7, hc.y, hr, RED);
    draw_circle(hc.x + hr * 0.7, hc.y, hr, RED);
    draw_triangle(
        vec2(hc.x - hr * 1.65, hc.y + hr * 0.3),
        vec2(hc.x + hr * 1.65, hc.y + hr * 0.3),
        vec2(hc.x, hc.y + hr * 2.2),
        RED,
    );
    // Надпись МАМА: тень и белые буквы.
    let (tw, th) = (s * 0.84 * pulse, s * 0.3 * pulse);
    let (tx, ty) = (x + (s - tw) / 2.0, y + s * 0.52);
    draw_mama_word(tx + s * 0.012, ty + s * 0.012, tw, th, deep);
    draw_mama_word(tx, ty, tw, th, WHITE);
}

/// Слово «МАМА» линиями (в шрифте нет кириллицы): 4 буквы в прямоугольнике.
pub fn draw_mama_word(x: f32, y: f32, w: f32, h: f32, color: Color) {
    let lw = w / 4.0;
    let th = lw * 0.17;
    for i in 0..4 {
        let l = x + i as f32 * lw + lw * 0.1;
        let r = x + (i + 1) as f32 * lw - lw * 0.1;
        let (top, bot) = (y, y + h);
        let mid = (l + r) / 2.0;
        if i % 2 == 0 {
            // М: две стойки и «галочка» к середине.
            draw_line(l, bot, l, top, th, color);
            draw_line(r, bot, r, top, th, color);
            draw_line(l, top, mid, top + h * 0.6, th, color);
            draw_line(mid, top + h * 0.6, r, top, th, color);
            draw_circle(l, top, th / 2.0, color);
            draw_circle(r, top, th / 2.0, color);
        } else {
            // А: две наклонные и перекладина.
            draw_line(l, bot, mid, top, th, color);
            draw_line(mid, top, r, bot, th, color);
            draw_line(l + (r - l) * 0.22, top + h * 0.62, r - (r - l) * 0.22, top + h * 0.62, th, color);
            draw_circle(mid, top, th / 2.0, color);
        }
    }
}
