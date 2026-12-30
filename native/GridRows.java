package hp;

/** Pure row scheduling for the 34x34 padded terrain window. */
final class GridRows {
    static final int WIDTH=34,COUNT=WIDTH*WIDTH;
    private GridRows(){}
    static double coordinate(int origin,int offset){return origin+offset-1+.5;}
    static int end(int origin,int start,int tile){
        if(start<0||start>=WIDTH||tile<=0)throw new IllegalArgumentException("row segment");
        int key=(int)Math.floor(coordinate(origin,start)/tile),end=start+1;
        while(end<WIDTH&&(int)Math.floor(coordinate(origin,end)/tile)==key)end++;
        return end;
    }
}
