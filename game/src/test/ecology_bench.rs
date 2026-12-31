#[allow(unused_imports)]
use crate::prelude::*;

/// Paired warmed comparison, same JVM, same scene coordinates. Run without another game instance.
pub struct EcologyBench;
/// What all of `EcologyBench` share.
#[derive(Default)]
pub struct EcologyBenchStatics { pub SCENES: Fin<Arr<Arr<i32>>>, }
static ECOLOGY_BENCH_STATICS: rt::shared::Statics<EcologyBenchStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl EcologyBench {
    pub const WIDTH: i32 = 6;
    pub const COUNT: i32 = EcologyBench::WIDTH * EcologyBench::WIDTH;
    #[inline]
    pub fn st() -> &'static EcologyBenchStatics { ECOLOGY_BENCH_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static EcologyBenchStatics) {
        Fin::init(&st.SCENES, arr![arr![-260, 70], arr![-2764, -2815], arr![-1342, -2277], arr![-1457, -2836], arr![1572, -1050], arr![-1838, 2185],
            arr![-1267, 1455]]);
    }
    pub fn chunk(g: &Ref<Gen>, x: i32, z: i32) -> i64 {
        let start: i64 = nano_time();
        let c: Ref<Chunk> = Chunk::new(x, z);
        g.generate(&c);
        nano_time() - start
    }
    pub fn report(label: &Str, sample: &Arr<i64>) {
        sample.sort();
        print!("{}", say!(&s!("%s n=%d median %.3f p95 %.3f worst %.3f ms %.1f chunks/s%n"), label, sample.len(), sample[sample.len() / 2] as f64 / 1e6, sample[(sample.len() as f64 * 0.95).ceil() as i32 - 1] as f64 / 1e6, sample[sample.len() - 1] as f64 / 1e6, 1e9 / (sample.iter().sum::<i64>() as f64 / sample.len() as f64)));
    }
    pub fn main(args: &Arr<Str>) {
        let gen_: Arr<Ref<Gen>> = arr![Gen::new(&gen_::Shared::new_3(1337, Lands::WILD, gen_::Generation::ECOLOGY)), Gen::new(&gen_::Shared::new(1337))];
        let sample: Arr<Arr<i64>> = grid![i64; 2, EcologyBench::COUNT * EcologyBench::st().SCENES.len()];
        for j in 0..EcologyBench::st().SCENES.len() {
            let cx: i32 = (EcologyBench::st().SCENES[j][0] >> 5) - EcologyBench::WIDTH / 2;
            let cz: i32 = (EcologyBench::st().SCENES[j][1] >> 5) - EcologyBench::WIDTH / 2;
            for k in -EcologyBench::COUNT..EcologyBench::COUNT {
                for pass in 0..2 {
                    let i: i32 = pass ^ k & 1;
                    let time: i64 = EcologyBench::chunk(&gen_[i].clone(), cx + floor_mod(k, EcologyBench::WIDTH), cz + floor_div(k, EcologyBench::WIDTH));
                    if k >= 0 { sample[i].set(EcologyBench::COUNT * j + k, time); }
                }
            }
            for i in 0..2 {
                EcologyBench::report(&cat!(cat!(&EcologyBench::st().SCENES[j].clone()), " ", gen_[i].S.generation.get()),
                    &sample[i].clone().copy_of_range(j * EcologyBench::COUNT, (j + 1) * EcologyBench::COUNT));
            }
        }
        for i in 0..2 { EcologyBench::report(&gen_[i].S.generation.get().to_str(), &sample[i]); }
    }
}

