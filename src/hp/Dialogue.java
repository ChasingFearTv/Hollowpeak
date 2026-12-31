package hp;

/** Voice and temperament are independent, and stable for a villager across visits. */
final class Dialogue {
    private Dialogue() {}
    private static final String[][] REFUSALS={
        {"I must ask you to leave. Please spare us both a scene.","I remember what happened. My door is closed to you.","No, thank you. You have done quite enough.","Kindly take your business elsewhere.","Even an apology would have to wait."},
        {"Get gone. I know your face.","You've got a nerve coming back here.","Go bother a wolf. See how far you get.","You again? I'd sooner shake hands with a bear.","Off my doorstep. Now."},
        {"No time for this. Move.","Spare me the excuses. I've work to do.","You had your chance. Next!","I'm late enough without you.","Keep walking. I've nothing for you."},
        {"I saw what happened. Keep your hands where I can see them.","Please, just go. I've had enough trouble.","If I call out, half the street will hear.","Stay back. I haven't forgotten.","Don't come any closer. I mean it."},
        {"Oh, look. Trouble's learnt to knock.","Of all the doors in town, you picked mine?","Try the scarecrow. He might forgive you.","A fine day it was, right up till now.","What a surprise. My least favourite customer."},
        {"Aye, I know you. Take the long road out.","There's no room at my fire for you.","The whole lane remembers. Away with you.","You can save your breath for the climb home.","I'd sooner bar the door than hear another word."}
    };
    private static final String[][] GREET={
        {"Welcome. Let me put these things aside for you.","Please, take a moment to catch your breath.","Good to have company. What brings you this way?","If it's directions you need, I'll do my best."},
        {"Well? Spit it out.","You're standing in my light.","Boots off the good rug, if you please.","If you're selling something, I'm broke."},
        {"Quickly, now. I've a dozen things on the boil.","Catch me before the next bell. What is it?","Go on, I'm listening. Just making a list.","One moment. Where did I put that key?"},
        {"Did you pass anyone on the road?","Best keep your voice down. The walls are thin.","Mind that latch. It rattles like a skeleton.","I thought I heard a second pair of boots."},
        {"I'd offer you a seat, but the cat outranks us both.","How's the road? Still mostly uphill?","If you've come for wisdom, I'm fresh out.","Tell me a good story and I'll pretend I believe it."},
        {"Aye, pull up a stool. You've the look of a traveller.","Come in out of that draught, will you?","How fares the road beyond the ridge?","Well met. What news from down the valley?"}
    };
    private static final String[][] FRIEND={
        {"I kept a place for you. How have you been?","It's a comfort to see you safely back."},
        {"You're late. I was starting to worry.","Oh, it's you. Good. Stay a bit."},
        {"For you? I can spare a minute.","Wait! I meant to ask how your trip went."},
        {"Thank goodness. A face I trust.","I saw your light on the road. Glad it was you."},
        {"There you are! I owe somebody a penny.","I knew those boots before I saw your face."},
        {"Aye, there's my old friend. Draw near.","It's been a long road home, hasn't it?"}
    };
    private static final String[][] TIME={
        {"Good morning. I hope you slept well.","Good evening. Shall I leave the lamp lit?"},
        {"Too early for questions.","Some of us are trying to sleep."},
        {"Daylight already? I'm behind!","Make it quick. I've got shutters to close."},
        {"The dawn watch looked uneasy today.","Did you hear something scratching outside?"},
        {"The rooster's awake. Sadly, so am I.","Even the moon's yawning. What's your excuse?"},
        {"A fine morning for the high road.","Best mind the dark on your way back."}
    };
    private static final String[] HURT={"Please sit down. You look hurt.","You're a mess. Get that seen to.","Quick, check your pack for a healing draught.","You look pale. Can you stand?","You ought to see the other fellow, I hope.","Easy now, friend. Rest those weary bones."};
    private static final String[] CHILD={"I can whistle through a blade of grass. Can you?","Do dragons get the hiccups?","I bet I can beat you to the next corner.","I found a stone that's shaped like a tiny loaf."};
    private static final String[] CHILD_NO={"I'm telling!","Go away. You're scary.","I don't want to play with you.","Leave me be!"};
    private static final String[] LIZARD={"May the stones hold their warmth for you.","Your steps carry very far. I knew you were coming.","Sit in the sun with me a while.","The wind tastes of the road today."};
    private static final String[] LIZARD_NO={"No warmth for you here.","My scales still rise at the sight of you.","Leave. I have no wish to bare my teeth.","I know the tread of trouble. Go."};

    static int seed(Mob m) {
        long x=m.npcKey()==-1 ? java.util.Objects.hashCode(m.name) : m.npcKey();
        x=(x^(x>>>30))*0xbf58476d1ce4e5b9L;
        return Long.hashCode(x^(x>>>27));
    }
    static int mood(Mob m){return Math.floorMod(seed(m),GREET.length);}
    private static String pick(String[] lines,int i){return lines[Math.floorMod(i,lines.length)];}
    static String text(Mob m,int turn,boolean hurt,int time){
        int s=seed(m), mood=mood(m), i=s+turn;
        if(m.job()==Job.CHILD)return pick(m.trust()<0?CHILD_NO:CHILD,i);
        if(m.lizard()>=0)return pick(m.trust()<0?LIZARD_NO:LIZARD,i);
        if(m.trust()<0)return pick(REFUSALS[mood],i);
        if(hurt && turn%3==0)return HURT[mood];
        if(m.trust()>=2 && turn%3==0)return pick(FRIEND[mood],s+turn/3);
        if(time>=0 && turn%4==0)return TIME[mood][time];
        return pick(GREET[mood],i);
    }
    static String fallback(String kind,int i) {
        return switch(kind) {
            case "care" -> pick(new String[]{"How are things at home?","You look tired. Been a long day?","Did you sleep any better?"},i);
            case "back" -> pick(new String[]{"Better, thank you.","I'll manage. Thanks for asking.","I've had worse."},i);
            case "joke" -> pick(new String[]{"Well, that explains the feathers.","Remind me never to ask again.","You'll have to tell that one at the inn."},i);
            default -> pick(new String[]{"Fancy that.","So that's what happened.","Go on, then. What else?"},i);
        };
    }
}