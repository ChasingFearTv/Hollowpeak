"""Writes art/CHATGPT LIST.txt: every picture that is still missing, in the order that shows most in the game. Run hp.Names first."""
import re, os
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'art')
t = open(os.path.join(R, 'names.txt'), encoding='utf-8').read()
key = lambda s: re.sub('[^a-z0-9]', '', s.lower())
def names(d):
    body = t.split('art/' + d + '  (', 1)[1].split('\nart/', 1)[0].split('\n\n', 1)[1]
    return [q.strip().replace(':', '') for q in body.replace('\n', ' ').split(',') if q.strip()]
def missing(d):
    have = {key(f.rsplit('.', 1)[0]) for f in os.listdir(os.path.join(R, d))} if os.path.isdir(os.path.join(R, d)) else set()
    return [q for q in names(d) if key(q) not in have]
GUI = {'window': '1024 x 1024, a dark panel with a thin gold border', 'button': '512 x 128', 'button hover': '512 x 128, a little brighter', 'button on': '512 x 128, chosen, teal glow', 'button off': '512 x 128, greyed out', 'slot': '256 x 256, one empty bag slot', 'slot on': '256 x 256, the same slot, chosen', 'tab': '512 x 128', 'tab on': '512 x 128, chosen', 'tooltip': '512 x 256, small dark panel', 'heart': '256 x 256, soft red heart', 'heart empty': '256 x 256, the same shape, hollow', 'heart metal': '256 x 256, steel rim', 'heart gold': '256 x 256, gold rim', 'bar': '1024 x 64, the empty frame of a bar', 'stamina bar': '1024 x 64, green filling', 'mana bar': '1024 x 64, blue filling'}
# pictures that Tripo turns into 3D models: name -> what it looks like (file art/reference/<name>.png)
MODELS = [
 ('Weapons and tools, all in plain iron with a wooden or leather grip (the other materials are made from these)', {
  'Sword': '', 'Greatsword': 'two hands long', 'Rapier': 'thin, with a basket guard', 'Twin Daggers': 'one of the two', 'Battle Axe': 'two blades', 'Mace': '', 'Spear': '', 'Halberd': '', 'Scythe': '', 'Great Hammer': '', 'Staff': 'wood, a crystal on top', 'Pistol': 'flintlock', 'Rifle': 'flintlock', 'Scattergun': 'short, wide mouth', 'Pickaxe': '', 'Axe': 'for wood, one blade', 'Shovel': ''}),
 ('Monsters', {
  'Gruk': 'stocky purple goblin brute, big ears, tusks, copper bits, empty hands', 'Boneling': 'walking skeleton with scraps of old armor', 'Golem': 'big body of mossy stone blocks, glowing core in the chest', 'Glob': 'round jelly blob with two eyes', 'Ogre': 'huge, fat, one-horned brute in hides', 'Troll': 'tall, lanky, green, long nose and arms', 'Minotaur': 'bull head, strong body, loincloth of leather and fur', 'Mimic': 'treasure chest with teeth, tongue and short legs', 'Weaver': 'giant spider with patterned back', 'Skitter': 'dog-sized hive beetle', 'Hive Queen': 'huge pale insect queen, crown of horns', 'Wraith': 'floating torn hooded cloak, no legs, glowing eyes', 'Gargoyle': 'stone, winged, crouching upright', 'Dragon': 'four legs, wings half open, grey-white scales (colours are added later)'}),
 ('Animals', {
  'Sheep': '', 'Cow': '', 'Pig': '', 'Hen': '', 'Rabbit': '', 'Deer': 'stag with antlers', 'Boar': '', 'Donkey': '', 'Horse': 'no saddle', 'Camel': 'one hump', 'Wolf': '', 'Bear': '', 'Mountain Cat': 'like a puma', 'Alligator': ''}),
 ('Furniture and things', {
  'Enchanter': 'table of dark wood and gold, open rune book, floating crystal', 'Workbench': '', 'Furnace': 'stone, fire inside', 'Anvil': '', 'Chest': 'closed', 'Bed': '', 'Table': '', 'Chair': '', 'Barrel': '', 'Lantern': '', 'Lamp Post': '', 'Cauldron': '', 'Tombstone': '', 'Boat': 'small, with mast and sail'}),
]
STYLE = 'Style for all of them: hand-painted fantasy game art like The Legend of Zelda: soft shading, clear outline, warm light from the upper left, no words, no frame, no watermark.'
def wrap(l):
    s, line = '', ''
    for q in l:
        if len(line) + len(q) > 130: s += line + '\n'; line = ''
        line += q + ', '
    return (s + line).rstrip(', \n') + '\n'
o = 'HOLLOWPEAK: PICTURES THAT CHATGPT STILL HAS TO MAKE\n\nOne picture per file. Name the file exactly like the thing, for example "Flame.png", and put it into the folder named above the list.\nRestart the game to see new pictures. Whatever is missing keeps its stand-in.\n\n' + STYLE + '\n'
n = 0
m = missing('enchantments')
if m: n += 1; o += f'\n{n}. art/enchantments: {len(m)} signs for the Enchanter (PNG, 512 x 512, clear background)\n' + wrap(m)
g = [q for q in missing('gui')]
if g: n += 1; o += f'\n{n}. art/gui: {len(g)} parts of the menus (PNG, clear background)\n' + ''.join('%-14s %s\n' % (q, GUI.get(q, '')) for q in g)
have = {key(f.rsplit('.', 1)[0]) for f in os.listdir(os.path.join(R, 'reference'))}; parts = [(a, {q: d for q, d in b.items() if key(q) not in have}) for a, b in MODELS]; k = sum(len(b) for a, b in parts)
if k:
    n += 1; o += f'\n{n}. art/reference: {k} pictures for the 3D models (PNG, 1024 x 1024). Tripo builds each model from its picture, so these decide how the models look.\nThe whole thing in the picture, alone, seen from the front and a little from the side. Plain light grey background, soft even light, no shadow on the floor, no other things.\nTwo-legged monsters stand straight with their arms held away from the body and empty hands. Animals stand on all four legs, legs apart, mouth closed. Weapons lie flat, seen from the side.\n'
    for a, b in parts:
        if b: o += f'\n   {a}\n' + ''.join('   %-15s %s\n' % (q, d) if d else f'   {q}\n' for q, d in b.items())
m = missing('items')
if not os.path.exists(os.path.join(R, 'items', 'enchanter.png')): m = ['Enchanter'] + m
if m: n += 1; o += f'\n{n}. art/items: {len(m)} pictures for the bag (PNG, 512 x 512, one thing in the middle, clear background)\n' + wrap(m)
m = missing('blocks')
if m: n += 1; o += f'\n{n}. art/blocks: {len(m)} blocks. Not urgent: blocks already use your pictures from art/materials. A file here replaces the whole block.\n(PNG, 1024 x 1024, seen straight on, no shadow, edges that repeat)\n' + wrap(m)
p = os.path.join(R, 'CHATGPT LIST.txt'); open(p, 'w', encoding='utf-8').write(o); print(o[:3000])
