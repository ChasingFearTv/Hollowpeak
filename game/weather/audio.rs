//! Original weather field effects. PCM assets are built into the executable so installations
//! and the preview tour work offline, without a decoder or an ElevenLabs connection.
use super::*;
use crate::prelude::{Any, arr};
static BANK: [(&str, &[u8]); 6] = [
    ("wxRain", include_bytes!("audio/rain.wav")),
    ("wxEaves", include_bytes!("audio/eaves.wav")),
    ("wxGust", include_bytes!("audio/wind.wav")),
    ("wxDrip", include_bytes!("audio/drips.wav")),
    ("wxShower", include_bytes!("audio/shower.wav")),
    ("wxThunder", include_bytes!("audio/thunder.wav")),
];
// Canonical 44-byte PCM WAV headers. Fail the build on an LFS pointer or a changed format.
const _: () = {
    let mut i = 0;
    while i < BANK.len() {
        let data = BANK[i].1;
        assert!(
            data.len() > 44
                && data.len() % 4 == 0
                && data[0] == 82
                && data[20] == 1
                && data[22] == 2
                && data[34] == 16
                && data[36] == 100
        );
        assert!(u32::from_le_bytes([data[24], data[25], data[26], data[27]]) == 44100);
        assert!(
            u32::from_le_bytes([data[40], data[41], data[42], data[43]]) as usize
                == data.len() - 44
        );
        i += 1;
    }
};
fn install(g: &Game) {
    for &(name, data) in &BANK {
        let key = Str::lit(name);
        if g.sound.knows(&key) {
            continue;
        }
        let pcm = Arr::from_vec(
            data[44..]
                .chunks_exact(2)
                .map(|x| i16::from_le_bytes([x[0], x[1]]))
                .collect(),
        );
        // Use the regular OpenAL upload queue. The third field specifies interleaved stereo.
        g.sound
            .incoming
            .add(arr![Any::of(key), Any::of(pcm), Any::of(true)]);
    }
}
pub(super) fn quiet(g: &Game) {
    for &(name, _) in &BANK[..5] {
        let k = Str::lit(name);
        g.sound.loop_(&k, &k, 0., false);
    }
}
impl Weather {
    fn mix_levels(&self, cave: f64, under: bool) -> [f64; 5] {
        let e = self.exposure;
        let c = self.channels;
        let vol = self.settings_values[6] as f64 * 0.2 * if under { 0.035 } else { 1. };
        let outside = 1. - cave.clamp(0., 1.) * 0.93;
        let rain = self.liquid;
        let wash = smooth((rain - 0.20) / 0.70);
        [
            rain.sqrt() * e * (0.28 - 0.10 * wash),
            rain.sqrt() * (1. - e) * 0.28 * outside,
            c[1] * (0.06 + self.ice * 0.23 + c[5] * 0.19) * (0.11 + 0.89 * e) * outside,
            self.display[0] * (1. - rain) * (0.11 + 0.06 * (1. - e)) * outside,
            wash * e * 0.34,
        ]
        .map(|v| v * vol)
    }
    pub(super) fn ambience(&mut self, g: &Game) {
        if !g.sound.on.get() {
            return;
        }
        if !self.audio {
            install(g);
            self.audio = true
        }
        let targets = self.mix_levels(g.cave_now.get(), g.sky.underwater.get());
        for (i, &(name, _)) in BANK[..5].iter().enumerate() {
            self.levels[i] += (targets[i] - self.levels[i]) * (1. - (-self.dt * 4.).exp());
            let k = Str::lit(name);
            g.sound.loop_(&k, &k, self.levels[i], false);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stereo_loops() {
        for &(name, wav) in &BANK {
            let pcm: Vec<_> = wav[44..]
                .chunks_exact(2)
                .map(|s| i16::from_le_bytes([s[0], s[1]]) as f64)
                .collect();
            assert!(pcm.iter().all(|s| s.abs() < 25000.), "{name}");
            assert!(pcm.iter().any(|s| s.abs() > 1500.));
            let change =
                pcm.windows(3).map(|p| (p[0] - p[2]).powi(2)).sum::<f64>() / pcm.len() as f64;
            for ch in 0..2 {
                assert!(
                    (pcm[ch] - pcm[pcm.len() - 2 + ch]).abs() < change.sqrt() * 2.5,
                    "{name}"
                );
            }
        }
    }
    #[test]
    fn mix_shelter() {
        let mut s = Weather::default();
        s.settings_values[6] = 5;
        s.liquid = 1.;
        s.exposure = 1.;
        s.channels[1] = 1.;
        let outside = s.mix_levels(0., false);
        assert!(outside[0] > 0. && outside[4] > 0. && outside[1] == 0.);
        s.exposure = 0.;
        let roof = s.mix_levels(0., false);
        assert!(roof[0] == 0. && roof[4] == 0. && roof[1] > 0. && roof[2] < outside[2]);
        assert!(s.mix_levels(1., false)[1] < roof[1] * 0.1);
        s.settings_values[6] = 0;
        assert_eq!(s.mix_levels(0., true), [0.; 5]);
    }
}
