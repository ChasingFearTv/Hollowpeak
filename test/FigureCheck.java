package hp;
public class FigureCheck {
    public static double[] spot(Gen g,boolean winter){
        Gen.Col o=new Gen.Col();
        for(int n=0;n<160000;n++){
            int x=(n%400-200)*43,z=(n/400-200)*43;
            g.land(x,z,o);
            if(o.h<Blocks.SEA+14||o.mm>.18)continue;
            if(winter){
                if(o.bio!=7&&o.bio!=29)continue;
                for(Gen.Tree t:g.treesFor(x>>4,z>>4))
                    if(t.snowy&&t.t.equals("pine"))return new double[]{t.x,t.y,t.z};
            } else if((o.surfaceBio==4)!=(o.bio==4)){
                int sand=0;
                for(int i=-36;i<36;i+=4)for(int j=-36;j<36;j+=4)
                    if(g.land(x+i,z+j,o).surfaceBio==4)sand++;
                if(sand>90&&sand<230){
                    double y=g.column(x,z,o).h;
                    if(o.edge<40||y<Blocks.SEA+12)continue;
                    boolean flat=true;
                    for(int a:new int[]{-35,0,35})for(int b:new int[]{-35,0,35})
                        if(Math.abs(g.column(x+a,z+b,o).h-y)>12)flat=false;
                    if(flat)return new double[]{x,y,z};
                }
            }
        }
        return null;
    }
    public static void zoom(Game g,double h,double mid){g.menu.aim(h,mid);}
    public static void yaw(Game g,double a){g.menu.dollYaw=(float)a;}
    public static void unequip(Game g,Wear.Slot slot){g.menu.maker.clothes[slot.ordinal()]=null;}
    public static void equip(Game g,Wear.Slot slot,int material,Rarity rarity){
        g.menu.maker.clothes[slot.ordinal()]=new Wear(slot,material,rarity,Wear.Boon.NONE);
    }
}