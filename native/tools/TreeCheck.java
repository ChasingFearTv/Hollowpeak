package hp;
public final class TreeCheck {
    public static void main(String[] args){
        if(!Live.VERIFY)throw new AssertionError("Enable verification");
        String[] kinds={"oak","autumn","joak","birch","pine","cherry","acacia","jungle","palm","cactus","willow","giant","bush_oak","bush_autumn","bush_cherry","bush_acacia","bush_jungle","bush_willow","rock","mossrock","redrock","shroom"};
        int[] count={0};
        Gen.Tree t=new Gen.Tree();
        for(String kind:kinds) for(int j=0;j<256;j++){
            t.t=kind;t.seed=j*0x9e3779b9;t.x=j*104729-800000;t.z=-t.x;t.y=127;
            if(Kernels.canopy.get().draw(t)<0)throw new AssertionError("Fallback "+kind);
            Gen.growTree(t,(x,y,z,id)->count[0]++);
        }
        System.out.println(kinds.length*256+" generated features, "+count[0]+" matching ordered block writes");
    }
}
