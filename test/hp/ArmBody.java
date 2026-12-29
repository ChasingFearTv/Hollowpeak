package hp;
import engine.anim.*;
/** Two bodies for ArmTest: everything in the middle, and arms and biceps at their largest. */
public final class ArmBody { public static void run(ArmTest.Body b) { Rig r = Cast.HERO.rig(); for (int i = 0; i < 2; i++) { Person p = new Person(); p.female = false; if (i == 1) { p.part[Person.ARMS] = p.part[Person.BICEPS] = p.part[Person.MUSCLE] = 1; } System.out.println(i == 0 ? "ordinary arms" : "the biggest arms"); b.go(r, p.girth(r), p.shape(r), p.joints(r)); } } }
