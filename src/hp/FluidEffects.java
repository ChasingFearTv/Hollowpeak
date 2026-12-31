package hp;

import static hp.Blocks.*;
import engine.gfx.Fx;
import java.util.Random;

/** Cosmetic cues only. Never tick the fluid simulation or advance its random stream. */
final class FluidEffects {
    private final Random rng = new Random(173);
    private double elapsed;
    private int cursor;

    // Return the liquid above one or two uninterrupted solid ceiling blocks.
    static int seep(World world,int x,int roof,int z) {
        if(roof<0 || roof>=H-1 || !SOLID[world.id(x,roof,z)])return AIR;
        int id=world.id(x,roof+1,z);
        if(SOLID[id] && roof+2<H)id=world.id(x,roof+2,z);
        return id==LAVA || id==WATER ? id : AIR;
    }

    void update(Game g,double dt) {
        elapsed+=dt;
        if(elapsed<.06)return;
        elapsed%=.06;
        var feet=g.player.a.m;
        int cx=(int)Math.floor(feet.x()), cy=(int)Math.floor(feet.y()), cz=(int)Math.floor(feet.z());
        // Visit every nearby column once per second. Stagger visits even on a large lake.
        for(int k=0;k<17;k++) {
            cursor=(cursor+79)%289;
            int dx=cursor%17-8,dz=cursor/17-8,x=cx+dx,z=cz+dz;
            for(int y=Math.max(0,cy-5);y<=Math.min(H-2,cy+4);y++) {
                if(g.world.id(x,y,z)==LAVA && g.world.id(x,y+1,z)==AIR &&
                        rng.nextDouble() < 1./(1.+.08*(dx*dx+dz*dz))) {
                    bubble(g.fx,x+.2+rng.nextDouble()*.6,y+.83,z+.2+rng.nextDouble()*.6);
                    break;
                }
            }
            if(Math.abs(dx)>4 || Math.abs(dz)>4)continue;
            for(int y=Math.max(1,cy+1);y<=Math.min(H-2,cy+6);y++) {
                if(g.world.id(x,y,z)==AIR)continue;
                int id=seep(g.world,x,y,z);
                if(id!=AIR && g.world.id(x,y-1,z)==AIR && (dx*dx+dz*dz<=10 || rng.nextDouble()<.45)) {
                    boolean hot=id==LAVA;
                    double px=x+.2+rng.nextDouble()*.6,pz=z+.2+rng.nextDouble()*.6;
                    int tint=hot ? 0xffff7122 : 0xff4ccfff;
                    int drop=Fx.DROP;
                    g.fx.add(drop,px,y-.09,pz,0,-.07,0,.23,1.14,tint,hot?3.4:1.55,hot?7:12,0);
                    g.fx.add(drop,px,y-.06,pz,0,0,0,.13,.6,tint,hot?2.6:1.3,.9,0);
                }
                break;
            }
        }
    }

    private void bubble(Fx fx,double x,double y,double z) {
        fx.floor("Rain Ring",x,y+.017,z,.49,0,.44,0xffffa23e,1.8);
        int count=2+rng.nextInt(4);
        for(int j=0;j<count;j++){
            double angle=rng.nextDouble()*6.283,vel=.18+rng.nextDouble()*.85;
            double up=1.2+rng.nextDouble()*2.35;
            fx.add(Fx.SPARK,x,y,z,vel*Math.cos(angle),up,vel*Math.sin(angle),
                    .075+.09*rng.nextDouble(),up*.2,j==0?0xffffe594:0xffff7320,2.7,9.8,.15);
        }
        fx.add(Fx.PUFF,x,y+.12,z,.05,.48,0,.19,1.24,0x66483936,.08,0,.25);
    }
}
