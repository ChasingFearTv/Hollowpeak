package hp;

import java.lang.reflect.Field;
import java.nio.file.*;
import java.util.*;

/** Player preferences besides graphics. Saved as plain text next to the graphics settings. */
public final class Options {
    public float sensitivity = 1, master = .8f, effects = 1, music = .55f, /** Spoken words. */ voices = 1, uiScale = 1, /** Metres from the hero to the camera in third person. */ view = 3.9f;
    public boolean invertY, autoJump = true, /** The choices of a level-up open when the fight is over, otherwise only with L. */ levelUps = true, dismember = true, showFps, shake = true, /** The hero says something now and then. */ remarks = true, /** What people say is written above their heads. */ words = true, /** Looking through the hero's own eyes. */ first, /** A label names the block, plant or creature in sight and the tool it needs. */ names = true, /** The land is made of blocks; otherwise it is smooth. */ blocks = true, /** The hand is filled again from the bag. */ refill = true, /** Digging takes the right tool from the bar. */ rightTool = true, /** Crafting uses the chests nearby. */ nearby = true, /** Hearts, bars and slots fade while nothing happens. */ quiet = false;
    public int difficulty = 2; /** Keys that differ from the usual ones, see Key. */ public String keys = "";
    public static final String[] DIFFICULTY = {"Peaceful", "Easy", "Normal", "Hard"};

    public void save(Path f) { try { Files.createDirectories(f.toAbsolutePath().getParent()); List<String> l = new ArrayList<>(); for (Field x : getClass().getFields()) if (!java.lang.reflect.Modifier.isStatic(x.getModifiers())) l.add(x.getName() + "=" + x.get(this)); Files.write(f, l); } catch (Exception e) { engine.core.Log.error("could not save options", e); } }
    public void load(Path f) {
        if (!Files.exists(f)) return;
        try { for (String l : Files.readAllLines(f)) { int e = l.indexOf('='); if (e < 0) continue; try { Field x = getClass().getField(l.substring(0, e)); String v = l.substring(e + 1).trim(); if (x.getType() == float.class) x.setFloat(this, Float.parseFloat(v)); else if (x.getType() == int.class) x.setInt(this, Integer.parseInt(v)); else if (x.getType() == String.class) x.set(this, v); else x.setBoolean(this, Boolean.parseBoolean(v)); } catch (NoSuchFieldException | NumberFormatException ignored) { } } } catch (Exception e) { engine.core.Log.error("could not read options", e); }
    }
}
