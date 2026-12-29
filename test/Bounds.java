package hp;
/** Prints how big each kind of garment is, to check icon sizes (needs no window). */
public class Bounds { public static void main(String[] a) { java.util.stream.IntStream.range(0, 15).parallel().forEach(k -> { Wear.Slot s = Wear.Slot.values()[k / 3]; Cast.Model m = Dress.wear(Dress.HERO, s, Wear.Line.values()[k % 3], 1, 2, true); m.finish("test"); float[] b = m.bounds(); System.out.printf("%s %s x %.2f..%.2f y %.2f..%.2f z %.2f..%.2f  %d vertices%n", s, Wear.Line.values()[k % 3], b[0], b[3], b[1], b[4], b[2], b[5], m.near.v.length / 9); }); System.exit(0); } }
