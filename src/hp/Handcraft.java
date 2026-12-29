package hp;

import engine.anim.Shape;
import static engine.anim.Sculpt.*;

/** Close-up surface details in the item's own coordinates. */
final class Handcraft {
    static void finish(Shape s,int id) {
        final int gold=0xe5b85c;
        switch(id) {
            case Items.STICK -> {
                for(int i=-2;i<=2;i++){
                    double z=i*.024;
                    s.at(.017,.018,0).paint(CLOTH,(i&1)==0?0xcdac76:0x967043)
                     .lathe(10,1,1,z-.012,.034,z-.008,.041,z+.009,.041,z+.012,.034);
                }
                s.at(0,0,0).paint(WOOD,0xcfa063).bar(8,-.03,0,-.4,.034,-.03,0,-.401,0)
                  .bar(8,-.01,-.01,.4,.026,-.01,-.01,.401,0);
            }
            case Items.BONES -> {
                s.paint(BONE,0xf2e0bf).lathe(12,1,1,-.32,.059,-.26,.069,-.14,.049,0,.046,.17,.051,.26,.064,.32,.058);
                for(int i:new int[]{-1,1})for(int j:new int[]{-1,1})
                    s.paint(BONE,0xe8dcc0).bar(10,0,i*.035,j*.265,.059,0,i*.059,j*.32,.071,0,i*.06,j*.374,.045,0,i*.06,j*.395,0);
            }
            case Items.FANG,Items.DRAGONTOOTH -> {
                boolean dragon=id==Items.DRAGONTOOTH;
                double z=dragon?-.33:-.283,r=dragon?.138:.094;
                s.at(0,dragon?-.09:-.05,0).paint(BONE,0x9d7857)
                 .lathe(16,1,1,z-.05,0,z-.044,r*.73,z-.022,r,z+.03,r*.93);
                for(int i=0;i<14;i++){
                    double a=i*Math.PI/7;
                    s.paint(BONE,i%2==0?0xcea779:0xe3cfb1).bar(4,r*Math.cos(a),r*Math.sin(a),z,.012,
                        .7*r*Math.cos(a),r*.72*Math.sin(a)+.046,z+.135,.001);
                }
                s.at(0,0,0);
            }
            case Items.ANTLER -> {
                s.at(0,-.10,0).paint(BONE,0x976139).lathe(15,1,1,-.41,0,-.4,.053,-.37,.076,-.34,.053,-.31,.046);
                for(int i=0;i<12;i++)s.paint(BONE,0xc79b6c).gem(.06*Math.sin(.524*i),.06*Math.cos(.524*i),-.368,.018);
                s.at(0,0,0).paint(BONE,0xd8c09a).bar(8,0,0,-.07,.028,-.08,.095,.16,.017,-.13,.12,.23,0);
            }
            case Items.FEATHER -> {
                for(int i=0;i<21;i++){
                    double z=-.29+i*.028,w=.096*Math.pow(Math.sin((i+1)*Math.PI/23),.61);
                    for(int side:new int[]{-1,1}){
                        if(i==4 && side==1 || i==14 && side==-1)continue;
                        s.paint(FEATHER,i>16?0x91644e:i%4==0?0xd0b594:0xf7e8d0)
                            .bar(5,0,0,z,.009,0,w*side*.65,z+.046,.008,0,w*side,z+.081,.001);
                    }
                }
            }
            case Items.CORE -> {
                s.paint(METAL,0xa37544).lathe(16,1,1,.108,.19,.13,.19,.13,.223,.107,.224);
                for(int i=0;i<8;i++){
                    double a=i*Math.PI/4;
                    s.paint(GLOSS,0xb7fff9).glow(.53).gem(.238*Math.cos(a),.238*Math.sin(a),.122,.023);
                }
            }
            case Items.BUTTER -> {
                s.paint(CLOTH,0xf4e7c5).box(0,-.088,0,.196,.008,.283);
                for(int i:new int[]{-1,1})s.paint(CLOTH,0xe8ce9c).box(.163*i,-.044,0,.008,.05,.272)
                    .paint(CLOTH,0x528f76).box(.172*i,-.055,0,.003,.012,.27);
                for(int i=-2;i<=2;i++)s.paint(SKIN,0xffe996).bar(8,-.115,.089,.08*i,.002,.092,.089,.08*i,.01,.141,.089,.08*i,.001);
            }
            case Items.HIDE,Items.WRAITHCLOTH -> {
                boolean spirit=id==Items.WRAITHCLOTH;
                for(int i=-6;i<=6;i++){
                    double z=.041*i;
                    double y=spirit?-.245+.16*(z+.25):-.28+.03*(z+.25);
                    s.paint(spirit?GLOW:CLOTH,spirit?0xa4d6f5:0xffd093).glow(spirit?.52:0)
                      .bar(5,-.012,y,z,.006,0,y-.017,z+.004,.008,.014,y+.005,z+.01,.005);
                }
                s.warp(v->v[0]+=.023*Math.sin(24*v[1]+4*v[2]));
            }
            case Items.COALS -> {
                for(int i=0;i<7;i++)s.paint(STONE,0x514c59).gem(.12*Math.sin(i*.9),.10*Math.cos(i*.9),.075*Math.cos(i*3),.085);
            }
            case Items.NIGHTSHARD -> {
                for(int i=0;i<4;i++)s.at(.025*(i-2),.018*i,0).paint(GLOSS,0x9363d9).glow(.21)
                    .blade(-.24,-.025,.025,.035,-.14,-.054,.05,.042,.22-.07*i,0,0,0);
                s.at(0,0,0);
            }
            default -> {}
        }
        if(Trinket.of(id)==Trinket.SATCHEL) {
            s.paint(LEATHER,0x613721).bar(10,-.16,.18,0,.023,-.13,.31,0,.023,.12,.31,0,.023,.16,.18,0,.023);
            for(int i=-6;i<=6;i++)s.paint(CLOTH,0xedc781).bar(5,.04*i-.012,.015,.17,.004,.04*i+.012,.015,.17,.004);
            for(int j:new int[]{-1,1})s.paint(METAL,gold).gem(.14*j,0,.21,.019);
        }
        if(Trinket.of(id)==Trinket.GRIMOIRE) {
            for(int side:new int[]{-1,1}){
                double y=side*.092;
                for(int j:new int[]{-1,1}){
                    s.paint(METAL,gold).bar(6,0,y,.035,.007,j*.071,y,.14,.005);
                    s.paint(GLOSS,0x649689).bar(10,0,y,.02,.013,.076*j,y,.055,.046,.14*j,y,.073,.004)
                        .paint(GLOSS,0x4a676c).bar(9,0,y,-.01,.018,.07*j,y,-.066,.039,.099*j,y,-.139,.004)
                        .paint(GLOW,0xffdc84).glow(.4).gem(.084*j,y*1.43,.055,.015);
                }
                s.paint(METAL,gold).bar(8,0,y,-.089,.006,0,y,.024,.021,0,y,.084,.007);
            }
            s.zUp();
        }
        // Bake fine veins and grain into the vertex colours of untextured materials.
        s.warp(v->{
            int mat=(int)v[10];
            if(mat!=WOOD && mat!=LEATHER && mat!=CLOTH && mat!=BONE && mat!=STONE)return;
            double wave=Math.sin(59*v[0]+21*v[1]+7*v[2]+id+Math.sin(v[2]*12));
            double factor=.93+.07*wave;
            int c=(int)v[8];
            v[8]=((int)((c>>16&255)*factor)<<16)|((int)((c>>8&255)*factor)<<8)|(int)((c&255)*factor);
        });
    }
}
