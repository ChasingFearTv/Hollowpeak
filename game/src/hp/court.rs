#[allow(unused_imports)]
use crate::prelude::*;

/// An audience with the ruler of a big town: how the town is doing, what it needs, thanks for a friend, and a way back for somebody who did harm.
pub struct Court;
#[allow(dead_code)]
impl Court {
    /// From this standing on the ruler counts the hero among the friends of the town.
    pub const FRIEND: i32 = 8;
    pub fn talk(g: &Ref<Game>, m: &Ref<Mob>) -> bool {
        let t: Ref<Town> = m.town();
        if m.job() != Job::RULER || t.is_null() { return false; }
        let p: Ref<Player> = g.player.get();
        let you: Str = p.a.person.peek().name.get();
        let key: Str = cat!("friend of ", Settle::key(t.site.x.get(), t.site.z.get()));
        let r: i32 = g.renown(&t.site);
        let l: List<Ref<choice::Answer>> = List::new();
        m.say(1.8);
        if r < 0 {
            let cost: i32 = 45 * -r;
            m.act(Gesture::SHAKE);
            if p.bag.count(Items::PESO) >= cost {
                l.add(choice::Answer::new(&cat!("Pay ", cost, " pesoGems"), &s!("The town forgives you"), &items::Stack::new_2(Items::PESO, cost), Hud::GOLD, &{
                    let p = p.clone();
                    let g = g.clone();
                    let t = t.clone();
                    let m = m.clone();
                    fun!(move || {
                        p.bag.take(Items::PESO, cost);
                        Court::pardon(&g, &t);
                        m.act(Gesture::NOD);
                        g.hud.banner(&s!("Forgiven"), &cat!(t.site.name.get(), " will not speak of it again"));
                    })
                }));
            }
            l.add(choice::Answer::new(&s!("I will make it right"), &s!("Help people here, or wait until they forget"), &Ref::NULL, Hud::TEAL, &{
                let m = m.clone();
                fun!(move || { m.act(Gesture::NOD); })
            }));
            g.menu.choice.ask(m, &m.name.get(), &cat!("I know who you are, ", you, ". My people showed me their bruises.\nWhat was broken costs ", cost,
                " pesoGems. Pay it, and we start again."), &l);
            return true;
        }
        let gift: bool = r >= Court::FRIEND && !g.done.contains(&key);
        if gift {
            l.add(choice::Answer::new(&s!("I am honoured"), &s!("A gift from the house"), &Ref::NULL, Hud::GOLD, &{
                let g = g.clone();
                let key = key.clone();
                let t = t.clone();
                let p = p.clone();
                let m = m.clone();
                fun!(move || {
                    g.done.add(key.clone());
                    let s: Ref<items::Stack> = Loot::prize(&Random::new(t.site.x.get() as i64 * 31 + t.site.z.get() as i64),
                        if g.rnd.next_int_below(5) == 0 { Rarity::LEGENDARY } else { Rarity::VERY_RARE }, 3.);
                    if p.bag.room(&s) {
                        p.bag.add(&s);
                        g.hud.got(&s);
                    } else { g.drop_(&s, m.m.x(), m.m.y() + 1., m.m.z(), 0., 2., 0.); }
                    g.pay(150, m.m.x(), m.m.y() + 1., m.m.z());
                    p.growth.gain(100.);
                    m.act(Gesture::BOW);
                    g.hud.banner(&cat!("Friend of ", t.site.name.get()), &s!("Every door in this town is open to you"));
                    g.sound.ui(&s!("goal"), 0.7, 1.);
                })
            }));
        }
        l.add(choice::Answer::new(&cat!("How is ", t.site.name.get(), " doing?"), &s!("The state of the town"), &Ref::NULL, Hud::TEAL, &{
            let m = m.clone();
            let g = g.clone();
            let t = t.clone();
            fun!(move || {
                m.act(Gesture::EXPLAIN);
                g.menu.read(&t.site.name.get(), &Court::state(&g, &t));
            })
        }));
        l.add(choice::Answer::new(&s!("Can I be of use?"), &s!("What the town needs"), &Ref::NULL, Hud::TEAL, &{
            let g = g.clone();
            let m = m.clone();
            fun!(move || { g.trade(&m); })
        }));
        l.add(choice::Answer::new(&s!("Only paying my respects"), &s!(""), &Ref::NULL, Hud::GOLD, &{
            let p = p.clone();
            let m = m.clone();
            fun!(move || {
                p.a.act(Gesture::BOW);
                m.act(Gesture::NOD);
            })
        }));
        m.act(if gift { Gesture::BOW } else { Gesture::NOD });
        g.menu.choice.ask(m, &m.name.get(), &(if gift {
            cat!("Stand up, ", you, ". Nobody who has done so much for ", t.site.name.get(),
                " kneels in this house.\nI have had something put aside for the day you would come.")
        } else {
            cat!(if g.done.contains(&key) { s!("My friend. Sit, the chair is yours. ") } else { cat!("Welcome to my house, ", you, ". ") },
                m.job().line((m.npc_key() % 7) as i32 + g.day.get(), false, &t.site.name.get()))
        }), &l);
        true
    }
    pub fn pardon(g: &Ref<Game>, t: &Ref<Town>) {
        g.renown_2(&t.site, -g.renown(&t.site));
        for o in g.mobs.iter() {
            if o.town() == *t {
                o.set_trust(max(0., o.trust()));
                if o.target() == g.player.peek().a { o.set_target(&Ref::NULL); }
            }
        }
    }
    /// The ruler's report: true numbers in plain words.
    pub fn state(g: &Ref<Game>, t: &Ref<Town>) -> Str {
        let mut folk: i32 = 0;
        let mut kids: i32 = 0;
        let mut scaled: i32 = 0;
        let mut guards: i32 = 0;
        for n in t.folk().iter() {
            folk += 1;
            let j: Job = Job::of(n[7]);
            if j == Job::CHILD { kids += 1; }
            if j == Job::GUARD { guards += 1; }
            if n[8] >> 20 > 0 { scaled += 1; }
        }
        let s: Text = Text::new();
        s.append(&folk).append(&s!(" people sleep behind these walls, ")).append(&(if kids == 0 { s!("none of them children, which worries me") } else if kids == 1 { s!("one of them a child, who runs the place") } else { cat!(kids, " of them children") })).append(&s!("."));
        if scaled > 0 {
            s.append(&s!(" ")).append(&(if scaled == 1 { s!("One of them has scales") } else { cat!(scaled,
                " of them have scales") })).append(&s!(" and a longer memory than all of us. We made the doors higher."));
        }
        s.append(&s!("\n")).append(&guards).append(&s!(" guards walk the ")).append(&(if t.ward.peek().is_null() { s!("streets") } else if t.ward.peek().level.get() == 2 { s!("wall") } else if t.ward.peek().level.get() == 1 { s!("palisade") } else { s!("fence") })).append(&s!(" at night. "));
        let d: Str = g.delve.word(t, 0);
        s.append(&(if !d.is_null() { d.clone() } else { cat!(t.many(), " come from the ", Watch::of(t.lair.get()), ". They have always come.") }));
        let hurt: List<Arr<i32>> = g.missing(t);
        if !hurt.is_empty() {
            s.append(&s!("\n"));
            {
                let mut i: i32 = 0;
                while i < min(3, hurt.size()) {
                    s.append(&(if i == 0 { s!("") } else { s!(", ") })).append(&t.name_2(&hurt.get(i), 0));
                    i += 1;
                }
            }
            s.append(&(if hurt.size() == 1 { s!(" lies") } else { s!(" lie") })).append(&s!(" at the healer's. I sit there in the evenings, when nobody has to see it."));
        }
        let n: Arr<Str> = g.gossip.towns(t);
        if n.len() > 0 {
            s.append(&s!("\nOur nearest neighbours are ")).append(&(if n.len() == 1 { n[0].clone() } else { cat!(Str::join_arr(&s!(", "),
                &n.copy_of(n.len() - 1)), " and ", n[n.len() - 1].clone()) })).append(&s!("."));
        }
        let r: i32 = g.renown(&t.site);
        s.append(&s!("\n")).append(&(if r >= Court::FRIEND { s!("And you are a friend of this town.") } else if r > 0 { s!("People speak well of you here.") } else { s!("People do not know you yet. That can be changed.") }));
        s.to_str()
    }
}

