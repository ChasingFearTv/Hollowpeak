package hp;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import static hp.Items.*;

public final class Rules {
    // Enumerate the exact random branches in Items.drops at base luck.
    static class Choice extends RuntimeException {int n;Choice(int n){this.n=n;}}
    static void drops(PrintWriter out,int v,List<Integer> path){
        try{
            int[][] loot=Items.drops(v,new Random(){
                int i;
                public int nextInt(int n){if(i==path.size())throw new Choice(n);return path.get(i++);}
            },0);
            out.print(" 0 "+loot.length);
            for(int[] item:loot)out.print(" "+item[0]+" "+item[1]);
        }catch(Choice c){
            out.print(" "+c.n);
            for(int i=0;i<c.n;i++){path.add(i);drops(out,v,path);path.removeLast();}
        }
    }
    static String strike(engine.combat.Weapon w){
        var style=w.style();var a=style.light[0];double speed=w.speed*style.speed;
        return (w.damage*a.damage)+" "+(a.from/speed)+" "+(a.cancel/speed)+" "+(w.kind.to*w.reach+a.reach)+" "+(a.stamina*w.effort*(w.kind.two?1.25:1));
    }
    public static void main(String[] args)throws Exception{
        try(var out=new PrintWriter(Files.newBufferedWriter(Path.of("native/target/rules.hp1")))){
            out.println("HPR3 "+BERRIES+" "+Blocks.TORCH+" "+Blocks.BENCH);
            out.println("A "+strike(new engine.combat.Weapon("Fists",engine.combat.Weapon.Kind.FISTS,3)));
            for(int i=1;i<DEF.length;i++)if(DEF[i]!=null){
                float[] f=FOOD[i];
                if(fuel(i)>0)out.println("F "+i+" "+fuel(i));
                out.println("I "+i+" "+DEF[i].max()+" "+(f==null?"0 0":f[0]+" "+f[1])+" "+DEF[i].name());
            }
            for(int i=0;i<256;i++){
                if(Openings.storage(i)||i==Blocks.FURNACE)out.println("C "+i+" "+(i==Blocks.FURNACE?1:0));
                double seconds=hardness(i)*2.2*(1+.6*Math.max(0,tier(i)-1))/(toolFor(i)==0?1.6:1);
                out.print("D "+i+" "+seconds+" "+tier(i)+" "+toolFor(i)+" "+(hardness(i)>.1?1:0));
                drops(out,i,new ArrayList<>());drops(out,i|Blocks.PLACED,new ArrayList<>());out.println();
            }
            for(int id=1;id<DEF.length;id++)if(smelt(id)!=0)out.println("S "+id+" "+smelt(id));
            for(Type type:Type.values())for(int h=0;h<HEADS.length&&!Tree.last(h);h++)
            for(int d=0;d<HANDLES.length;d++)for(int g=0;g<GEMS.length;g++){
                Tool t=new Tool(type,h,d,g);
                int a=HEADS[h].item(), b=HANDLES[d].item();
                var cost=new LinkedHashMap<Integer,Integer>();
                cost.put(a,type.heads);
                cost.merge(b,type.kind.two?2:1,Integer::sum);
                if(g>0)cost.merge(GEMS[g].item(),1,Integer::sum);
                if(type.gun()){
                    cost.putIfAbsent(IRON_BAR,1);
                    if(h==5)cost.put(CORE,1);
                }
                int mask=switch(type){case PICK->2;case AXE,GREATAXE->4;case SHOVEL->8;case HAMMER->10;default->0;};
                double speed=3*t.digSpeed()/HEADS[0].speed()*(type==Type.HAMMER?.42:1);
                out.print("T "+type.ordinal()+" "+h+" "+d+" "+g+" "+t.uses()+" "+t.tier()+" "+mask+" "+speed);
                for(int wet=0;wet<2;wet++)for(int rock=0;rock<2;rock++)
                    out.print(" "+Materials.wear(t,null,rock!=0,false,wet!=0));
                out.print(" "+(Materials.mends(t)?1:0));
                out.print(" "+strike(t.weapon));out.print(" "+type.label.replace(' ','_')+" "+HEADS[h].name().replace(' ','_')+" "+HANDLES[d].name().replace(' ','_')+" "+GEMS[g].name().replace(' ','_'));
                for(var e:cost.entrySet()){
                    int item=e.getKey();
                    int want=item==Blocks.P_OAK?ANYPLANK:item==Blocks.COBBLE?ANYSTONE:item;
                    out.print(" "+e.getValue()+":");
                    for(int i=1;i<DEF.length;i++)if(DEF[i]!=null&&fits(want,i))out.print(i+",");
                }
                out.println();
            }
            int[] starter={-1,0,1,2,1,-1};
            for(Wear.Slot slot:Wear.Slot.values()){
                for(int j=0;j<Materials.GUARDS.length&&!Tree.lastGuard(j);j++){
                    int i=slot.ordinal();
                    for(int kit=0;kit<=(starter[i]==j?1:0);kit++){
                        var w=new Wear(slot,j,kit!=0&&i==4?Rarity.UNCOMMON:Rarity.COMMON,Wear.Boon.NONE);
                        var guard=w.guard();
                        int id=40000+i*64+(kit==1?63:j);
                        double stop=w.armor()*Math.clamp(2-guard.lets()[1],0.,1.6);
                        out.print("W "+id+" "+w.uses()+" "+stop+" "+guard.weight()*slot.share+" "+Dress.hides(w)+" "+w.name.replace(' ','_'));
                        if(kit==0){
                            int item=guard.item(),want=item==Blocks.P_OAK?ANYPLANK:item==Blocks.COBBLE?ANYSTONE:item;
                            out.print(" "+(item==FIBER?slot.parts*2:slot.parts)+":");
                            for(int n=1;n<DEF.length;n++)if(DEF[n]!=null&&fits(want,n))out.print(n+",");
                            if(item!=FIBER)out.print(" 2:"+FIBER+",");
                        }
                        out.println();
                    }
                }
            }
            for(var r:RECIPES){
                out.print("R "+r.out()+" "+r.n()+" "+(r.bench()?1:0));
                for(int[] in:r.in()){
                    out.print(" "+in[1]+":");
                    for(int i=1;i<DEF.length;i++)if(DEF[i]!=null&&fits(in[0],i))out.print(i+",");
                }
                out.println();
            }
        }
        System.out.println(DEF.length+" definitions, "+RECIPES.size()+" recipes");
    }
}

