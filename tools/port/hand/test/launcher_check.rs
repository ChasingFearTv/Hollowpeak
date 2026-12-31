use crate::hp::updates::{Package, Updates};
use crate::launcher::{self, Look, Sheet, View};
use crate::prelude::*;
use crate::web::Address;

/// The start window and what it makes of GitHub's answers. "LauncherCheck folder" saves pictures, "LauncherCheck folder live" opens the window and asks GitHub.
pub struct LauncherCheck;
fn release(tag: &str) -> String { format!(r#"{{"tag_name":"{tag}","draft":false,"assets":[{{"name":"Hollowpeak-Windows.zip","state":"uploaded"}}]}}"#) }
fn save(s: &Sheet, to: &str) {
    let px: Vec<u8> = s.px.iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8]).collect();
    std::fs::write(to, crate::pic::write_png(s.w as usize, s.h as usize, 3, &px)).unwrap();
}
impl LauncherCheck {
    pub fn main(args: &Arr<Str>) {
        let own = "1.0.9";
        let ask = |l: &[String]| Updates::parse(&format!("[{}]", l.join(",")), own).unwrap();
        let next = release("v1.0.10");
        let newer = ask(&[release("v1.0.8"), next.clone()]);
        let p = newer.update.unwrap();
        assert!(!p.automatic());
        assert_eq!(p.page(), "https://github.com/ChasingFearTv/Hollowpeak/releases/tag/v1.0.10");
        assert_eq!(newer.message, "Version v1.0.10 available. Update and restart.");
        assert!(ask(&[]).message.contains("No Windows"));
        assert!(ask(&[release("v1.0.9")]).message.contains("up to date"));
        for l in [release("1.0"), next.replace("false", "true"), next.replace("Windows", "Linux"), next.replace("uploaded", "starter"), release("nightly")] { assert!(ask(&[l]).update.is_none()); }
        assert!(ask(&[release("nightly")]).message.contains("Unrecognized"));
        assert!(Updates::parse(&format!("[{next}]"), "dev").unwrap().update.is_none());
        assert!(Updates::parse("{}", own).is_err() && Updates::parse("[", own).is_err());
        let full = next.replace(r#""state""#, &format!(r#""size":1987654321,"digest":"sha256:{}","state""#, "0a".repeat(32)));
        let p: Package = ask(&[full]).update.unwrap();
        assert!(p.automatic() && p.size == 1987654321);
        for bad in ["http://github.com/a", "https://me@github.com/a", "https://github.com:80/a", "https:///a", "github.com"] { assert!(Address::of(bad).is_none(), "{bad}"); }
        let a = Address::of("https://github.com/a?b=c").unwrap();
        assert_eq!((a.path.as_str(), a.on("/d").unwrap().host.as_str(), a.on("//evil.example/x")), ("/a?b=c", "github.com", None));
        if args.len() > 0 {
            let to = args[0].to_string();
            let v = View { stage: "Preparing the renderer".into(), progress: 42, seconds: 3, long: false, status: None };
            save(&launcher::picture(&v, 1.), &format!("{to}/loading.png"));
            for scale in [1., 1.5] {
                let mut s = launcher::picture(&View { status: Some("Version 1.1.0".into()), ..v.clone() }, scale);
                for (id, name, x, look) in [(1, "PLAY GAME", 30., Look { focus: true, ..Default::default() }), (10, "Check for Update", 263., Look::default())] {
                    let b = launcher::button(id, name, look, &s, scale);
                    let (x, y) = ((x * scale) as i32, (116. * scale).round() as i32);
                    for j in 0..b.h { for i in 0..b.w { s.px[((y + j) * s.w + x + i) as usize] = b.px[(j * b.w + i) as usize]; } }
                }
                save(&s, &format!("{to}/ready{}.png", (scale * 100.) as i32));
            }
        }
        if args.len() > 1 {
            let w = launcher::Board::open(&Gpu::st().res.get().resolve(&s!("icon.png")));
            w.step(50, "Checking the window");
            let wait = |what: &str, f: &dyn Fn() -> bool| {
                for _ in 0..200 { if f() { return; } std::thread::sleep(std::time::Duration::from_millis(100)); }
                panic!("{what} did not happen");
            };
            std::thread::sleep(std::time::Duration::from_millis(400));
            assert!(!w.wants_to_play());
            w.ready();
            wait("ready", &|| w.says().is_some());
            w.press(false);
            wait("asking", &|| w.says().is_some_and(|s| !s.0.starts_with("Version ") || s.1));
            wait("an answer", &|| w.says().is_some_and(|s| !s.1));
            println!("Update check: {}", w.says().unwrap().0);
            assert!(!w.wants_to_play());
            w.press(true);
            wait("play", &|| w.wants_to_play());
            w.close();
        }
        println!("Launcher checks passed");
    }
}
