#[allow(unused_imports)]
use crate::prelude::*;

/// Two bodies for ArmTest: everything in the middle, and arms and biceps at their largest.
pub struct ArmBody;
#[allow(dead_code)]
impl ArmBody {
    pub fn run(b: &Fun<dyn Fn(&Ref<Rig>, &Arr<Arr<f64>>, &Arr<Arr<f64>>, &Arr<Arr<f64>>)>) {
        let r: Ref<Rig> = Cast::st().HERO.rig();
        for i in 0..2 {
            let p: Ref<Person> = Person::new();
            p.female.set(false);
            if i == 1 { p.part.set(Person::ARMS, p.part.put(Person::BICEPS, p.part.put(Person::MUSCLE, 1.))); }
            println!("{}", &(if i == 0 { s!("ordinary arms") } else { s!("the biggest arms") }));
            (b)(&r, &p.girth(&r), &p.shape(&r), &p.joints(&r));
        }
    }
}

