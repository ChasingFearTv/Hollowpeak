package hp;
import java.util.*;
public final class StoryCheck {
    /** Check packaged dialogue and subtitles without a graphics or audio device. */
    public static void main(String[] args) throws java.io.IOException {
        if (!all()) throw new AssertionError("Invalid achievement definitions");
        var dir=engine.gfx.Gpu.res.resolve("voices");
        int total=0;
        for (String voice:List.of("m3","w3")) {
            var q=engine.audio.Qoa.open(java.nio.file.Files.readAllBytes(dir.resolve(voice+".qoa")));
            var samples=q.all();
            Set<String> kinds=new HashSet<>();
            int end=0;
            for(String line:java.nio.file.Files.readAllLines(dir.resolve(voice+".txt"))) {
                var p=line.split("\\|",4);
                if (p.length!=4 || p[3].isBlank()) throw new AssertionError(line);
                int start=Integer.parseInt(p[1]), stop=Integer.parseInt(p[2]);
                if(start<end || stop>samples.length || stop-start<400) throw new AssertionError(line);
                int peak=0;
                for(int i=start;i<stop;i++)peak=Math.max(peak,Math.abs((int)samples[i]));
                if(peak<100)throw new AssertionError("Silent recording for "+p[3]);
                kinds.add(p[0]);
                end=stop;
                total++;
            }
            if(!kinds.containsAll(List.of("hello","grumble","haste","rude","friend","hurt","bye")))
                throw new AssertionError("Missing interactions in "+voice);
        }
        System.out.println(Achievement.ALL.length+" achievements and "+total+" voiced lines checked");
    }
    public static boolean all(){
        Set<String> keys=new HashSet<>();
        for(var a:Achievement.ALL){
            if(!keys.add(a.key()) || a.xp()<1 || a.icon()<=0)return false;
            if(!a.key().equals("foal") && Arrays.stream(Game.GOALS).noneMatch(row->row[0].equals(a.key())))return false;
        }
        return keys.size()==24;
    }
    public static boolean choose(Game g,Mob m,boolean woman) {
        m.years=32;
        for(int k=1;k<=100;k++){
            m.npcKey(k);
            if((woman?"w3":"m3").equals(g.voices.of(m)))return true;
        }
        return false;
    }
    public static String words(Mob m){return m.response;}
    public static boolean recorded(Game g,Mob m){
        for(var said:g.voices.now)if(said.who==m && said.name!=null && said.text.equals(m.response))return true;
        return false;
    }
}
