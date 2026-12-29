package hp;

import engine.ui.Ui;
import java.util.*;
import static hp.Hud.*;

/** Tap to cycle, hold and point to pick. The centre cancels a hold. */
final class Radial {
    private final Player p;
    private final List<Object> options=new ArrayList<>();
    private Key key;
    private double elapsed,x,y,preview;
    private int selected=-1,step;
    private boolean spirits;
    Radial(Player p) { this.p=p; }
    boolean open() { return key!=null && elapsed>=.22; }
    private int index() { return options.indexOf(spirits?p.perks.guardian:p.spell); }
    private int next() { return Math.floorMod(index()+step,options.size()); }
    private void gather(boolean ghosts) {
        spirits=ghosts;
        options.clear();
        if(spirits) {
            for (Perk v:p.perks.slots) if(v.way==Perk.Way.SPIRIT && !options.contains(v)) options.add(v);
        } else for (Spell s:Spell.values()) if(p.g.creative || p.knows[s.ordinal()]>0) options.add(s);
    }
    private void choose(int i) {
        Object o=options.get(i);
        if(o instanceof Spell s) { p.spell=s; p.g.hud.spellT=2; }
        else p.perks.pick((Perk)o);
        p.g.sound.ui("click",.4,1.25);
        preview=3;
    }
    boolean update(double dt,boolean active) {
        var w=p.g.win;
        preview=Math.max(0,preview-dt);
        if(!active) { key=null; return false; }
        if(key==null && (Key.SPELL.hit(w) || Key.SPIRIT.hit(w))) {
            key=Key.SPELL.hit(w)?Key.SPELL:Key.SPIRIT;
            gather(key==Key.SPIRIT);
            if(options.isEmpty()) {
                p.g.toast(spirits?"Equip a guardian spirit card first":"Read a spell book to learn a spell");
                key=null; return false;
            }
            step=Key.EXTRA.held(w)?-1:1;
            elapsed=x=y=0; selected=-1;
        }
        if(key==null) return false;
        elapsed+=dt;
        boolean wheel=open();
        if(wheel) {
            x+=w.dx; y+=w.dy;
            double r=Math.hypot(x,y);
            if (r>115) { x*=115/r; y*=115/r; }
            selected=r<12?-1:Math.floorMod((int)Math.round(Math.atan2(x,-y)*options.size()/(2*Math.PI)),options.size());
        }
        if(!key.held(w)) {
            if(!wheel) choose(next());
            else if(selected>=0) choose(selected);
            key=null;
        }
        return wheel;
    }
    private String name(int i) { return options.get(i) instanceof Spell s?s.title:((Perk)options.get(i)).title; }
    private int icon(int i) { return options.get(i) instanceof Spell s?s.book():((Perk)options.get(i)).icon; }
    void draw(Ui u,float cx,float cy) {
        if(options.isEmpty()) return;
        if(!open()) {
            if(preview<=0) return;
            int i=next(); float py=u.h-180;
            String label="Next   "+name(i);
            u.panel(22,py,Math.max(192,u.width(label,17,0)+80),58,18,INK,TEAL,1.5f);
            u.icon(p.g.gear.icon(icon(i)),31,py+8,42,0xffffffff);
            u.text(label,82,py+36,17,CREAM,0,0);
            return;
        }
        float r=Math.min(204,cy*.53f);
        u.panel(cx-r-54,cy-r-54,r*2+108,r*2+108,r+54,0xd0101c25,GOLD,2);
        u.ring(cx,cy,r,2,1,0x9075b4aa,0);
        for(int i=0;i<options.size();i++) {
            double a=i*2*Math.PI/options.size();
            float sx=cx+r*(float)Math.sin(a),sy=cy-r*(float)Math.cos(a);
            boolean on=i==selected;
            u.panel(sx-35,sy-35,70,70,35,on?0xff29615e:INK,on?TEAL:i==index()?GOLD:DIM,on?4:2);
            u.icon(p.g.gear.icon(icon(i)),sx-25,sy-25,50,0xffffffff);
        }
        u.text(spirits?"Guardian spirits":"Spells",cx,cy-36,18,GOLD,.5f,0);
        u.text(selected<0?"Point to choose":name(selected),cx,cy+5,23,CREAM,.5f,1);
        u.text(selected<0?"Release to cancel":"Release to select",cx,cy+39,16,TEAL,.5f,0);
        u.rect(cx+(float)x-4,cy+(float)y-4,8,8,4,TEAL);
    }
}
