//! Great chasms that open into a glowing hollow, and how close a place is to a cave: Gen.chasm, Gen.caveD.
use crate::exact::hypot;
use crate::land::SEA;
use crate::noise::ss;
use crate::terrain::caves;
use crate::world::{Cell, Col, Walker, World};

const CELL: f64 = 520.;

/// Here and there the chambers under the land run together into one great system.
pub fn halls(w: &World, x: f64, z: f64) -> f64 {
    0.11 * ss(0.12, 0.45, w.n.n2(x * 0.0031 + 90., z * 0.0031 - 40.))
}

/// How freely caves may open at a height: 1 as far as the open air.
pub fn reach(w: &World, o: &Col, x: f64, z: f64, y: f64) -> f64 {
    let dep = o.h - y;
    if o.edge < 9. {
        ss(7., 17., dep)
    } else if o.h > SEA + 9. && (o.mm > 0.3 || w.n.n2(x * 0.008 + 500., z * 0.008) > 0.12) {
        1.
    } else if o.h < SEA + 5. {
        ss(7., 17., dep)
    } else {
        ss(3., 12., dep)
    }
}

/// Distance to the wall of the nearest cave, below zero inside.
pub fn cave(w: &World, o: &Col, x: f64, y: f64, z: f64) -> f64 {
    let n = &w.n;
    let (t1, t2) = (n.n3(x * 0.0155, y * 0.023, z * 0.0155), n.n3(x * 0.0155 + 200., y * 0.023, z * 0.0155));
    let chamber = n.n3(x * 0.011, y * 0.019, z * 0.011 + 90.) * 0.75 + n.n3(x * 0.03, y * 0.038, z * 0.03) * 0.3;
    caves(t1, t2, chamber, y, o.h - y, reach(w, o, x, z, y), ss(0.25, 0.5, o.mm), halls(w, x, z))
}

impl World {
    /// Middle and radius of the chasm of a cell.
    fn chasm(&self, m: &mut Walker, k: Cell) -> Option<[f64; 3]> {
        self.chasms.get(k).unwrap_or_else(|| {
            let (n, (gx, gz)) = (&self.n, k);
            let mut found = None;
            if n.hash(gx, gz, 91) < 0.5 {
                let mut c = Col::DRY;
                let at = |g: i32, salt| ((g as f64 + 0.15 + 0.7 * n.hash(gx, gz, salt)) * CELL).floor();
                for t in 0..6 {
                    let (x, z) = (at(gx, 92 + t * 3), at(gz, 93 + t * 3));
                    if x * x + z * z < 8100. {
                        continue;
                    }
                    self.column(m, x, z, &mut c);
                    if c.h > SEA + 9. && c.mm < 0.4 && c.edge > 52. {
                        found = Some([x, z, 8. + 4. * n.hash(gx, gz, 94)]);
                        break;
                    }
                }
            }
            self.chasms.put(k, found, usize::MAX)
        })
    }

    pub fn chasms_near(&self, m: &mut Walker, x: f64, z: f64, rad: f64) -> Vec<[f64; 3]> {
        let span = |v: f64| ((v - rad) / CELL).floor() as i32..=((v + rad) / CELL).floor() as i32;
        let mut out = Vec::new();
        for i in span(x) {
            for j in span(z) {
                out.extend(self.chasm(m, (i, j)).filter(|q| hypot(q[0] - x, q[1] - z) < rad));
            }
        }
        out
    }
}
