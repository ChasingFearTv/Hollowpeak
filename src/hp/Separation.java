package hp;

/** Resolve horizontal overlaps only where both actors have room to step. */
final class Separation {
    static void resolve(Game g) {
        Mob mount = g.player.riding.current();
        for (int i=0; i<g.mobs.size(); i++) {
            Mob b=g.mobs.get(i);
            if (b.dead() || b.dist(g.player.a)>42 || b == mount) continue;
            separate(mount == null ? g.player.a : mount,b);
            for(int j=0;j<i;j++) {
                Mob a=g.mobs.get(j);
                if (a!=mount && !a.dead() && Math.abs(a.x()-b.x())<2.5) separate(a,b);
            }
        }
    }
    private static boolean fixed(Actor a) {
        return a.sitting() || a instanceof Mob m && (m.slumber()>0 || m.life!=null && m.life.asleep() ||
            m.horse!=null && (m.horse.busy || m.tame!=null && !m.running()));
    }
    private static void separate(Actor a,Actor b) {
        if (a.dead() || a.y()+a.m.h()<=b.y()+.06 || b.y()+b.m.h()<=a.y()+.06) return;
        double dx=b.x()-a.x(),dz=b.z()-a.z(),r=a.m.w()+b.m.w(), d2=dx*dx+dz*dz;
        if (d2>=r*r) return;
        boolean A=fixed(a), B=fixed(b);
        if (A && B) return;
        double d=Math.sqrt(d2);
        if (d<1e-6) { dx=1; dz=0; } else { dx/=d; dz/=d; }
        double amount=Math.min(.23,r-d), share=B?1:A?0:.5;
        if (!A && !push(a,-dx*amount*share,-dz*amount*share)) share=0;
        if (!B && !push(b,dx*amount*(1-share),dz*amount*(1-share)) && !A)
            push(a,-dx*amount*(1-share),-dz*amount*(1-share));
    }
    private static boolean push(Actor a,double dx,double dz) {
        if (!a.m.free(a.x()+dx,a.y()+.002,a.z()+dz)) return false;
        a.m.x(a.m.x() + dx); a.m.z(a.m.z() + dz);
        return true;
    }
}
