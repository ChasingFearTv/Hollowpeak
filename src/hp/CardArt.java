package hp;

import engine.gfx.Gpu;
import engine.ui.Ui;
import engine.gfx.Pictures;
import java.nio.ByteBuffer;
import static org.lwjgl.opengl.GL46C.*;
import static hp.Hud.*;

/** One layer per painting. Each has its own mip chain so adjacent pictures never bleed together. */
final class CardArt {
    private static final int SIZE = 240;
    private final boolean[] present = new boolean[Perk.ALL.length];

    CardArt(Ui u) {
        u.cards = Gpu.tex3(GL_TEXTURE_2D_ARRAY, GL_RGBA8, SIZE, SIZE, present.length, 5, GL_LINEAR, GL_CLAMP_TO_EDGE);
        ByteBuffer pixels = ByteBuffer.allocateDirect(SIZE * SIZE * 4).order(java.nio.ByteOrder.nativeOrder());
        var files = Pictures.list("cards");
        for (Perk k : Perk.ALL) {
            var file = files.get(Pictures.key(k.title));
            if (file == null) continue;
            var source = Pictures.load(file);
            if (source == null) continue;
            var painting = Pictures.scale(source, SIZE, SIZE);
            pixels.clear();
            for (int c : painting.p) pixels.putInt(c);
            pixels.flip();
            glTextureSubImage3D(u.cards, 0, 0, 0, k.ordinal(), SIZE, SIZE, 1,
                GL_BGRA, GL_UNSIGNED_INT_8_8_8_8_REV, pixels);
            present[k.ordinal()] = true;
            Art.used++;
        }
        glGenerateTextureMipmap(u.cards);
    }

    static int foil(Perk k) {
        return switch (k.rarity) {
            case COMMON -> 0xffcfccbd;
            case UNCOMMON -> 0xff86dfac;
            case RARE -> 0xff84c5ff;
            case VERY_RARE -> 0xffd3a2ff;
            case LEGENDARY -> 0xffffc265;
        };
    }

    void face(Ui u, Perks perks, Perk k, float x, float y, float w, float h, float art,
              boolean large, boolean owned, boolean over, boolean selected) {
        int state = selected ? 3 : over ? 2 : owned ? 1 : 0;
        if (large || over || selected)
            u.shadow(x, y + 4, w, h, 9, large ? 19 : 7, selected ? 0x9956dfcb : 0xbb000000);
        u.card(present[k.ordinal()] ? k.ordinal() : -1, x, y, w, h, art, foil(k), large, state);
        if (!present[k.ordinal()]) {
            float size = Math.min(w, art) * .72f;
            u.icon(perks.picture(k), x + (w - size) / 2, y + (art - size) / 2, size, owned ? -1 : 0x90707c88);
        }
    }

    void badge(Ui u, Perks perks, Perk k, float cx, float cy, float radius, int tint) {
        if (present[k.ordinal()]) u.medallion(k.ordinal(), cx, cy, radius, tint);
        else u.icon(perks.picture(k), cx - 21, cy - 21, 42, tint);
    }

    static void heading(Ui u, String name, float x, float y, float width, float size, int color, int font) {
        while (size > 10 && u.width(name, size, font) > width) size -= 1;
        u.label(name, x, y, size, color, .5f, font);
    }
}
