package hp;

import engine.anim.*;
import java.util.*;

/** The smaller relatives of the great monsters, and the companions of cottages and gardens. Each has a body of its own and lives, fights and eats like its family. */
public final class Kin {
    /** name: also the name of its model. of: whose ways it has. tier: 0 common to 4 rare. tall: metres. gift: what a companion finds, 0 for none. */
    public record One(String name, Actor.Kind of, int tier, double tall, int gift, String about) { public boolean pal() { return of == Actor.Kind.PAL; } String key() { return name.toLowerCase(Locale.ROOT); } public boolean here() { return Models.has(name); } }
    /** How much larger they stand in the world than their models were made. */ public static final double GROWN = 2;
    /** Smallest scale any of the great ones is born with, and the most a relative varies. */ private static final double LEAST = .9, MOST = 1.06;
    /** How much larger one of them stands. Companions twice; a wild relative about as big as a wolf, whatever its shape. */
    public static double grown(Cast c, One o) {
        if (o.pal()) return GROWN; double[] a = SIZE.computeIfAbsent(o.key(), k -> { double[] b = Models.box(k); return new double[]{b[4] - b[1], Math.max(b[3] - b[0], b[5] - b[2]), Math.cbrt((b[3] - b[0]) * (b[4] - b[1]) * (b[5] - b[2]))}; });
        return Math.min(WOLF / a[2], Math.min(1.22 / a[0], 1.60 / a[1]));
    }
    /** The bulk of a wolf in metres: the side of a box that holds as much as the one around it. */ private static final double WOLF = .88; private static final Map<String, double[]> SIZE = new java.util.concurrent.ConcurrentHashMap<>(); private static final Map<Actor.Kind, Double> GREAT = new java.util.concurrent.ConcurrentHashMap<>();
    /** How much larger a kind stands than its model: great ones tower over their small relatives, at least twice as tall and twice as long, and the smallest animals are no mice either. */
    static double great(Cast c, Actor.Kind k) {
        switch (k) { case RABBIT: return 1.85; case HEN: return 1.6; case GLOB: return 1.25; case SKITTER, PIG: return 1.2; case BOAR: return 1.1; default: } if (k == Actor.Kind.PAL || !BY.containsKey(k)) return 1; Double have = GREAT.get(k); if (have != null) return have;
        float[] b = c.get(k.model).bounds(); double tall = b[4] - b[1], big = Math.max(b[3] - b[0], b[5] - b[2]), g = 1; for (One o : family(k)) if (o.here()) { double s = grown(c, o) * 2.03 * MOST / LEAST; double[] a = SIZE.get(o.key()); g = Math.max(g, Math.max(a[0] * s / tall, a[1] * s / big)); } GREAT.put(k, g); return g;
    }
    /** Its way through doors: a body may be larger than the place it needs. */ static double fits(double was, double now, double door) { return now <= door ? now : Math.max(was, door); }
    public static final List<One> ALL = new ArrayList<>(); private static final Map<Actor.Kind, List<One>> BY = new EnumMap<>(Actor.Kind.class);
    private static void f(Actor.Kind k, double tall, String... n) { for (int i = 0; i < n.length; i++) { int c = n[i].indexOf(':'); ALL.add(new One(n[i].substring(0, c), k, i, tall * (.92 + i * .05), 0, n[i].substring(c + 1))); } }
    private static void p(String n, double tall, int gift, String about) { ALL.add(new One(n, Actor.Kind.PAL, 1, tall, gift, about)); }
    static {
        f(Actor.Kind.TOLLKEEPER, 1.15, "Tin Toller:Wears a tin mug and collects for a bridge that fell down.", "Rope Ringer:Pulls the bell nobody hears any more.", "Chapel Chime:Painted by somebody who cared.", "Foundry Knell:Still warm from the casting.", "Verdigris Watch:Has stood in the rain for a hundred years, and grown a garden.");
        f(Actor.Kind.SEXTON, 1.20, "Dust Clerk:Writes down everybody who is buried, and does not need to look.", "Pew Tender:Keeps the candles, and a hat against the sun.", "Votive Keeper:Has sealed its eyes with wax.", "Shroud Singer:Hums while it digs.", "Cairn Deacon:Carries the stones itself.");
        f(Actor.Kind.GUTTER, .85, "Cellar Sneak:Knows every cellar and all their cheese.", "Rind Gnawer:Has eaten well, and means to go on.", "Drain Runner:Gone before you have seen it.", "Candle Thief:Nobody knows what it does with them.", "Scrap Foreman:Gives the orders, and wears the helmet.");
        f(Actor.Kind.SALT, 1.30, "Brine Deckhand:Still in the striped shirt of the ship.", "Bilge Lurker:More seaweed than sailor.", "Barnacle Mate:The barnacles are the captain now.", "Shackle Wader:Broke the chain, but not the habit.", "Reef Diver:Went down to look, and stayed.");
        f(Actor.Kind.WAX, .95, "Wickling:A candle that got up and left.", "Tallow Drip:Never quite dry.", "Honeycomb Walker:Smells of summer.", "Soot Apostle:Burned down once already.", "Votive Cluster:Three wishes that grew together.");
        f(Actor.Kind.HAG, 1.10, "Twig Knuckle:Collects leaves, and names them.", "Burr Sister:Holds on to whoever passes.", "Rose Crone:Beautiful, from a distance.", "Marsh Aunt:Somebody's aunt, surely.", "Pitch Matron:Sticky, and stern about it.");
        f(Actor.Kind.HOUND, .70, "Dust Pup:Digs where it should not.", "Chapel Cur:The bell tells you it is coming.", "Marrow Sniffer:Finds bones that nobody has lost.", "Black Parish:Walks behind the last cart home.", "Gravel Mastiff:Slow to anger, and slower to stop.");
        f(Actor.Kind.BASILISK, .55, "Shard Skink:Suns itself on crystals.", "Prism Newt:Changes colour when it is embarrassed.", "Quartz Creeper:Rings when it runs.", "Bottleback:Light falls right through its sail.", "Mirror Frill:Shows you yourself, and hopes that you run.");
        f(Actor.Kind.MANTICORE, .85, "Rust Cub:Has not grown into its tail.", "Grotto Stalker:You hear the drip, not the paws.", "Dune Pouncer:Sleeps under the sand with its ears out.", "Briar Barb:Brings half the hedge along.", "Crag Brute:Uses its head on rocks.");
        f(Actor.Kind.TOAD, .50, "Button Croaker:Wears its mushroom with pride.", "Bog Gulp:The noise is the warning.", "Mosscap Hopper:All legs, and no plan.", "Lantern Toad:Lights the marsh for everybody.", "Sour Puff:Tastes the way it looks.");
        f(Actor.Kind.BARROW, .75, "Pebble Piglet:Collects stones on its back.", "Ditch Rooter:Ploughs fields nobody owns.", "Slateback:Built like a roof.", "Lichen Tusk:Older than it looks.", "Cairn Charger:Took the gravestones along.");
        f(Actor.Kind.LYNX, .80, "Frost Kit:Small paws, cold paws.", "Snowdrift Prowler:Mostly fur.", "Needle Paw:Walks on ice as if it were moss.", "Blue Hail:Comes with the storm.", "Hoarfang:The winter it was born in never ended.");
        f(Actor.Kind.LICH, 1.25, "Ash Novice:Failed one exam too many.", "Ink Hexer:Spells well, in both senses.", "Violet Cantor:Sings the parts in the margin.", "Crown Shard:Is sure that it was somebody.", "Dusk Acolyte:Carries the moon on its back.");
        f(Actor.Kind.COLOSSUS, 1.15, "Root Stub:Somebody cut the tree, and it minded.", "Bark Knocker:Knock, and it knocks back.", "Moss Hauler:Moves the stones when nobody looks.", "Amber Sapling:Autumn on two legs.", "Shrine Sprout:Grew through a chapel, and kept the arch.");
        f(Actor.Kind.HYDRA, .95, "Twin Snapper:Two heads, one stomach.", "Mire Fork:Cannot decide where to go.", "Cinder Brood:The youngest is the angriest.", "Pool Striker:Strikes from under the lilies.", "Garnet Triad:Three opinions about everything.");
        f(Actor.Kind.DRAKE, .95, "Rafter Imp:Lives over the market, eats the pigeons' bread.", "Tile Skipper:Knows every roof in town.", "Soot Glider:Sleeps in chimneys.", "Gutter Drake:Drinks where the rain runs off.", "Brass Roost:Guards a weathercock.");
        f(Actor.Kind.MOON, .60, "Duskmote:Comes when the lamps go out.", "Pollen Veil:Carries spring from field to field.", "Sleepdust:You did not mean to sit down.", "Silver Glint:A piece of the moon that got lost.", "Eclipse Moth:Seen once in a lifetime, they say.");
        f(Actor.Kind.WIDOW, .50, "Pin Walker:Dropped by a tailor.", "Spool Spinner:Never runs out of thread.", "Latch Skitter:Opens what you have locked.", "Gem Watcher:Sees you from six sides.", "Anvil Crawler:A smith's bad idea.");
        p("Kettle Sprite", .55, Items.TONIC, "Always on the boil. Pours something warm for whoever looks tired."); p("Flour Mouse", .50, Items.BREAD, "Bakes at night, and leaves a loaf on the sill."); p("Button Dormouse", .50, Blocks.SAPLING, "Forgets where it has buried its acorns, so there are woods."); p("Brook Otter", .50, Items.FISH, "Juggles stones, and shares its fish."); p("Honey Puff", .55, Items.HONEY, "Too round to fly, and has never been told.");
        p("Thimble Hedgehog", .45, Items.BERRIES, "Carries the berries home on its back."); p("Hearth Corgi", .60, Items.BONES, "Herds sheep, children and guests."); p("Dew Gecko", .40, Blocks.FL_WHITE, "Drinks the morning from the flowers."); p("Loaf Cat", .50, Items.FEATHER, "Sits. Purrs. Owns the house."); p("Rain Peeper", .42, Blocks.LILY, "Sings before the rain, and holds its own umbrella."); p("Truffle Pig", .60, Items.SHROOM, "Smells a mushroom through a yard of soil."); p("Woolly Lamb", .60, Blocks.WOOL, "Leaves tufts of wool on every fence."); p("Stitch Beetle", .40, Items.FIBER, "Brings its own thread.");
        p("Bookmark Owl", .55, Items.PESO, "Reads by moonlight, and remembers the page."); p("Acorn Warden", .50, Items.APPLE, "Keeps count of every tree."); p("Pond Duck", .50, Items.EGG, "Follows whoever has bread."); p("Teacup Wyrm", .55, Items.COALS, "The smallest dragon there is. Keeps the tea warm."); p("Quilt Moth", .45, Items.SILK, "Patches the holes that other moths make.");
        for (One o : ALL) BY.computeIfAbsent(o.of, k -> new ArrayList<>()).add(o);
    }
    public static One of(String name) { for (One o : ALL) if (o.name.equals(name)) return o; return null; }
    public static List<One> family(Actor.Kind k) { return BY.getOrDefault(k, List.of()); }
    /** One of a family that has a body, rare ones rarely. Null when there is none. */
    static One pick(Actor.Kind k, Random r) { List<One> l = new ArrayList<>(); for (One o : family(k)) if (o.here()) for (int i = 0; i < (k == Actor.Kind.PAL ? 1 : 5 - o.tier); i++) l.add(o); return l.isEmpty() ? null : l.get(r.nextInt(l.size())); }
    /** Swims for fun, or lives in water. */ static boolean wet(One o) { return switch (o.name) { case "Brook Otter", "Rain Peeper", "Pond Duck", "Teacup Wyrm", "Hearth Corgi" -> true; default -> false; }; }
    static String voice(One o, boolean pain) { return switch (o.name) { case "Hearth Corgi" -> pain ? "yelp" : "bark"; case "Truffle Pig" -> "pig"; case "Woolly Lamb" -> "sheep"; case "Pond Duck", "Bookmark Owl" -> "hen"; case "Loaf Cat" -> pain ? "yelp" : "sniff"; case "Kettle Sprite", "Teacup Wyrm" -> "clink"; case "Honey Puff", "Quilt Moth" -> "flap"; case "Rain Peeper" -> "croak"; case "Dew Gecko" -> "blob"; case "Stitch Beetle" -> "chitter"; default -> pain ? "squeak" : "sniff"; }; }
    /** How a small moth moves. */
    static void flutter(Actor a, double dt) {
        Pose p = a.pose; p.clear(); double v = Math.min(1, Math.hypot(a.m.vx(), a.m.vz()) / 3), nap = a instanceof Mob m ? m.sunk() : 0, t = a.age(), beat = 1 - nap, w = Math.sin(t * 13) * beat; p.root[1] = (.16 + Math.sin(t * 2.1) * .05 - w * .03) * beat; p.set("hips", .35 + v * .4, 0, Math.sin(t * 1.3) * .06); p.set("head", -.3 - v * .2, 0, 0);
        for (int i = 1; i >= -1; i -= 2) { String n = i > 0 ? "L" : "R"; p.set("flap" + n, 0, i * (-.2 - .75 * w * beat - .9 * nap), 0); p.set("low" + n, 0, i * (-.1 - .5 * Math.sin(t * 13 - .6) * beat - .7 * nap), 0); }
    }
    /** The body, made at start-up. */
    static Cast.Model body(One o) {
        String n = o.key(); double h = o.tall; Map<String, Object> z = Models.size(n); Map<String, double[]> j = Models.joints(n);
        if (j.containsKey("flapL")) return Beasts.moth(n, h); if (j.containsKey("leg0L")) return Beasts.crawler(n, h); if (j.containsKey("wingL")) return Beasts.bird(n, h);
        if (z != null && z.containsKey("torso")) { Biped b = new Biped(); Models.measure(n, b); return j.containsKey("wingAL") ? Beasts.flier(n, b, h) : Beasts.walker(b, h); }
        return j.containsKey("sideL") || j.containsKey("sideR") ? Beasts.heads(n, h) : j.containsKey("wingAL") ? Beasts.winged(n, h) : Beasts.beast(n, h);
    }
}
