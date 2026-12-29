package hp;

public final class BetaCheck {
    public static boolean unrank(Game g,Perk c){return g.player.perks.catalogue(c,true);}
    public static boolean ceiling(Game g,int x,int y,int z){
        for(int i=0;i<3;i++){
            if(FluidEffects.seep(g.world,x-1,y,z-i)!=(i==2?Blocks.AIR:Blocks.LAVA) ||
               FluidEffects.seep(g.world,x+1,y,z-i)!=(i==2?Blocks.AIR:Blocks.WATER))return false;
        }
        return FluidEffects.seep(g.world,x,y,z)==Blocks.AIR;
    }
}
