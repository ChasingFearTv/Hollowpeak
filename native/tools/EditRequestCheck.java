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
        System.out.println("PASS: 200 reusable HPL8 requests, "+entries+" edits, 203 malformed cases");
    }
}
