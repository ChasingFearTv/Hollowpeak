# Execute the two original Harvest.fell traversals against the Rust test trees.
$ErrorActionPreference='Stop'
Push-Location (Resolve-Path "$PSScriptRoot/../..")
try{
    $text=Get-Content src/hp/Harvest.java -Raw
    $i=$text.IndexOf('World w = g.world; int id = w.id(x, y, z); HashSet<Long> seen')
    if($i -lt 0){throw 'Review Harvest.fell start'}
    $j=$text.IndexOf('for (int[] c : trunk) { w.set(',$i)
    if($j -lt 0){throw 'Review Harvest.fell end'}
    $body=$text.Substring($i,$j-$i).Replace('World w = g.world;', 'var w = new Fixture();')
    $src=@"
package hp;
import java.util.*;
import static hp.Blocks.*;
public class TreeOracle {
    static int mode;
    static class Fixture {
        int id(int x,int y,int z){return get(x,y,z)&255;}
        int get(int x,int y,int z){
            if(mode==1){
                if(x==0&&z==0&&y>=0&&y<6)return T_OAK;
                if(y==6&&Math.abs(x)<=2&&Math.abs(z)<=2)return L_OAK;
                return AIR;
            }
            if(x==0&&z==0&&y>=-1&&y<=1||x==1&&y==2&&z==1)return T_OAK;
            if(x==1&&y==3&&z==1)return T_OAK|PLACED;
            if(x==2&&y==2&&z==1)return T_BIRCH;
            if(x==1&&y==2&&z>=2&&z<=7)return L_OAK;
            if(x==1&&y==2&&z==8)return L_CHERRY;
            if(x==1&&y==3&&z==2)return GLOWFRUIT;
            return AIR;
        }
    }
    static void check(int x,int y,int z){
        $body
        long fruit=leaves.stream().filter(v->v[3]==GLOWFRUIT).count();
        System.out.println("logs="+trunk.size()+" canopy="+leaves.size()+" fruit="+fruit);
        if(trunk.size()!=(mode==0?3:6)||leaves.size()!=(mode==0?7:25)||
            fruit!=(mode==0?1:0)||leaves.get(0)[3]!=L_OAK)throw new AssertionError();
        if(Items.APPLE!=379||Items.STICK!=256||SAPLING!=64||GLOWFRUIT!=67)throw new AssertionError();
    }
    public static void main(String[] args){check(0,0,0);mode=1;check(0,0,0);}
}
"@
    $dir='native/target/tree-oracle'
    New-Item -ItemType Directory -Force $dir | Out-Null
    Set-Content "$dir/TreeOracle.java" $src -Encoding ascii
    javac -d $dir -cp 'out;lib/*' "$dir/TreeOracle.java"
    if($LASTEXITCODE){throw 'Felling oracle compilation failed'}
    java -cp "$dir;out;lib/*" hp.TreeOracle
    if($LASTEXITCODE){throw 'Java Harvest.fell differs from the Rust fixture expectations'}
}finally{Pop-Location}
