package hp;

import engine.gfx.Quality;

public final class StartupCheck {
    static void check(boolean value) { if(!value)throw new AssertionError(); }
    public static void main(String[] args) {
        check(Startup.tier("Intel UHD",0,16)==0);
        check(Startup.tier("NVIDIA",3072,16)==0);
        check(Startup.tier("AMD Radeon(TM) Graphics",0,8)==0);
        check(Startup.tier("NVIDIA",12288,4)==0);
        check(Startup.tier("AMD Radeon RX",0,12)==1);
        check(Startup.tier("NVIDIA",8192,12)==2);
        var q=new Quality();
        Startup.configure(q,0,true);
        check(!q.fullscreen && !q.clouds && !q.rtLight && !q.shafts && q.renderScale==77);
        System.out.println("Startup profile checks passed");
    }
}
