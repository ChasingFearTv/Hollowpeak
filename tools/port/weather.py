"""Keep the Rust integration points reproducible after port.sh regenerates the scene."""
from pathlib import Path
def hook(path,a,b):
 p=Path("game/src/"+path+".rs")
 s=p.read_text(encoding="utf8")
 if b in s: return
 if s.count(a)!=1: raise ValueError((path,a,s.count(a)))
 p.write_text(s.replace(a,b),encoding="utf8",newline="\n")
hook("test/play",'pub struct Play {}','pub struct Play {}\ninclude!("../../weather/bench.rs");')
hook("test/play",'"pace" => { Play::pace(); }','"weatherproof" => Play::weather_run(),\n            "pace" => { Play::pace(); }')
hook("test/play",'if want.is_empty() || want.contains(&s) {','if want.contains(&s!("weatherproof")) { Play::weather_run(); break; }\n            if want.is_empty() || want.contains(&s) {')

hook("lib","pub mod web;",'pub mod web;\n#[path="../weather/mod.rs"]\npub mod weather_live;')
hook("hp/game",'self.world.set(World::new_5(self.seed.get(), self.lands.get(), &self.R, &self.jobs, generation));','self.world.set(World::new_5(self.seed.get(), self.lands.get(), &self.R, &self.jobs, generation));\n        crate::weather_live::reset(self);')
hook("hp/game",'Files::replace(&t, &f.resolve(&s!("player.dat")));','Files::replace(&t, &f.resolve(&s!("player.dat")));\n                crate::weather_live::save(self);')
hook("hp/game",'self.sky.wind.set((1. + 0.35 * (self.clock.get() * 0.07).sin()) as f32);','crate::weather_live::tick(self,dt);')
hook("hp/game",'if self.state.get() == Game::PLAY { self.scene(dt); }','if self.state.get() == Game::PLAY { self.scene(dt); }\n        crate::weather_live::draw(self);')
hook("hp/game","self.menu.draw(real);","self.menu.draw(real);\n        crate::weather_live::hud(self);")
hook("hp/world","pub fn set(&self, x: i32, y: i32, z: i32, v: i32, density: i32) {","pub fn set(&self, x: i32, y: i32, z: i32, v: i32, density: i32) {\n        crate::weather_live::invalidate(x,z);")
hook("engine/gfx/renderer",'Fin::init(&self.u, Buf::new_big(2048).little());','Fin::init(&self.u, Buf::new_big(16384).little());')
hook("engine/gfx/renderer",'Fin::init(&self.ubo, Gpu::buffer(2048));','Fin::init(&self.ubo, Gpu::buffer(16384));')
hook("engine/gfx/renderer",'self.glows.set(0);\n        self.u.flip();','self.glows.set(0);\n        crate::weather_live::uniforms(self);\n        self.u.flip();')
hook("engine/gfx/renderer",'if self.q.clouds.get() { self.q.cloud_steps.get() } else { 0 }','if self.q.clouds.get() { crate::weather_live::steps(self.q.cloud_steps.get()) } else { 0 }')

hook("engine/gfx/renderer","pub surface_maps: Var<i32>,","pub surface_maps: Var<i32>,\n    pub weather_spec: Var<i32>,")
hook("engine/gfx/renderer","Renderer::tex(24, self.ground_textures.get());","Renderer::tex(24, self.ground_textures.get());\n        Renderer::tex(30, self.weather_spec.get());")
hook("hp/textures","renderer.surface_maps.set(Surfaces::upload","crate::weather_live::materials::build(renderer,L+if more{Library::PICTURED}else{0});\n            renderer.surface_maps.set(Surfaces::upload")

hook("hp/main",'g.R.screenshot(&home.resolve(&s!("check.png")));','g.R.screenshot(&home.resolve(&s!("check.png")));\n        if frames==240 && rt::text::setting_is(&s!("weatherProbe")) {crate::weather_live::package_probe(g,home);}')


# Air used to synthesize extra showers from a cloud threshold. Keep the insects,
# blossom and bubbles, but let the forecast own all precipitation and impact rings.
air=Path("game/src/hp/air.rs")
text=air.read_text(encoding="utf8")
if "let heavy: f64" in text:
 start=text.index("        let heavy: f64")
 end=text.index("        if night {",start)
 text=text[:start]+"""        self.rain.set(crate::weather_live::rain());
        if cold || self.rain.get() > 0.3 { return; }
"""+text[end:]
 air.write_text(text,encoding="utf8",newline="\n")
hook("hp/tunes","else { 0. })) * near * gust }, false);","else { 0. })) * near * gust * crate::weather_live::wind_bed() }, false);")
hook("hp/main",'Game::new_5(&window, &q, &home, !check && !safe,','Game::new_5(&window, &q, &home, (!check || rt::text::setting_is(&s!("weatherProbe"))) && !safe,')
hook("hp/main",'g.open(&s!("check"), 1337, false, false);','if rt::text::setting_is(&s!("weatherProbe")) {g.opt.master.set(0.); }\n        g.open(&s!("check"), 1337, false, false);')
