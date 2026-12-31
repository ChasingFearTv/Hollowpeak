#[allow(unused_imports)]
use crate::prelude::*;

pub struct StartupCheck;
#[allow(dead_code)]
impl StartupCheck {
    pub fn check(value: bool) {
        if !value { Ex::new(ExKind::Error).throw(); }
    }
    pub fn main(args: &Arr<Str>) {
        let res: Path = Gpu::st().res.get();
        Startup::check_icon(&res.resolve(&s!("icon.png")));
        let tmp: Path = crate::hand::temp_folder(&s!("hollowpeak-test"));
        let clip: Path = tmp.resolve(&s!("moves/broken.bin"));
        {
            let end = attempt(|| -> Flow<()> {
                Files::create_directories(&clip.get_parent());
                Gpu::st().res.set(tmp.clone());
                for bad in arr![s!(""), s!("version https://git-lfs.github.com/spec/v1"), s!("12345678")].iter() {
                    Files::write_string(&clip, &bad);
                    {
                        let end = attempt(|| -> Flow<()> {
                            Startup::check_icon(&clip);
                            Ex::new(ExKind::Error).throw();
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end {
                            Ok(Flow::On) => unreachable!(),
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(e) if e.is(Catch::Io) => { StartupCheck::check(e.get_message().contains(&s!("git lfs pull"))); }
                            Err(e) => e.throw(),
                        }
                    }
                    {
                        let end = attempt(|| -> Flow<()> {
                            Moves::look(&s!("broken"));
                            Ex::new(ExKind::Error).throw();
                            #[allow(unreachable_code)] Flow::On
                        });
                        match end {
                            Ok(Flow::On) => unreachable!(),
                            #[allow(unreachable_patterns)] Ok(_) => unreachable!(),
                            Err(e) if e.is(Catch::IllegalArgument) => { StartupCheck::check(e.get_message().contains(&s!("broken.bin"))); }
                            Err(e) => e.throw(),
                        }
                    }
                }
                #[allow(unreachable_code)] Flow::On
            });
            Gpu::st().res.set(res.clone());
            Files::delete_if_exists(&clip);
            Files::delete_if_exists(&clip.get_parent());
            Files::delete_if_exists(&tmp);
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        StartupCheck::check(Startup::tier(&s!("Intel UHD"), 0, 16) == 0);
        StartupCheck::check(Startup::tier(&s!("NVIDIA"), 3072, 16) == 0);
        StartupCheck::check(Startup::tier(&s!("AMD Radeon(TM) Graphics"), 0, 8) == 0);
        StartupCheck::check(Startup::tier(&s!("NVIDIA"), 12288, 4) == 0);
        StartupCheck::check(Startup::tier(&s!("AMD Radeon RX"), 0, 12) == 1);
        StartupCheck::check(Startup::tier(&s!("NVIDIA"), 8192, 12) == 2);
        let q: Ref<Quality> = Quality::new();
        for i in 0..4 {
            q.preset(i);
            StartupCheck::check(q.material_size() == arr![1024, 1024, 2048, 4096][i]);
        }
        q.preset(1);
        q.material_quality.set(3);
        let settings: Path = tmp.resolve_sibling(&cat!(tmp.get_file_name(), ".txt"));
        {
            let end = attempt(|| -> Flow<()> {
                q.save(&settings);
                let saved: Ref<Quality> = Quality::new();
                saved.load(&settings);
                StartupCheck::check(saved.material_size() == 4096);
                saved.material_quality.set(999);
                StartupCheck::check(saved.material_size() == 1024);
                #[allow(unreachable_code)] Flow::On
            });
            Files::delete_if_exists(&settings);
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
        Startup::configure(&q, 0, true);
        StartupCheck::check(q.material_size() == 1024);
        StartupCheck::check(!q.fullscreen.get() && !q.clouds.get() && !q.rt_light.get() && !q.shafts.get() && q.render_scale.get() == 77);
        println!("{}", &s!("Startup profile checks passed"));
    }
}

