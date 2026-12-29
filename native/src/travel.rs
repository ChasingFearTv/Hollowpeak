use glam::{IVec3, Vec3};
use std::io;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Travel {
    pub look: [u8; 4],
    pub camera: u8,
    pub sensitivity: u8,
    pub invert: bool,
    pub muted: bool,
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub slot: usize,
    pub bed: Option<Vec3>,
    pub time: f64,
    pub day: u32,
    pub rested: f32,
}
impl Default for Travel {
    fn default() -> Self {
        Self {
            eye: Vec3::ZERO,
            yaw: 0.,
            pitch: 0.,
            look: [0, 0, 1, 0],
            camera: 0,
            sensitivity: 10,
            invert: false,
            muted: false,
            slot: 0,
            bed: None,
            time: 0.32,
            day: 1,
            rested: 0.,
        }
    }
}
impl Travel {
    pub fn sleep(&mut self, p: IVec3) -> bool {
        self.bed = Some(p.as_vec3() + Vec3::new(0.5, 2.5, 0.5));
        if self.time > 0.23 && self.time < 0.72 {
            return false;
        }
        if self.time > 0.5 {
            self.day = self.day.saturating_add(1)
        }
        self.time = 0.262;
        self.rested = 1800.;
        true
    }
    pub fn advance(&mut self, dt: f32) {
        self.time += dt as f64 / 1200.;
        if self.time >= 1. {
            self.time -= 1.;
            self.day = self.day.saturating_add(1);
        }
        self.rested = (self.rested - dt).max(0.);
    }
    pub fn encode(&self, b: &mut [u8]) {
        let bed = self.bed.unwrap_or_default();
        for (v, c) in [
            self.eye.x,
            self.eye.y,
            self.eye.z,
            self.yaw,
            self.pitch,
            bed.x,
            bed.y,
            bed.z,
            self.rested,
        ]
        .into_iter()
        .zip(b.as_chunks_mut::<4>().0)
        {
            c.copy_from_slice(&v.to_le_bytes());
        }
        b[36..44].copy_from_slice(&self.time.to_le_bytes());
        b[44..48].copy_from_slice(&self.day.to_le_bytes());
        b[48] = self.slot as u8;
        b[49..53].copy_from_slice(&self.look);
        b[53] = self.camera;
        b[54] = self.sensitivity;
        b[55] = self.invert as u8;
        b[56] = self.muted as u8;
    }
    pub fn decode(b: &[u8]) -> io::Result<Self> {
        if b.len() != 120 { return Err(io::ErrorKind::InvalidData.into()); }
        let f = |i: usize| f32::from_le_bytes(b.as_chunks::<4>().0[i]);
        let eye = Vec3::new(f(0), f(1), f(2));
        let bed = Vec3::new(f(5), f(6), f(7));
        let t = Self {
            eye,
            yaw: f(3),
            pitch: f(4),
            bed: (bed.y > 0.).then_some(bed),
            rested: f(8),
            time: f64::from_le_bytes(b[36..44].try_into().unwrap()),
            day: u32::from_le_bytes(b[44..48].try_into().unwrap()),
            slot: b[48] as usize,
            look: if b[54] == 0 {
                [0, 0, 1, 0]
            } else {
                b[49..53].try_into().unwrap()
            },
            camera: b[53] % 3,
            sensitivity: if b[54] == 0 { 10 } else { b[54].clamp(1, 30) },
            invert: b[55] != 0,
            muted: b[56] != 0,
        };
        if !eye.is_finite()
            || !bed.is_finite()
            || !(0. ..1.).contains(&t.time)
            || t.slot >= 9
            || !t.yaw.is_finite()
            || !t.pitch.is_finite()
            || !t.rested.is_finite()
            || t.rested < 0.
            || t.look.iter().zip([2, 15, 9, 13]).any(|(&v, limit)| v >= limit)
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(t)
    }
}
#[test]
fn night_and_day() {
    let mut t = Travel {
        eye: Vec3::new(13., 171., -7.),
        slot: 8,
        ..Default::default()
    };
    assert!(!t.sleep(IVec3::ONE));
    assert!(t.bed.is_some());
    t.time = 0.82;
    assert!(t.sleep(IVec3::ONE));
    assert_eq!(t.day, 2);
    t.advance(2.);
    assert_eq!(t.rested, 1798.);
    let mut b = [0; 120];
    t.encode(&mut b);
    assert_eq!(Travel::decode(&b).unwrap(), t);
}

#[test]
fn reject_invalid_appearance_and_truncated_travel() {
    let mut b = [0;120];
    Travel::default().encode(&mut b);
    assert!(Travel::decode(&b[..119]).is_err());
    b[50] = 15;
    assert!(Travel::decode(&b).is_err());
    b[50] = 0;
    assert!(Travel::decode(&b).is_ok());
}
