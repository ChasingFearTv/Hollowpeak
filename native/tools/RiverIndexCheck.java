package hp;
import java.util.*;
public final class RiverIndexCheck {
    public static void main(String[] args){
        Random r=new Random(43017);long full=0,visited=0;int cases=0;
        for(int c=0;c<128;c++){
            ArrayList<Rivers.Seg> src=new ArrayList<>();float x=r.nextInt(20000)-10000,z=r.nextInt(20000)-10000;
            int n=c==0?0:1+r.nextInt(1800);
            for(int i=0;i<n;i++){
                Rivers.Seg s=new Rivers.Seg();s.x0=x;s.z0=z;s.x1=x+=r.nextFloat()*12-2;s.z1=z+=r.nextFloat()*10-5;s.w=r.nextFloat()*20;
                if(i%41==0){s.x1=s.x0;s.z1=s.z0;s.w=68;}
                if(c%17==0&&i==0)s.x0=Float.NaN;
                src.add(s);
            }
            RiverIndex index=new RiverIndex(src);
            for(int q=0;q<64;q++){
                double x0=x-r.nextInt(10000),z0=z-r.nextInt(1000),x1=x0+240,z1=z0+240;
                if(n>0&&q%4==0){Rivers.Seg s=src.get(r.nextInt(n));x0=Math.max(s.x0,s.x1)+s.w;z0=s.z0-10;x1=x0+240;z1=z0+240;}
                ArrayList<Rivers.Seg> expected=new ArrayList<>(),actual=new ArrayList<>();
                for(Rivers.Seg s:src){double w=s.w;if(Math.max(s.x0,s.x1)+w<x0||Math.min(s.x0,s.x1)-w>x1||Math.max(s.z0,s.z1)+w<z0||Math.min(s.z0,s.z1)-w>z1)continue;expected.add(s);}
                visited+=RiverIndex.append(index,actual,x0,z0,x1,z1);full+=src.size();cases++;
                if(!expected.equals(actual))throw new AssertionError("index order or coverage "+c+"/"+q);
            }
        }
        System.out.println("PASS "+cases+" ordered tile queries, "+full+" scalar visits vs "+visited+" indexed segment visits");
    }
}
