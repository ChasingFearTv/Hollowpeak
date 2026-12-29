package hp;

import engine.anim.*;
import static engine.anim.Sculpt.*;

/** The grip is the origin and the arrow travels along +Z. All dimensions are in metres. */
final class Bow {
    private static final int GOLD=0xc38b43, LIGHT=0xf3cc80, DARK=0x442619, YEW=0x99502a, INLAY=0x25666a;
    static final int FRAMES=16;
    static final double GRIP=.015;
    static double nock(double draw){return -.155-.42*draw;}
    static void make(Shape s,double draw) {
        // Glued strips of heartwood and sapwood with horn recurves.
        for(int side:new int[]{-1,1}) {
            double[][] sections=new double[29][];
            for(int i=0;i<sections.length;i++) {
                double t=i/28.0;
                double y=side*(.08+t*(.65-.08*draw));
                double z=.065*Math.sin(t*5.6)-.15*t*t+.115*Math.pow(t,14)-.18*draw*t*t;
                double width=.030-.019*t+.008*Math.sin(t*Math.PI*3)*Math.pow(1-t,2);
                sections[i]=new double[]{y,z,width};
            }
            for(int i=1;i<sections.length;i++){
                double[] a=sections[i-1],b=sections[i];
                boolean trim=i==1 || i==3 || i==6 || i==22 || i==26 || i==28;
                int color=trim?GOLD:i==2 || i>22?DARK:YEW;
                s.paint(trim?METAL:WOOD,color).bar(10,0,a[0],a[1],a[2],0,b[0],b[1],b[2]);
                for(int j:new int[]{-1,1}) {
                    double w=i<7?.006:.0035;
                    s.paint(trim?METAL:WOOD,trim?LIGHT:i<7?INLAY:0xd79954)
                     .bar(5,j*a[2]*.92,a[0],a[1],w,j*b[2]*.92,b[0],b[1],w);
                }
            }
            for(int i:new int[]{1,3,6,22,26}) {
                double[] p=sections[i];
                s.paint(METAL,LIGHT).bar(10,0,p[0]-.004,p[1],p[2]+.003,0,p[0]+.004,p[1],p[2]+.003);
            }
            double[] end=sections[26];
            s.paint(CLOTH,0xebdec4).bar(5,0,end[0],end[1],.0023,.03,.067,nock(draw),.0023);
            // A leaf ornament and inset blue glass on the inside of each limb.
            double[] mid=sections[4];
            s.paint(METAL,GOLD).bar(8,0,side*.096,-.016,.006,0,mid[0],mid[1]-.036,.026,0,side*.245,mid[1]-.024,.002);
            s.paint(GLOSS,0x3bbdb2).gem(0,mid[0],mid[1]-.055,.014);
        }
        for(int i=-6;i<=6;i++){
            double y=i*.012;
            s.paint(LEATHER,i%2==0?0x512c22:0x704030).bar(14,0,y-.007,0,GRIP,0,y+.007,0,GRIP-.001);
        }
        s.paint(METAL,GOLD).box(.031,.05,0,.023,.004,.017);
    }
    static void arrow(Shape s,int tip) {
        int k=tip-Items.ARROW;
        int trim=new int[]{0xc0c7ca,0xed672f,0x82e7fc,0x96cf52}[k];
        int shade=new int[]{0x495360,0x8b311a,0x247796,0x2a6944}[k];
        s.paint(WOOD,0x9e6034).bar(10,0,0,-.405,.009,0,0,.299,.011);
        for(double z:new double[]{-.394,-.362,-.245,.243,.268,.292})
            s.paint(METAL,z==.268?trim:GOLD).bar(10,0,0,z-.006,.012,0,0,z+.006,.012);
        for(int sign:new int[]{-1,1}) s.paint(BONE,0xe2d9bb).bar(6,0,0,-.39,.011,0,sign*.01,-.42,.005);
        // Three vanes with alternating feather barbs. Both sides are visible.
        for(int j=0;j<3;j++){
            double a=j*2*Math.PI/3;
            for(int i=0;i<9;i++){
                double t=i/9.,z=-.36+.112*t, r=.038-.023*t*t;
                double x=Math.cos(a),y=Math.sin(a);
                double[] p={x*.008,y*.008,z},q={x*.008,y*.008,z+.014},b={x*r,y*r,z-.015},c={x*r,y*r,z-.029};
                s.paint(CLOTH,i==2 || i==6?0xffe6b4:i%2==0?trim:shade).face(p,q,b,c).face(c,b,q,p);
            }
        }
        s.paint(METAL,shade).lathe(10,1,1,.28,.014,.30,.017,.365,.012,.425,0);
        // Different profiles for the flint, forked fire, long ice and barbed poison heads.
        double width=new double[]{.033,.041,.027,.036}[k],back=new double[]{.30,.26,.317,.249}[k];
        for(int side:new int[]{-1,1}) {
            double[] edge={side*width,0,back}, tipPoint={0,0,.437}, root={0,0,.285};
            for(int face:new int[]{-1,1}){
                double[] ridge={0,.014*face,.325};
                s.paint(k==2?GLOSS:METAL,face*side==1?trim:shade)
                 .face(root,edge,tipPoint,ridge).face(ridge,tipPoint,edge,root);
                s.paint(METAL,0xe4d6b2).bar(4,side*width,0,back,.002,0,0,.437,.0008);
            }
            if(k==1 || k==3) s.paint(METAL,trim).bar(5,0,0,.348,.01,0,side*.022,.283,.001);
        }
        if(k!=0) s.paint(GLOSS,trim).glow(.65).gem(0,0,.278,.016);
    }
    static void held(Game g,Player p,double x,double y,double z,double[] axis,double scale,float hurt,float fade) {
        int frame=(int)Math.round(p.drawTime*FRAMES);
        double draw=(double)frame/FRAMES;
        g.gear.hold(g.gear.bow(frame),x,y,z,axis,scale,hurt,fade,0);
        if(frame>0){
            double[] shift=Q.rot(axis,.03,.067,nock(draw)+.42);
            g.gear.hold(g.gear.item(p.arrow),x+shift[0]*scale,y+shift[1]*scale,z+shift[2]*scale,axis,scale,hurt,fade,0);
        }
    }
}