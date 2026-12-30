package engine.combat;
import engine.anim.Motion; import engine.anim.Solver; import engine.anim.Moves; import java.util.*;
import static engine.combat.Attack.Limb.*;

/**
 * A way of fighting: how the character stands, guards and moves, and which attacks follow each other. Any weapon kind can list several styles.
 * To add one, copy a block below: write key poses as text and list the attacks. See docs/ENGINE.md for the channel names.
 */
public final class Style {
    public final String name, about; public final double[] ready, guard; public Attack[] light, heavy, sprint, air; public double speed = 1, evade = 1; public boolean dual; private Style(String n, String a, String ready, String guard) { name = n; about = a; this.ready = Motion.parse(Motion.rest(), ready); this.guard = Motion.parse(this.ready, guard); } private Motion.Clip c(String... l) { return new Motion.Clip(ready, l); } /** A recorded move (see engine.anim.Moves). */ private Attack m(String n, double f, double t, double c, String move) { return new Attack(n, Moves.of(move), f, t, c); } private Attack a(String n, double f, double t, double c, String... l) { return new Attack(n, c(l), f, t, c); }
    private Object core; private Solver coreOf;
    /** This style as the solver knows it, or null. */ Object core(Solver o) {
        if (coreOf == o) return core; Attack[][] sets = {light, heavy, sprint, air}; int[] many = new int[4]; var l = new ArrayList<Attack>(); for (int i = 0; i < 4; i++) if (sets[i] != null) { many[i] = sets[i].length; l.addAll(Arrays.asList(sets[i])); } Object[] clips = new Object[l.size()]; double[] n = new double[l.size() * 5];
        for (int i = 0; i < clips.length; i++) { Attack a = l.get(i); clips[i] = o.of(a.clip); n[i * 5] = a.to; n[i * 5 + 1] = a.cancel; n[i * 5 + 2] = a.stamina; n[i * 5 + 3] = a.heavy ? 1 : 0; n[i * 5 + 4] = a.limb == FOOT_L || a.limb == FOOT_R ? 1 : 0; } core = o.style(ready, guard, speed, many, clips, n); coreOf = o; return core;
    }
    private static final LinkedHashMap<String, Style> ALL = new LinkedHashMap<>(); public static Style get(String n) { Style s = ALL.get(n); if (s == null) throw new IllegalArgumentException("no fighting style " + n); return s; } public static Collection<Style> all() { return ALL.values(); } private static Style add(Style s) { ALL.put(s.name, s); return s; }
    static {
        Style s = add(new Style("Wayfarer", "Balanced sword work: wide cuts that end in a leaping blow.", "hy=-.075 hyaw=-.30 cyaw=-.16 cpit=.07 fl=.02,0,.20 flw=.05 fr=-.05,0,-.20 frw=-.7 r=-.33,1.05,.22 b=.18,.75,.62 l=.27,1.12,.26 o=.2,.4,1 er=.12 el=.1", "hy=-.13 r=-.14,1.26,.42 b=.92,.42,-.05 l=.13,1.22,.40 cyaw=.05 er=.3"));
        s.light = new Attack[]{
            s.m("Cleaving cut", .15, .27, .34, "a_cleave"),
            s.m("Returning cut", .11, .23, .30, "a_return").damage(1.05),
            s.m("Rising thrust", .15, .26, .36, "a_third").damage(1.15).step(4.2).sever(.6),
            s.m("Falling star", .30, .42, .58, "a_star").damage(1.7).push(1.8).step(3.4).heavy()};
        s.heavy = new Attack[]{s.m("Whirl", .22, .50, .62, "a_judge").damage(1.6).push(1.5).step(1.5).heavy()};
        s.sprint = new Attack[]{s.m("Gale slash", .16, .30, .40, "a_gale").damage(1.3).step(7).push(1.4)};
        s.air = new Attack[]{s.a("Plunge", .12, 9, 9, "0:", ".14: cpit=.25 hpit=.15 r=-.08,1.32,.32 b=0,-.98,.18 l=.08,1.40,.30 lon=.6 fl=.06,.30,.05 fr=-.05,.42,-.20 flp=.4 frp=.9", "9: ").damage(1.9).push(1.6).step(0)};

        s = add(new Style("Duelist", "Light on the feet: quick thrusts, long lunges, sideways guard.", "hy=-.09 hyaw=-.85 cyaw=-.25 nyaw=.05 fl=.02,0,-.18 flw=1.1 fr=.06,0,.24 frw=-.05 r=-.22,1.18,.42 b=.10,.22,.97 l=.30,1.42,-.30 o=.4,.6,-.2 el=.5 er=.05", "r=-.16,1.20,.40 b=.45,.86,.1 hz=-.06")); s.speed = 1.12; s.evade = 1.2;
        s.light = new Attack[]{s.a("Probe", .10, .18, .24, "0:", ".07: r=-.24,1.18,.20 b=.05,.10,.99", ".13: hyaw=-.6 cyaw=.10 r=-.08,1.32,.76 b=.02,.05,1 hz=.12 fr=.05,0,.40", ".22: r=-.08,1.32,.74", ".44: end").damage(.75).step(3).sever(.4), s.a("Riposte", .10, .19, .26, "0:", ".07: r=-.10,1.10,.20 b=-.15,.05,.98", ".13: hyaw=-.5 cyaw=.25 r=-.02,1.08,.80 b=.05,-.08,1 hz=.15 hy=-.14 fr=.05,0,.44", ".23: r=-.02,1.08,.78", ".46: end").damage(.8).step(3).sever(.4), s.a("Flick cut", .09, .18, .26, "0:", ".07: r=.10,1.38,.30 b=.7,.6,.2 cyaw=.35", ".14: r=-.30,1.28,.62 b=-.45,.10,.88 cyaw=-.35", ".21: r=-.48,1.18,.36 b=-.95,-.1,.2", ".46: end").damage(.85), s.a("Full lunge", .16, .30, .44, "0:", ".12: hy=-.16 hz=-.10 r=-.26,1.16,.12 b=.02,.04,1 l=.28,1.5,-.2", ".21: hyaw=-.35 cyaw=.35 hy=-.32 hz=.34 r=-.04,1.22,.98 b=0,.02,1 l=.42,1.12,-.42 fr=.05,0,.74 fl=.03,0,-.42 flp=.35 cpit=.18", ".36: r=-.04,1.22,.96", ".74: end").damage(1.7).step(7).push(1.2).sever(.6)};
        s.heavy = new Attack[]{s.a("Heartseeker", .34, .46, .64, "0:", ".28: hy=-.22 hz=-.16 hyaw=-1.1 r=-.30,1.38,-.12 b=.06,-.05,1 l=.20,1.36,.42 o=0,0,1", ".38: hyaw=-.3 cyaw=.45 hy=-.34 hz=.40 r=-.02,1.28,1.0 b=0,-.03,1 l=.4,1.1,-.45 fr=.05,0,.80 fl=.03,0,-.45 flp=.4 cpit=.2", ".56: r=-.02,1.28,.98", "1.0: end").damage(2.4).step(9).sever(.8).heavy()}; s.sprint = new Attack[]{s.light[3]}; s.air = Style.get("Wayfarer").air;

        s = add(new Style("Tempest", "Two blades and no pauses: crossing cuts and spins.", "hy=-.13 hyaw=0 cpit=.16 fl=.07,0,.14 flw=.3 fr=-.07,0,-.10 frw=-.4 r=-.30,1.10,.28 b=.25,.25,.93 l=.30,1.10,.30 o=-.25,.25,.93 er=.25 el=.25", "r=-.10,1.28,.42 b=.62,.75,.1 l=.10,1.28,.42 o=-.62,.75,.1")); s.speed = 1.25; s.evade = 1.25; s.dual = true;
        s.light = new Attack[]{s.a("Right fang", .07, .16, .19, "0:", ".06: cyaw=-.55 r=-.42,1.40,.02 b=-.5,.6,-.3", ".12: cyaw=.20 r=-.02,1.22,.58 b=.3,0,.95 hz=.05", ".18: cyaw=.55 r=.30,1.02,.34 b=.95,-.25,.1", ".38: end").damage(.62), s.a("Left fang", .07, .16, .19, "0:", ".06: cyaw=.55 l=.42,1.40,.02 o=.5,.6,-.3", ".12: cyaw=-.20 l=.02,1.22,.58 o=-.3,0,.95 hz=.05", ".18: cyaw=-.55 l=-.30,1.02,.34 o=-.95,-.25,.1", ".38: end").damage(.62).limb(OFFHAND), s.a("Scissor", .10, .20, .26, "0:", ".09: cpit=-.10 r=-.50,1.35,.05 b=-.8,.4,.2 l=.50,1.35,.05 o=.8,.4,.2", ".15: cpit=.25 r=-.02,1.20,.52 b=.35,0,.94 l=.02,1.16,.52 o=-.35,0,.94 hz=.10", ".23: r=.24,1.08,.30 b=.95,-.1,-.1 l=-.24,1.04,.30 o=-.95,-.1,-.1", ".46: end").damage(1.0).step(3), s.m("Twin cyclone", .08, .42, .50, "a_blades").damage(1.25).twice(.26, .42)}; s.heavy = new Attack[]{s.light[3]}; s.sprint = new Attack[]{s.light[2]}; s.air = Style.get("Wayfarer").air;

        s = add(new Style("Colossus", "Great weapons swung with the whole body. Slow, but nothing stays standing.", "hy=-.11 hyaw=-.45 cyaw=-.10 cpit=.10 fl=.05,0,.24 flw=.1 fr=-.08,0,-.24 frw=-.8 r=-.20,1.02,.26 b=-.30,.86,-.30 lon=1 el=.1 er=.2", "r=-.16,1.30,.40 b=.95,.25,.1 hy=-.18")); s.speed = .82; s.evade = .8;
        s.light = new Attack[]{s.m("Felling swing", .30, .46, .62, "a_fell").damage(1.0).push(1.5).step(2.6), s.a("Backswing", .26, .42, .58, "0: hyaw=.6 cyaw=.8 r=.40,1.08,.12 b=.72,.05,-.70", ".18: hyaw=.75 cyaw=.9 r=.38,1.20,-.02 b=.60,.30,-.74", ".30: hyaw=.1 cyaw=0 r=.02,1.16,.56 b=.15,.05,.98 hz=.10 fl=.05,0,.36", ".40: hyaw=-.6 cyaw=-.7 r=-.48,1.20,.26 b=-.95,.12,.20", ".56: hyaw=-.7 cyaw=-.8 r=-.46,1.25,.02 b=-.72,.25,-.64", "1.0: end").damage(1.1).push(1.6).step(2.6), s.a("Earthbreaker", .42, .54, .78, "0:", ".30: cpit=-.32 hpit=-.06 hyaw=-.1 cyaw=0 r=-.08,1.88,-.10 b=0,.10,-.99 hy=.03 fl=.04,.12,.30 hz=-.05", ".40: cpit=.10 r=-.05,1.72,.36 b=0,.75,.65", ".48: cpit=.62 hpit=.10 hy=-.30 r=-.02,.88,.62 b=0,-.42,.90 fl=.05,0,.42 fr=-.08,0,-.30 frp=.4 hz=.14", ".74: r=-.02,.86,.60 b=0,-.44,.89", "1.25: end").damage(1.8).push(2.4).step(3).heavy()};
        s.heavy = new Attack[]{s.m("Avalanche", .34, .86, 1.05, "a_axespin").damage(1.7).push(2.2).step(2.4).heavy().twice(.62, .88)}; s.sprint = new Attack[]{s.light[2]}; s.air = new Attack[]{s.a("Meteor", .16, 9, 9, "0:", ".16: cpit=-.25 r=-.05,1.80,.0 b=0,.3,-.95 fl=.05,.3,.05 fr=-.05,.4,-.15 frp=.8", ".30: cpit=.35 r=-.03,1.20,.58 b=0,-.55,.83", "9:").damage(2.4).push(2.6).step(0)};

        s = add(new Style("Longreach", "Spears, staves and scythes: keep them at a distance, sweep when they get close.", "hy=-.11 hyaw=-.75 cyaw=-.10 nyaw=.05 fl=.05,0,.26 flw=.0 fr=-.06,0,-.24 frw=-1.0 r=-.22,1.06,-.04 b=.12,.06,.99 lon=1 er=.35 el=.05", "r=-.20,1.20,.30 b=.92,.38,.1")); s.speed = 1.0;
        s.light = new Attack[]{s.a("Jab", .14, .24, .32, "0:", ".10: r=-.24,1.10,-.26 b=.10,.04,.99 cyaw=-.30 hz=-.05", ".18: hyaw=-.35 cyaw=.20 r=-.10,1.16,.44 b=.06,.04,1 hz=.14 fl=.05,0,.42", ".28: r=-.10,1.16,.42", ".54: end").damage(.9).step(3).sever(.5), s.a("High jab", .13, .23, .32, "0:", ".10: r=-.24,1.24,-.24 b=.08,.12,.99 cyaw=-.35", ".17: hyaw=-.3 cyaw=.25 r=-.08,1.36,.46 b=.04,.06,1 hz=.16 fl=.05,0,.44", ".27: r=-.08,1.36,.44", ".54: end").damage(.95).step(3).sever(.5), s.a("Low sweep", .20, .38, .48, "0:", ".15: hyaw=-1.1 cyaw=-.55 r=-.36,.98,-.05 b=-.75,-.30,.55 hy=-.24", ".27: hyaw=-.1 cyaw=.05 r=-.10,.92,.36 b=0,-.40,.92 hy=-.28", ".38: hyaw=.5 cyaw=.5 r=.16,.95,.26 b=.92,-.30,.2", ".76: end").damage(1.1).push(1.5).step(1.5)}; s.heavy = new Attack[]{s.a("Skyfall sweep", .32, .56, .74, "0:", ".24: hyaw=-.9 cyaw=-.5 r=-.24,1.72,-.10 b=-.55,.25,-.80 hy=-.05", ".40: hyaw=.1 cyaw=.1 r=-.06,1.42,.40 b=.0,.15,.99 hy=-.2 fl=.05,0,.44", ".54: hyaw=.7 cyaw=.6 r=.25,.98,.24 b=.9,-.38,.1 hy=-.26", "1.1: end").damage(1.8).push(1.8).step(3).heavy()}; s.sprint = new Attack[]{new Attack("Charge", s.light[0].clip, .12, .30, .40).damage(1.5).step(8).push(1.6)}; s.air = Style.get("Wayfarer").air;

        s = add(new Style("Ravager", "One-handed axes and maces: brutal chops with the shield arm out.", "hy=-.10 hyaw=-.40 cyaw=-.15 cpit=.12 fl=.05,0,.20 flw=.1 fr=-.07,0,-.22 frw=-.8 r=-.36,1.18,.12 b=.05,.92,.20 l=.24,1.16,.34 o=0,.6,.7 er=.3 el=.3", "l=.06,1.30,.44 r=-.34,1.10,.10 hy=-.15 cyaw=-.35")); s.speed = .95;
        s.light = new Attack[]{s.m("Hack", .18, .30, .38, "a_hack").damage(1.1).sever(1.4), s.m("Cross chop", .16, .28, .36, "a_cross").damage(1.15).sever(1.4), s.a("Skullsplitter", .30, .42, .56, "0:", ".20: hy=.02 cpit=-.25 r=-.12,1.86,-.10 b=0,.20,-.97 l=.05,1.78,-.02 lon=.8", ".34: hy=-.27 cpit=.52 r=-.03,1.0,.62 b=0,-.20,.97 lon=.9 fl=.05,0,.38 frp=.4 hz=.12", ".52: r=-.03,.94,.58", ".92: end").damage(1.75).push(1.7).sever(1.8).step(3).heavy()}; s.heavy = new Attack[]{s.light[2]}; s.sprint = new Attack[]{new Attack("Bull rush", s.light[0].clip, .14, .32, .42).damage(1.5).step(7.5).push(2)}; s.air = Style.get("Wayfarer").air;

        s = add(new Style("Brawler", "Bare fists: jabs, hooks and an uppercut that lifts.", "hy=-.10 hyaw=-.45 cyaw=-.10 cpit=.14 fl=.04,0,.18 flw=.0 fr=-.05,0,-.20 frw=-.8 r=-.16,1.34,.24 l=.12,1.38,.36 b=0,.9,.4 o=0,.9,.4 er=.1 el=.1", "r=-.09,1.50,.24 l=.09,1.50,.26 cpit=.24 hy=-.15")); s.speed = 1.15; s.evade = 1.15;
        s.light = new Attack[]{s.m("Jab", .06, .13, .16, "p_jab").damage(.55).limb(FIST_L), s.m("Cross", .09, .17, .22, "p_cross").damage(.8).limb(FIST_R).step(3), s.m("Hook", .11, .20, .26, "p_hook").damage(.95).limb(FIST_L).push(1.3), s.m("Uppercut", .16, .26, .38, "p_upper").damage(1.4).limb(FIST_R).push(1.4).lift(5).step(3)};
        s.heavy = new Attack[]{s.a("Hammer fist", .26, .38, .54, "0:", ".20: cpit=-.25 r=-.08,1.88,-.05 l=.08,1.88,-.05 hy=.02", ".31: cpit=.55 r=-.05,1.02,.56 l=.05,1.02,.56 hy=-.26 hz=.10 fl=.05,0,.34", ".48: r=-.05,.96,.52 l=.05,.96,.52", ".84: end").damage(1.8).limb(FIST_R).push(2).heavy()}; s.sprint = new Attack[]{new Attack("Flying cross", s.light[1].clip, .08, .20, .30).damage(1.4).limb(FIST_R).step(8).push(1.8)}; s.air = new Attack[]{s.a("Drop kick", .10, 9, 9, "0:", ".14: hpit=-.45 cpit=.30 fl=.05,.42,.62 fr=-.05,.20,-.10 flp=-.5 frp=.8 r=-.45,1.2,-.1 l=.45,1.2,-.1", "9:").damage(1.4).limb(FOOT_L).push(1.8).step(0)};

        s = add(new Style("Crane", "Open-handed kicking art: snaps, roundhouses and a spinning heel.", "hy=-.06 hyaw=-.60 cyaw=-.05 fl=.03,0,.16 flw=.05 fr=-.04,0,-.18 frw=-1.0 flp=.2 r=-.22,1.22,.20 l=.14,1.36,.42 b=0,.5,.8 o=0,.6,.8 er=.4 el=.2", "r=-.05,1.36,.34 l=.12,1.24,.42 hz=-.06")); s.speed = 1.1; s.evade = 1.3;
        s.light = new Attack[]{s.a("Snap kick", .12, .21, .27, "0:", ".08: fr=.0,.42,.18 frp=.9 hz=-.03 cpit=-.05", ".15: fr=.06,.78,.80 frp=.1 hpit=-.18 cpit=.10 hz=.04 l=.32,1.30,.20 r=-.40,1.10,-.05", ".22: fr=.04,.50,.35 frp=.8", ".44: end").damage(.85).limb(FOOT_R).push(1.2), s.m("Roundhouse", .15, .28, .38, "k_round").damage(1.15).limb(FOOT_R).push(1.6).step(2.4), s.a("Palm strike", .10, .19, .25, "0:", ".07: cyaw=.35 l=.18,1.25,.12", ".13: hyaw=-.75 cyaw=-.45 l=.02,1.40,.76 o=0,1,.1 hz=.13 fl=.03,0,.34", ".20: l=.02,1.40,.74", ".42: end").damage(.9).limb(FIST_L).push(1.8), s.m("Spinning heel", .23, .40, .52, "k_spin").damage(1.7).limb(FOOT_L).push(2.2).step(3).lift(2)}; s.heavy = new Attack[]{s.m("Axe kick", .18, .34, .48, "k_high").damage(1.9).limb(FOOT_L).push(1.7).heavy()}; s.sprint = new Attack[]{s.m("Flying side kick", .12, .30, .44, "k_fly").damage(1.5).limb(FOOT_L).step(8.5).push(2.2)}; s.air = Style.get("Brawler").air;

        s = add(new Style("Gunslinger", "One hand on the trigger, feet always moving.", "hy=-.05 hyaw=-.55 cyaw=-.05 fl=.02,0,.14 fr=-.04,0,-.16 frw=-.9 r=-.12,1.40,.56 b=0,0,1 l=.26,1.02,.12 er=.1", "r=-.14,1.30,.30 b=.5,.8,.3")); s.light = Style.get("Brawler").light; s.heavy = new Attack[]{s.a("Pistol whip", .14, .24, .32, "0:", ".10: cyaw=-.5 r=-.36,1.6,.0 b=0,.8,-.5", ".18: cyaw=.3 r=.0,1.25,.6 b=.3,.1,.9 hz=.08", ".5: end").damage(.9)}; s.sprint = s.heavy; s.air = Style.get("Brawler").air; s.evade = 1.2;
        s = add(new Style("Marksman", "Stock to the shoulder, both hands steady.", "hy=-.07 hyaw=-.70 cyaw=.05 cpit=.06 fl=.04,0,.20 fr=-.05,0,-.20 frw=-1.0 r=-.12,1.34,.24 b=0,0,1 lon=1 er=.45 el=-.05", "r=-.14,1.20,.26 b=.7,.7,.1")); s.light = Style.get("Brawler").light; s.heavy = new Attack[]{s.a("Stock strike", .16, .26, .36, "0:", ".12: cyaw=-.4 r=-.26,1.26,.05 b=.5,.75,.2", ".20: cyaw=.35 r=.02,1.30,.52 b=.85,.45,.0 hz=.10", ".56: end").damage(1).push(1.6)}; s.sprint = s.heavy; s.air = Style.get("Brawler").air;
        Style great=get("Colossus"), pole=get("Longreach"), axe=get("Ravager");
        s=school("Stonehook","A compact overhead pick strike and a cross chop.",axe,.98);
        s.light=new Attack[]{axe.light[2],axe.light[1]};
        s.heavy=new Attack[]{great.light[2]};
        s=school("Quake","Drive the hammer straight down and brace for the impact.",great,.91);
        Attack slam=s.a("Fault line",.32,.52,.75,"0:",".18: hy=.02 cpit=-.2 r=-.12,1.76,.15 b=0,.95,-.3",
            ".30: r=-.04,1.87,.02 b=0,.25,-.97 cpit=-.3",".39: hy=-.12 r=-.02,1.26,.56 b=0,.1,1 cpit=.28",
            ".49: hy=-.32 cpit=.63 r=-.03,.67,.51 b=0,-.54,.84 hz=.16 fl=.06,0,.35",
            ".67: hy=-.28 cpit=.52 r=-.03,.72,.48 b=0,-.5,.86","1.08: end").heavy().damage(2.05).push(2.65).step(2);
        s.light=new Attack[]{great.light[2],great.light[1],slam}; s.heavy=new Attack[]{slam};
        s=school("Timberfall","A diagonal cleave followed by a returning hook.",great,.89);
        s.light=new Attack[]{great.light[0],great.light[2],great.light[1]};
        s.heavy=new Attack[]{s.a("Split oak",.26,.51,.67,"0:",".22: hyaw=-.96 r=-.39,1.68,.02 b=-.62,.72,-.3",
            ".36: hyaw=0 cpit=.21 r=-.06,1.17,.53 b=.08,-.20,.97 hz=.13",
            ".49: hyaw=.83 r=.29,.69,.34 b=.82,-.54,.19 hy=-.23 cpit=.36",".99: end").heavy().damage(1.95).sever(2).push(1.8).step(3)};
        s=school("Iron guard","Short rising mace blows and a shield-side counter.",axe,.99);
        Attack rise=s.a("Chin breaker",.13,.32,.45,"0:",".10: hy=-.23 r=-.4,.77,.18 b=-.3,-.85,.4",
            ".21: r=-.19,1.03,.57 b=.06,.08,1 hz=.1",".30: r=-.14,1.53,.44 b=.12,.9,.41 cpit=-.19",".68: end").damage(1.12).push(1.6).step(2);
        s.light=new Attack[]{rise,axe.light[1],axe.light[0]}; s.heavy=new Attack[]{axe.light[2]};
        s=school("Orbit","Wind the flail high and whip the weight across the guard.",axe,.94);
        Attack whip=s.a("Roundhouse",.23,.47,.55,"0:",".10: r=-.42,1.61,.14 b=-.95,.26,0",
            ".19: r=-.26,1.76,.05 b=.42,.4,-.81 cyaw=-.69",".28: r=-.52,1.46,.23 b=-.96,.05,.18",
            ".36: r=-.06,1.22,.54 b=.20,-.28,.94",".46: r=.31,1.07,.37 b=.9,-.38,.2 cyaw=.67",".83: end").damage(1.36).push(1.7).step(2);
        s.light=new Attack[]{whip,axe.light[1]}; s.heavy=new Attack[]{whip,axe.light[2]};
        s=school("Spade","A low scoop and a short thrust with the flat of the blade.",pole,.97);
        s.light=new Attack[]{rise,pole.light[0]}; s.heavy=new Attack[]{pole.light[2]};
        s=school("Willow","Fast staff sweeps, a jab and a rising strike.",pole,1.13);
        s.light=new Attack[]{pole.light[2],pole.light[0],rise}; s.heavy=new Attack[]{pole.heavy[0],great.light[1]};
        s=school("Reaper","Wide scythe hooks pull back across the knees.",pole,.97);
        Attack reap=s.a("Harvest",.18,.44,.55,"0:",".14: hyaw=1.1 cyaw=.37 r=.26,1.26,.36 b=.88,-.1,.45",
            ".31: hyaw=.08 r=-.02,.94,.52 b=.02,-.39,.91 hy=-.18",".42: hyaw=-.95 cyaw=-.5 r=-.42,.88,.05 b=-.88,-.3,.4",".88: end").sever(1.6).damage(1.24).step(2);
        s.light=new Attack[]{reap,pole.light[2]}; s.heavy=new Attack[]{great.heavy[0]};
        s=school("Vanguard","Halberd thrusts lead into a hooking slash and an overhead chop.",pole,.96);
        s.light=new Attack[]{pole.light[1],reap,great.light[2]}; s.heavy=new Attack[]{great.light[2],pole.heavy[0]};
        s=school("Breach","Brace the scattergun low and shove with the stock.",get("Marksman"),.95);
        s.ready[Motion.RY]=1.15; s.ready[Motion.HY]=-.14;
        s.heavy=new Attack[]{s.a("Door knocker",.14,.28,.37,"0:",".11: r=-.23,1.13,.02 b=.94,.3,.15",
            ".21: r=-.12,1.19,.53 b=.97,.15,.14 hz=.16 cpit=.18",".59: end").damage(1.2).push(2.15).step(3)};
    }
    /** Whole-body moves every style shares. */
    private static Style school(String name,String about,Style base,double speed) {
        Style s=add(new Style(name,about,"",""));
        System.arraycopy(base.ready,0,s.ready,0,s.ready.length);
        System.arraycopy(base.guard,0,s.guard,0,s.guard.length);
        s.light=base.light; s.heavy=base.heavy; s.sprint=base.sprint; s.air=base.air;
        s.speed=speed; s.evade=base.evade;
        return s;
    }
    public static final Motion.Clip ROLL = new Motion.Clip(Motion.rest(), "0:", ".07: hy=-.34 hpit=.7 cpit=.7 tuck=.7 npit=.4", ".20: hy=-.60 hpit=3.0 cpit=.95 tuck=1", ".34: hy=-.56 hpit=5.2 tuck=1", ".45: hy=-.30 hpit=6.283 cpit=.5 tuck=.35", ".60: hy=0 hpit=6.283 cpit=0 tuck=0"), SIDESTEP = new Motion.Clip(Motion.rest(), "0:", ".08: hy=-.16 crol=.25 hrol=.12 fl=.20,.10,0 fr=-.02,.05,0", ".18: hy=-.05 fl=.10,.14,0 fr=-.15,.12,0", ".30: hy=-.17 fl=.10,0,.05 fr=-.10,0,-.05 crol=-.1", ".42: end"),
        FLINCH = Moves.of("flinch"), STAGGER = Moves.of("stagger"),
        EAT = new Motion.Clip(Motion.rest(), "0:", ".15: r=-.05,1.45,.20 b=.2,.8,.3 rs=pinch er=.2 npit=.12", ".32: r=-.07,1.41,.22", ".48: r=-.05,1.45,.20", ".64: r=-.07,1.41,.22", ".9: end"), PULL = new Motion.Clip(Motion.rest(), "0: l=.22,1.62,.34 r=-.22,1.62,.34 ls=claw rs=claw el=.25 er=.25 npit=-.3 fl=.08,.30,.18 fr=-.08,.14,.18 flp=-.3 frp=-.3", ".16: l=.23,1.34,.38 r=-.23,1.34,.38 lf=-.1,0,1 rf=.1,0,1 lp=0,-1,0 rp=0,-1,0 ls=open rs=open cpit=.12 npit=-.15 fl=.09,.12,.12 fr=-.09,.34,.20", ".34: l=.25,.86,.30 r=-.25,.86,.30 lf=-.1,0,1 rf=.1,0,1 lp=0,-1,0 rp=0,-1,0 el=.5 er=.5 cpit=.50 hpit=.12 hy=-.08 hz=-.08 npit=-.25 fr=-.12,.42,.34 fl=.09,.02,-.10 flp=.5", ".50: l=.27,.66,.34 r=-.22,.80,.30 lf=-.1,0,1 lp=0,-1,0 ls=open cpit=.46 hpit=.10 hy=-.26 hz=.02 fr=-.10,.0,.26 fl=.10,.22,-.26 flp=.7", ".72: end"), PLACE = new Motion.Clip(Motion.rest(), "0: rs=hold", ".07: rs=open r=-.10,1.18,.62 b=0,.2,1 cyaw=.25 cpit=.10", ".24: end"), 
        MINE = new Motion.Clip(Motion.rest(), "0: hy=-.05 r=-.22,1.10,.26 b=0,.8,.5 lon=.8 cyaw=-.1", ".14: cyaw=-.45 cpit=-.12 r=-.20,1.66,.0 b=-.1,.72,-.68 lon=1 hy=-.02", ".27: cyaw=.10 cpit=.30 r=-.06,1.16,.52 b=.05,-.05,1 lon=1 hy=-.10 hz=.04", ".33: r=-.07,1.20,.50 b=.05,.05,1", ".52: hy=-.05 cyaw=-.1 cpit=0 r=-.22,1.10,.26 b=0,.8,.5 lon=.8 hz=0"), CHOP = new Motion.Clip(Motion.rest(), "0: hy=-.07 r=-.20,1.10,.28 b=0,.7,.6 lon=.8 fl=.05,0,.12 fr=-.06,0,-.12", ".15: cyaw=-.80 hyaw=-.30 r=-.36,1.32,-.08 b=-.65,.45,-.55 lon=1", ".28: cyaw=.15 hyaw=.10 r=-.05,1.18,.54 b=.10,.0,1 hz=.05 hy=-.12", ".34: r=-.07,1.19,.52", ".56: hyaw=0 cyaw=0 r=-.20,1.10,.28 b=0,.7,.6 lon=.8 hz=0 hy=-.07"), DIG = new Motion.Clip(Motion.rest(), "0: r=-.16,1.05,.20 b=.1,-.7,.7 lon=1 hy=-.06", ".14: r=-.18,1.24,.12 b=.1,-.75,.62 hy=-.02", ".26: r=-.12,.80,.38 b=.05,-.85,.5 cpit=.40 hy=-.18", ".40: r=-.20,1.10,.30 b=.25,-.15,.95 cpit=.1 cyaw=-.3", ".60: r=-.16,1.05,.20 b=.1,-.7,.7 cyaw=0 cpit=0 hy=-.06"),
        CAST = Moves.of("c_push"), CASTUP = Moves.of("c_slam"),
        GRAB = new Motion.Clip(Motion.rest(), "0:", ".08: rs=open", ".16: hy=-.30 cpit=.55 r=-.12,.62,.38 rf=.05,-.75,.65 rp=.35,-.5,-.6 rs=claw", ".22: rs=fist", ".40: end");
}
