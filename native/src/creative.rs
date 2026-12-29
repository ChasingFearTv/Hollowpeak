//! Creative subset of hp.Game.kit, Player.pick, Key and Hud.slot.
use glam::{IVec3, Vec2, Vec3};
pub struct Forms {
    pub choice: usize,
    names: Vec<String>,
    data: Vec<u8>,
}
impl Forms {
    pub fn load() -> Self {
        let raw = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/forms.hp1"),
        )
        .expect("Run hp.Forms");
        assert_eq!(&raw[..4], b"HPB1");
        let end = 8 + u32::from_be_bytes(raw[4..8].try_into().unwrap()) as usize;
        let names: Vec<_> = std::str::from_utf8(&raw[8..end])
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect();
        assert_eq!(raw.len() - end, 256 * 9 + names.len() * 768);
        Self {
            choice: 0,
            names,
            data: raw[end..].to_vec(),
        }
    }
    pub fn cycle(&mut self, back: bool) {
        let n = self.names.len();
        self.choice = (self.choice + if back { n - 1 } else { 1 }) % n;
    }
    pub fn voxel(&self, id: u8, eye: Vec3, d: Vec3, hit: IVec3, place: IVec3) -> u16 {
        let sector =
            ((d.x.atan2(-d.z) / std::f32::consts::FRAC_PI_4).floor() as i32).rem_euclid(8) as usize;
        let dir = [3, 0, 0, 2, 2, 1, 1, 3][sector];
        let base = id as usize * 9;
        let j = base + 1 + 2 * dir;
        let v = u16::from_be_bytes([self.data[j], self.data[j + 1]]);
        if self.data[base] == 0 {
            return v;
        }
        if self.choice == 7 && id < 30 {
            return id as u16;
        }
        let normal = place - hit;
        let axis = if normal.x != 0 {
            0
        } else if normal.y != 0 {
            1
        } else {
            2
        };
        let face = axis * 2 + usize::from(normal[axis] < 0);
        let plane = hit[axis] as f32 + if normal[axis] > 0 { 1. } else { 0. };
        let p = eye + d * ((plane - eye[axis]) / d[axis]) - place.as_vec3() - 0.5;
        let top = normal.y < 0 || (normal.y == 0 && p.y > 0.);
        let bits = usize::from(p.x > 0.)
            + 2 * usize::from(p.z > 0.)
            + 4 * usize::from(p.x.abs() >= p.z.abs())
            + 8 * usize::from(top);
        let shape = self.data[256 * 9 + ((self.choice * 8 + sector) * 6 + face) * 16 + bits];
        v | ((shape as u16) << 8)
    }
}
pub struct Creative {
    pub survival: Option<crate::survival::Survival>,
    pub forms: Forms,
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
        assert_eq!(&data[..4], b"HPI2");
        let end = 8 + u32::from_be_bytes(data[4..8].try_into().unwrap()) as usize;
        let mut names = vec![String::new(); 256];
        let mut entries = vec![];
        for line in std::str::from_utf8(&data[8..end]).unwrap().lines() {
            let (id, name) = line.split_once('\t').unwrap();
            let id = id.parse::<u8>().unwrap();
            names[id as usize] = name.to_owned();
            entries.push(id);
        }
        assert_eq!(data.len() - end, 96 * 96 * 16 * 34 * 4);
        // The first three slots are reserved for the sword, rifle and pick.
        (
            Self {
                survival: None,
                forms: Forms::load(),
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
        self.survival
            .as_ref()
            .map_or(self.slots[self.selected], |s| s.held(self.selected))
    }
    pub fn pick(&mut self, mut id: u8) {
        if let Some(s) = &mut self.survival {
            return s.pick(id, &mut self.selected);
        }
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
        if self.open
            && let Some(s) = &mut self.survival
        {
            return s.scroll(delta);
        }
        if delta != 0. {
            self.selected = (self.selected as i32 - delta.signum() as i32).rem_euclid(9) as usize;
        }
    }
    pub fn title(&self, size: Vec2) -> String {
        if self.survival.is_some() {
            return format!(
                "Hollowpeak | Survival | E Inventory | R {} | Y Pick",
                self.forms.names[self.forms.choice]
            );
        }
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
            "Hollowpeak   |   {} · {}   |   R  {}   |   E  Blocks     Y  Pick     1–9  Slot     F  Fly     Esc  Release",
            self.selected + 1,
            name,
            if self.forms.data[id as usize * 9] != 0 {
                &self.forms.names[self.forms.choice]
            } else {
                "Block"
            }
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
        if let Some(s) = &self.survival {
            return s.layout(
                size,
                self.cursor,
                self.selected,
                self.open,
                &mut self.instances,
            );
        }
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
    let (mut c, _) = Creative::load(&std::fs::read("target/icons.hp2").unwrap());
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
#[test]
#[ignore = "requires hp.Forms"]
fn shape_orientation() {
    let mut f = Forms::load();
    f.choice = 2;
    let clicked = |d: Vec3| f.voxel(80, Vec3::splat(0.5), d, d.as_ivec3(), IVec3::ZERO);
    assert_ne!(clicked(Vec3::X), clicked(Vec3::Z));
    assert_ne!(clicked(Vec3::X) >> 8, 0);
    assert_eq!(clicked(Vec3::X) as u8, 80);
}
