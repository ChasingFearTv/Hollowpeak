package hp;

import engine.gfx.MeshData;

/** Windows JDK25 FFM test: exercise the actual production adapter. */
public final class MeshFinishCheck extends MeshFinishOracle {
    public static void main(String[] args){
        MeshFinishCheck f=new MeshFinishCheck();
        Kernels.MeshFinish scratch=new Kernels.MeshFinish();
        long vertices=0,indices=0;
        for(int i=0;i<=66;i++)for(int s=0;s<2;s++){
            f.load(i,s==1);
            vertices+=f.v.n/7;indices+=f.si.n+f.ci.n+f.wi.n;
            MeshData candidate=scratch.finish(f.shallow,f.v,f.si,f.ci,f.wi,f.g,f.l);
            Kernels.MeshFinish.verify(candidate,f.reference());
        }
        // Exercise small and empty fixtures after the oversized ephemeral map.
        for(int i:new int[]{4,0}){
            f.load(i,false);
            MeshData candidate=scratch.finish(false,f.v,f.si,f.ci,f.wi,f.g,f.l);
            Kernels.MeshFinish.verify(candidate,f.reference());
        }
        System.out.printf("134 original MeshWriter cases, %d source vertices, %d source indices; exact arrays and metadata; 2 reuse checks%n",vertices,indices);
    }
}
