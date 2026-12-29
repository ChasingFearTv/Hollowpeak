package hp;

import static hp.Items.*;

/** Stable keys are the milestones already recorded per world in Game.done. */
record Achievement(String key,String title,String task,int xp,int icon) {
    static final Achievement[] ALL={
        new Achievement("tree","Timber!","Fell your first tree",15,STICK),
        new Achievement("stone","Below the Turf","Mine stone with a pickaxe",15,Blocks.STONE),
        new Achievement("village","Smoke on the Horizon","Discover a village",20,BREAD),
        new Achievement("talk","Well Met","Speak with a villager",15,HONEY),
        new Achievement("forge","Hammer and Tongs","Forge your first tool",25,IRON_BAR),
        new Achievement("house","Under One Roof","Build a room or blueprint",30,Blocks.BED),
        new Achievement("foe","Stand Your Ground","Defeat an enemy",20,FANG),
        new Achievement("dodge","By a Hair","Dodge at the last moment",35,FEATHER),
        new Achievement("kept","As Good as My Word","Keep a promise",45,PIE),
        new Achievement("brew","A Steady Hand","Brew your first potion",30,TONIC),
        new Achievement("cast","A Spark Within","Cast your first spell",30,Spell.FIREBALL.book()),
        new Achievement("enchant","Written in Runes","Use an enchanter",45,LUMINITE_GEM),
        new Achievement("tamed","Earned Trust","Tame a creature",50,BERRIES),
        new Achievement("foal","Little Hooves","Breed a foal",80,EGG),
        new Achievement("sail","Beyond the Shore","Set sail in a boat",40,BOAT),
        new Achievement("glide","Borrowed Wings","Take flight with a glider",40,GLIDER),
        new Achievement("depths","By Torchlight","Map an underground cavern",45,Blocks.TORCH),
        new Achievement("diamond","Light in the Dark","Find a diamond",60,DIAMOND_GEM),
        new Achievement("summit","Above the Clouds","Reach a high summit",70,SKY_BAR),
        new Achievement("golem","Heart of Stone","Defeat a golem",85,CORE),
        new Achievement("keeper","Last Watch","Defeat a dungeon keeper",120,NIGHTSHARD),
        new Achievement("peace","The Quiet Way","Settle a dungeon peacefully",120,RELIC),
        new Achievement("tribute","A Dragon's Favour","Befriend a dragon with tribute",160,GOLD_BAR),
        new Achievement("dragon","When Wings Fall","Defeat a dragon",200,EMBER_BAR)
    };
    static Achievement forKey(String key){
        for(var a:ALL)if(a.key.equals(key))return a;
        return null;
    }
    static int earned(Game g){
        int n=0;
        for(var a:ALL)if(g.done.contains(a.key))n++;
        return n;
    }
}
