package hp;
import java.io.*;
import java.util.Random;
public final class EditRequestCheck {
    static final int VOX=524288;
    static void check(boolean b) { if(!b) throw new AssertionError(); }
    static void reject(EditRequest r, byte[] bytes) throws Exception {
        try { r.read(new DataInputStream(new ByteArrayInputStream(bytes)),VOX); }
        catch(IOException expected) { return; }
        throw new AssertionError("accepted malformed request");
    }
    public static void main(String[] args) throws Exception {
        Random rng=new Random(30);
        EditRequest r=new EditRequest();
        long entries=0;
        for(int trial=0;trial<200;trial++){
            ByteArrayOutputStream buf=new ByteArrayOutputStream();
            DataOutputStream out=new DataOutputStream(buf);
            int[][] expected=new int[9][];
            for(int k=0;k<9;k++){
                int count=trial%4==0?0:trial%17==0?5000:rng.nextInt(80);
                expected[k]=new int[count*2];out.writeInt(count);
                for(int j=0;j<count*2;j+=2){
                    int i=rng.nextInt(VOX);short v=(short)rng.nextInt();
                    expected[k][j]=i;expected[k][j+1]=v;
                    out.writeInt(i);out.writeShort(v);entries++;
                }
            }
            byte[] bytes=buf.toByteArray();
            DataInputStream in=new DataInputStream(new ByteArrayInputStream(bytes));
            r.read(in,VOX);check(in.available()==0);
            for(int k=0;k<9;k++){
                check(r.length(k)==expected[k].length);
                for(int j=0;j<r.length(k);j++)check(r.word(k,j)==expected[k][j]);
            }
            r.releaseLarge();
            for(int k=0;k<9;k++)check(r.length(k)==0);
            reject(r,java.util.Arrays.copyOf(bytes,bytes.length-1));
            r.releaseLarge();
        }
        reject(r,new byte[]{-1,-1,-1,-1});
        reject(r,new byte[]{0,8,0,1});
        reject(r,new byte[]{0,0,0,1,-1,-1,-1,-1,0,0});
        // The cache must be exactly pristine after every request, including
        // duplicate edits, empty snapshots, and large reusable buffers.
        short[] cells=new short[VOX]; byte[] density=new byte[VOX];
        for(int i=0;i<VOX;i++){cells[i]=(short)rng.nextInt();density[i]=(byte)rng.nextInt();}
        short[] base=cells.clone(); byte[] baseDensity=density.clone();
        long overlayEdits=0;
        for(int trial=0;trial<240;trial++){
            ByteArrayOutputStream buf=new ByteArrayOutputStream();
            DataOutputStream out=new DataOutputStream(buf);
            short[] expected=base.clone(); byte[] expectedDensity=baseDensity.clone();
            for(int k=0;k<9;k++){
                int count=k==4?(trial%5==0?0:trial%7==0?9000:120):0;
                out.writeInt(count);
                for(int j=0;j<count;j++){
                    int i=rng.nextInt(97);short word=(short)(j%4==0?30:j%4==1?5:j%4==2?0:0x8050);
                    out.writeInt(i);out.writeShort(word);overlayEdits++;
                    expected[i]=word;expectedDensity[i]=(byte)(word>0&&word<30?70:word==30?0:-128);
                }
            }
            r.read(new DataInputStream(new ByteArrayInputStream(buf.toByteArray())),VOX);
            r.apply(4,cells,density);
            check(java.util.Arrays.equals(cells,expected));check(java.util.Arrays.equals(density,expectedDensity));
            r.restore(4,cells,density);r.releaseLarge();
            check(java.util.Arrays.equals(cells,base));check(java.util.Arrays.equals(density,baseDensity));
        }
        System.out.println("PASS: 240 complete overlay snapshots, "+overlayEdits+" edits, exact pristine cache restoration");
        System.out.println("PASS: 200 reusable HPL8 requests, "+entries+" edits, 203 malformed cases");
    }
}
