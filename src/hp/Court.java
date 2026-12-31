package hp;

import engine.anim.*;
import java.util.*;

/** An audience with the ruler of a big town: how the town is doing, what it needs, thanks for a friend, and a way back for somebody who did harm. */
final class Court {
    private Court() { }
    /** From this standing on the ruler counts the hero among the friends of the town. */ static final int FRIEND = 8;

    static boolean talk(Game g, Mob m) {
        Town t = m.town(); if (m.job() != Job.RULER || t == null) return false; Player p = g.player; String you = p.a.person.name, key = "friend of " + Settle.key(t.site.x, t.site.z); int r = g.renown(t.site); List<Choice.Answer> l = new ArrayList<>(); m.say(1.8);
        if (r < 0) {
            int cost = 45 * -r; m.act(Gesture.SHAKE); if (p.bag.count(Items.PESO) >= cost) l.add(new Choice.Answer("Pay " + cost + " pesoGems", "The town forgives you", new Items.Stack(Items.PESO, cost), Hud.GOLD, () -> { p.bag.take(Items.PESO, cost); pardon(g, t); m.act(Gesture.NOD); g.hud.banner("Forgiven", t.site.name + " will not speak of it again"); }));
            l.add(new Choice.Answer("I will make it right", "Help people here, or wait until they forget", null, Hud.TEAL, () -> m.act(Gesture.NOD))); g.menu.choice.ask(m, m.name, "I know who you are, " + you + ". My people showed me their bruises.\nWhat was broken costs " + cost + " pesoGems. Pay it, and we start again.", l); return true;
        }
        boolean gift = r >= FRIEND && !g.done.contains(key); if (gift) l.add(new Choice.Answer("I am honoured", "A gift from the house", null, Hud.GOLD, () -> { g.done.add(key); Items.Stack s = Loot.prize(new Random(t.site.x * 31L + t.site.z), g.rnd.nextInt(5) == 0 ? Rarity.LEGENDARY : Rarity.VERY_RARE, 3); if (p.bag.room(s)) { p.bag.add(s); g.hud.got(s); } else g.drop(s, m.m.x(), m.m.y() + 1, m.m.z(), 0, 2, 0); g.pay(150, m.m.x(), m.m.y() + 1, m.m.z()); p.growth.gain(100); m.act(Gesture.BOW); g.hud.banner("Friend of " + t.site.name, "Every door in this town is open to you"); g.sound.ui("goal", .7, 1); }));
        l.add(new Choice.Answer("How is " + t.site.name + " doing?", "The state of the town", null, Hud.TEAL, () -> { m.act(Gesture.EXPLAIN); g.menu.read(t.site.name, state(g, t)); })); l.add(new Choice.Answer("Can I be of use?", "What the town needs", null, Hud.TEAL, () -> g.trade(m))); l.add(new Choice.Answer("Only paying my respects", "", null, Hud.GOLD, () -> { p.a.act(Gesture.BOW); m.act(Gesture.NOD); }));
        m.act(gift ? Gesture.BOW : Gesture.NOD); g.menu.choice.ask(m, m.name, gift ? "Stand up, " + you + ". Nobody who has done so much for " + t.site.name + " kneels in this house.\nI have had something put aside for the day you would come." : (g.done.contains(key) ? "My friend. Sit, the chair is yours. " : "Welcome to my house, " + you + ". ") + m.job().line((int) (m.npcKey() % 7) + g.day, false, t.site.name), l); return true;
    }
    private static void pardon(Game g, Town t) { g.renown(t.site, -g.renown(t.site)); for (Mob o : g.mobs) if (o.town() == t) { o.trust(Math.max(0, o.trust())); if (o.target() == g.player.a) o.target(null); } }

    /** The ruler's report: true numbers in plain words. */
    static String state(Game g, Town t) {
        int folk = 0, kids = 0, scaled = 0, guards = 0; for (int[] n : t.folk()) { folk++; Job j = Job.of(n[7]); if (j == Job.CHILD) kids++; if (j == Job.GUARD) guards++; if (n[8] >> 20 > 0) scaled++; } StringBuilder s = new StringBuilder(); s.append(folk).append(" people sleep behind these walls, ").append(kids == 0 ? "none of them children, which worries me" : kids == 1 ? "one of them a child, who runs the place" : kids + " of them children").append(".");
        if (scaled > 0) s.append(" ").append(scaled == 1 ? "One of them has scales" : scaled + " of them have scales").append(" and a longer memory than all of us. We made the doors higher.");
        s.append("\n").append(guards).append(" guards walk the ").append(t.ward == null ? "streets" : t.ward.level == 2 ? "wall" : t.ward.level == 1 ? "palisade" : "fence").append(" at night. "); String d = g.delve.word(t, 0); s.append(d != null ? d : t.many() + " come from the " + Watch.of(t.lair) + ". They have always come.");
        List<int[]> hurt = g.missing(t); if (!hurt.isEmpty()) { s.append("\n"); for (int i = 0; i < Math.min(3, hurt.size()); i++) s.append(i == 0 ? "" : ", ").append(t.name(hurt.get(i), 0)); s.append(hurt.size() == 1 ? " lies" : " lie").append(" at the healer's. I sit there in the evenings, when nobody has to see it."); }
        String[] n = g.gossip.towns(t); if (n.length > 0) s.append("\nOur nearest neighbours are ").append(n.length == 1 ? n[0] : String.join(", ", Arrays.copyOf(n, n.length - 1)) + " and " + n[n.length - 1]).append("."); int r = g.renown(t.site); s.append("\n").append(r >= FRIEND ? "And you are a friend of this town." : r > 0 ? "People speak well of you here." : "People do not know you yet. That can be changed."); return s.toString();
    }
}
