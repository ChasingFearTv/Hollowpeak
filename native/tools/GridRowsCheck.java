package hp;
import java.util.ArrayList;
import java.util.List;
import java.util.Random;

/** Exercises the actual pure scheduling helper without native libraries. */
public final class GridRowsCheck {
    private static long tile(int x0,int z0,int i,int j){
        int x=(int)Math.floor((x0+i-1+.5)/128),z=(int)Math.floor((z0+j-1+.5)/128);
        return ((long)x<<32)|(z&0xffffffffL);
    }
    private static void append(List<Long> list,long key){
        if(list.isEmpty()||list.get(list.size()-1)!=key)list.add(key);
    }
    public static void main(String[] args){
        Random random=new Random(0x394813L);
        boolean[] active=new boolean[GridRows.COUNT];
        long cells=0,runs=0;
        for(int c=0;c<4096;c++){
            int x0=c<256?Integer.MIN_VALUE+c:c<512?Integer.MAX_VALUE-(c-256):random.nextInt();
            int z0=c%2==0?-x0:random.nextInt();
            List<Long> scalar=new ArrayList<>(),batch=new ArrayList<>();
            for(int j=0;j<34;j++)for(int i=0;i<34;i++){
                int index=i+j*34;
                active[index]=random.nextInt(5)<c%5;
                if(active[index])append(scalar,tile(x0,z0,i,j));
                if(GridRows.coordinate(x0,i)!=x0+i-1+.5||GridRows.coordinate(z0,j)!=z0+j-1+.5)throw new AssertionError("coordinate");
            }
            for(int j=0;j<34;j++){
                int segments=0;
                for(int i=0;i<34;){
                    int end=GridRows.end(x0,i,128);
                    if(end<=i||end>34)throw new AssertionError("run bounds");
                    long key=tile(x0,z0,i,j);
                    int first=i;
                    while(first<end&&!active[first+j*34])first++;
                    if(first<end)append(batch,tile(x0,z0,first,j));
                    for(int k=i;k<end;k++){
                        if(tile(x0,z0,k,j)!=key)throw new AssertionError("split tile");
                        cells++;
                    }
                    if(end<34&&tile(x0,z0,end,j)==key)throw new AssertionError("unnecessary split");
                    segments++;runs++;i=end;
                }
                if(segments>2)throw new AssertionError("too many segments");
            }
            if(!scalar.equals(batch))throw new AssertionError("tile discovery order");
        }
        if(cells!=4096L*GridRows.COUNT)throw new AssertionError("coverage");
        System.out.printf("PASS 4096 padded windows, %d cells, %d tile-aligned row segments, scalar tile-transition order preserved%n",cells,runs);
    }
}
