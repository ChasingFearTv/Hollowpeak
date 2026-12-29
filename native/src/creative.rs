//! Creative subset of hp.Game.kit, Player.pick, Key and Hud.slot.
use glam::Vec2;
pub struct Creative {
    pub selected: usize,
    pub open: bool,
    pub cursor: Vec2,
    pub slots: [u8; 9],
    entries: Vec<u8>,
    names: Vec<String>,
    pub instances: Vec<[f32; 4]>,
}
impl Creative {
    pub fn load(data: &[u8]) -> (Self, &[u8]) {
        assert_eq!(&data[..4], b"HPI1");
        let end = 8 + u32::from_be_bytes(data[4..8].try_into().unwrap()) as usize;
        let mut names = vec![String::new(); 256];
        let mut entries = vec![];
        for line in std::str::from_utf8(&data[8..end]).unwrap().lines() {
            let (id, name) = line.split_once('\t').unwrap();
            let id = id.parse::<u8>().unwrap();
            names[id as usize] = name.to_owned();
            entries.push(id);
        }
        assert_eq!(data.len() - end, 96 * 96 * 16 * 17 * 4);
        // The first three slots are reserved for the sword, rifle and pick.
        (
            Self {
                selected: 3,
                open: false,
                cursor: Vec2::ZERO,
                slots: [0, 0, 0, 80, 90, 100, 97, 99, 76],
                entries,
                names,
                instances: Vec::with_capacity(540),
            },
            &data[end..],
        )
    }
    pub fn held(&self) -> u8 {
        self.slots[self.selected]
    }
    pub fn pick(&mut self, mut id: u8) {
        if (32..=36).contains(&id) {
            id += 85 - 32;
        }
        if self.names[id as usize].is_empty() {
            return;
        }
        if let Some(slot) = self.slots.iter().position(|&v| v == id) {
            self.selected = slot
        } else {
            self.slots[self.selected] = id
        }
    }
    pub fn scroll(&mut self, delta: f32) {
        if delta != 0. {
            self.selected = (self.selected as i32 - delta.signum() as i32).rem_euclid(9) as usize;
        }
    }
    pub fn title(&self, size: Vec2) -> String {
        let id = if self.open {
            self.hover(size).unwrap_or(self.held())
        } else {
            self.held()
        };
        let name = if id == 0 {
            "Empty"
        } else {
            self.names[id as usize].as_str()
        };
        format!(
            "Hollowpeak   |   {} · {}   |   E  Blocks     Y  Pick     1–9  Slot     F  Fly     Esc  Release",
            self.selected + 1,
            name
        )
    }
    fn grid(&self, size: Vec2) -> (Vec2, f32) {
        let rows = self.entries.len().div_ceil(16) as f32;
        let step = (size.x / 17.).min(size.y / (rows + 3.)).min(76.);
        (Vec2::new((size.x - step * 16.) / 2., step * 0.4), step)
    }
    pub fn hover(&self, size: Vec2) -> Option<u8> {
        let (base, step) = self.grid(size);
        let p = ((self.cursor - base) / step).floor();
        if p.x < 0. || p.x >= 16. || p.y < 0. {
            return None;
        }
        self.entries.get(p.y as usize * 16 + p.x as usize).copied()
    }
    fn slot(&mut self, p: Vec2, s: f32, id: u8, on: bool) {
        self.instances
            .push([p.x, p.y, s, if on { 257. } else { 256. }]);
        if id != 0 {
            self.instances.push([p.x, p.y, s, id as f32]);
        }
    }
    pub fn layout(&mut self, size: Vec2) {
        self.instances.clear();
        if self.open {
            let (base, step) = self.grid(size);
            let hover = self.hover(size);
            for j in 0..self.entries.len() {
                let id = self.entries[j];
                self.slot(
                    base + Vec2::new((j % 16) as f32, (j / 16) as f32) * step,
                    step * 0.96,
                    id,
                    hover == Some(id),
                );
            }
        }
        let scale = (size.y / 1080.).min(size.x / 660.);
        for i in 0..9 {
            let on = i == self.selected;
            let p = Vec2::new(
                size.x * 0.5 + (69. * i as f32 - 307.) * scale,
                size.y - (86. + if on { 5. } else { 0. }) * scale,
            );
            self.slot(p, 62. * scale, self.slots[i], on);
        }
    }
}
#[test]
#[ignore = "requires hp.Icons"]
fn pick_and_scroll() {
    let (mut c, _) = Creative::load(&std::fs::read("target/icons.hp1").unwrap());
    assert_eq!(c.held(), 80);
    c.pick(32);
    assert_eq!(c.held(), 85);
    c.pick(99);
    assert_eq!(c.selected, 7);
    c.selected = 0;
    c.scroll(1.);
    assert_eq!(c.selected, 8);
    let size = Vec2::new(1280., 720.);
    let (p, s) = c.grid(size);
    c.cursor = p + s / 2.;
    assert_eq!(c.hover(size), Some(c.entries[0]));
}
