package hp;

import java.awt.image.BufferedImage;
import java.nio.file.*;
import java.util.concurrent.atomic.AtomicBoolean;
import javax.swing.*;

public final class LauncherCheck {
    private static void check(boolean value) { if (!value) throw new AssertionError(); }

    private static String release(String tag) {
        return """
            {"tag_name":"%s","draft":false,"assets":[{"name":"Hollowpeak-Windows.zip","state":"uploaded"}]}
            """.formatted(tag);
    }

    public static void main(String[] args) throws Exception {
        String current="1.0.9";
        String next=release("v1.0.10");
        var newer=Updates.parse("["+release("v1.0.8")+","+next+"]",current);
        check(!newer.update().automatic());
        check(newer.update().page().toString().equals("https://github.com/ChasingFearTv/Hollowpeak/releases/tag/v1.0.10"));
        check(Updates.parse("[]",current).message().contains("No Windows"));
        check(Updates.parse("["+release("v1.0.9")+"]",current).message().contains("up to date"));
        check(Updates.parse("["+release("1.0")+"]",current).update()==null);
        check(Updates.parse("["+next.replace("false","true")+"]",current).update()==null);
        check(Updates.parse("["+next.replace("Windows","Linux")+"]",current).update()==null);
        check(Updates.parse("["+next.replace("uploaded","starter")+"]",current).update()==null);
        check(Updates.parse("["+release("nightly")+"]",current).update()==null);
        try { Updates.parse("{}",current); throw new AssertionError(); }
        catch(java.io.IOException expected) {}
        var start=new Startup();
        var launched=new AtomicBoolean();
        var panelRef=new java.util.concurrent.atomic.AtomicReference<Startup.Banner>();
        SwingUtilities.invokeAndWait(()->panelRef.set(start.new Banner()));
        var panel=panelRef.get();
        SwingUtilities.invokeAndWait(()->{
            panel.setSize(panel.getPreferredSize());
            panel.ready(()->launched.set(true));
            check(panel.play.getText().equals("PLAY GAME") && panel.updates.getText().equals("Check for Update"));
            if (args.length>0) capture(panel,args[0]);
            panel.showResult(newer);
            check(panel.updates.getText().equals("Update"));
            panel.showResult(new Updates.Result("Offline",null));
            check(panel.play.isEnabled() && panel.updates.isEnabled());
            if (args.length>1) {
                panel.updates.doClick(0);
                check(!panel.updates.isEnabled() && panel.play.isEnabled());
            }
            panel.play.doClick(0);
            check(launched.get());
        });
        if (args.length>1) {
            var done=new AtomicBoolean();
            for(int i=0; i<200 && !done.get(); i++) {
                Thread.sleep(100);
                SwingUtilities.invokeAndWait(()->done.set(panel.updates.isEnabled()));
            }
            check(done.get());
            SwingUtilities.invokeAndWait(()->System.out.println("Update check: "+panel.status.getText()));
        }
        System.out.println("Launcher checks passed");
    }

    private static void capture(Startup.Banner panel,String path) {
        var image=new BufferedImage(panel.getWidth(),panel.getHeight(),BufferedImage.TYPE_INT_RGB);
        var graphics=image.createGraphics();
        panel.paint(graphics);
        graphics.dispose();
        try { javax.imageio.ImageIO.write(image,"png",Path.of(path).toFile()); }
        catch(java.io.IOException e) { throw new java.io.UncheckedIOException(e); }
    }
}
