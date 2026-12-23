"""Curated quest transitions, guarded against server and guide drift.
Each rule runs only for a quest actually in the player's active log.
Numbers are one-based steps, never progress percentages.
"""
# A successful quest begin includes all required actions on page one.
START = {
    0: (0,3,8,9,11,12,27,60,63,64,65,72,75,76,88,100,108,110),
    1: (1,3,16,21,27,28,31,33,34,37,43,51,58,61,62,63,82,85),
    2: (4,11,15,16,38,40,42,63,93),
    3: (4,5,6,13,22,23,26,42,60,61,63,64,70,86,92,166),
    4: (2,3,6,19,23,25,26,79,81,82,83),
    5: (4,12,132,135,137,140,163,165),
    6: (1,2,12,15,21,24,25,26,43,44,61,90,93),
}
# Positive possession of a quest-specific key item. Never infer a hand-in
# from an absent item, or advance on a common reward or job unlock.
PROOF = {
    (0,96):"DRAGON_CURSE_REMEDY:3",
    (1,52):"LETTER_FROM_DALZAKK:2 SAN_DORIAN_MARTIAL_ARTS_SCROLL:3",
    (2,9):"MOON_BAUBLE:3",
    (2,13):"OVERDUE_BOOK_NOTIFICATION_CHASING_TALES:2 A_SONG_OF_LOVE:4",
    (2,71):"BOMB_INCENSE:2",
    (5,9):"TREASURE_MAP:2",
    (5,141):"WASHUS_TASTY_WURST:2 YOMOTSU_FEATHER:3 YOMOTSU_HIRASAKA:4 FADED_YOMOTSU_HIRASAKA:5",
    (6,96):"SCOURSHROOM:3",
    (0,18):"SCRIPTURE_OF_WIND:2 SCRIPTURE_OF_WATER:3",
    (0,20):"THYME_MOSS:4 COUGH_MEDICINE:4",
    (0,27):"WEAPONS_RECEIPT:3",
    (0,30):"AMAURAS_FORMULA:2 COLD_MEDICINE:3",
    (0,59):"TUNING_FORK_OF_ICE:2 WHISPER_OF_FROST:4",
    (0,60):"CURILLAS_BOTTLE_FULL:3",
    (0,90):"ORDELLE_WHETSTONE:3",
    (0,94):"ALTEPA_POLISHING_STONE:3",
    (0,108):"TORN_OUT_PAGES:3",
    (0,109):"TONBERRY_BLACKBOARD:4",
    (0,110):"RIVERNEWORT:3",
    (1,3):"LETTER_FROM_DOMIEN:3",
    (1,21):"LETTER_FROM_ROH_LATTEH:3",
    (1,23):"TATTERED_MISSION_ORDERS:3",
    (1,33):"CORRUPTED_DIRT:3",
    (1,42):"CARRIER_PIGEON_LETTER:3",
    (1,57):"DARKSTEEL_FORMULA:4",
    (1,60):"STRANGELY_SHAPED_CORAL:3 SEALED_DAGGER:3",
    (1,61):"WHISPER_OF_TREMORS:4",
    (1,73):"DIARY_OF_MUKUNDA:3",
    (1,75):"OLD_NAMETAG:4",
    (1,78):"LETTER_FROM_MUCKVIX:3 PROVIDENCE_POT:4",
    (2,0):"NEW_MODEL_HAT:2",
    (2,2):"OFF_OFFERING:3",
    (2,4):"TATTERED_TEST_SHEET:4",
    (2,15):"SMALL_BAG:3",
    (2,20):"ART_FOR_EVERYONE:3",
    (2,30):"NOTE_FROM_IPUPU:2",
    (2,41):"FAKE_MOUSTACHE:3",
    (2,42):"OLD_RING:3",
    (2,45):"RANPI_MONPIS_SPECIAL_STEW:3",
    (2,63):"SHANTOTTOS_NEW_SPELL:3",
    (2,64):"GANTINEUXS_LETTER:3",
    (2,69):"SIGNED_ENVELOPE:3",
    (2,72):"PERCHONDS_ENVELOPE:3 CHIEFTAINNESSS_TWINSTONE_EARRING:4",
    (2,77):"JOKER_CARD:3",
    (2,78):"INVISIBLE_MAN_STICKER:3",
    (2,92):"DEED_TO_PURGONORGO_ISLE:3",
    (2,93):"WHISPER_OF_DREAMS:4",
}

PROOF.update({
    (3,1):"DUCAL_GUARDS_LANTERN_LIT:3",
    (3,6):"HOLY_CANDLE:3",
    (3,17):"TENSHODO_APPLICATION_FORM:3",
    (3,42):"MAGICAL_PATTERN:3",
    (3,60):"GUIDING_BELL:3",
    (3,64):"STAR_RING1:4",
    (3,66):"MOONDROP:3",
    (3,72):"SILVER_COMETS_COLLAR:4",
    (4,4):"LAND_CRAB_BISQUE:3",
    (4,17):"ETCHED_RING:3",
    (4,23):"TRADERS_SACK:3",
    (4,27):"TUNING_FORK_OF_LIGHTNING:2 WHISPER_OF_STORMS:4",
    (4,66):"TINY_WRISTLET:3",
    (4,67):"WHISPERING_CONCH:3",
    (4,72):"ALABASTER_HAIRPIN:2",
    (4,73):"TAVNAZIAN_COOKBOOK:3",
    (4,74):"PARTICULARLY_POIGNANT_PETAL:3",
    (4,77):"RED_OIL:3",
    (5,7):"RAUTEINOTS_PARCEL:2 SUBLIME_STATUE_OF_THE_GODDESS:3",
    (5,12):"WHISPER_OF_FLAMES:4",
    (5,132):"BARREL_OF_OPO_OPO_BREW:3",
    (5,133):"TUNING_FORK_OF_WATER:2 WHISPER_OF_TIDES:4",
    (5,136):"SEA_SERPENT_STATUE:3",
    (5,137):"SEALED_IRON_BOX:3",
    (5,142):"CHARRED_HELM:4",
    (5,143):"TRICK_BOX:4",
    (5,149):"CALIGINOUS_BLADE:3",
    (5,193):"TABLET_OF_ANCIENT_MAGIC:2",
    (5,194):"TUNING_FORK_OF_WIND:2 WHISPER_OF_GALES:4",
    (6,7):"ANTIQUE_AUTOMATON:3",
    (6,16):"BAG_OF_GOLD_PIECES:3",
    (6,22):"SEALED_IMMORTAL_ENVELOPE:2",
    (6,29):"VALKENGS_MEMORY_CHIP:3",
    (6,43):"LILAC_RIBBON:3",
    (6,91):"DARK_RIDER_HOOFPRINT:3",
})
SETS = {
    (4,32): tuple('EYE_OF_'+n for n in ('FLAMES','FROST','GALES','STORMS','TIDES','TREMORS')),
    (1,62): ('LANCIENNE','LEPHEMERE','UN_MOMENT'),
    (3,88): ('PROMYVION_DEM_SLIVER','PROMYVION_HOLLA_SLIVER','PROMYVION_MEA_SLIVER'),
    (6,92): tuple('TEST_TUBE_'+str(i) for i in range(1,6)),
}

# Reviewed legacy quest starters register via player:addQuest rather than
# quest:begin. Check the exact area and symbol even for multi-quest NPCs.
LEGACY_START = {
    0: (16,26,82,83,89,93,107,112,117),
    2: (1,8,18,19,21,24,29,34,35,37,44,47,48,51,52,60,61,62,67,68,82,90,91),
    3: (16,41,62),
    4: (7,9,16,18,28,71,76),
    5: (8,10,15,130,134,145,148,192,196,197,201),
}
# The second step explicitly refers back to the same quest giver.
SAME_CONTACT = {(3,2),(4,76),(6,95),(1,12),(1,74),(2,1),(2,18),(2,19),(2,24),(2,34),(2,44),
                (3,10),(3,91),(4,1),(6,0)}
EXTRA_START = {
    1: (12,64,72,74),
    2: (10,),
    3: (2,10,68,91,132),
    4: (0,1),
    5: (164,),
    6: (0,5,45,95),
}

# Inventory suggests the next useful interaction, never proves an event was watched.
IN_PACK = {
    (0,1): [('BLESSED_WATERSKIN',1,2),('SKIN_OF_CHEVAL_RIVER_WATER',1,3)],
    (1,59): [('VIAL_OF_QUADAV_MAGE_BLOOD',1,2)],
    (2,5): [('SMOOTH_STONE',1,2)],
    (2,39): [('SPOOL_OF_SILK_THREAD',3,2),('CRAWLER_CALCULUS',3,2)],
    (2,47): [('BRUISED_STARFRUIT',1,3)],
    (2,53): [('STARFALL_TEAR',1,3)],
    (2,62): [('TWINSTONE_EARRING',1,3)],
    (6,40): [('BLUE_MAGES_TESTIMONY',1,2)],
}

def apply(quests, sources, ki, read, logs, qids, item_ids):
    for k,rules in IN_PACK.items():
        e=quests[k]
        script=read(sources[k])
        for name,count,to in rules:
            # Legacy Illu Bohjaa checks the SQL item number directly.
            item=1156 if k==(2,39) and name=='CRAWLER_CALCULUS' else item_ids[name]
            assert 'xi.item.'+name in script or (k==(2,39) and '{ %d, 3 }'%item in script), (k,name)
            assert e['guide'][to-1]['zone'], (k,to)
            e.setdefault('pack_steps',[]).append([item,count,to])
    import re
    # Cross-check server step numbers when generating against a matching checkout.
    server = read('modules/mission_guide/lua/mission_guide.lua')
    for area, number, codes in re.findall(r"^    \{ (\d+), (\d+), '([2-9-]+)' \}, --", server, re.M):
        k = int(area), int(number)
        e = quests[k]
        script = re.sub(r'--[^\n]*', '', read(sources[k]))
        if k == (3,15): # Repeatable and timed. Require the actual lamp countdown.
            assert "quest:getVar(player, 'Count')" in script and "quest:setVar(player, 'Prog', 2)" in script
        else:
            assert 'QUEST_ACCEPTED' in script and "'Prog'" in script, k
        steps = sorted({int(digit) for digit in codes if digit != '-'})
        assert all(n <= len(e['guide']) and e['guide'][n-1]['zone'] for n in steps), k
        e['confirmed'] = steps
    for number, flag, pattern in [(91,'aBoysDreamCS','-2345678'),(92,'UnderOathCS','23456789')]:
        assert f"{{ 0, {number}, '{pattern}', '{flag}' }}" in server
        guide=quests[0,number]
        assert len(guide['guide'])==int(pattern[-1])
        assert flag in read(sources[0,number])
        guide['confirmed']=[int(d) for d in pattern if d!='-']
    starts = {(area, n) for area, ids in START.items() for n in ids}
    starts.update((a,n) for a, numbers in EXTRA_START.items() for n in numbers)
    old = {(a,n) for a, numbers in LEGACY_START.items() for n in numbers}
    starts.update(old)
    for k in sorted(starts | PROOF.keys() | SETS.keys()):
        e = quests[k]
        g = e['guide']
        s = re.sub(r'--\[\[.*?\]\]|--[^\n]*', '', read(sources[k]), flags=re.S)
        def check(symbol):
            assert re.search(r'xi\.keyItem\.' + symbol + r'\b', s), (k, symbol)
            return ki[symbol]
        if k in starts:
            if k in old:
                group = logs[k[0]]
                syms = re.findall(r'player:addQuest\(xi\.questLog\.' + group + r',\s*xi\.quest\.id\.\w+\.(\w+)\)', s)
                assert any(qids[group].get(symbol) == k[1] for symbol in syms), k
            else:
                assert 'quest:begin(player)' in s, k
            if k in SAME_CONTACT:
                assert not g[1]['zone'] and e['zone'] and e['at'], k
                g[1].update(zone=e['zone'], npc=e['npc'], at=e['at'])
            assert g[1]['zone'], k
            e['after_accept'] = 2
        if k in PROOF:
            for rule in PROOF[k].split():
                symbol, to = rule.split(':')
                step = int(to)
                assert 1 < step <= len(g) and g[step-1]['zone'], (k,rule)
                e.setdefault('proofs', []).append([check(symbol),step])
        if k in SETS:
            assert g[-1]['zone'] and len(g) != len(SETS[k])+2, k
            e['set_keys'] = [check(item) for item in SETS[k]]
    print("Reviewed transitions:", len(starts), "on acceptance,", len(PROOF), "with item proof,",len(SETS),"sets")
