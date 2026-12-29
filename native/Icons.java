package hp;

import engine.gfx.Pictures;
import java.nio.file.*;
import java.io.*;
import java.awt.*;
import java.awt.image.BufferedImage;
import java.util.Map;

/** Build the creative block index from Items and the original GUI and block pictures. */
public final class Icons {
    static final int N=96;
    static BufferedImage picture(Path path){
        var img=Pictures.trim(Pictures.clear(Pictures.load(path)));
        var b=new BufferedImage(img.w,img.h,BufferedImage.TYPE_INT_ARGB);
        b.setRGB(0,0,img.w,img.h,img.p,0,img.w);
        return b;
    }
    static void draw(Graphics2D g,int slot,BufferedImage image,int margin){
        int x=slot%16*N,y=slot/16*N;
        double scale=(N-2.*margin)/Math.max(image.getWidth(),image.getHeight());
        int w=(int)Math.round(image.getWidth()*scale),h=(int)Math.round(image.getHeight()*scale);
        g.drawImage(image,x+(N-w)/2,y+(N-h)/2,w,h,null);
    }
    public static void main(String[] args)throws Exception{
        var atlas=new BufferedImage(N*16,N*17,BufferedImage.TYPE_INT_ARGB);
        var g=atlas.createGraphics();
        g.setRenderingHint(RenderingHints.KEY_INTERPOLATION,RenderingHints.VALUE_INTERPOLATION_BICUBIC);
        g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
        Map<String,Path> art=Pictures.list("blocks","items","materials");
        var names=Art.class.getDeclaredMethod("names",int.class);
        names.setAccessible(true);
        var index=new StringBuilder();
        int count=0;
        for(int id=1;id<256;id++)if(Items.placeable(id)){
            String title=new Items.Stack(id,99).name();
            index.append(id).append('\t').append(title).append('\n');
            Path p=null;
            for(String n:(String[])names.invoke(null,id)){
                p=art.get(Pictures.key(n));
                if(p!=null)break;
            }
            if(p!=null){draw(g,id,picture(p),13);count++;}
            else{
                g.setColor(new Color(0xffebc0));
                String[] words=title.split(" ");
                int y=id/16*N+N/2+7-(words.length-1)*9;
                for(String word:words){
                    g.setFont(new Font("Serif",Font.BOLD,Math.min(18,115/word.length())));
                    g.drawString(word,id%16*N+(N-g.getFontMetrics().stringWidth(word))/2,y);
                    y+=19;
                }
            }
        }
        var gui=Pictures.list("gui");
        draw(g,256,picture(gui.get(Pictures.key("slot"))),0);
        draw(g,257,picture(gui.get(Pictures.key("slot on"))),0);
        g.dispose();
        var file=Path.of("native/target/icons.hp1");
        try(var out=new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(file)))){
            out.writeBytes("HPI1");
            byte[] text=index.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8);
            out.writeInt(text.length);out.write(text);
            for(int y=0;y<atlas.getHeight();y++)for(int x=0;x<atlas.getWidth();x++){
                int c=atlas.getRGB(x,y);out.writeInt(c<<8|c>>>24);
            }
        }
        System.out.println(index.toString().lines().count()+" placeable blocks, "+count+" pictures");
    }
}
