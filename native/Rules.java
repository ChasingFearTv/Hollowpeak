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
    public static void main(String[] args)throws Exception{
        try(var out=new PrintWriter(Files.newBufferedWriter(Path.of("native/target/rules.hp1")))){
            out.println("HPR1 "+BERRIES+" "+Blocks.TORCH+" "+Blocks.BENCH);
            for(int i=1;i<DEF.length;i++)if(DEF[i]!=null){
                float[] f=FOOD[i];
                out.println("I "+i+" "+DEF[i].max()+" "+(f==null?"0 0":f[0]+" "+f[1])+" "+DEF[i].name());
            }
            for(int i=0;i<256;i++){
                double seconds=hardness(i)*2.2*(1+.6*Math.max(0,tier(i)-1))/(toolFor(i)==0?1.6:1);
                out.print("D "+i+" "+seconds+" "+tier(i));
                drops(out,i,new ArrayList<>());drops(out,i|Blocks.PLACED,new ArrayList<>());out.println();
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
