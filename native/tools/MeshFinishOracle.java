package hp;

import engine.gfx.MeshData;
import engine.gfx.MeshWriter;

/** Independent original MeshWriter fixture. Compile against unchanged source. */
public class MeshFinishOracle extends MeshWriter {
    private static final int LAST_CASE=66;
    private static final class Rng {
        int x;
        Rng(int seed){x=seed;}
        int next(){x^=x<<13;x^=x>>>17;x^=x<<5;return x;}
    }
    protected void load(int test,boolean onlyDaylight){
        begin(1024);parts=true;shallow=onlyDaylight;
        int count=test==0?0:test==64?160001:test==65?160003:test==66?280001:1+test*37%307;
        Rng r=new Rng(0x7a9331e5^test);
        v.need(count*7);
        for(int i=0;i<count;i++)for(int w=0;w<7;w++){
            int x=r.next();
            if(w==4)x=(x&~255)|((test==65?false:test==66?i%3==0:test%7==1||(test%7!=2&&i%3==0))?1:0);
            v.a[v.n++]=x;
        }
        Buf[] groups={si,ci,wi};
        for(int j=0;j<groups.length;j++){
            int n=count==0?0:test>=64?count/(j+1):(test%7==3&&j==0)||(test%7==4&&j!=0)?0:(test*(j+7)+11)%181;
            Buf b=groups[j];b.need(n*3);
            for(int i=0;i<n*3;i++)b.a[b.n++]=Integer.remainderUnsigned(r.next(),count);
        }
        // Exercise retained non-triangle streams and exact leaf bounds too.
        if(test%5!=0){g.need(4);for(int j=0;j<4;j++)g.a[g.n++]=r.next();}
        if(test%3!=0){l.need(5);for(int j=0;j<5;j++)l.a[l.n++]=r.next();}
    }
    protected MeshData reference(){return finish();}
    private static long hash(long h,int v){return(h^Integer.toUnsignedLong(v))*0x100000001b3L;}
    private static long array(long h,int[] a){h=hash(h,a.length);for(int x:a)h=hash(h,x);return h;}
    static long digest(MeshData m){
        long h=0xcbf29ce484222325L;
        h=array(h,m.v);h=array(h,m.i);h=array(h,m.deep==null?new int[0]:m.deep.v);h=array(h,m.deep==null?new int[0]:m.deep.i);
        for(int x:new int[]{m.nv,m.nSolid,m.nCut,m.nWater,m.deep==null?0:m.deep.nv,m.deep==null?0:m.deep.nSolid})h=hash(h,x);
        return h;
    }
    public static void main(String[] args){
        MeshFinishOracle f=new MeshFinishOracle();
        for(int i=0;i<=LAST_CASE;i++)for(int s=0;s<2;s++){
            f.load(i,s==1);MeshData m=f.reference();
            System.out.printf("%d %d %016x%n",i,s,digest(m));
        }
    }
}
