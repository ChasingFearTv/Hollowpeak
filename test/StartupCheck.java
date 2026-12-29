package hp;

import engine.gfx.Quality;

public final class StartupCheck {
    static void check(boolean value) { if(!value)throw new AssertionError(); }
    public static void main(String[] args) throws Exception {
        var res=engine.gfx.Gpu.res;
        Startup.checkIcon(res.resolve("icon.png"));
        var tmp=java.nio.file.Files.createTempDirectory("hollowpeak-test");
        var clip=tmp.resolve("moves/broken.bin");
        try {
            java.nio.file.Files.createDirectory(clip.getParent());
            engine.gfx.Gpu.res=tmp;
            for (String bad:new String[]{"", "version https://git-lfs.github.com/spec/v1", "12345678"}) {
                java.nio.file.Files.writeString(clip,bad);
                try { Startup.checkIcon(clip); throw new AssertionError(); }
                catch (java.io.IOException e) { check(e.getMessage().contains("git lfs pull")); }
                try { engine.anim.Moves.look("broken"); throw new AssertionError(); }
                catch (IllegalArgumentException e) { check(e.getMessage().contains("broken.bin")); }
            }
        } finally {
            engine.gfx.Gpu.res=res;
            java.nio.file.Files.deleteIfExists(clip);
            java.nio.file.Files.deleteIfExists(clip.getParent());
            java.nio.file.Files.deleteIfExists(tmp);
        }
        check(Startup.tier("Intel UHD",0,16)==0);
        check(Startup.tier("NVIDIA",3072,16)==0);
        check(Startup.tier("AMD Radeon(TM) Graphics",0,8)==0);
        check(Startup.tier("NVIDIA",12288,4)==0);
        check(Startup.tier("AMD Radeon RX",0,12)==1);
        check(Startup.tier("NVIDIA",8192,12)==2);
        var q=new Quality();
        for (int i=0; i<4; i++) {
            q.preset(i);
            check(q.materialSize() == new int[]{1024,1024,2048,4096}[i]);
        }
        q.preset(1);
        q.materialQuality = 3;
        var settings = tmp.resolveSibling(tmp.getFileName()+".txt");
        try {
            q.save(settings);
            var saved = new Quality();
            saved.load(settings);
            check(saved.materialSize() == 4096);
            saved.materialQuality = 999;
            check(saved.materialSize() == 1024);
        } finally {
            java.nio.file.Files.deleteIfExists(settings);
        }
        Startup.configure(q,0,true);
        check(q.materialSize() == 1024);
        check(!q.fullscreen && !q.clouds && !q.rtLight && !q.shafts && q.renderScale==77);
        System.out.println("Startup profile checks passed");
    }
}
