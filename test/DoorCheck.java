package hp;

import static hp.Blocks.*;

/** Exercise actual hinged doors and Mover collision in the loaded test world. */
public final class DoorCheck {
    public static void run(Game g) {
        var m = g.player.a.m;
        int x = (int)Math.floor(m.x()), y = (int)Math.floor(m.y()) + 4, z = (int)Math.floor(m.z());
        double ox=m.x(), oy=m.y(), oz=m.z(), height=m.h(), width=m.w();
        try {
            m.h(1.96);
            for (int side=0; side<4; side++) {
                int dx=side<2 ? side*2-1 : 0, dz=side>=2 ? side*2-5 : 0;
                int v=DOOR | PLACED | side<<8;
                g.world.begin();
                for(int i=-2;i<=2;i++) for(int j=-2;j<=2;j++) for(int h=-1;h<=2;h++) {
                    boolean wall=dx!=0 ? j!=0 : i!=0;
                    g.world.set(x+i,y+h,z+j,wall || h==-1 || h==2 ? COBBLE|PLACED : AIR,0);
                }
                g.world.set(x,y,z,v,0);
                g.world.set(x,y+1,z,v|2048,0);
                g.world.end();
                for(int half=0;half<2;half++) {
                    // At the hinge-side jamb, still clear of the closed panel.
                    m.x(x+.5+dz*.18); m.z(z+.5+dx*.18); m.y(y+.0001);
                    check(m.free(m.x(),m.y(),m.z()),side,"starting position");
                    g.harvest.door(x,y+half,z);
                    check(g.world.get(x,y,z)==(v|1024) && g.world.get(x,y+1,z)==(v|3072),side,"both halves open");
                    check(m.free(m.x(),m.y(),m.z()),side,"opening leaves room");
                    for(int step=0;step<24;step++) {
                        m.vx(dx*3); m.vz(dz*3);
                        m.move(1.0/60,24,45);
                    }
                    check((m.x()-x-.5)*dx+(m.z()-z-.5)*dz>1 && Math.abs(m.y()-y)<.01,side,"walk through");
                    m.x(x+.5+dx*.18); m.z(z+.5+dz*.18);
                    g.harvest.door(x,y+1-half,z);
                    check(m.free(m.x(),m.y(),m.z()) && g.world.get(x,y,z)==v && g.world.get(x,y+1,z)==(v|2048),side,"close safely");
                    check(!m.free(x+.5+dx*.4,m.y(),z+.5+dz*.4),side,"closed door blocks passage");
                }
                m.x(x+.5); m.z(z+.5);
                g.harvest.door(x,y,z);
                check(m.x()==x+.5 && m.z()==z+.5,side,"centered actor stays put");
                g.harvest.door(x,y,z);
                // A wider body can stand behind this door but cannot share the opening.
                m.w(.44); m.x(x+.5-dx*.13); m.z(z+.5-dz*.13);
                check(m.free(m.x(),m.y(),m.z()),side,"wide actor fits before opening");
                g.harvest.door(x,y,z);
                check(g.world.get(x,y,z)==v && g.world.get(x,y+1,z)==(v|2048) &&
                      m.free(m.x(),m.y(),m.z()),side,"blocked swing stays shut");
                m.w(width);
            }
        } finally {
            m.h(height); m.w(width); m.x(ox); m.y(oy); m.z(oz);
            m.vx(m.vy(m.vz(0)));
        }
    }

    private static void check(boolean ok,int side,String step) {
        if (!ok) throw new AssertionError("Door side "+side+" failed at "+step);
    }
}
