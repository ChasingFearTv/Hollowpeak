package hp;

import java.util.*;

/**
 * What people tell each other. Every town has its own talk: rumours of the day about real people who live there, the land
 * around, the ruler, the neighbours, whoever got hurt, and what the hero has done. Words in braces stand for names.
 */
final class Gossip {
    private final Game g; private final Random rnd = new Random(); private final ArrayDeque<String> said = new ArrayDeque<>(); private final Map<Long, String[]> near = new HashMap<>();
    private long dayKey = -1; private List<List<String>> today = List.of();
    Gossip(Game g) { this.g = g; }

    /** Talk of the region, in the order of the styles: market town, stone town, timber hold, oasis, garden town, reed village, camp, elder grove. */
    private static final String[][] LAND = {
        {"The market smelled of plums all week.", "Three carts went through before noon. One of them did not pay.", "Somebody let the geese into the tax office. I say thank them.", "The hay is in, and nobody lost a finger this year.", "They want to paint the bell red. Red!", "Prices went up again. Even the turnips look proud."},
        {"The quarry sang last night. Old stone does that before the frost.", "Another wall is leaning. We build them straight, and the hill disagrees.", "They found stairs under the cellar. Going down. Nobody has counted them yet.", "The mortar froze in the bucket. In the kitchen!", "Every stone here has been somebody's doorstep before.", "My roof has more moss than my garden."},
        {"The woodpile is lower than it should be by now.", "Bear tracks behind the smokehouse. Big ones. Polite ones, they went around the fence.", "The old pine came down at last. It missed three houses out of kindness.", "Whoever snores on the north side: the snow comes off the roofs because of you.", "They brewed the dark one again. Two people are still asleep.", "The wolves were quiet. I like it better when they complain."},
        {"The well tasted of iron today. The deep water is coming up.", "The wind moved a whole dune. My cousin's fence is somewhere inside.", "A caravan came in with one camel too many. Nobody knows whose it is.", "The dates are sweet this year. That means a dry one is coming.", "Sand in the bread again. We call it seasoning.", "Somebody heard singing from under the sand. Everybody else heard the wind."},
        {"The first blossom fell on the bridge. That is good luck, if you leave it there.", "The koi know who feeds them. They are ignoring me now.", "Somebody raked the gravel garden into the shape of a duck. The gardener is thinking about it.", "The tea is better when it rains. So I am told. By people who sell umbrellas.", "They hung new lanterns. The moths had a meeting.", "The poem on the gate has a new last line. Nobody will say who wrote it."},
        {"The water stands a hand higher than last week.", "The eels are back. So are the people who tell you how big theirs was.", "A boat came home by itself. With fish in it. We ate them, and nobody talks about it.", "My floor grows mushrooms. My guests think it is on purpose.", "The frogs stopped all at once last night. I counted to ten before they went on.", "Fog until noon. I said good morning to a post."},
        {"The herd wants to move. You can hear it in how they chew.", "Somebody's tent went over the hill in the wind, with the pot still in it.", "The grass is bent to the east. Riders, I say. Wind, says everybody else.", "The foals are up already, and faster than the children.", "We should not stay another winter. We say that every winter.", "The sky was so big last night that I went back inside."},
        {"The old tree has dropped a branch. It pointed at the hall. Make of that what you like.", "The lights were out between the roots again. I left them some bread.", "Somebody carved a name into the ancient wood. By morning it had closed over it.", "The deer walked right through the square. They looked as if they were counting us.", "The moss says rain. The moss is always right.", "I dreamed of the tree again. So did you, did you not? Everybody did."}};
    /** Talk about people: {a} and {b} live here, {j} and {k} are their trades, {t} is the town, {n} the next one. By topic: joke, gossip, bad news, business, quarrel, something sweet, plans. */
    private static final String[][] PEOPLE = {
        {"{a} fell into the trough again. Third time this month. The horse has started waiting for it.", "{a} tried to teach the hen to stay. The hen taught {a} to leave.", "Never ask {a} for the short version. There is none.", "{a} bowed to a scarecrow yesterday. In my opinion it was the right thing to do."},
        {"{a} was seen at {b}'s door. With flowers. The good ones.", "{a} has not slept at home since the full moon, and says it is the roof.", "They say {a} has a chest under the floor, and not a word about what is in it.", "{b} told {a} something, and now {a} will not look at the well.", "{a} the {j} and {b} the {k}. Mark my words.", "{a} came home from {n} with new boots and no story."},
        {"{a}'s back is bad again. I carry the water over in the mornings.", "{b} lost the good knife, the one from {b}'s mother. We are all looking.", "It is quiet at {a}'s place. Too quiet. I will knock later.", "{a} got a letter from {n}, read it twice and put it in the fire."},
        {"{a} wants twice the price. {b} will pay it, too.", "If {a} the {j} gets the new tools, I want the old ones.", "{b} owes me two sacks, and I owe {a} three. We should all just meet.", "They need hands in {n}. Good pay, bad beds."},
        {"{a} moved the fence. By a foot! In the night!", "Do not start with {b}. I have said what I have to say about {b}.", "{a} says I snore. From across the street!", "{b} the {k} promised it for yesterday. It has been yesterday for a week."},
        {"I made too much. Take some home, and take some to {a}.", "{a} mended my gate and said nothing. I only saw it this morning.", "Sit with us tonight. {b} is bringing the big pot.", "You look tired. Go home, I will finish this for you."},
        {"{a} wants to plant a tree on the square. I said I would dig.", "We should build a bench where {b} always stands.", "{a} and I are walking to {n} when the weather holds.", "Next feast day {b} cooks. Bring something, in case."}};
    private static final String[] RULER = {"{r} walked through the streets alone last night. Just looking at the windows.", "{r} paid for the new roof out of the family silver. I saw the empty shelf.", "They argued until midnight up at the manor. The candles were out before the voices.", "{r} asked my name. And remembered it!", "{r} wants to lower the gate toll. The guards are pretending to be sad.", "The terrace at the manor has new shrubs. The old ones heard too much."};
    private static final String[] BOTH = {"The scaled ones pay in warm stones. I have stopped asking, my bed has never been better.", "{l} says our doors are for children. So we made the door higher.", "{l} taught my youngest to count in their tongue. Now the dog is a number.", "Under their mountain they have a waterfall inside a house. {l} told me, and {l} does not joke.", "It took a winter until {l} sat at our table. Now there is a chair for the tail."};
    private static final String[] SCALED = {"The upstairs folk cook everything twice. Once is for the smell.", "{a} knocked before coming in. They are learning.", "I miss the falls. But here they have rain, and nobody even built it.", "I asked {a} why they shake hands. They did not know either.", "They put a roof over a warm place, and then a fire under the roof. Clever."};
    private static final String[] DEEP = {"The water spoke lower today. It has rained up there.", "{a} counted the lamps, and there is one more than yesterday.", "The kiln wants feeding. It has eaten all the slow wood.", "Somebody sang down the well. I sang back. Now we wait.", "{b} brought a leaf from above. It is dying very beautifully.", "The rock moved a finger's width this year. It is in no hurry, and neither are we.", "{a} traded three beads for a hat. Nobody has the heart to say it.", "The young ones want to see snow. I told them: it is stone that gave up."};

    // ------------------------------------------------------------ choosing the words
    /** A rumour for this conversation, or null to use one of the lines that have been recorded. */
    String tell(Mob m, Mob o, int topic) {
        if (m.life == null) return null; if (m.life.town == null && m.life.place == null) return null; if (rnd.nextInt(10) < 3) return null; List<String> l = new ArrayList<>(); Town t = m.life.town;
        if (topic == 5) l.addAll(day(m).get(5)); else { if (t != null && topic < 3 && rnd.nextInt(10) < 4) news(t, l); if (l.isEmpty()) { l.addAll(day(m).get(topic)); if (topic == 1 || topic == 6 || topic == 2) l.addAll(day(m).get(7)); if (topic == 0 || topic == 1) l.addAll(day(m).get(8)); } }
        l.removeIf(s -> said.contains(s) || s.contains(m.name) || o != null && s.contains(o.name)); if (l.isEmpty()) return null; String s = l.get(rnd.nextInt(l.size())); said.add(s); if (said.size() > 14) said.poll(); return s;
    }
    /** What this person tells the hero about the town; the same words for the same k all day long. */
    String told(Mob m, int k) {
        Town t = m.town(); if (t == null) return null; List<String> l = new ArrayList<>(); news(t, l); int n = l.size(); for (int i : new int[]{1, 2, 7, 8, 0}) l.addAll(day(m).get(i)); l.removeIf(s -> s.contains(m.name)); if (l.isEmpty()) return null; return Math.floorMod(k, 2) == 0 && n > 0 && n <= l.size() ? l.get(Math.floorMod(k / 2, n)) : l.get(Math.floorMod(k * 7 + (int) (m.npcKey() % 97), l.size()));
    }
    /** What has really happened: who was hurt, what the hero did, what the ruler and the lizard folk are up to. */
    private void news(Town t, List<String> l) {
        String h = g.player.a.person == null ? "the stranger" : g.player.a.person.name; for (int[] n : g.missing(t)) { String s = t.name(n, 0); l.add("They carried " + s + " to the healer more dead than alive. I am bringing soup tonight."); l.add("I set a place for " + s + " anyway. By tomorrow it will be needed."); l.add("If " + s + " does not pull through, I will not forgive whoever did it."); }
        int r = g.renown(t.site); if (r >= 12) { l.add("The children play " + h + " now. Nobody wants to be the monster."); l.add("They want to name the new bridge after " + h + ". We do not have a new bridge yet."); } else if (r >= 4) { l.add("That " + h + " is all right. Put the good cup out."); l.add(h + " helped without being asked. I had almost forgotten that people do that."); } else if (r <= Game.OUTLAW) l.add("If you see " + h + ", close the shutters and call the guards."); else if (r < 0) l.add("Keep an eye on " + h + ". I heard things. Bad ones.");
        if (r >= 0 && g.player.growth.level >= 10) l.add("Level " + g.player.growth.level + ", they say. " + h + ", I mean. I am still working on my stairs."); if (g.day > 0 && g.done.contains("robbed")) l.add("There are quick fingers on the road. Ask " + h + "."); String d = g.delve.word(t, rnd.nextInt(3)); if (d != null) l.add(d);
        if (g.time > .72) l.add("Bar the door tonight. I do not like how the dogs are looking at the gate.");
    }
    /** The rumours of this place today, sorted: 0 to 6 by topic, 7 about the land and the ruler, 8 about living together. */
    private List<List<String>> day(Mob m) {
        Town t = m.life.town; Place p = m.life.place; long key = (t != null ? Settle.key(t.site.x, t.site.z) : Settle.key(p.site.x, p.site.z) ^ 77) * 1000003L + g.day; boolean scaled = m.lizard() >= 0; if (key * 2 + (scaled ? 1 : 0) == dayKey) return today;
        Random q = new Random(key * 0x9E3779B97F4A7C15L); q.nextInt(); List<List<String>> l = new ArrayList<>(); for (int i = 0; i < 9; i++) l.add(new ArrayList<>()); List<String[]> who = people(m, false), lizards = people(m, true); if (who.isEmpty()) return l;
        for (int i = 0; i < 7; i++) for (String s : some(PEOPLE[i], 3, q)) l.get(i).add(fill(s, t, who, lizards, q));
        if (p != null) { for (String s : some(DEEP, 5, q)) l.get(7).add(fill(s, t, who, lizards, q)); }
        else { int k = List.of(Houses.VALE, Houses.HILL, Houses.PINE, Houses.DESERT, Houses.BLOSSOM, Houses.FEN, Houses.STEPPE, Houses.GROVE).indexOf(t.site.style); for (String s : some(LAND[Math.max(0, k)], 3, q)) l.get(7).add(s); if (!t.ruler().isEmpty()) for (String s : some(RULER, 2, q)) l.get(7).add(fill(s, t, who, lizards, q)); if (scaled) for (String s : some(SCALED, 3, q)) l.get(8).add(fill(s, t, who, lizards, q)); else if (!lizards.isEmpty()) for (String s : some(BOTH, 2, q)) l.get(8).add(fill(s, t, who, lizards, q)); }
        dayKey = key * 2 + (scaled ? 1 : 0); return today = l;
    }
    private static List<String> some(String[] all, int n, Random q) { List<String> l = new ArrayList<>(List.of(all)); Collections.shuffle(l, q); return l.subList(0, Math.min(n, l.size())); }
    /** Names and trades of those who live in the same place. */
    private List<String[]> people(Mob m, boolean scaled) {
        List<String[]> l = new ArrayList<>(); Town t = m.life.town; if (t != null) { for (int[] n : t.folk()) { Job j = Job.of(n[7]); if (j != Job.RULER && j != Job.CHILD && (!scaled || n[8] >> 20 > 0)) l.add(new String[]{t.name(n, 0), j.title.toLowerCase()}); } return l; }
        for (Mob o : g.mobs) if (o.life != null && o.life.place == m.life.place && (!scaled || o.lizard() >= 0)) l.add(new String[]{o.name, o.job().title.toLowerCase()}); return l;
    }
    private String fill(String s, Town t, List<String[]> who, List<String[]> lizards, Random q) {
        String[] a = who.get(q.nextInt(who.size())), b = who.get(q.nextInt(who.size())); for (int i = 0; i < 9 && b[0].equals(a[0]); i++) b = who.get(q.nextInt(who.size()));
        s = s.replace("{a}", a[0]).replace("{b}", b[0]).replace("{j}", a[1]).replace("{k}", b[1]); if (!lizards.isEmpty()) s = s.replace("{l}", lizards.get(q.nextInt(lizards.size()))[0]); if (t != null) { String[] n = towns(t); s = s.replace("{t}", t.site.name).replace("{r}", t.ruler()).replace("{n}", n.length == 0 ? "the next town" : n[q.nextInt(n.length)]); } return s;
    }
    /** The towns next to this one. They are looked up in the background, since the land out there has to be measured first. */
    String[] towns(Town t) {
        long k = Settle.key(t.site.x, t.site.z); String[] n = near.get(k); if (n != null) return n; near.put(k, new String[0]); World w = g.world; int gx = Math.floorDiv(t.site.x, w.main.spacing()), gz = Math.floorDiv(t.site.z, w.main.spacing());
        w.jobs.submit(40, () -> { List<String> l = new ArrayList<>(); for (int i = -1; i <= 1; i++) for (int j = -1; j <= 1; j++) if (i != 0 || j != 0) { Town.Site s = w.gen().site(gx + i, gz + j); if (s != null && !s.name.equals(t.site.name)) l.add(s.name); } g.later.add(() -> { if (g.world == w) { near.put(k, l.toArray(new String[0])); dayKey = -1; } }); }); return near.get(k);
    }
    void clear() { near.clear(); said.clear(); dayKey = -1; today = List.of(); }

    // ------------------------------------------------------------ kindness
    private static final String[] HELP = {"Hold still, {a}. This will sting.", "Who did this to you, {a}? No, tell me later. Sit.", "I have you, {a}. Breathe.", "You are bleeding on your good shirt, {a}. Come here."}, THANKS = {"I owe you one.", "Better. Much better. Thank you, {a}.", "What would I do without you, {a}?", "Do not tell the others I made that noise."};
    private static final String[] GREET = {"Morning, {a}.", "{a}! How is the back?", "Good to see you, {a}.", "Come by later, {a}.", "{a}. You forgot your hat again."}, LATE = {"Get home safe, {a}.", "Evening, {a}.", "Sleep well, {a}."}, VIGIL = {"We are all thinking of you, {a}.", "I left bread on the step, {a}. Eat something.", "Get well, {a}. It is too quiet without you."};
    String help(Mob to) { return HELP[rnd.nextInt(HELP.length)].replace("{a}", first(to.name)); }
    String thanks(Mob to) { return THANKS[rnd.nextInt(THANKS.length)].replace("{a}", first(to.name)); }
    String greet(Mob to) { if (to.job() == Job.RULER) return "Good day, " + to.name + "."; String[] l = g.time > .68 ? LATE : g.time < .45 ? GREET : Arrays.copyOfRange(GREET, 1, GREET.length); return l[rnd.nextInt(l.length)].replace("{a}", first(to.name)); }
    String vigil(String name) { return VIGIL[rnd.nextInt(VIGIL.length)].replace("{a}", first(name)); }
    private static String first(String s) { int i = s.indexOf(" the "); return i > 0 ? s.substring(0, i) : s; }
}
