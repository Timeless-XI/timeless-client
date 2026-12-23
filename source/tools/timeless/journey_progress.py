# Explicit evidence only. Never infer completion from a zone visit or the item's sale price.
import re


def apply(quests, ki, items, drops, read, contact, sources):
    def key(code):
        return tuple(map(int, code.split('.')))

    def entry(code):
        return quests[key(code)]

    def target(code, n):
        e = entry(code)
        assert e['guide'][n - 1]['zone'], (code,n)
        return e

    def home(code, text):
        e = entry(code)
        assert e['zone'] and e['at'], code
        return dict(zone=e['zone'], at=e['at'], npc=e['npc'], text=text)

    def carry(code, name, count, step):
        e = target(code, step)
        e.setdefault('pack_steps', []).append([items[name], count, step])

    def need(e, name, count=1):
        number = items[name]
        if not any(x[1] == number for x in e.get('materials', [])):
            e.setdefault('materials', []).append([name.removesuffix('_1').replace('_',' ').title(), number, count, drops[number]])

    for code in '0.67 1.45 2.7 2.27 2.33 2.50 3.3 3.7 5.2 5.195'.split():
        if code == '2.7':
            entry(code)['guide'][1]=home(code,entry(code)['guide'][1]['text'])
        target(code,2)['after_accept']=2

    entry('2.27')['guide'].append(home('2.27','Report to Kuoh Rhel.'))
    entry('1.54')['guide'].append(contact(237,'Naji','Speak to Naji in the Metalworks.'))
    entry('3.4')['guide'][2].update({k:entry('3.4')['guide'][1][k] for k in ('zone','at','npc')})
    entry('2.74')['guide'][3]['zone']=112
    entry('6.27')['guide'].insert(1,contact(53,'Dnegan','Speak to Dnegan in Nashmau.'))

    for rule in '''0.97 INDIGESTED_STALAGMITE 4
1.65 INDIGESTED_ORE 4
2.84 INDIGESTED_MEAT 4
0.68 NEUTRALIZER 3
0.83 FEIYIN_MAGIC_TOME 3
1.22 PAINTING_OF_A_WINDMILL 3
1.43 CARRIER_PIGEON_LETTER 3
1.54 SWORD_GRIP_MATERIAL 3
2.8 BROKEN_WAND 3
2.31 OLD_TIGERS_FANG 3
3.13 MAGIC_TRASH 3
3.16 SUPER_SOUP_POT 3
4.68 PIECE_OF_RIPPED_FLOORPLANS 3
5.145 TRICK_BOX 3
6.2 ELECTROCELL 3
6.2 ELECTROPOT 3
6.2 ELECTROLOCOMOTIVE 3'''.splitlines():
        code,name,n=rule.split()
        target(code,int(n)).setdefault('proofs',[]).append([ki[name],int(n)])

    for rule in '''0.0 OINTMENT_CASE
0.3 GILT_GLASSES
0.7 CLUMP_OF_BATAGREENS
0.11 TOMB_GUARDS_WATERSKIN
0.72 ENGRAVED_KEY
0.87 TAVNAZIA_PASS
0.89 TAVNAZIA_BELL
0.89 TAVNAZIAN_MASK 4
0.93 WYVERN_EGG
1.24 PINCH_OF_VALKURM_SUNSAND
1.31 CANTEEN_OF_DRACHENFALL_WATER
1.51 MINERS_PENDANT
1.53 XALMO_FEATHER
1.64 FALLEN_STAR
2.11 BURNITE_SHELL_STONE
2.16 CANTEEN_OF_GIDDEUS_WATER
2.50 TAHRONGI_CACTUS
2.66 FADED_CRYSTAL
2.66 GLOWSTONE 4
2.67 WHINE_CELLAR_KEY 4
4.9 DISH_OF_GUSGEN_CLAY
4.19 CLAY_TABLET
4.20 ROLANBERRY_881_CE
4.20 ROLANBERRY_874_CE
4.20 ROLANBERRY_864_CE
4.25 POWER_SANDALS
6.45 FRAYED_ARROW'''.splitlines():
        code,name,*step=rule.split()
        carry(code,name,1,int(step[0]) if step else 3)

    for rule in '''1.9 DOG_COLLAR
1.32 QUADAV_HELM
1.35 SILKWORM_EGG
1.46 SAND_BAT_FANG
1.79 GARHADA_TEAK_LUMBER
2.10 METEORITE
2.38 BRONZE_BOX
2.61 SCORPION_STINGER
2.80 STARMITE_SHELL
3.25 KAISER_SWORD
3.31 QUADAV_CHARM
3.69 CHAMELEON_DIAMOND
3.71 EGRET_FISHING_ROD
4.103 SOILED_LETTER
5.192 VIAL_OF_DESERT_VENOM
6.90 IMP_WING'''.splitlines():
        code,name=rule.split()
        e=entry(code)
        count=3 if code=='2.80' else 1
        need(e,name,count)
        assert len(e['guide'])==2,code
        text='Trade '+('three Starmite Shells' if count==3 else 'the '+name.replace('_',' ').title())+' to '+e['npc']+'.'
        if code=='3.69':
            text+=' Then speak to Matoaka.'
        e['guide'].append(home(code,text))
        carry(code,name,count,3)

    for rule in '''0.88 CANTEEN_OF_YAGUDO_HOLY_WATER MOCCASINS
1.48 LUMBERING_HORN RAMPAGING_HORN
1.82 CARMINE_CHIP CYAN_CHIP GRAY_CHIP
3.10 TARUT_CARD_THE_FOOL TARUT_CARD_DEATH TARUT_CARD_THE_HERMIT TARUT_CARD_THE_KING
3.41 NUE_FANG MORBOLGER_VINE DODO_SKIN
5.129 SACRED_BRANCH LUMP_OF_BOMB_STEEL'''.splitlines():
        code,*names=rule.split()
        e=entry(code)
        for name in names:
            need(e,name)
        e['turn_in']=len(e['guide'])
        target(code,e['turn_in'])

    g=entry('2.73')['guide']
    g.insert(1,contact(249,'Koh_Lenbalalako','Speak to Koh Lenbalalako in Mhaura.'))
    carry('2.73','OLD_EARRING',1,5)
    g=entry('2.83')['guide']
    g[1]['text']='Get the Lightning Pendulum from Ripapa.'
    g[2]['text']='Get the Wind Pendulum from Agado-Pugado.'
    g.insert(1,contact(239,'Koru-Moru','Speak to Koru-Moru.'))
    g.insert(3,dict(zone=202,npc='Cloister of Storms',at=None,text='Trade the Lightning Pendulum and defeat both Gremlins.'))
    g.insert(4,contact(239,'Koru-Moru','Return to Koru-Moru for the charm.'))
    g=entry('3.8')['guide']
    g[-1]['text']='Return to Panta-Putta.'
    g.insert(1,contact(241,'Apururu','Visit Apururu in Windurst Woods.'))
    g.insert(3,contact(241,'Apururu','Trade the Ten of Cups card to Apururu.'))
    entry('3.8')['after_accept']=2
    carry('3.8','TEN_OF_CUPS_CARD',1,4)
    g=entry('3.67')['guide']
    g[1:]=[contact(z,n,text) for z,n,text in [
        (245,'_6tc','Examine the Neptune’s Spire door.'),
        (245,'_6tc','Trade a Wyrm Beard to the door.'),
        (235,'Degenhard','Speak to Degenhard.'),
        (245,'_6tc','Trade a Behemoth Tongue to the door.'),
        (243,'Maat','Speak to Maat.'),
        (245,'_6tc','Trade an Adamantoise Egg to the door.'),
        (245,'_6tc','Trade the Brown Belt to the door.')]]
    g=entry('5.3')['guide']
    g.insert(1,contact(238,'Angelica','Give the letter to Angelica.'))
    g.insert(2,home('5.3','Return to Etteh Sulaej for the painting.'))
    g.append(home('5.3','Return to Etteh Sulaej.'))
    entry('5.3')['after_accept']=2
    g=entry('5.11')['guide']
    trades=['Workbench','Ten of Coins card','Sands of Silence','Wandering Bulb','Giant Fish Bones','Blackened Toad','Wyvern Skull','Ancient Salt','Lucky Egg']
    g[1:]=[contact(250,n,'Trade '+item+' to '+n+'.') for n,item in zip('Kukupp Mumupp Roropp Popopp Bubupp Tatapp Kakapp Lalapp Nenepp'.split(),trades)]
    entry('6.24')['guide'].append(contact(50,'Ratihb','Report to Ratihb.'))
    entry('6.25')['guide'].append(home('6.25','Return to the ship in Arrapago Reef.'))
    entry('0.101')['guide'][2]=home('0.101','Report back to the carpenters.')
    entry('5.162')['proofs']=[[ki['PRISMATIC_FRAGMENT'],2]]
    g=entry('2.14')['guide']
    g[1]['text']='Talk to Kerutoto and trade Grilled Hare.'
    g.insert(2,contact(238,'Kenapa-Keppa','Speak to Kenapa-Keppa until you have the order. Trade a Hard-boiled Egg.'))
    g[-1]['text']='Ask Ohbiru-Dohbiru for the order. Trade Pamtam Kelp, a Tortilla and Windurstian Tea together.'
    entry('2.14')['confirmed']=[2,3,4]
    g=entry('5.131')['guide']
    g[1:]=[home('5.131','Still needed: '+item+'. Obtain it from '+source+' and deliver it to Mamaulabion. You can trade in any order.') for item,source in [
        ('Bubbly Water','Trial by Wind'),('Egil’s Torch','Trial by Fire'),('Eye of Nept','Trial by Water'),
        ('Desert Light','Trial by Earth'),('Elder Branch','Trial by Lightning'),('Rust ‘B’ Gone','Trial by Ice'),('Ancients’ Key','The Moonlit Path')]]
    g.append(home('5.131','All seven delivered. Return to Mamaulabion after the wait.'))
    entry('5.131')['confirmed']=list(range(2,10))
    server=read('modules/mission_guide/lua/mission_guide.lua').split('-- Additional Journal stages.',1)[1].split('\n}',1)[0]
    for area,num,codes,extra in re.findall(r"\{ (\d+), (\d+), '([0-9-]*)'([^}]*)\}",server):
        code=area+'.'+num
        e=entry(code)
        if 'wildcat' in extra:
            src=read(sources[key(code)])
            names=re.findall(r"\['([^']+)'\s*\]\s*=\s*\{\s*(\d+),",src)
            assert len(names)==20,code
            norm=lambda x: re.sub('[^a-z]','',x.lower())
            for name,idx in names:
                actual=e['guide'][int(idx)+1]['npc']
                assert norm(name)==norm(actual),(name,actual)
            steps=list(range(2,23))
        elif 'opo' in extra:
            steps=list(range(2,11))
        elif 'prelog' in extra:
            e['prelog']=True
            steps=[3] if code=='3.76' else [2,3]
        elif 'petition' in extra:
            steps=[2,3,4]
        else:
            steps=sorted({int(x) for x in codes if x!='-'})
        for n in steps:
            target(code,n)
        e['confirmed']=steps

    # Separate alternatives from bundles. Counts are current inventory, never items already handed in.
    for row in """0.5 SHEEPSKIN:3
0.10 REVIVAL_TREE_ROOT
0.15 LIZARD_SKIN:3
0.23 BLACK_TIGER_FANG:3
0.31 TIGER_HIDE:3
0.61 VIAL_OF_BEASTMAN_BLOOD
0.62 CHUNK_OF_DERFLAND_HUMUS
0.69 RABBIT_HIDE:3
0.75 | MOAT_CARP_1 FOREST_CARP
0.76 | MOAT_CARP_1 FOREST_CARP
0.77 FLINT_STONE:4
0.78 BAT_WING:2
0.79 BULB_OF_SHAMAN_GARLIC:2
0.80 JUG_OF_MARYS_MILK
0.81 CHUNK_OF_LUFET_SALT:3
1.8 CHUNK_OF_ZINC_ORE:4
1.12 | TREANT_BULB SLEEPSHROOM WILD_ONION
1.14 FLINT_STONE:4
1.17 BRASS_HAIRPIN
1.20 MYTHRIL_SALLET
1.39 PINCH_OF_ZERUHN_SOOT:3
1.40 CHUNK_OF_DARKSTEEL_ORE:2
1.41 RUSTY_BUCKET:5
1.44 ROBE BRONZE_SUBLIGAR
2.3 BLOCK_OF_ANIMAL_GLUE
2.12 VIAL_OF_SLIME_OIL FROST_TURNIP
2.19 | MUDDY_BAR_TAB TORN_EPISTLE DAMP_ENVELOPE ODD_POSTCARD
2.25 YAGUDO_BEAD_NECKLACE:4
2.28 BIRD_FEATHER TWO_LEAF_MANDRAGORA_BUD
2.29 | DEATHBALL SOBBING_FUNGUS
2.32 BONE_CHIP:2 PINCH_OF_BOMB_ASH
2.34 | CORNETTE PINCH_OF_YUHTUNGA_SULFUR THREE_LEAF_MANDRAGORA_BUD FOUR_LEAF_MANDRAGORA_BUD SNOBBY_LETTER
2.36 RARAB_TAIL
2.51 SERVING_OF_ROYAL_JELLY
2.52 BASTORE_SARDINE_1
2.60 | BEEHIVE_CHIP:3 REMI_SHELL:2
3.0 SLICE_OF_COEURL_MEAT
3.24 FLAME_DEGEN
3.43 YELLOW_ROCK
4.0 SLICE_OF_DHALMEL_MEAT:2
4.1 SLICE_OF_DHALMEL_MEAT BEEHIVE_CHIP
4.2 PUFFBALL
4.5 CRAWLER_EGG:4
4.16 | ONION_DAGGER:5 ONION_KNIFE:5 ONION_SWORD:5 ONION_ROD:5 ONION_STAFF:5
4.18 | LA_THEINE_CABBAGE:5 EAR_OF_MILLIONCORN:3 CLUMP_OF_BOYAHDA_MOSS
4.22 SHALL_SHELL
4.71 HIPPOGRYPH_TAILFEATHER:2
4.96 CLUSTER_CORE:2
5.130 | PIECE_OF_EASTERN_POTTERY:4 NORTHERN_FUR:4 SOUTHERN_MUMMY:4
5.134 GOLD_BEASTCOIN:3
5.135 DAMP_SCROLL
6.0 SHEET_OF_PARCHMENT JAR_OF_BLACK_INK
6.12 POT_OF_WHITE_HONEY:3
6.13 MERROW_SCALE
6.14 IMP_WING:2
6.15 AHTAPOT ISTAKOZ ISTAVRIT_1 ISTIRIDYE MERCANBALIGI""".splitlines():
        code,*names=row.split()
        src=read(sources[key(code)])
        e=entry(code)
        if names[0]=='|':
            e['alternatives']=True
            names.pop(0)
        for part in names:
            name,_,qty=part.partition(':')
            assert 'xi.item.'+name in src,(code,name)
            need(e,name,int(qty or 1))
        if code=='4.71':
            e['guide'].append(home(code,'Trade two Hippogryph Tailfeathers to Ferchinne.'))
            e['turn_in']=3
