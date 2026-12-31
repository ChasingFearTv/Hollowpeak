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
        int heard=loudness(dir);
        System.out.println(Achievement.ALL.length+" achievements and "+total+" voiced lines checked, "+heard+" lines neither too loud nor cut off");
    }
    /** Every line of every voice: a badly packed recording is a loud noise, with its peaks pressed flat against the limit. */
    static int loudness(java.nio.file.Path dir) throws java.io.IOException {
        List<java.nio.file.Path> texts;
        try(var files=java.nio.file.Files.list(dir)){texts=files.filter(f->f.toString().endsWith(".txt")).sorted().toList();}
        int n=0;
        for(var text:texts) {
            String voice=text.getFileName().toString().replace(".txt","");
            var samples=engine.audio.Qoa.open(java.nio.file.Files.readAllBytes(dir.resolve(voice+".qoa"))).all();
            for(String line:java.nio.file.Files.readAllLines(text)) {
                var p=line.split("\\|",4);
                if(p.length<4)continue;
                int start=Integer.parseInt(p[1]), stop=Math.min(samples.length,Integer.parseInt(p[2])), full=0;
                double sum=0;
                for(int i=start;i<stop;i++){sum+=(double)samples[i]*samples[i];if(Math.abs((int)samples[i])>=32700)full++;}
                double level=10*Math.log10(sum/Math.max(1,stop-start)/(32768.*32768)+1e-12);
                if(level>-14 || full>20)throw new AssertionError("%s is too loud or cut off (%.1f dB, %d samples at the limit): %s".formatted(voice,level,full,p[3]));
                n++;
            }
        }
        return n;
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
