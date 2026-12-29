package hp;

import engine.core.Log;
import engine.gfx.Quality;
import java.awt.*;
import java.awt.event.*;
import java.nio.file.*;
import java.util.Locale;
import javax.swing.*;
import org.lwjgl.opengl.GL;
import static org.lwjgl.opengl.GL46C.*;

/** Independent of GLFW and game assets, so even a cold driver or shader cache has a responsive UI. */
final class Startup implements AutoCloseable {
    private final long start=System.nanoTime();
    private volatile String stage="Opening Hollowpeak";
    private volatile int progress=3;
    private volatile long since=start;
    private JFrame frame;
    private Timer timer;
    private long elapsed() {return (System.nanoTime()-start)/1_000_000;}

    static void checkIcon(Path icon) throws java.io.IOException {
        // Check a required LFS asset before entering the native image loader.
        if (Files.isRegularFile(icon)) {
            try (var in = new java.io.DataInputStream(Files.newInputStream(icon))) {
                if (Files.size(icon) >= 8 && in.readLong()==0x89504e470d0a1a0aL) return;
            }
        }
        throw new java.io.IOException("Missing or damaged game files ("+icon+"). "
            +"Extract the entire Windows game ZIP. For a source checkout, run git lfs pull.");
    }

    void begin(boolean visible,Path icon) throws Exception {
        Log.info("Startup on "+System.getProperty("os.name")+" / "+System.getProperty("os.arch")
            +" / Java "+Runtime.version()+" / "+Runtime.getRuntime().availableProcessors()
            +" logical CPUs / heap limit "+(Runtime.getRuntime().maxMemory()>>20)+" MiB");
        if(!visible)return;
        SwingUtilities.invokeAndWait(()->{
            frame=new JFrame("Hollowpeak");
            frame.setDefaultCloseOperation(WindowConstants.DO_NOTHING_ON_CLOSE);
            frame.addWindowListener(new WindowAdapter(){
                public void windowClosing(WindowEvent e){
                    Log.info("Startup cancelled during "+stage);
                    System.exit(0);
                }
            });
            if(Files.isRegularFile(icon)) frame.setIconImage(new ImageIcon(icon.toString()).getImage());
            frame.setContentPane(new Banner());
            frame.setResizable(false);
            frame.pack();
            frame.setLocationRelativeTo(null);
            frame.setVisible(true);
            timer=new Timer(80,e->frame.repaint());
            timer.start();
        });
    }

    void step(int percent,String text) {
        stage=text; progress=percent; since=System.nanoTime();
        Log.info("["+elapsed()+" ms] "+text);
    }

    static int tier(String gpu,int videoMB,int cpu) {
        String id=gpu.toLowerCase(Locale.ROOT);
        if(cpu<=4 || (videoMB>0 && videoMB<4096) || id.contains("intel")&&!id.contains("arc")
                || id.contains("radeon(tm) graphics") || id.contains("radeon graphics")
                || id.contains("llvmpipe") || id.contains("software"))return 0;
        return videoMB>=8192 && cpu>=8 ? 2 : 1;
    }

    static void configure(Quality q,int preset,boolean safe) {
        q.preset(preset);
        q.rt(preset==2 ? 2 : 0);
        q.fullscreen=preset==2;
        q.dynamic=true;
        q.targetFps=preset==2 ? 90 : 60;
        q.renderScale=preset==0 ? 77 : 100;
        if(safe) { q.clouds=false; q.cloudShade=false; q.bloom=false; q.shafts=false; }
    }

    void graphics(Quality q,boolean fresh,boolean safe) {
        String gpu=glGetString(GL_RENDERER);
        int mb=GL.getCapabilities().GL_NVX_gpu_memory_info
            ? glGetInteger(org.lwjgl.opengl.NVXGPUMemoryInfo.GL_GPU_MEMORY_INFO_DEDICATED_VIDMEM_NVX)/1024 : 0;
        Log.info("OpenGL "+glGetString(GL_VERSION)+" / "+glGetString(GL_VENDOR)+" / "+gpu
            +(mb>0 ? " / "+mb+" MiB dedicated" : " / VRAM unknown"));
        if(safe || fresh) configure(q,safe?0:tier(gpu,mb,Runtime.getRuntime().availableProcessors()),safe);
        Log.info((safe?"Safe mode":fresh?"Automatic":"Saved")+" preset "+q.preset+" / scale "+q.renderScale+"% / RT "+q.rtPreset+" / fullscreen "+q.fullscreen);
    }

    final class Banner extends JPanel {
        Banner(){setPreferredSize(new Dimension(512,214));}
        @Override protected void paintComponent(Graphics raw){
            var g=(Graphics2D)raw.create();
            g.setRenderingHint(RenderingHints.KEY_ANTIALIASING,RenderingHints.VALUE_ANTIALIAS_ON);
            g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
            int w=getWidth(), h=getHeight();
            g.setPaint(new GradientPaint(0,0,new Color(0x183947),0,h,new Color(0x0b1622)));
            g.fillRect(0,0,w,h);
            g.setColor(new Color(0x20404a));
            g.fillPolygon(new int[]{0,80,136,190,256,362,409,512,512,0},
                          new int[]{107,57,103,72,25,107,65,123,214,214},10);
            g.setColor(new Color(0x132933));
            g.fillPolygon(new int[]{0,108,238,319,402,512,512,0},new int[]{75,115,89,112,78,113,214,214},8);
            g.setColor(new Color(0xd3ac67));
            g.drawRect(7,7,w-15,h-15);
            g.setFont(new Font("Serif",Font.BOLD,38));
            String name="Hollowpeak";
            g.setColor(new Color(0xffedc9));
            g.drawString(name,(w-g.getFontMetrics().stringWidth(name))/2,74);
            g.setFont(new Font("Segoe UI",Font.PLAIN,16));
            g.drawString(stage,30,127);
            String secs=elapsed()/1000+" s";
            g.drawString(secs,w-30-g.getFontMetrics().stringWidth(secs),127);
            g.setColor(new Color(0x365562));g.fillRoundRect(30,143,w-60,6,6,6);
            int bar=(w-60)*progress/100;
            g.setColor(new Color(0x52d7c6));g.fillRoundRect(30,143,bar,6,6,6);
            g.setColor(new Color(0xffcf79));g.fillOval(26+bar,142,8,8);
            g.setFont(new Font("Segoe UI",Font.PLAIN,13));
            g.setColor(new Color(0xbad1d9));
            g.drawString(System.nanoTime()-since>12_000_000_000L ?
                "Still loading. First launch can take longer on this PC." :
                "Preparing your journey",30,180);
            g.dispose();
        }
    }
    public void close() {
        if(frame!=null) SwingUtilities.invokeLater(()->{timer.stop();frame.dispose();});
    }
}
