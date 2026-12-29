package hp;

import static org.lwjgl.glfw.GLFW.*;

import engine.core.Window;
import java.util.*;
import java.util.regex.*;

/** Everything the player can do with a key, a mouse button or the wheel, and which one does it. The page Options, Controls changes them; texts name them as [use] or [Dodge]. */
public enum Key {
    FORWARD("Forward", GLFW_KEY_W), BACK("Back", GLFW_KEY_S), LEFT("Left", GLFW_KEY_A), RIGHT("Right", GLFW_KEY_D), JUMP("Jump, glide, swim up", GLFW_KEY_SPACE), SPRINT("Sprint, set the sail", GLFW_KEY_LEFT_SHIFT), CROUCH("Crouch, dive, let go", GLFW_KEY_LEFT_CONTROL), DODGE("Dodge", GLFW_KEY_C),
    ATTACK("Attack, dig, shoot, build", Window.MOUSE), USE("Use, place, guard, aim", Window.MOUSE + 1), LOCK("Lock on, let go", Window.MOUSE + 2), HEAVY("Heavy attack", GLFW_KEY_R), RELOAD("Reload", GLFW_KEY_R), STYLE("Style / sneak to dual wield", GLFW_KEY_F), BASH("Strike with the gun", GLFW_KEY_F),
    CAST("Cast the spell", GLFW_KEY_G), SPELL("Next spell", GLFW_KEY_T), ABILITY("Use ability", GLFW_KEY_X), SPIRIT("Next guardian spirit", GLFW_KEY_H),
    PREV("Previous item, or turn", Window.WHEEL), NEXT("Next item, or turn back", Window.WHEEL + 1), DROP("Drop", GLFW_KEY_Q), WHOLE("Hold: drop all of it", GLFW_KEY_LEFT_CONTROL),
    SLOT1("1", GLFW_KEY_1), SLOT2("2", GLFW_KEY_2), SLOT3("3", GLFW_KEY_3), SLOT4("4", GLFW_KEY_4), SLOT5("5", GLFW_KEY_5), SLOT6("6", GLFW_KEY_6), SLOT7("7", GLFW_KEY_7), SLOT8("8", GLFW_KEY_8), SLOT9("9", GLFW_KEY_9),
    CAMERA("Far, close, first person", GLFW_KEY_V), CLOSER("Camera closer", GLFW_KEY_PAGE_UP), AWAY("Camera away", GLFW_KEY_PAGE_DOWN), ZOOM("Hold: wheel moves camera", GLFW_KEY_LEFT_ALT),
    BUILD("Quick building", GLFW_KEY_B), SHAPE("Block shape, turn", GLFW_KEY_R), UNDO("Undo building", GLFW_KEY_Z), PICK("Pick the block you see", GLFW_KEY_Y), DECOR("Place as decoration", GLFW_KEY_P), LINEUP("Hold: line it up", GLFW_KEY_LEFT_CONTROL), EXTRA("Hold: second use", GLFW_KEY_LEFT_SHIFT),
    BAG("Inventory", GLFW_KEY_E), LAST("Last open page", GLFW_KEY_TAB), JOURNAL("Journal", GLFW_KEY_J), MAP("Map", GLFW_KEY_M), MARK("Mark this place", GLFW_KEY_N), LEVEL("Level-up choices", GLFW_KEY_L), GUIDE("Guide", GLFW_KEY_F1), FPS("Frame rate", GLFW_KEY_F3), SCREEN("Full screen", GLFW_KEY_F11), ONWARD("Walk on by itself", GLFW_KEY_EQUAL);

    static final Key[] ALL = values(); /** The columns of the Controls page: a heading, then its keys. */
    static final Object[][] PAGE = {{"Moving", FORWARD, BACK, LEFT, RIGHT, JUMP, SPRINT, CROUCH, DODGE, ONWARD, "Fighting", ATTACK, USE, LOCK, HEAVY, RELOAD, STYLE, BASH}, {"Magic", CAST, SPELL, ABILITY, SPIRIT, "In your hand", PREV, NEXT, DROP, WHOLE, SLOT1, SLOT4, SLOT7, "Camera", CAMERA, CLOSER, AWAY, ZOOM}, {"Building", BUILD, SHAPE, UNDO, PICK, DECOR, LINEUP, EXTRA, "Screens", BAG, LAST, JOURNAL, MAP, MARK, LEVEL, GUIDE, FPS, SCREEN}};
    final String title; final int usual; int now;
    Key(String title, int usual) { this.title = title; this.usual = now = usual; }

    public boolean held(Window w) { return w.holds(now); }
    public boolean hit(Window w) { return w.hits(now); }
    /** The same while a page is open, where the mouse is busy with clicking. */ boolean page(Window w) { return (now < Window.MOUSE || now > Window.MOUSE + 1 && now < Window.WHEEL) && hit(w); }
    static Key slot(int i) { return ALL[SLOT1.ordinal() + i]; }
    /** What the wheel does: more than 0 for the previous thing, less for the next. */
    static double turn(Window w) { return PREV.step(w) - NEXT.step(w); } private double step(Window w) { return !hit(w) ? 0 : now >= Window.WHEEL ? Math.abs(w.wheel) : 1; }

    // ------------------------------------------------------------ choosing
    public static void usual() { for (Key k : ALL) k.now = k.usual; }
    public static String write() { StringBuilder s = new StringBuilder(); for (Key k : ALL) if (k.now != k.usual) s.append(s.isEmpty() ? "" : ",").append(k.name()).append(':').append(k.now); return s.toString(); }
    public static void read(String s) { usual(); for (String p : s.split(",")) { String[] q = p.split(":"); if (q.length == 2) try { int c = Integer.parseInt(q[1].trim()); if (c >= 0 && c < Window.CODES) valueOf(q[0].trim()).now = c; } catch (IllegalArgumentException ignored) { } } }
    /** Others on the same key, except those that always share one. */
    List<Key> clash() { List<Key> l = new ArrayList<>(); for (Key k : ALL) if (k != this && k.now == now && k.usual != usual) l.add(k); return l; }

    // ------------------------------------------------------------ names
    public String label() { return label(now); }
    static String label(int c) {
        if (c == Window.WHEEL) return "Wheel up"; if (c == Window.WHEEL + 1) return "Wheel down"; if (c >= Window.MOUSE) return switch (c - Window.MOUSE) { case 0 -> "Left click"; case 1 -> "Right click"; case 2 -> "Middle click"; default -> "Mouse " + (c - Window.MOUSE + 1); };
        if (c >= GLFW_KEY_F1 && c <= GLFW_KEY_F25) return "F" + (c - GLFW_KEY_F1 + 1); if (c >= GLFW_KEY_KP_0 && c <= GLFW_KEY_KP_9) return "Pad " + (c - GLFW_KEY_KP_0);
        String s = switch (c) { case GLFW_KEY_SPACE -> "Space"; case GLFW_KEY_LEFT_SHIFT -> "Shift"; case GLFW_KEY_RIGHT_SHIFT -> "Right Shift"; case GLFW_KEY_LEFT_CONTROL -> "Ctrl"; case GLFW_KEY_RIGHT_CONTROL -> "Right Ctrl"; case GLFW_KEY_LEFT_ALT -> "Alt"; case GLFW_KEY_RIGHT_ALT -> "Right Alt"; case GLFW_KEY_TAB -> "Tab"; case GLFW_KEY_ENTER -> "Enter"; case GLFW_KEY_BACKSPACE -> "Backspace"; case GLFW_KEY_INSERT -> "Insert"; case GLFW_KEY_DELETE -> "Delete"; case GLFW_KEY_HOME -> "Home"; case GLFW_KEY_END -> "End"; case GLFW_KEY_PAGE_UP -> "Page up"; case GLFW_KEY_PAGE_DOWN -> "Page down"; case GLFW_KEY_UP -> "Up"; case GLFW_KEY_DOWN -> "Down"; case GLFW_KEY_LEFT -> "Left"; case GLFW_KEY_RIGHT -> "Right"; case GLFW_KEY_CAPS_LOCK -> "Caps lock"; case GLFW_KEY_SCROLL_LOCK -> "Scroll lock"; case GLFW_KEY_NUM_LOCK -> "Num lock"; case GLFW_KEY_PRINT_SCREEN -> "Print"; case GLFW_KEY_PAUSE -> "Pause"; case GLFW_KEY_MENU -> "Menu"; case GLFW_KEY_KP_ENTER -> "Pad Enter"; case GLFW_KEY_KP_ADD -> "Pad +"; case GLFW_KEY_KP_SUBTRACT -> "Pad -"; case GLFW_KEY_KP_MULTIPLY -> "Pad *"; case GLFW_KEY_KP_DIVIDE -> "Pad /"; case GLFW_KEY_KP_DECIMAL -> "Pad ."; default -> null; };
        if (s == null && c >= 32) s = glfwGetKeyName(c, 0); /* what is printed on this keyboard */ return s == null || s.isBlank() ? c > 32 && c < 97 ? String.valueOf((char) c) : "Key " + c : s.length() == 1 ? s.toUpperCase(Locale.ROOT) : s;
    }
    private static final Pattern NAMED = Pattern.compile("\\[([A-Za-z][a-z0-9]+)([>.]?)\\]");
    /** Puts the keys into a text: [use] is its name, [Use>] an order with something behind it ("Right click" or "Press E on"), [Use.] one that stands alone. A small first letter keeps it small. */
    public static String words(String s) {
        if (s == null || s.indexOf('[') < 0) return s; Matcher m = NAMED.matcher(s); StringBuilder o = new StringBuilder();
        while (m.find()) { String n = m.group(1), t; boolean big = Character.isUpperCase(n.charAt(0)); int c = -1; if (n.equalsIgnoreCase("wheel")) t = PREV.now == Window.WHEEL && NEXT.now == Window.WHEEL + 1 ? "Wheel" : PREV.label() + "/" + NEXT.label(); else try { Key k = valueOf(n.toUpperCase(Locale.ROOT)); c = k.now; t = k.label(); } catch (IllegalArgumentException e) { continue; }
            boolean mouse = c < 0 || c >= Window.MOUSE; if (!m.group(2).isEmpty() && !mouse) t = (big ? "Press " : "press ") + t + (m.group(2).equals(">") ? " on" : ""); else if (mouse && !big) t = t.toLowerCase(Locale.ROOT); m.appendReplacement(o, Matcher.quoteReplacement(t)); }
        return m.appendTail(o).toString();
    }
}
