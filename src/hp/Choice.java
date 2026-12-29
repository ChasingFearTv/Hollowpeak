package hp;

import static hp.Hud.*;

import engine.ui.Ui;
import java.util.*;

/** A question somebody asks the hero, with a few answers to choose from. Time stands still until one is picked. */
final class Choice {
    /** icon may be null. The action runs after the page has closed. */
    record Answer(String title, String about, Items.Stack icon, int color, Runnable then) { }
    private final Menu m; private String title = "", text = ""; private Mob who; private final List<Answer> list = new ArrayList<>();
    Choice(Menu m) { this.m = m; }

    void ask(Mob who, String title, String text, List<Answer> l) { this.who = who; this.title = title; this.text = text; list.clear(); list.addAll(l); m.open(Menu.CHOICE, false); }
    /** Picks an answer by its number; also used by tests. */
    void pick(int i) { if (i < 0 || i >= list.size()) return; Answer a = list.get(i); m.game().sound.ui("click", .5, 1); m.close(); if (a.then != null) a.then.run(); }
    int size() { return list.size(); }

    void draw(float W, float H) {
        Ui u = m.ui(); float w = 860, text = lines(u, w - 88) * 27, h = 120 + text + list.size() * 92 + 26, x = W / 2 - w / 2, y = H / 2 - h / 2; m.frame(x, y, w, h, title); float q = y + 104; for (String p : this.text.split("\n")) q = u.wrap(p, x + 44, q, w - 88, 19, CREAM, 0) + 4; q = y + 104 + text;
        for (int i = 0; i < list.size(); i++) {
            Answer a = list.get(i); boolean o = m.over(x + 36, q, w - 72, 80); u.panel(x + 36, q, w - 72, 80, 14, o ? 0xf0305058 : 0xd01a252c, o ? a.color : 0x80d9b468, o ? 2.6f : 1.4f); float tx = x + 60;
            if (a.icon != null) { m.game().hud.stack(x + 48, q + 10, 60, a.icon); tx = x + 124; } u.text(a.title, tx, q + 34, 23, o ? a.color : CREAM, 0, 1); u.text(a.about, tx, q + 60, 16, DIM, 0, 0); u.text(String.valueOf(i + 1), x + w - 64, q + 48, 20, DIM, .5f, 1);
            if (m.pressed(a.title, x + 36, q, w - 72, 80)) { pick(i); return; } q += 92;
        }
    }
    private int lines(Ui u, float w) { int n = 0; for (String p : text.split("\n")) n += (int) Math.ceil(u.width(p, 19, 0) / (w - 30)); return Math.max(1, n); }
}
