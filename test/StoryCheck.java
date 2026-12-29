package hp;
import java.util.*;
public final class StoryCheck {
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
            m.npcKey=k;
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
