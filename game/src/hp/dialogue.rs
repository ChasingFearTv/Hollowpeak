#[allow(unused_imports)]
use crate::prelude::*;

/// Voice and temperament are independent, and stable for a villager across visits.
pub struct Dialogue;
/// What all of `Dialogue` share.
#[derive(Default)]
pub struct DialogueStatics {
    pub REFUSALS: Fin<Arr<Arr<Str>>>,
    pub GREET: Fin<Arr<Arr<Str>>>,
    pub FRIEND: Fin<Arr<Arr<Str>>>,
    pub TIME: Fin<Arr<Arr<Str>>>,
    pub HURT: Fin<Arr<Str>>,
    pub CHILD: Fin<Arr<Str>>,
    pub CHILD_NO: Fin<Arr<Str>>,
    pub LIZARD: Fin<Arr<Str>>,
    pub LIZARD_NO: Fin<Arr<Str>>,
}
static DIALOGUE_STATICS: rt::shared::Statics<DialogueStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl Dialogue {
    #[inline]
    pub fn st() -> &'static DialogueStatics { DIALOGUE_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static DialogueStatics) {
        Fin::init(&st.REFUSALS, arr![arr![s!("I must ask you to leave. Please spare us both a scene."),
            s!("I remember what happened. My door is closed to you."), s!("No, thank you. You have done quite enough."),
            s!("Kindly take your business elsewhere."), s!("Even an apology would have to wait.")], arr![s!("Get gone. I know your face."),
            s!("You've got a nerve coming back here."), s!("Go bother a wolf. See how far you get."), s!("You again? I'd sooner shake hands with a bear."),
            s!("Off my doorstep. Now.")], arr![s!("No time for this. Move."), s!("Spare me the excuses. I've work to do."), s!("You had your chance. Next!"),
            s!("I'm late enough without you."), s!("Keep walking. I've nothing for you.")],
            arr![s!("I saw what happened. Keep your hands where I can see them."), s!("Please, just go. I've had enough trouble."),
            s!("If I call out, half the street will hear."), s!("Stay back. I haven't forgotten."), s!("Don't come any closer. I mean it.")],
            arr![s!("Oh, look. Trouble's learnt to knock."), s!("Of all the doors in town, you picked mine?"), s!("Try the scarecrow. He might forgive you."),
            s!("A fine day it was, right up till now."), s!("What a surprise. My least favourite customer.")],
            arr![s!("Aye, I know you. Take the long road out."), s!("There's no room at my fire for you."), s!("The whole lane remembers. Away with you."),
            s!("You can save your breath for the climb home."), s!("I'd sooner bar the door than hear another word.")]]);
        Fin::init(&st.GREET, arr![arr![s!("Welcome. Let me put these things aside for you."), s!("Please, take a moment to catch your breath."),
            s!("Good to have company. What brings you this way?"), s!("If it's directions you need, I'll do my best.")], arr![s!("Well? Spit it out."),
            s!("You're standing in my light."), s!("Boots off the good rug, if you please."), s!("If you're selling something, I'm broke.")],
            arr![s!("Quickly, now. I've a dozen things on the boil."), s!("Catch me before the next bell. What is it?"),
            s!("Go on, I'm listening. Just making a list."), s!("One moment. Where did I put that key?")], arr![s!("Did you pass anyone on the road?"),
            s!("Best keep your voice down. The walls are thin."), s!("Mind that latch. It rattles like a skeleton."),
            s!("I thought I heard a second pair of boots.")], arr![s!("I'd offer you a seat, but the cat outranks us both."),
            s!("How's the road? Still mostly uphill?"), s!("If you've come for wisdom, I'm fresh out."),
            s!("Tell me a good story and I'll pretend I believe it.")], arr![s!("Aye, pull up a stool. You've the look of a traveller."),
            s!("Come in out of that draught, will you?"), s!("How fares the road beyond the ridge?"), s!("Well met. What news from down the valley?")]]);
        Fin::init(&st.FRIEND, arr![arr![s!("I kept a place for you. How have you been?"), s!("It's a comfort to see you safely back.")],
            arr![s!("You're late. I was starting to worry."), s!("Oh, it's you. Good. Stay a bit.")], arr![s!("For you? I can spare a minute."),
            s!("Wait! I meant to ask how your trip went.")], arr![s!("Thank goodness. A face I trust."), s!("I saw your light on the road. Glad it was you.")],
            arr![s!("There you are! I owe somebody a penny."), s!("I knew those boots before I saw your face.")],
            arr![s!("Aye, there's my old friend. Draw near."), s!("It's been a long road home, hasn't it?")]]);
        Fin::init(&st.TIME, arr![arr![s!("Good morning. I hope you slept well."), s!("Good evening. Shall I leave the lamp lit?")],
            arr![s!("Too early for questions."), s!("Some of us are trying to sleep.")], arr![s!("Daylight already? I'm behind!"),
            s!("Make it quick. I've got shutters to close.")], arr![s!("The dawn watch looked uneasy today."),
            s!("Did you hear something scratching outside?")], arr![s!("The rooster's awake. Sadly, so am I."),
            s!("Even the moon's yawning. What's your excuse?")], arr![s!("A fine morning for the high road."), s!("Best mind the dark on your way back.")]]);
        Fin::init(&st.HURT, arr![s!("Please sit down. You look hurt."), s!("You're a mess. Get that seen to."),
            s!("Quick, check your pack for a healing draught."), s!("You look pale. Can you stand?"), s!("You ought to see the other fellow, I hope."),
            s!("Easy now, friend. Rest those weary bones.")]);
        Fin::init(&st.CHILD, arr![s!("I can whistle through a blade of grass. Can you?"), s!("Do dragons get the hiccups?"),
            s!("I bet I can beat you to the next corner."), s!("I found a stone that's shaped like a tiny loaf.")]);
        Fin::init(&st.CHILD_NO, arr![s!("I'm telling!"), s!("Go away. You're scary."), s!("I don't want to play with you."), s!("Leave me be!")]);
        Fin::init(&st.LIZARD, arr![s!("May the stones hold their warmth for you."), s!("Your steps carry very far. I knew you were coming."),
            s!("Sit in the sun with me a while."), s!("The wind tastes of the road today.")]);
        Fin::init(&st.LIZARD_NO, arr![s!("No warmth for you here."), s!("My scales still rise at the sight of you."),
            s!("Leave. I have no wish to bare my teeth."), s!("I know the tread of trouble. Go.")]);
    }
    pub fn seed(m: &Ref<Mob>) -> i32 {
        let mut x: i64 = if m.npc_key() == -1 { rt::Key::hash(&Any::of(m.name.get())) as i64 } else { m.npc_key() };
        x = (x ^ (x as u64 >> 30) as i64) * 0xbf58476d1ce4e5b9_u64 as i64;
        rt::Key::hash(&(x ^ (x as u64 >> 27) as i64))
    }
    pub fn mood(m: &Ref<Mob>) -> i32 { floor_mod(Dialogue::seed(m), Dialogue::st().GREET.len()) }
    pub fn pick(lines: &Arr<Str>, i: i32) -> Str { lines[floor_mod(i, lines.len())].clone() }
    pub fn text(m: &Ref<Mob>, turn: i32, hurt: bool, time: i32) -> Str {
        let s: i32 = Dialogue::seed(m);
        let mood: i32 = Dialogue::mood(m);
        let i: i32 = s + turn;
        if m.job() == Job::CHILD {
            return Dialogue::pick(&(if m.trust() < 0. { Dialogue::st().CHILD_NO.clone() } else { Dialogue::st().CHILD.clone() }), i);
        }
        if m.lizard() >= 0 {
            return Dialogue::pick(&(if m.trust() < 0. { Dialogue::st().LIZARD_NO.clone() } else { Dialogue::st().LIZARD.clone() }), i);
        }
        if m.trust() < 0. { return Dialogue::pick(&Dialogue::st().REFUSALS[mood].clone(), i); }
        if hurt && turn % 3 == 0 { return Dialogue::st().HURT[mood].clone(); }
        if m.trust() >= 2. && turn % 3 == 0 { return Dialogue::pick(&Dialogue::st().FRIEND[mood].clone(), s + turn / 3); }
        if time >= 0 && turn % 4 == 0 { return Dialogue::st().TIME[mood][time].clone(); }
        Dialogue::pick(&Dialogue::st().GREET[mood].clone(), i)
    }
    pub fn fallback(kind: &Str, i: i32) -> Str {
        match kind.as_str() {
            "care" => {
                Dialogue::pick(&arr![s!("How are things at home?"), s!("You look tired. Been a long day?"), s!("Did you sleep any better?")], i)
            }
            "back" => {
                Dialogue::pick(&arr![s!("Better, thank you."), s!("I'll manage. Thanks for asking."), s!("I've had worse.")], i)
            }
            "joke" => {
                Dialogue::pick(&arr![s!("Well, that explains the feathers."), s!("Remind me never to ask again."),
                    s!("You'll have to tell that one at the inn.")], i)
            }
            _ => {
                Dialogue::pick(&arr![s!("Fancy that."), s!("So that's what happened."), s!("Go on, then. What else?")], i)
            }
        }
    }
}

