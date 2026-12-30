package hp;
import java.util.*;
import java.util.zip.CRC32C;
/** Frozen 1.0.4 terrain, density, map, climate and water fingerprints. */
public class LegacyTerrainCheck {
 static final String[] EXPECTED = {
   "b0542d53 a752ea0a ae31175c 97d0eacd f089d4d2 7a292850",
   "49a6d342 770f0164 b4e9958c 8bbbdfac a3084922 98bf6e44",
   "fd96f1e1 b8a50f02 76af363d 2fa6c273 0711d4a4 8070e477",
   "b1ad1566 e4f79414 01eb53e2 26e64858 15cd8100 78ee4cfc",
   "16ccc8a1 30246457 bb20acbd fa8cddba 1172957f 608aa7c0",
   "88227232 6249bb11 c30295e6 1b04e003 21f5ae61 a3c94f08",
   "f47b1f2f a2b1e7d7 2d66cd5b 83c4222e aa0ae8fc 6317e03b",
   "ab229a70 d6b40c55 ae35de4f 9ee882ff dd8c1173 34c2f630",
   "dc653b59 bfbb1e6a c5d6a18f 40114b9c 930f52af f4f32807",
   "b7e92fb0 e30ac92a 2d8c26e2 efe06dc1 6b8acaea ed9e642f",
 };
 static long checksum(Chunk c){
   var sum=new CRC32C();
   for(short s:c.t()){sum.update(s&255);sum.update(s>>>8);}
   sum.update(c.d());sum.update(c.bio);sum.update(c.tint);sum.update(c.map);
   for(short s:c.level){sum.update(s&255);sum.update(s>>>8);}
   sum.update(c.flowX);sum.update(c.flowZ);sum.update(c.foam);
   return sum.getValue();
 }
 public static void main(String[] args){
  int row=0;
  for(boolean f:new boolean[]{false,true}) for(Lands preset:Lands.values()) {
    int seed=1337-911*preset.ordinal();
    Gen.Shared s=new Gen.Shared(seed,preset,f ? Gen.Generation.FRONTIER : Gen.Generation.CLASSIC);
    Gen g=new Gen(s);
    var result=new StringJoiner(" ");
    for(int[] point:new int[][]{{-1,-1},{0,-1},{-1,0},{0,0},{-92,148},{107,-69}}) {
       Chunk c=new Chunk(point[0],point[1]);g.generate(c);
       result.add("%08x".formatted(checksum(c)));
    }
    if(!result.toString().equals(EXPECTED[row++])) throw new AssertionError(s.generation+" "+preset+" "+result);
  }
  System.out.println("60 legacy chunks matched 1.0.4");
 }
}
