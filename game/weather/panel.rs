use super::*;
const CAP: [usize; 10] = [5, 5, 5, 5, 2, 6, 6, 3, 2, 21];
/// The first four follow the quality of the picture.
const AUTO: usize = 4;
const ROWS: [&str; 10] = [
    "Cloud detail",
    "Particle density",
    "Cloud shadows",
    "Valley fog",
    "Wet reflections",
    "Thunder",
    "Weather ambience",
    "Lightning",
    "Thunder captions",
    "Select weather",
];
pub(super) fn read(path: &Path) -> [usize; 10] {
    let mut a = [AUTO, AUTO, AUTO, AUTO, 1, 4, 3, 1, 1, 0];
    if let Ok(s) = std::fs::read_to_string(path) {
        for (i, v) in s.split_whitespace().take(9).enumerate() {
            if let Ok(n) = v.parse::<usize>() {
                if n < CAP[i] {
                    a[i] = n;
                }
            }
        }
    }
    a
}
/// What the page of options shows: one of the first nine rows of ROWS, and the state that is tried out.
pub fn option(g: &Game, i: usize) -> usize {
    LOCAL.with_borrow_mut(|s| {
        s.remember(g);
        s.settings_values[i]
    })
}
pub fn set_option(g: &Game, i: usize, v: usize) {
    LOCAL.with_borrow_mut(|s| {
        s.remember(g);
        if i < 9 && v < CAP[i] && v != s.settings_values[i] {
            s.settings_values[i] = v;
            s.keep();
        }
    })
}
pub fn trying() -> Option<usize> {
    LOCAL.with_borrow(|s| s.mode)
}
/// Tries out one kind of weather, all of them in turn, or goes back to what the forecast says.
pub fn try_out(state: Option<usize>, tour: bool) {
    LOCAL.with_borrow_mut(|s| {
        s.select(state, tour);
        s.panel = false
    })
}
pub fn names() -> [&'static str; 21] {
    NAMES
}
impl Weather {
    /// The options are also there before a world is open.
    fn remember(&mut self, g: &Game) {
        if self.settings.as_os_str().is_empty() {
            self.settings = g.home.real().join("weather-v1.cfg");
            self.settings_values = read(&self.settings);
        }
    }
    fn keep(&self) {
        let data = self.settings_values[..9].iter().map(usize::to_string).collect::<Vec<_>>().join(" ");
        if let Err(e) = std::fs::write(&self.settings, data) {
            eprintln!("Weather settings: {e}")
        }
    }
    pub(super) fn tier(&self, i: usize, preset: i32) -> usize {
        if self.settings_values[i] == AUTO { preset.clamp(0, 3) as usize } else { self.settings_values[i] }
    }
    pub(super) fn select(&mut self, next: Option<usize>, tour: bool) {
        if self.mode.is_none() || next.is_none() || next == Some(18) {
            self.preview = Ground::default();
        }
        if next == Some(18) {
            self.old_temp = 32.;
        } else {
            self.old_temp = self.temp;
        }
        self.from = self.channels;
        if next == Some(18) {
            self.from[2] = 0.;
        }
        self.mode = next;
        self.elapsed = 0.;
        self.paused = false;
        self.tour = tour && next.is_some();
        self.tick = f64::NEG_INFINITY;
        self.screen.dirty = true;
        self.strikes = Default::default();
        if let Some(i) = next {
            self.settings_values[9] = i
        }
    }
    pub(super) fn controls(&mut self, g: &Game) {
        #[cfg(feature = "tests")]
        if self.previous == 0. {
            if let Some(n) = std::env::var("HP_WEATHER")
                .ok()
                .and_then(|k| NAMES.iter().position(|&s| s == k))
            {
                self.select(Some(n), false);
            }
        }
        let hit = |k| g.win.pressed(k);
        if g.menu.is_open() {
            return;
        }
        if hit(keyc::GLFW_KEY_F1 + 8) {
            self.panel = !self.panel;
        }
        if hit(keyc::GLFW_KEY_F1 + 9) {
            self.select(Some(0), true);
            self.panel = false;
        }
        if hit(keyc::GLFW_KEY_F5) {
            self.select(None, false);
            self.panel = false;
        }
        if hit(keyc::GLFW_KEY_F1 + 3) && self.mode.is_some() {
            self.paused = !self.paused;
        }
        if hit(keyc::GLFW_KEY_F1 + 1) && (self.panel || self.mode.is_some()) {
            self.select(Some(self.mode.map_or(0, |i| (i + 1) % 21)), self.tour);
        }
        if !self.panel {
            return;
        }
        if hit(keyc::GLFW_KEY_UP) {
            self.row = (self.row + 9) % 10
        }
        if hit(keyc::GLFW_KEY_DOWN) {
            self.row = (self.row + 1) % 10
        }
        let i = self.row;
        let left = hit(keyc::GLFW_KEY_LEFT);
        if left || hit(keyc::GLFW_KEY_RIGHT) || hit(keyc::GLFW_KEY_ENTER) {
            if i != 9 || !hit(keyc::GLFW_KEY_ENTER) {
                self.settings_values[i] =
                    (self.settings_values[i] + if left { CAP[i] - 1 } else { 1 }) % CAP[i];
            }
            if i == 9 {
                self.select(Some(self.settings_values[i]), false);
            } else {
                self.keep();
            }
        }
    }
    pub(super) fn overlay(&self, g: &Game) {
        if g.menu.is_open() {
            return;
        }
        let ui = &g.R.ui;
        let text = |v: &str, x: f32, y: f32, size: f32, col: u32| {
            ui.label(&Str::from(v), x, y, size, col as i32, 0., 0)
        };
        let gold = 0xffeed18au32;
        let ice = 0xff84e4dfu32;
        let white = 0xfff1e9d7u32;
        let box_at = |x, y, w, h| {
            ui.panel(
                x,
                y,
                w,
                h,
                10.,
                0xed0c1b26u32 as i32,
                0xbbbe995cu32 as i32,
                1.5,
            )
        };
        let x = (ui.w.get() - 650.) * 0.5;
        if self.strikes.caption > 0. && self.settings_values[8] > 0 {
            text(
                "Thunder rolling in",
                x + 239.,
                ui.h.get() - 198.,
                20.,
                white,
            );
        }
        if !self.panel && self.mode.is_none() {
            return;
        }
        let c = self.channels;
        let climate = match self.mode {
            Some(14) => "upland",
            Some(15..=17) => "polar",
            Some(18) => "dry",
            Some(19) => "volcanic",
            Some(20) => "enchanted",
            Some(_) => "temperate",
            _ => CLIMATES[self.focus],
        };
        let f = self.front;
        let state = if self.liquid > 0.06 && self.ice > 0.06 {
            "sleet"
        } else if self.ice > 0.09 {
            if c[1] > 0.8 { "blizzard" } else { "snow" }
        } else if self.liquid > 0.08 {
            if c[4] > 0.5 {
                "thunder"
            } else if c[2] > 0.65 {
                "downpour"
            } else if c[2] < 0.28 {
                "drizzle"
            } else {
                "rain"
            }
        } else {
            NAMES[f.a]
        };
        let title = match self.mode {
            Some(k) => format!(
                "{}  {:02} / 21    {}    {}",
                if self.tour { "Weather tour" } else { "Preview" },
                k + 1,
                NAMES[k],
                if self.paused { "Paused" } else { "" }
            ),
            None => format!("Natural weather    {}    {}", state, EP[f.ep]),
        };
        box_at(x, 18., 650., 110.);
        text(&title, x + 16., 45., 22., gold);
        text(
            &format!(
                "{}   {:.1} C    Wind {:.0}%    Precip {:.0}%    Exposure {:.0}%",
                climate,
                self.temp,
                c[1] * 100.,
                c[2] * 100.,
                self.exposure * 100.
            ),
            x + 16.,
            78.,
            18.,
            white,
        );
        text(
            "F10 Tour    F4 Pause    F2 Next    F5 Natural    F9 Settings",
            x + 16.,
            108.,
            17.,
            ice,
        );
        if !self.panel {
            return;
        }
        let y = 143.;
        box_at(x, y, 650., 493.);
        for (i, &s) in ROWS.iter().enumerate() {
            let v = self.settings_values[i];
            let col = if i == self.row { ice } else { white };
            let value = match i {
                0..=3 => ["Low", "Medium", "High", "Ultra", "Auto"][v].to_string(),
                4 | 8 => ["Off", "On"][v].into(),
                7 => ["Off", "Reduced", "Full"][v].into(),
                9 => NAMES[v].into(),
                _ => format!("{}%", v * 20),
            };
            let top = y + 27. + i as f32 * 30.;
            text(s, x + 20., top, 19., col);
            text(&format!("<  {value}  >"), x + 435., top, 19., col);
        }
        text(
            "Use the arrow keys to select a row and change its value.",
            x + 20.,
            y + 333.,
            17.,
            gold,
        );
        for (i, line) in self.diagnostics(g).iter().enumerate() {
            text(line, x + 20., y + 365. + i as f32 * 26., 16., white)
        }
    }
    pub(super) fn diagnostics(&self, g: &Game) -> [String; 5] {
        let f = self.front;
        let c = self.channels;
        let weights = (0..10)
            .filter(|&i| self.weights[i] > 0.01)
            .map(|i| format!("{} {:.0}%", CLIMATES[i], self.weights[i] * 100.))
            .collect::<Vec<_>>()
            .join("  ");
        [
            format!(
                "Seed {}   Day {}   {:.1}s   X {:.0}   Y {:.0}   Z {:.0}",
                g.seed.get(),
                g.day.get(),
                self.clock,
                self.point[0],
                self.point[1],
                self.point[2]
            ),
            format!(
                "{}    {} to {}    Clouds {:.0}%",
                weights,
                NAMES[f.a],
                NAMES[f.b],
                c[0] * 100.
            ),
            format!(
                "Rain {:.2}    Snowfall {:.2}   Wet {:.2}   Snow {:.2}   Pools {:.2}",
                self.liquid, self.ice, self.display[0], self.display[1], self.display[2]
            ),
            format!(
                "{} particles   Weather CPU {:.2} ms   Frame GPU {:.2} ms",
                self.particles, self.load_ms, self.gpu
            ),
            format!(
                "Cloud history {}   Front {}    {}  to  {}",
                if self.valid { "on" } else { "reset" },
                f.k,
                NAMES[f.a],
                NAMES[f.b]
            ),
        ]
    }
}
