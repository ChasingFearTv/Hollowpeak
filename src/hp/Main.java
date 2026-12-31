package hp;

import engine.core.*;
import engine.gfx.*;
import java.lang.management.ManagementFactory;
import java.nio.file.*;

/**
 * Starts the game. With "--check folder" it opens a new world in a hidden window instead, saves a picture and a log in that folder, and ends with 0 when
 * everything worked. package.sh uses this to test the finished .exe.
 */
public final class Main {
    /** Settings, saves and the log live here. */
    static Path home() {
        String h = System.getProperty("hp.home");
        return h != null ? Path.of(h) : Path.of(System.getProperty("user.home"), "Saved Games", "Hollowpeak");
    }

    public static void main(String[] args) {
        if (args.length==3 && args[0].equals("--finish-update")) {
            Installer.finish(args);
            return;
        }
        var argsList=java.util.Arrays.asList(args);
        boolean check=args.length>1 && args[0].equals("--check");
        boolean preview=args.length>1 && args[0].equals("--startup-check");
        boolean hidden=check || preview, safe=argsList.contains("--safe");
        Path home=hidden ? Path.of(args[1]) : home();
        Path settings=home.resolve("graphics.txt"), log=home.resolve("log.txt");
        Log.open(log);
        Backend.choose(home,settings,safe);
        Window w=null;
        int result=0;
        try {
            Quality q=new Quality();
            Game g;
            try (Startup boot=new Startup()) {
                Path icon=Gpu.res.resolve("icon.png");
                Startup.checkIcon(icon);
                boot.begin(!hidden,icon);
                boot.step(5,"Checking graphics hardware");
                boolean fresh=!Files.exists(settings);
                if(!safe && !fresh) q.load(settings);
                if(preview) javax.swing.SwingUtilities.invokeAndWait(()->{
                    var pane=boot.new Banner(); pane.setSize(pane.getPreferredSize());
                    var image=new java.awt.image.BufferedImage(pane.getWidth(),pane.getHeight(),1);
                    var graphics=image.createGraphics(); pane.paint(graphics); graphics.dispose();
                    try { javax.imageio.ImageIO.write(image,"png",home.resolve("loading.png").toFile()); }
                    catch(java.io.IOException e){ throw new java.io.UncheckedIOException(e); }
                });
                boolean sized=!safe && q.windowWidth>=640 && q.windowHeight>=360;
                w=new Window("Hollowpeak",safe?1024:1280,safe?576:720,false,hidden,Boolean.getBoolean("gldebug"),true);
                boot.graphics(q,fresh,safe);
                if(hidden)q.fullscreen=false;
                w.icon(icon);
                Window window=w;
                g=window.load(()->new Game(window,q,home,!check && !safe,boot::step));
                g.temporarySettings=safe;
                w.vsync(q.vsync && !hidden);
                w.poll();
                Log.info(Store.report());
                if(!check) {
                    boot.step(89,"Preparing the main menu");
                    g.menu.toTitle();
                    w.poll();
                    boot.step(96,"Drawing the first frame");
                    g.frame(1.0/60); w.swap();
                    if (!hidden) {
                        Installer.afterRestart();
                        Backend.started(); // whoever closes the launcher now has not seen Vulkan fail
                        boot.awaitPlay();
                        Backend.starting(); // the window is still to come
                    }
                    if(sized)w.size(q.windowWidth,q.windowHeight);
                    w.reveal(q.fullscreen);
                    w.poll();
                    g.frame(1.0/60); w.swap();
                    Log.info("Menu ready after "+age()+" ms");
                    Backend.started();
                    if(preview) g.R.screenshot(home.resolve("title.png"));
                }
            }
            Backend.started();
            if(check) result=check(g,w,home);
            else if(preview) result=Log.errors==0?0:1;
            else play(g,w);
            g.save();
            if(!safe) { q.save(settings); g.opt.save(home.resolve("options.txt")); }
            g.sound.close();
            if(g.world!=null)g.world.close();
            g.jobs.close();
            w.destroy();
        } catch(Throwable t) {
            Log.error("the game stopped",t);
            result=1;
            try { if(w!=null) w.destroy(); } catch(Throwable ignored) {}
            if(!hidden && Backend.again(args,settings)) System.exit(0);
            if(!hidden) javax.swing.JOptionPane.showMessageDialog(null,
                "Hollowpeak had to stop.\n"+t+"\n\n"+
                (safe ? "" : "Try Hollowpeak Safe Mode in the game folder.\n")+
                "Details are in "+log,"Hollowpeak",javax.swing.JOptionPane.ERROR_MESSAGE);
        }
        System.exit(result);
    }

    private static void play(Game g, Window w) {
        long last=System.nanoTime();
        while(!w.closing()) {
            w.poll();
            long now=System.nanoTime();
            double dt=(now-last)/1e9;
            last=now;
            g.frame(dt);
            w.swap();
            pace(now, g.R.q.frameCap);
        }
    }
    /** Waits until the next frame may begin: asleep for most of it, awake for the last moment, because sleep ends late. */
    static void pace(long began, int most) {
        if (most <= 0) return; long until = began + 1_000_000_000L / most;
        for (long left; (left = until - System.nanoTime()) > 0; ) if (left > 2_500_000) java.util.concurrent.locks.LockSupport.parkNanos(left - 2_000_000); else Thread.onSpinWait();
    }

    /** Opens a world, looks around for a few seconds and takes a picture. */
    private static int check(Game g, Window w, Path home) {
        g.open("check", 1337, false, false); long end = System.nanoTime() + 150_000_000_000L; int frames = 0;
        while (frames < 240 && System.nanoTime() < end) { w.poll(); g.frame(1 / 60.0); w.swap(); if (g.state == Game.PLAY) frames++; }
        g.R.screenshot(home.resolve("check.png")); boolean ok = frames == 240 && Log.errors == 0;
        Log.info("check " + (ok ? "passed" : "FAILED") + " after " + age() + " ms, " + frames + " frames, " + Log.errors + " errors"); return ok ? 0 : 1;
    }
    private static long age() { return System.currentTimeMillis() - ManagementFactory.getRuntimeMXBean().getStartTime(); }
}
