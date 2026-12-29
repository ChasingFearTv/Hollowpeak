package hp;

/** Runs the bridge comparison on actual river tiles, including wet columns. */
public final class RiverCheck {
    public static void main(String[] args) {
        if(!Live.VERIFY)throw new AssertionError("Use -Dhp.verify=true");
        int wet=0,bank=0,foam=0,falls=0,lake=0;
        for(int seed:new int[]{5,-123,1337}){
            Gen gen=new Gen(new Gen.Shared(seed));
            for(int z=-768;z<=768;z+=6)for(int x=-768;x<=768;x+=6){
                Gen.Col c=gen.column(x+.5,z+.5,new Gen.Col());
                if(c.wl>0){wet++;if(c.ww==99)lake++;}
                else if(c.edge<10)bank++;
                if(c.foam>0)foam++;
                if(c.fall>0)falls++;
            }
        }
        System.out.printf("wet %d bank %d foam %d fall %d lake %d%n",wet,bank,foam,falls,lake);
        if(wet==0||bank==0||foam==0)throw new AssertionError("Missing river coverage");
    }
}
