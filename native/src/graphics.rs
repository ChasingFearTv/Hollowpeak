//! Presentation policy only. Never changes the seed, geometry mode, or save ID.
//! Bounded radius protects the current dense chunk representation and single worker.
pub const MIN_RADIUS: i32 = 2;
pub const MAX_RADIUS: i32 = 5;
pub const DEFAULT_RADIUS: i32 = 3;
pub const MAX_CHUNKS: usize = ((MAX_RADIUS * 2 + 1) * (MAX_RADIUS * 2 + 1)) as usize;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Graphics {
    radius: i32,
    fov: u32,
    pub shadows: bool,
    pub water_refraction: bool,
    pub water_detail: bool,
    pub clouds: bool,
    pub grass: u32,
    pub shadow_size: u32,
    pub texture_skip: u32,
    pub anisotropy: u16,
    pub width: u32,
    pub height: u32,
}
impl Default for Graphics {
    fn default() -> Self {
        Self { radius: DEFAULT_RADIUS, fov: 68, shadows: true, water_refraction: false, water_detail: true, clouds: true, grass: 119,
            shadow_size: 2048, texture_skip: 0, anisotropy: 1, width: 1280, height: 720 }
    }
}
impl Graphics {
    pub fn parse(args: impl IntoIterator<Item = impl AsRef<str>>) -> Result<Self, String> {
        let mut s = Self::default();
        for arg in args {
            let arg = arg.as_ref();
            if let Some(n) = arg.strip_prefix("--render-distance=") {
                s.radius = n.parse().map_err(|_| "Invalid render distance")?;
                if !(MIN_RADIUS..=MAX_RADIUS).contains(&s.radius) { return Err("Render distance must be 2..5 (32-block chunk radius)".into()); }
            } else if let Some(n) = arg.strip_prefix("--fov=") {
                s.fov = n.parse().map_err(|_| "Invalid FOV")?;
                if !(50..=110).contains(&s.fov) { return Err("Vertical FOV must be 50..110 degrees".into()); }
            } else if let Some(n) = arg.strip_prefix("--grass=") {
                s.grass = match n { "off" => 0, "low" => 60, "normal" => 119, "high" => 160, _ => return Err("Grass must be off, low, normal or high".into()) };
            } else if let Some(n) = arg.strip_prefix("--shadow-size=") {
                s.shadow_size = match n { "1024" => 1024, "2048" => 2048, "4096" => 4096, _ => return Err("Shadow size must be 1024, 2048 or 4096".into()) };
            } else if let Some(n) = arg.strip_prefix("--terrain-textures=") {
                s.texture_skip = match n { "full" => 0, "half" => 1, "quarter" => 2, _ => return Err("Terrain textures must be full, half or quarter".into()) };
            } else if let Some(n) = arg.strip_prefix("--anisotropy=") {
                s.anisotropy = match n { "1" => 1, "2" => 2, "4" => 4, "8" => 8, "16" => 16, _ => return Err("Anisotropy must be 1, 2, 4, 8 or 16".into()) };
            } else if let Some(n) = arg.strip_prefix("--resolution=") {
                let (w,h) = n.split_once('x').ok_or("Resolution must be WIDTHxHEIGHT")?;
                s.width = w.parse().map_err(|_| "Invalid width")?;
                s.height = h.parse().map_err(|_| "Invalid height")?;
                if !(640..=3840).contains(&s.width) || !(360..=2160).contains(&s.height) { return Err("Resolution outside 640x360..3840x2160".into()); }
            } else if arg == "--water-refraction" { s.water_refraction = true; }
            else if arg == "--simple-water" { s.water_detail = false; }
            else if arg == "--no-shadows" { s.shadows = false; }
            else if arg == "--no-clouds" { s.clouds = false; }
            else if ["--render-distance", "--fov", "--grass", "--shadow-size", "--resolution", "--terrain-textures", "--anisotropy"].contains(&arg) {
                return Err(format!("{arg} requires =VALUE"));
            }
        }
        if s.water_refraction && !s.water_detail { return Err("Choose either simple water or depth-aware refraction".into()); }
        Ok(s)
    }
    pub fn radius(self) -> i32 { self.radius }
    pub fn set_radius(&mut self, radius: i32) { self.radius = radius.clamp(MIN_RADIUS,MAX_RADIUS); }
    pub fn step_fov(&mut self, delta: i32) { self.fov = (self.fov as i32 + delta).clamp(50,110) as u32; }
    pub fn fov_radians(self) -> f32 { (self.fov as f32).to_radians() }
    pub fn far(self) -> f32 { (self.radius as f32 * 60.).max(180.) }
    pub fn fog_scale(self) -> f32 { self.radius as f32 / DEFAULT_RADIUS as f32 }
    pub fn chunk_limit(self) -> usize { ((self.radius * 2 + 1).pow(2)) as usize }
    pub fn grass_next(&mut self) { self.grass = match self.grass {0=>60,60=>119,119=>160,_=>0}; }
    pub fn description(self) -> String {
        format!("RD {} ({} chunks) | FOV {} | Shadows {} | Clouds {} | Grass {} | Water {}",
            self.radius,self.chunk_limit(),self.fov,if self.shadows {"on"} else {"off"},
            if self.clouds {"on"} else {"off"},self.grass,if self.water_refraction {"depth-aware requested"} else if self.water_detail {"detailed"} else {"fast"})
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_bounds() {
        let mut g=Graphics::parse(["--bench"]).unwrap();
        assert_eq!(g,Graphics::default());
        assert!(Graphics::parse(["--water-refraction"]).unwrap().water_refraction);
        assert!(!Graphics::parse(["--simple-water"]).unwrap().water_detail);
        assert!(Graphics::parse(["--simple-water","--water-refraction"]).is_err()); assert_eq!(g.chunk_limit(),49);
        assert_eq!(g.fog_scale(),1.); assert_eq!(g.far(),180.);
        for r in -100..=100 {
            g.set_radius(r);
            assert!((MIN_RADIUS..=MAX_RADIUS).contains(&g.radius()));
            assert!((25..=MAX_CHUNKS).contains(&g.chunk_limit()));
            assert!(g.far()>=g.radius() as f32*32.);
        }
        g.step_fov(-100); assert_eq!(g.fov,50); g.step_fov(100); assert_eq!(g.fov,110);
        g.grass=119; for expected in [160,0,60,119] {g.grass_next();assert_eq!(g.grass,expected);}
    }
    #[test]
    fn texture_quality_choices() {
        let g=Graphics::parse(["--terrain-textures=quarter","--anisotropy=16"]).unwrap();
        assert_eq!((g.texture_skip,g.anisotropy),(2,16));
        for arg in ["--terrain-textures=ultra","--anisotropy=3","--anisotropy=0","--terrain-textures","--anisotropy"] { assert!(Graphics::parse([arg]).is_err()); }
    }
    #[test]
    fn invalid_args_and_quality_choices() {
        for arg in ["--render-distance=0","--render-distance=6","--render-distance","--fov=nan","--fov=49","--grass=ultra","--shadow-size=8192","--resolution=0x720","--resolution=4k"] { assert!(Graphics::parse([arg]).is_err(),"{arg}"); }
        let g=Graphics::parse(["--render-distance=5","--fov=90","--grass=off","--shadow-size=1024","--resolution=1920x1080","--no-clouds","--no-shadows"]).unwrap();
        assert_eq!((g.radius(),g.chunk_limit(),g.grass,g.shadow_size,g.width,g.height),(5,121,0,1024,1920,1080));
        assert!(!g.clouds&&!g.shadows);
    }
}
