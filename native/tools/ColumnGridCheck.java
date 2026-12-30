package hp;

/** Independent scalar comparison across multiple worlds and tile boundaries. */
public final class ColumnGridCheck {
    public static void main(String[] args){
        if(!Live.VERIFY||!Live.NATIVE_LAND)throw new AssertionError("Use -Dhp.verify=true -Dhp.nativeLand=true");
        int windows=0,wet=0,bank=0,dry=0;
        int[][] origins={{0,0},{128,-128},{-384,256}};
        Kernels scratch=new Kernels();
        Gen.Col[] cols=new Gen.Col[GridRows.COUNT];
        for(int i=0;i<cols.length;i++)cols[i]=new Gen.Col();
        for(Lands style:Lands.values())for(Gen.Generation generation:Gen.Generation.values()){
            int seed=generation==Gen.Generation.CLASSIC?-123:5;
            Gen.Shared shared=new Gen.Shared(seed,style,generation);
            Gen gen=new Gen(shared);
            for(int[] origin:origins){
                int x0=origin[0],z0=origin[1];
                for(int i=0;i<cols.length;i++){
                    Gen.Col c=gen.column(GridRows.coordinate(x0,i%GridRows.WIDTH),GridRows.coordinate(z0,i/GridRows.WIDTH),cols[i]);
                    if(c.wl>=0)wet++;else if(c.edge<10)bank++;else dry++;
                }
                scratch.verifyColumnGrid(gen,x0,z0,cols);
                windows++;
            }
        }
        if(windows!=45||wet+bank+dry!=windows*GridRows.COUNT)throw new AssertionError("Missing grid coverage");
        System.out.printf("PASS %d complete padded windows, %d wet %d bank %d dry columns%n",windows,wet,bank,dry);
    }
}
