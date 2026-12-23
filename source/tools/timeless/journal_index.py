"""Offline index of Timeless mission guides and quest scripts. Run with the server checkout as cwd."""
from pathlib import Path
import ctypes as c, json, re, sys, collections
def read(p): return Path(p).read_text(encoding='utf-8-sig')
def enum(text):
    return {k:int(v) for k,v in re.findall(r'^\s*([A-Z_0-9]+)\s*=\s*(\d+)',text,re.M)}
zones=enum(read('scripts/enum/zone.codegen.lua'))
def era(z):
    return 1<=z<=79 and z not in (15,45,49) or 100<=z<=252 and z not in (129,131,132,133,136,137,138,155,156,164,171,175,182,183,189,199,210,214,215,216,217,218,219,222,229)
logs=['SANDORIA','BASTOK','WINDURST','JEUNO','OTHER_AREAS','OUTLANDS','AHT_URHGAN']
groups=["San d'Oria","Bastok","Windurst","Jeuno","Other Areas","Outlands","Aht Urhgan"]
def ids(kind):
    chunks=re.split(r'^\s*\[xi\.'+kind+r'\.area\[[^]]+\.([A-Z_]+)\]\]\s*=',read('scripts/globals/'+kind+'s.lua'),flags=re.M)
    return {k:enum(v) for k,v in zip(chunks[1::2],chunks[2::2])}
qids,mids=ids('quest'),ids('mission')
npcs=collections.defaultdict(set)
normal=collections.defaultdict(set)
labels={}
for f in Path('data/zones').glob('*/npcs.yaml'):
    zone=zones.get(f.parent.name.upper())
    if not zone or not era(zone): continue
    for body in re.split(r'^  \d+:',read(f),flags=re.M)[1:]:
        # A duplicate actor staged for a cutscene is never a walk-up destination.
        if re.search(r'^    status:\s*cutscene_only\b',body,re.M): continue
        nm=re.search(r'^\s*script:\s*(\S+)',body,re.M)
        at=re.search(r'^\s*at:\s*\[([-\d.]+),\s*[-\d.]+,\s*([-\d.]+)(?=,|\])',body,re.M)
        if nm and at:
            key=(zone,nm[1].strip("'\""))
            point=tuple(map(float,at.groups()))
            npcs[key].add(point)
            if re.search(r'^    status:\s*normal\b',body,re.M):
                normal[key].add(point)
        if nm and nm[1].startswith('_'):
            label=re.search(r'^    display_name:[ \t]+(.+)$',body,re.M)
            if label:
                title=label[1].strip().strip(chr(39)).strip('"')
                if title.startswith('Door:'):
                    title=re.sub(' Rm$', ' Room', title[5:].strip('"'))+' (door)'
                labels[zone,nm[1]]=title
def display(zone,script):
    if script.startswith('blank_'): return 'Unmarked target'
    if (zone,script) in labels: return labels[zone,script]
    if re.fullmatch(r'_?\d\w\w',script):return 'Objective'
    return human(script)
def pos(z,n):
    points=normal[z,n] or npcs[z,n]
    return list(next(iter(points))) if len(points)==1 else None
def human(s): return s.replace('_',' ').strip()
def entry(group,index,num,name,zone,npc,**kwargs):
    return dict(group=group,log=index,id=num,name=name,zone=zone,npc=display(zone,npc),at=pos(zone,npc),**kwargs)
def steps():
    s=b"""
local base='modules/mission_guide/lua/mission_guide_'
local num=dofile(base..'numbers.lua')
local out={}
local function one(v) if type(v)=='table' then return v[1] else return v end end
for _,part in ipairs({'nations','zilart','cop','toau'}) do
 for log,t in pairs(dofile(base..'steps_'..part..'.lua')) do
  for key,list in pairs(t) do
   for i,v in ipairs(list) do
    local text=type(v.text)=='string' and v.text or ''
    local z,n=one(v.zone),one(v.npc)
    table.insert(out,table.concat({log,key,num[log][key] or '',text,type(z)=='string' and z or '',type(n)=='string' and n or ''},'|'))
   end
  end
 end
end
return table.concat(out,'\\n')
"""
    return lua_rows(s)

def lua_rows(s):
    lib=c.CDLL(str(Path('libluajit_64.dll').resolve()))
    lib.luaL_newstate.restype=c.c_void_p
    L=c.c_void_p(lib.luaL_newstate())
    lib.luaL_openlibs(L)
    lib.lua_tolstring.restype=c.c_char_p
    if lib.luaL_loadstring(L,s) or lib.lua_pcall(L,0,1,0): raise ValueError(lib.lua_tolstring(L,-1,None))
    result=lib.lua_tolstring(L,-1,None).decode()
    lib.lua_close(L)
    return result.splitlines()
ms={}
for line in steps():
    group,key,no,text,z,n=line.split('|')
    log=group.upper()
    idx=['SANDORIA','BASTOK','WINDURST','ZILART','TOAU','WOTG','COP'].index(log)
    num=mids[log][key]
    if num==65535:continue  # Between-mission guard hint, never an accepted mission.
    z=zones.get(z,0)
    if not era(z):z=0
    e=ms.setdefault((idx,num),entry((groups[:3]+['Rise of the Zilart','Treasures of Aht Urhgan','','Chains of Promathia'])[idx],idx,num,{'WELCOME_TNORG':'Welcome t\'Norg', 'ROMAEVE':"Ro'Maeve",'RANPERRES_FINAL_REST':"Ranperre's Final Rest",'PRESTIGE_OF_THE_PAPSQUE':'Prestige of the Papsque'}.get(key,human(key).title()),0,'',number=no,steps=[]))
    e['steps'].append(dict(text=text or 'Follow the current objective in the Mission Tracker.',zone=z,npc=display(z,n),at=pos(z,n)))
    if not e['zone'] and z: e.update(zone=z,npc=display(z,n),at=pos(z,n))
# These are mission acceptance locations, not the first objective after acceptance.
for i,(z,n) in enumerate([(231,'Grilau'),(234,'Rashid'),(238,'Mokyokyo')]):
    if (i,0) in ms:ms[i,0].update(zone=z,npc=n,at=pos(z,n))
jobs=enum(read('scripts/enum/job.codegen.lua'))
settings=enum(read('settings/default/main.lua'))
if Path('settings/main.lua').exists():settings.update(enum(read('settings/main.lua')))
quests={}
sources={}
for f in sorted(Path('scripts/quests').glob('*/*.lua')):
    if f.parent.name not in ('sandoria','bastok','windurst','jeuno','otherAreas','outlands','ahtUrhgan'):continue
    t=read(f)
    key=re.search(r'Quest:new\(\s*xi.questLog\.([A-Z_]+),\s*xi.quest.id\.\w+\.([A-Z0-9_]+)',t)
    if not key or key[1] not in logs or key[2] not in qids[key[1]]: continue
    area=logs.index(key[1])
    num=qids[key[1]][key[2]]
    if num>=256 or area==6 and num>=128:continue
    title=next((s[3:].strip() for s in t.splitlines()[:5] if s.startswith('-- ') and not s.startswith('-- !')),human(key[2]).title())
    if 'Log ID' in title or len(title)>86:title=human(key[2]).title()
    if key[2].startswith(('TRUST_', 'UNLOCKING_A_MYTH_')) or title.startswith('Trust:'): continue
    title=human(title)
    body=t.partition('quest.sections')[2]
    section=body.partition('xi.questStatus.QUEST_ACCEPTED')[0]
    start=re.search(r'\[xi\.zone\.([A-Z_0-9]+)\]\s*=\s*\{\s*(?:--[^\n]*\s*)*\[[\'"]([^\'"]+)[\'"]\]',section)
    zone,n=0,''
    if start and 'QUEST_AVAILABLE' in section[:start.start()] and 'quest:begin(' in body:
        zone,n=zones.get(start[1],0),start[2]
    # Explicit script exceptions: shared available/accepted gates and optional dialogue.
    if key[2] in ('THE_OLD_MONUMENT','A_MINSTREL_IN_DESPAIR'):zone,n=zones['LOWER_JEUNO'],'Mertaire'
    if key[2]=='PATH_OF_THE_BEASTMASTER':zone,n=zones['UPPER_JEUNO'],'Brutus'
    if key[2]=='GROCERIES':zone,n=zones['BASTOK_MINES'],'Tami'
    if key[2]=='PATH_OF_THE_BARD':zone,n=zones['VALKURM_DUNES'],'Song_Runes'
    if key[2]=='SECRETS_OF_OVENS_LOST':
        title='Secrets of Ovens Lost'
        zone,n=zones['TAVNAZIAN_SAFEHOLD'],'Jonette'
    if zone and not era(zone):continue
    simple=bool(re.search(r'return status == xi\.questStatus\.QUEST_AVAILABLE\s+end,\s*\[xi.zone.\w+\]\s*=\s*\{\s*\[.([^\]]+).\]\s*=\s*quest:progressEvent\(\d+\)',section))
    reward=t.partition('quest.reward')[2].partition('quest.sections')[0].split('}',1)[0]
    rewards=[human(i).title() for i in re.findall(r'^\s*item\s*=\s*xi.item.(\w+)',reward,re.M)]
    gil=re.search(r'^\s*gil\s*=\s*(\d+)\s*,',reward,re.M)
    if gil:rewards.append(gil[1]+' gil')
    need={}
    # Only direct conjuncts of the initial availability check are hard requirements.
    clean=re.sub(r'--[^\n]*','',section)
    gate=re.search(r'check\s*=\s*function\([^)]*\)\s*return\s+status\s*==\s*xi\.questStatus\.QUEST_AVAILABLE(.*?)\s+end,',clean,re.S)
    if gate and ' or ' not in ' '.join(gate[1].split()) and 'function' not in gate[1]:
        for term in re.split(r'\band\b',gate[1]):
            term=term.strip()
            if m:=re.fullmatch(r'player:getMainJob\(\)\s*==\s*xi\.job\.(\w+)',term):
                need['job']=[jobs[m[1]],m[1]]
            if m:=re.fullmatch(r'player:getMainLvl\(\)\s*>=\s*xi\.settings\.main\.(\w+)',term):
                if m[1] in settings:need['level']=settings[m[1]]
            if m:=re.fullmatch(r'player:getMainLvl\(\)\s*>=\s*(\d+)',term):
                need['level']=int(m[1])
            if m:=re.fullmatch(r'player:getFameLevel\(xi\.fameArea\.(\w+)\)\s*>=\s*(\d+)',term):
                city=groups[logs.index(m[1])] if m[1] in logs else human(m[1]).title()
                need['fame']=f'{city} fame level {m[2]}'
            term=re.sub(r'^player:getQuestStatus\(([^()]+)\)\s*==\s*xi\.questStatus\.QUEST_COMPLETED$',r'player:hasCompletedQuest(\1)',term)
            if m:=re.fullmatch(r'player:hasCompletedQuest\(xi\.questLog\.(\w+),\s*xi\.quest\.id\.\w+\.(\w+)\)',term):
                req=qids.get(m[1],{}).get(m[2])
                if m[1] in logs and req is not None and req<256:
                    need.setdefault('requires',[]).append([logs.index(m[1]),req,human(m[2]).title()])
    accepted=re.sub(r'--[^\n]*','',body.partition('xi.questStatus.QUEST_ACCEPTED')[2])
    trades=re.findall(r'npcUtil\.tradeMatches\(trade,\s*\{\s*\{\s*xi\.item\.(\w+),\s*(\d+)\s*\}\s*\}\s*\)',accepted)
    if len(trades)==1 and accepted.count('tradeMatches(')==1 and 'quest:complete(player)' in accepted and 'player:tradeComplete()' in accepted:
        item,qty=trades[0]
        need['items']=[f'{qty} × {human(item).title()}']
    if (area,num) in ((4,10),(4,24)):need['level']=18
    if key[2] in ('THE_OLD_MONUMENT','PATH_OF_THE_BEASTMASTER'):need['level']=30
    if key[2]=='THE_OLD_MONUMENT':need['items']=['1 × Sheet of Parchment']
    if key[2]=='A_MINSTREL_IN_DESPAIR':need['items']=['1 × Poetic Parchment']
    if (area,num)==(1,36):need['items']=['Pinch of Bomb Ash']
    sources[area,num]=f.as_posix()
    quests[area,num]=entry(groups[area],area,num,title,zone,n,plain=simple and bool(zone),**need,reward=', '.join(rewards))
# Older quests still begin directly in NPC scripts. Do not infer availability
# from an event handler, and do not choose between conflicting NPC locations.
legacy_file={}
legacy=collections.defaultdict(set)
for f in sorted(Path('scripts/zones').glob('*/npcs/*.lua')):
    z=zones.get(f.parent.parent.name.upper())
    if not z or not era(z):continue
    src=re.sub(r'--\[\[.*?\]\]','',read(f),flags=re.S)
    for group,symbol in re.findall(r'^\s*player:addQuest\(xi\.questLog\.(\w+),\s*xi\.quest\.id\.\w+\.(\w+)\)',src,re.M):
        if group not in logs or symbol.startswith(('TRUST_', 'UNLOCKING_A_MYTH_')):continue
        num=qids[group].get(symbol)
        area=logs.index(group)
        if num is None or num>=256 or area==6 and num>=128:continue
        legacy_file[z,f.stem]=f.as_posix()
        legacy[area,num,symbol].add((z,f.stem))
for (area,num,symbol),starts in legacy.items():
    if len(starts)!=1 or (area,num) in quests:continue
    z,n=next(iter(starts))
    title={'A_CRAFTSMANS_WORK':"A Craftsman's Work",'THE_ALL_NEW_C_2000':'The All-New C-2000','THE_ALL_NEW_C_3000':'The All-New C-3000'}.get(symbol,human(symbol).title())
    sources[area,num]=legacy_file[z,n]
    quests[area,num]=entry(groups[area],area,num,title,z,n,plain=False)
for num,npc,z,items in [(24,'Isacio',248,['Magicked Skull','Damselfly Worm','Crab Apron']),(10,'Vera',249,['Wild Rabbit Tail','Cup of Dhalmel Saliva','Bloody Robe'])]:
    e=quests[4,num]
    e.update(npc=npc,zone=z,at=pos(z,npc),items=items,reward='Support job access')
    assert e['at']
    e['guide']=[dict(zone=z,npc=npc,at=e['at'],text=f'Speak to {npc} to accept the quest.')]+[dict(zone=z,npc=npc,at=e['at'],text=f'Trade one {item} to {npc}.') for item in items]
def objective(zone,npc,text):
    z=zones[zone]
    return dict(zone=z,npc=human(npc),at=pos(z,npc),text=text)
def jeuno(key):
    return quests[3,qids['JEUNO'][key]]
jeuno('THE_OLD_MONUMENT')['guide']=[
    objective('LOWER_JEUNO','Mertaire','Speak to Mertaire in Lower Jeuno.'),
    objective('BUBURIMU_PENINSULA','Song_Runes','Examine the Song Runes in Buburimu Peninsula.'),
    objective('BUBURIMU_PENINSULA','Song_Runes','Trade a Sheet of Parchment to the Song Runes.')]
jeuno('A_MINSTREL_IN_DESPAIR')['guide']=[
    objective('LOWER_JEUNO','Mertaire','Trade the Poetic Parchment to Mertaire in Lower Jeuno.')]
jeuno('PATH_OF_THE_BARD').update(guide=[objective('VALKURM_DUNES','Song_Runes','Examine the Song Runes in Valkurm Dunes.')],reward='Bard · 3,000 gil')
jeuno('PATH_OF_THE_BEASTMASTER').update(guide=[objective('UPPER_JEUNO','Brutus','Speak to Brutus in Upper Jeuno.')],reward='Beastmaster')

# Script-reviewed exceptions. Entry triggers, homes and doors are not NPC conversations.
contacts={
(0,58):(231,'Kuu_Mohzolhi'),(0,101):(231,'Aurege'),(0,110):(230,'Rouva'),
(1,50):(236,'Valah_Molkot'),(1,74):(235,'Brygid'),
(2,4):(238,'Fuepepe'),(2,11):(239,'Koru-Moru'),(2,25):(241,'Nanaa_Mihgo'),
(2,45):(241,'Kuoh_Rhel'),(2,65):(239,'Ojha_Rhawash'),
(3,1):(244,'Baudin'),(3,15):(245,'Zauko'),(3,17):(245,'Ghebi_Damomohe'),
(3,21):(244,'_6s2'),(3,22):(244,'Rouliette'),(3,23):(246,'Karl'),
(3,26):(245,'Garnev'),(3,32):(245,'Sattal-Mansal'),(3,43):(246,'Zona_Shodhun'),
(3,61):(244,'Brutus'),(3,76):(243,'Maat'),(4,19):(248,'Abelard'),(4,21):(248,'Oswald'),
(4,25):(248,'Devean'),(4,81):(26,'Justinius'),(5,160):(123,'Cermet_Headstone'),
(5,161):(113,'Cermet_Headstone'),(5,162):(121,'Cermet_Headstone'),
(5,164):(178,'blank_divine_might'),(6,45):(48,'Gaweesh'),(6,46):(48,'Talhaal')}
for k,(z,n) in contacts.items():
    assert n in read(sources[k]),(k,n)
    title=display(z,n) if n!='blank_divine_might' else 'Unmarked target'
    quests[k].update(zone=z,npc=title,at=pos(z,n))
for k,z,n,point in [
    ((1,59),147,'Enter Beadeaux',None),
    *(( (3,i),243,'Palace entrance',[0,36]) for i in (86,88,89)),
    ((6,26),50,'Shaharat Teahouse',[79.5,-130]),
    ((6,98),50,'Event area',[27.5,-125])]:
    assert ('onZoneIn' if point is None else 'onTriggerAreaEnter') in read(sources[k])
    quests[k].update(zone=z,npc=n,at=point,text=('Enter Beadeaux.' if point is None else 'Walk into the marked area to trigger the event.'))
for i,items in enumerate([['Power Bow','Beetle Ring'],['Shrimp Lure','Selbina Butter'],['Raptor Mantle','Wool Hat']],100):
    quests[4,i].update(npc='Moogle in your Mog House',items=items,guide=[
        dict(zone=0,npc='Moogle',at=None,text='Speak to your Moogle at home when the furniture requirements are met.'),
        dict(zone=0,npc='Moogle',at=None,text='Trade both items together to your Moogle.')])
for k,item,condition in [
    ((3,22),'Lanolin Cube','A Candlelight Vigil'),((3,23),'White Rock','The Wonder Magic Set'),
    ((3,26),'Gold Orcmask','A Clock Most Delicate'),((4,21),'Danceshroom','')]:
    e=quests[k]
    intro=('While '+condition+' is active, talk to ' if condition else 'Talk to ')+e['npc']+'.'
    e.update(items=[item],guide=[dict(zone=e['zone'],npc=e['npc'],at=e['at'],text=text) for text in (intro,'Trade one '+item+' to '+e['npc']+'.')])
for k,item in [((0,58),'Marguerite'),((1,50),'Amaryllis'),((2,65),'Lilac'),((5,160),'Garnet'),((5,161),'Rain Lily'),((3,32),'Quadav Augury Shell')]:
    e=quests[k]
    e.update(items=[item],guide=[dict(zone=e['zone'],npc=e['npc'],at=e['at'],text='Trade one '+item+' to '+e['npc']+'.')])



# BG Wiki supplies route context. Check conditions, quantities and completion
# against the local scripts. Never invent a pin for a zone change or a fight.
def walkthrough(k, expected, steps, **changes):
    e=quests[k]
    assert e['npc']==expected,(k,e['npc'],expected)
    e.update(changes)
    def point(row):
        if isinstance(row,str):
            return dict(zone=e['zone'],npc=expected,at=e['at'],text=row)
        zone,title,target,text=row
        assert era(zone) or (zone==0 and target is None)
        at=pos(zone,target) if target else None
        assert not target or at,(k,zone,target)
        return dict(zone=zone,npc=title,at=at,text=text)
    e['guide']=[point(row) for row in steps]

sand2="San d'Oria fame level 2"
walkthrough((0,0),'Glenne',[
    "Accept Glenne’s request and leave room for the ointment.",
    (100,'Aaveleon','Aaveleon','Trade the ointment to Aaveleon in northern G-6. Keep the empty case.'),
    "Trade the Ointment Case to Glenne. If you lost the ointment before delivery, ask her for another dose."])
walkthrough((0,6),'Gulemont',[
    "Ask Gulemont about his lost document.",
    (100,'Three possible locations',None,'Check the ??? near the G-9 outpost, the G-10/G-11 border or the southern wall in F-11. Only one holds your document.'),
    "Once Gulemont’s document is in Key Items, speak to him again."])
walkthrough((0,8),'Raimbroy',[
    "Speak to Raimbroy in his shop. If the first conversation only introduces him, talk again.",
    "Trade all five pots of honey together."],items=['5 × Pot of Honey'])
walkthrough((0,18),'Olbergieut',[
    "Accept the Scripture of Wind from Olbergieut.",
    (102,'Faurbellant','Faurbellant','Find Faurbellant near the Crag of Holla at K-8. Speak to him to exchange scriptures.'),
    "Return with the Scripture of Water and talk to Olbergieut."],fame=sand2,reward='Cotton Cape')
walkthrough((0,19),'Balasiel',[
    "Ask Balasiel about your second test.",
    (193,'First ???','qm2',"In Ordelle’s Caves, find the two targets in the G-7 room. Examine the eastern one first to start the timer."),
    (193,'Second ???','qm3','Reach the western target within 30 seconds and examine it for Stalactite Dew. If time runs out, restart at the eastern target.'),
    "Report back to Balasiel with the dew."],level=10,reward="Squire Certificate")
walkthrough((0,26),'Pagisalis',[
    "Find Pagisalis downstairs in the cathedral and ask what he needs.",
    "Trade exactly two lumps of beeswax together."],items=['2 × Lump of Beeswax'],fame=sand2)
walkthrough((0,60),'Curilla',[
    "Agree to help Curilla and collect her empty bottle.",
    (139,'Hot Springs','Hot_Springs','Take the southern exit from Yughott Grotto to Horlais Peak. Examine the Hot Springs. Check the bottle description to confirm it is full.'),
    "Take the filled bottle back to Curilla."],name="The General’s Secret")
for n,attribute in enumerate(('nation','race','main job')):
    walkthrough((0,63+n),'Vilatroire',[
        "Use the C-7 exit from Northern San d’Oria to reach the West Ronfaure watchtower. Speak to Vilatroire there.",
        f"Form a two-person party with another player of the same {attribute}. Stand together within 15 yalms in West Ronfaure.",
        "Speak to Vilatroire again while your partner is beside you."],level=10,fame=f"San d'Oria fame level {2+n}")
walkthrough((0,117),'Vounebariont',[
    "Ask Vounebariont about beetle shells.",
    "Hand over five Beetle Shells in a single trade."],items=['5 × Beetle Shell'],fame=sand2)
walkthrough((1,28),'Gumbah',[
    "Visit Gumbah upstairs at J-7 in Bastok Mines. Ask about Zeid and keep an inventory slot free.",
    (143,'Dock lever',None,'On the third floor of Palborough Mines, board the boat at H-8. Use the lever to travel to Zeruhn Mines and receive Chaosbringer.'),
    (0,'Chaosbringer',None,'Equip Chaosbringer and land 100 finishing blows with normal attacks. Keep the sword. Dropping it can reset your count.'),
    (147,'Entrance from Pashhow Marshlands',None,'Walk into Beadeaux from Pashhow Marshlands to meet Zeid and unlock Dark Knight.')],level=30,reward='Dark Knight job')
walkthrough((2,5),'Chamama',[
    "Accept Chamama’s request. Hunt Crawlers in East or West Sarutabaruta for Smooth Stones.",
    "Trade one Smooth Stone at a time. If Chamama rejects it, bring another until she accepts one."],items=['1 × Smooth Stone'])
walkthrough((2,39),'Illu Bohjaa',[
    "Speak to Illu Bohjaa and agree to help. Look for Crawlers outside Windurst.",
    "Trade either three Silk Threads or three Crawler Calculi together. Use a single item type."],items=['3 Silk Threads or 3 Crawler Calculi'])

# Normal and solo trials have different fame gates and completion conditions.
for normal_id,solo_id,npc,helper,element,avatar,fame_city,rank,approach,route,cloister in [
    ((0,59),(0,107),'Gulmama','Castilchat','Ice','Shiva',"San d'Oria",6,204,"In Fei’Yin descend at G-9. Look for the Cloister of Frost at I-5 on the basement map.",203),
    ((1,61),(1,72),'Juroro','Ferrol','Earth','Titan','Bastok',6,208,'Enter Quicksand Caves from Eastern Altepa Desert at J-7. Stay on the first map and look for the hidden passage at E-10 to the Cloister of Tremors.',209),
    ((4,27),(4,28),'Ripapa','Lacia','Lightning','Ramuh','Windurst',6,153,'In The Boyahda Tree climb at A-7. On the next map, go behind the waterfall at I-11 to enter the Cloister of Storms.',202),
    ((5,12),(5,15),'Ronta-Onta','Dodmos','Fire','Ifrit','Windurst',6,205,'Enter Ifrit’s Cauldron from Yhoator Jungle at I-6. Wait for the flame spout at H-6 to subside and follow the passages toward the Cloister of Flames.',207),
    ((5,133),(5,148),'Edal-Tahdal','Verctissa','Water','Leviathan','Norg',4,160,'Use the Paintbrush of Souls at the empty frame in the Temple of Uggalepih to enter the Den of Rancor. Drop at J-7 on the first map and head for I-7 to reach the Cloister of Tides.',211),
    ((5,194),(5,197),'Agado-Pugado','Rahi Fohlatti','Wind','Garuda','Selbina Rabao',5,113,'Cross Cape Teriggan to F-5 and enter the Cloister of Gales.',201)]:
    walkthrough(normal_id,npc,[
        f"Ask {npc} for the Tuning Fork of {element}. Check Key Items before leaving.",
        (approach,'Route to the cloister',None,route),
        (cloister,f'{element} Protocrystal',None,f"Examine the crystal to enter the trial. Defeat {avatar} Prime and collect the whisper."),
        f"Return to {npc} to exchange the whisper. Choose the pact if you want to summon {avatar}."],
        name=f'Trial by {element}',fame=f'{fame_city} fame level {rank}',reward=f'{avatar} pact or another trial reward')
    walkthrough(solo_id,helper,[
        f"Set Summoner as your main job at level 20 or higher. Speak to {helper} for the Mini Tuning Fork of {element}.",
        f"When ready, trade the mini fork back to {helper} for transport.",
        (cloister,f'{element} Protocrystal',None,f'Trade the mini fork to the crystal. Defeat {avatar} Prime in the level 20 solo trial.')],
        name=f'Trial-Size Trial by {element}',level=20,condition='Summoner main job · Solo battle capped at 20',plain=False,fame=f'{fame_city} fame level 2',reward=f'{avatar} pact')

# Timeless has a 75 cap and no Wings of the Goddess or Monstrosity.
# Filtering by NPC zone alone includes later systems hosted in Jeuno.
for symbol in ('LAKESIDE_MINUET','THE_UNFINISHED_WALTZ','THE_ROAD_TO_DIVADOM','COMEBACK_QUEEN',
               'NEW_WORLDS_AWAIT','EXPANDING_HORIZONS','BEYOND_THE_STARS','DORMANT_POWERS_DISLODGED',
               'BEYOND_INFINITY','MARTIAL_MASTERY','PRELUDE_TO_PUISSANCE','FULL_SPEED_AHEAD'):
    quests.pop((3,qids['JEUNO'][symbol]),None)
quests.pop((4,qids['OTHER_AREAS']['MONSTROSITY']),None)

# Local OLDSCHOOL_G1/G2 are on. Retail fragment and bypass routes do not work.
def limit_break(num,level,steps,**extra):
    cap=55+5*(num-128)
    walkthrough((3,num),'Maat',steps,level=level,condition=f'Current level cap must be {cap-5}.' + (' Blue Mage, Corsair and Puppetmaster have separate trials.' if num==132 else ''),reward=f'Level cap {cap}',plain=False,**extra)
limit_break(128,50,[
    "At the level 50 cap, ask Maat about your limits. Collect these three drops in any order. The fragment shortcut is disabled here.",
    (197,'Exoray',None,'Hunt Exorays in Crawlers’ Nest for a clump of Exoray Mold.'),
    (200,'Explosure',None,'Hunt Explosures in Garlaige Citadel for a chunk of Bomb Coal. Watch for Self-Destruct.'),
    (195,'Lich',None,'Hunt Liches in The Eldieme Necropolis for a piece of Ancient Papyrus.'),
    "Trade all three drops to Maat together."],items=['1 × Clump of Exoray Mold','1 × Chunk of Bomb Coal','1 × Piece of Ancient Papyrus'])
limit_break(129,51,[
    "At the level 55 cap, speak to Maat. Visit the three Xarcabard caves in any order. Defeat each guardian and examine its ??? within 35 seconds.",
    (112,'Boreal Tiger','qm_boreal_tiger','Defeat the Tiger and collect the round frigicite.'),
    (112,'Boreal Coeurl','qm_boreal_coeurl','Defeat the Coeurl and collect the square frigicite.'),
    (112,'Boreal Hound','qm_boreal_hound','Defeat the Hound and collect the triangular frigicite.'),
    "Check that you have all three key items, then speak to Maat."])
limit_break(130,56,[
    "At the level 60 cap, ask Maat for your next challenge. Collect the three crests in any order.",
    (150,'Orcish Crest','qm1','Go through Davoi to Monastic Cavern. Examine the marked ??? for the Orcish Crest.'),
    (148,'Quadav Crest','qm1','Travel through Beadeaux to Qulun Dome. Examine the marked ??? for the Quadav Crest.'),
    (151,'Yagudo Crest','qm2','Climb Castle Oztroja and examine the marked ??? for the Yagudo Crest.'),
    "Report to Maat with the three crests."])
limit_break(131,61,[
    "At the level 65 cap, speak to Maat. Write down all four clues. The people he chooses vary by character.",
    (0,'Four recipients',None,'Find one contact in each of San d’Oria, Bastok and Windurst, plus one in Selbina or Mhaura. Trade one Kindred’s Seal to each person matching your clues.'),
    "Confirm you have the smiling, scowling, spirited and somber stones. Return to Maat."],items=['4 × Kindred’s Seal'])
limit_break(132,66,[
    "At the level 70 cap, speak to Maat on a job from Warrior through Summoner. Blue Mage, Corsair and Puppetmaster have separate trials.",
    "Obtain your current job’s testimony and trade it to Maat to arrange passage to your battlefield.",
    (0,'Job battlefield',None,'Trade the testimony at the Burning Circle. Clear the solo challenge for your job.'),
    "After winning, return to Maat to lift the cap to 75."])

# Only label ordered walkthroughs as such. The Lua order in a section is not
# progression order: branches, trades and optional dialogue share a table.
item_ids=enum(read('scripts/enum/item.lua'))
fames={'San d\'Oria':0,'Bastok':1,'Windurst':2,'Jeuno':3,'Selbina Rabao':4,'Norg':5}
drops=collections.defaultdict(list)
import hunt_sites
for iid, sites in hunt_sites.in_era(zones,era,item_ids).items():
    drops[iid]=[s[:2] for s in sites]
for k,e in quests.items():
    t=re.sub(r'--\[\[.*?\]\]|--[^\n]*','',read(sources[k]),flags=re.S)
    if e.get('fame'):
        area,level=e['fame'].split(' fame level ')
        if area in fames:e['standing']=[fames[area],int(level)]
    if 'guide' not in e:
        e['outline']=True
        points=e['guide']=[]
        def add(zone,title,at,text):
            if not any(p['zone']==zone and p['npc']==title and p['text']==text for p in points):
                points.append(dict(zone=zone,npc=title,at=at,text=text))
        start=e['npc']
        action=e.get('text') or (f'Examine {start}.' if '(door)' in start or 'Headstone' in start or start=='Unmarked target' else f'Check with {start} for the opening request.')
        add(e['zone'],start,e['at'],action)
        script=t.partition('quest.sections')[2]
        for zone_name,block in re.findall(r'\[xi\.zone\.(\w+)\]\s*=\s*\{(.*?)(?=\[xi\.zone\.|\Z)',script,re.S):
            z=zones.get(zone_name)
            if not z or not era(z):continue
            for n,handler in re.findall(r'''\[['"]([^'"]+)['"]\]\s*=\s*(.*?)(?=\[['"]|\[xi\.zone\.|onEventFinish\s*=|\Z)''',block,re.S):
                at=pos(z,n)
                if not at or not re.search(r'quest:(?:progress|complete|begin)|npcUtil\.trade',handler):continue
                title=display(z,n)
                if title=='Objective':continue
                if 'onTrade' in handler:
                    options=[]
                    for item,qty in re.findall(r'npcUtil\.trade(?:Matches|HasExactly)\(trade,\s*(?:\{\s*\{\s*)?xi\.item\.(\w+)(?:,\s*(\d+))?[\s}]*\)',handler):
                        options.append(f'{qty or 1} × {human(item).title()}')
                    if options:
                        add(z,title,at,'Trade checked here · '+' or '.join(dict.fromkeys(options))+'. Check the current request before trading.')
                    else:
                        add(z,title,at,'This contact handles a trade. Confirm the requested items in the dialogue.')
                elif (z,title)!=(e['zone'],start):
                    add(z,title,at,('Examine ' if n.startswith('_') or n.startswith('qm') else 'Check with ')+title+' when the quest directs you here.')
    materials=[]
    for item in e.get('items',[]):
        q,_,label=item.partition(' × ')
        symbol=(label or item).upper().replace(' ','_')
        symbol={'KINDRED’S_SEAL':'KINDREDS_SEAL','SELBINA_BUTTER':'STICK_OF_SELBINA_BUTTER'}.get(symbol,symbol)
        iid=item_ids.get(symbol)
        if iid:
            sources_for_item=sorted(drops[iid],key=lambda row:row[0] not in (103,118))
            materials.append([item,iid,int(q) if label else 1,sources_for_item])
    if materials:e['materials']=materials
# Reviewed routes use stable quest IDs. Resolve pins from this server's
# actor data at build time. Never manufacture coordinates for a moving target.
routes=json.loads(read(Path(__file__).with_name('journal_routes.json')))
def tidy(name):
    return re.sub(r"['’]",'',name.replace('_',' ')).lower()
actors=collections.defaultdict(list)
for z,n in sorted(list(npcs)):
    label=display(z,n)
    if len(label)>=4 and not n.startswith(('qm','blank_','_')) and pos(z,n):
        actors[tidy(label)].append((z,n))
areas={tidy(n):z for n,z in zones.items() if era(z)}
extra_contacts={
    'adolie',
    'agado-pugado',
    'albiona',
    'altar of ashes',
    'amagusa-chigurusa',
    'anilla',
    'arawn',
    'arminibit',
    'authere',
    'ayame',
    'bertenont',
    'bluffnix',
    'bondada',
    'cayu pensharhumi',
    'chalvatot',
    'cherlodeau',
    'chomomo',
    'choyi totlihpa',
    'crooked arrow',
    'curilla',
    'daggao',
    'degenhard',
    'deidogg',
    'deraquien',
    'disused well',
    'echo hawk',
    'etsa rhuyuli',
    'femitte',
    'fuepepe',
    'funpo-shipo',
    'gaweesh',
    'giaunne',
    'goraow',
    'griselda',
    'gulmama',
    'gurdern',
    'halver',
    'harmodios',
    'hilda',
    'hinda',
    'horatius',
    'invincible shield',
    'jakoh wahcondalo',
    'kaede',
    'kaela',
    'kagetora',
    'kakapp',
    'koh lenbalalako',
    'koru-moru',
    'kukupp',
    'kunchichi',
    'kyume-romeh',
    'lago-charago',
    'luto mewrilah',
    'mafwahb',
    'maloquedil',
    'manilam',
    'mashira',
    'maysoon',
    'moan-maon',
    'muhoho',
    'mulaujeant',
    'naih arihmepp',
    'nanaa mihgo',
    'narcheral',
    'naruru',
    'nenne',
    'npopo',
    'ohruru',
    'osker',
    'panta-putta',
    'parcarin',
    'patient wheel',
    'paujean',
    'pavel',
    'perdiouvilet',
    'perfaumand',
    'phairupegiont',
    'pitantimand',
    'pomilla',
    'popopp',
    'rahal',
    'raibaht',
    'red ghost',
    'renik',
    'rinzei',
    'ripapa',
    'rouva',
    'rugiette',
    'sagheera',
    'salaheem’s sentinels',
    'shamarhaan',
    'shami',
    'shantotto',
    'shiroro',
    'sibila-mobla',
    'soni-muni',
    'sutarara',
    'tapoh lihzeh',
    'three of clubs',
    'tiger bones',
    'tilian',
    'torino-samarino',
    'transcendental radiance',
    'twinkle tree',
    'umumu',
    'unmarked target',
    'vaghron',
    'varchet',
    'vemalpeau',
    'yaman-hachuman',
    'yavoraile',
    'yoriri',
    'yujuju',
    'zaldon',
    'zayhi-bauhi',
}
def route_point(e,text):
    clean=tidy(text)
    candidates={tidy(p['npc']):p for p in [*e['guide'],e] if p['at']}
    choices=[]
    # Longest matching name at a word boundary, in reading order.
    for match in re.finditer(r'\b[\w-]+',clean):
        start=match.start()
        for end in re.finditer(r'\b',clean[start:start+52]):
            if not end.start():continue
            name=clean[start:start+end.start()]
            if name in areas or name in candidates or name in actors:
                choices.append((start,-len(name),name))
    choices.sort()
    field=next((areas[t] for _,_,t in choices if t in areas),0)
    for _,_,name in choices:
        if name in areas:break
        if name in candidates:
            loc=candidates[name]
            return dict(zone=loc['zone'],npc=loc['npc'],at=loc['at'],text=text)
        # Only supplement a handler with a known contact. A noun like
        # Parchment or Truffle can also name an unrelated actor.
        if name in actors and len(actors[name])==1 and name in extra_contacts:
            z,n=actors[name][0]
            if (not field or z==field) and display(z,n) in text and name not in {'treasure chest','treasure coffer','signpost','nothing','monument','tombstone','waterfall','storage hole','home point'}:
                return dict(zone=z,npc=display(z,n),at=pos(z,n),text=text)
    return dict(zone=field,npc='Field task' if field else 'Next task',at=None,text=text)
for code,route in routes.items():
    k=tuple(map(int,code.split(':')))
    if k not in quests or qids[logs[k[0]]].get(route['symbol'])!=k[1]:
        raise ValueError(f'Review quest mapping for {code}')
    if route.get('exclude'):
        del quests[k]
        continue
    e=quests[k]
    assert e.get('outline') and len(route['steps'])>=2, code
    e['guide']=[route_point(e,text) for text in route['steps']]
    if 'start' in route:
        z,n=route['start']
        assert pos(z,n), (code,n)
        e.update(zone=z,npc=display(z,n),at=pos(z,n))
    if 'label' in route:e['npc']=route['label']
    if 'start' in route or route.get('pin_start'):
        e['guide'][0].update(zone=e['zone'],at=e['at'],npc=e['npc'])
    if route['symbol'].startswith('LURE_OF_THE_WILDCAT'):
        # Names such as Saprut appear in more than one area. Match the
        # active interaction in Lua before resolving the map position.
        targets={}
        for section in re.split(r'\[xi\.zone\.',read(sources[k]))[1:]:
            z=zones[section.split(']')[0]]
            for n in re.findall(r"\['([^']+)' *\] *= *wildcatOnTrigger",section):
                if not pos(z,n):raise ValueError((code,z,n))
                targets[n.replace('_',' ')]=(z,n)
        assert len(targets)==20,code
        for step in e['guide'][1:-1]:
            z,n=targets.pop(step['text'].removeprefix('Speak to ').removesuffix('.'))
            step.update(zone=z,npc=display(z,n),at=pos(z,n))
        assert not targets
    if 'trial' in route:
        area,n=route['trial']
        z=zones[area]
        if pos(z,n):e['guide'][3].update(zone=z,at=pos(z,n),npc='Trial site (???)')
    e.pop('outline')
    if 'title' in route:e['name']=route['title']
medal = quests[6,46]['guide'][1]
assert 'Leypoint' in medal['text']
quests[6,46]['guide'][1] = objective('WAJAOM_WOODLANDS', 'Leypoint', medal['text'])
for e in quests.values():
    for link in e.get('requires',[]):
        if tuple(link[:2]) in quests:link[2]=quests[tuple(link[:2])]['name']

# Advance only from positive log evidence. A page containing more than
# the acceptance conversation is deliberately kept manual.
ki=enum(read('scripts/enum/key_item.codegen.lua'))
for k,e in quests.items():
    script=re.sub(r'--[^\n]*','',read(sources[k]))
    first=e['guide'][0]
    begin=script.partition('quest:begin(player)')
    if (len(e['guide'])>1 and begin[1] and first['at'] and first['at']==e['at']
        and first['zone']==e['zone'] and first['text'].rstrip('.').count('.')==0
        and re.fullmatch(r"(?:Speak to|Talk to|Ask|Visit) "+re.escape(e['npc'])+r"(?: for work| about the clock)?\.",first['text'])
        and any(n.replace('_',' ')==e['npc'] and "['"+n+"']" in begin[0] for z,n in npcs if z==e['zone'])):
        e['after_accept']=2
    if k in ((1,49),(4,10),(4,24)) and begin[1]:e['after_accept']=2
    if k in ((1,0),(1,10),(1,11),(1,15)) and e.get('materials') and len(e['guide'])==3:
        e['turn_in']=3
    if k==(1,77):e['proofs']=[[ki['DAWN_TALISMAN'],2]]
    if k==(1,49):
        assert 'xi.keyItem.BUCKET_OF_DIVINE_PAINT' in script
        e['proofs']=[[ki['BUCKET_OF_DIVINE_PAINT'],3],[ki['LETTER_FROM_VIRNAGE'],3]]
    assert all(0<n<=len(e['guide']) for n in [e.get('after_accept',1),e.get('turn_in',1)])
for k,e in quests.items():
    script=re.sub(r'--[^\n]*','',read(sources[k]))
    # The opening interaction completes when the server enters ACCEPTED.
    if k in {(0,2),(0,6),(0,7),(0,19),(0,29),(0,66),(0,84),(0,87),
             (1,7),(1,26),(1,44),(3,128),(3,129),(3,130)}:
        assert 'quest:begin(player)' in script and e['guide'][1]['zone'], k
        e['after_accept']=2
    extra={
        (0,6):('GULEMONTS_DOCUMENT',3), (0,19):('STALACTITE_DEW',4),
        (0,29):('KNIGHTS_SOUL',4), (0,84):('ORCISH_DRIED_FOOD',3),
        (1,6):('BOUQUET_FOR_THE_PIONEERS',2), (1,7):('OLD_TOOLBOX',3),
        (1,26):('UNFINISHED_LETTER',3)
    }
    if k in extra:
        item,n=extra[k]
        assert 'xi.keyItem.'+item in script
        e['proofs']=[[ki[item],n]]
    if re.match(r'Collect the .* of Trials from ',e['guide'][0]['text']):
        assert len(e['guide'])==5 and all('xi.keyItem.'+item in script for item in
            ('WEAPON_TRAINING_GUIDE','MAP_TO_THE_ANNALS_OF_TRUTH','ANNALS_OF_TRUTH')),k
        e['proofs']=[[ki['MAP_TO_THE_ANNALS_OF_TRUTH'],4],[ki['ANNALS_OF_TRUTH'],5]]
    # Each set may be picked up in any order. Never infer a complete set from its last item.
    batch={(3,129):['ROUND_FRIGICITE','SQUARE_FRIGICITE','TRIANGULAR_FRIGICITE'],
           (3,130):['ORCISH_CREST','QUADAV_CREST','YAGUDO_CREST'],
           (3,131):['SMILING_STONE','SCOWLING_STONE','SPIRITED_STONE','SOMBER_STONE']}
    if k in batch:
        assert all('xi.keyItem.'+item in script for item in batch[k])
        e['set_keys']=[ki[item] for item in batch[k]]
    if k==(3,128):
        assert [i for _,i,_,_ in e['materials']]==[1089,1090,1088]
        e['turn_in']=5
    if e.get('after_accept') and not e['guide'][1]['zone']:del e['after_accept']
print('Verified gates',[(field,sum(bool(e.get(field)) for e in quests.values())) for field in ('job','level','standing','requires','materials','after_accept','turn_in')])
import journey_hints
# Keep a return conversation separate from the preceding field task. Only place an
# exact marker if the serving NPC has one unambiguous location in the zone.
def contact(z,n,text):
    at=pos(z,n)
    assert at, (z,n)
    return dict(zone=z,at=at,npc=display(z,n),text=text)
def zone_step(z,text):
    assert era(z)
    return dict(zone=z,at=None,npc='Field task',text=text)
# NPC cutscene variables are advanced by individual scripts, including door and area triggers.
door=contact(233,'_6h0','Examine the door to Prince Trion’s chambers. Leave a free inventory slot for your reward.')
door['npc']='Prince Royal’s Room'
quests[0,91]['guide']=[
 contact(231,'Ailbeche','Speak to Ailbeche as a level 50 or higher Paladin.'),
 contact(230,'Exoroche','Speak to Exoroche in Southern San d’Oria.'),
 contact(231,'Ailbeche','Return to Ailbeche and show him a Giant Shell Bug by trading it.'),
 zone_step(151,'Use the bug as bait in Castle Oztroja. Catch and defeat Odontotyrannus. Show the fish to Ailbeche before visiting Selbina.'),
 contact(248,'Zaldon','Trade Odontotyrannus to Zaldon for the Knight’s Boots.'),
 contact(231,'Ailbeche','Return to Ailbeche with the boots.'),
 contact(230,'Exoroche','Speak to Exoroche again.'),
 door.copy()]
quests[0,92]['guide']=[
 contact(230,'Vemalpeau','Accept at Prince Trion’s door as Paladin, then speak to Vemalpeau.'),
 contact(230,'Najjar','Talk to Najjar.'),
 contact(230,'Ullasa','Talk to Ullasa.'),
 zone_step(161,'Open a coffer in Castle Zvahl Baileys for Mique’s Paintbrush. Return to Vemalpeau.'),
 contact(230,'qm3','Examine the picture in Vemalpeau’s house to get the Strange Sheet of Paper. Show it to Exoroche.'),
 contact(149,'Village_Well','Check the Village Well. Defeat the two Orcs and trade the Well Weight to the well.'),
 contact(231,'Ailbeche','Speak to Ailbeche about the Knight’s Confession.'),
 dict(zone=104,at=[-484,292],npc='Maiden’s Spring',text='Approach Maiden’s Spring in Jugner Forest.'),
 door.copy()]
quests[0,92]['guide'][4]['npc']='Picture · ???'
g=quests[1,59]['guide']
g[1]=contact(157,'qm1',g[1]['text'])
g[1]['npc']='???'
g[2]=zone_step(157,g[2]['text'])
g=quests[2,13]['guide']
g[-1]['text']='Find Hae Jakhya at G-9 in Southern San d’Oria for the overdue book.'
g.append(contact(238,'Furakku-Norakku','Return A Song of Love to Furakku-Norakku.'))
g=quests[3,15]['guide']
g[1]=zone_step(245,g[1]['text'])
g=quests[5,141]['guide']
g.insert(2,contact(252,'Jaucribaix','Bring the Yomotsu Feather to Jaucribaix. Follow his instructions and return for the Yomotsu Hirasaka.'))
g=quests[6,20]['guide']
g[1]=dict(g[0],text=g[1]['text'])
g=quests[6,23]['guide']
g[1]=contact(72,'blank_transformations',g[1]['text'])
g[2]=dict(g[1],text=g[2]['text'])
g=quests[6,40]['guide']
g[2]=zone_step(67,g[2]['text'])
g=quests[6,96]['guide']
g[0]=contact(50,'Abquhbah','Accept from Abquhbah. Speak to Hagakoff, return to Abquhbah, then see Hagakoff again.')
g[1]=zone_step(68,'Enter Aydeewa Subterrane from I-10 in Wajaom Woodlands. Collect a Scourshroom from a fresh Mushroom Patch.')
g[2]=zone_step(68,'Plant it at a different unused patch. Leave the zone, then return to that patch to harvest. Early morning can improve your haul.')
g.append(contact(50,'Abquhbah','After harvesting, return to Abquhbah in Whitegate. Repeat the planting cycle if more polishing is needed.'))
journey_hints.apply(quests, sources, ki, read, logs, qids,item_ids)
import journey_progress
journey_progress.apply(quests,ki,item_ids,drops,read,contact,sources)
import csv
recipes=[]
names={v:k.replace('_',' ').title() for k,v in item_ids.items()}
# Only include recipes in the era-filtered Artisan catalogue, and match
# the complete material bill to avoid sending players to a different variant.
artisan=read(Path(__file__).resolve().parents[3]/'mods/timeless-artisan/lib/data.lua')
cards={}
for m in re.finditer(r'^\{(\d+),(\d+),(\d+),(\d+),0,\{[\d,]+\},\{([\d,]+)\},',artisan,re.M):
    rid,craft,cap,crystal=map(int,m.groups()[:4])
    mats=list(map(int,m[5].split(',')))
    cards[rid]=[craft,cap,crystal,dict(zip(mats[::2],mats[1::2]))]
for line in read('sql/synth_recipes.sql').splitlines():
    if not line.startswith('INSERT INTO ') or ' VALUES (' not in line:continue
    row=next(csv.reader([line.split(' VALUES (')[1][:-2]],quotechar="'",escapechar=chr(92)))
    nums=list(map(int,row[:21]))
    if nums[1] or nums[2] or sum(bool(v) for v in nums[3:11])!=1:continue
    skill=max(nums[3:11])
    ingredients=collections.Counter(v for v in [nums[11]]+nums[13:21] if v)
    if not ingredients or not all(v in names for v in ingredients) or not 1<=skill<=100:continue
    if not re.fullmatch(r"[a-zA-Z0-9 '.+-]+",row[29]):continue
    craft=nums[3:11].index(skill)+1
    if cards.get(nums[0])!=[craft,skill,nums[11],dict(collections.Counter(v for v in nums[13:21] if v))]:continue
    recipes.append([craft+48,skill,row[29],[[v,n,names[v]] for v,n in ingredients.items()],nums[0]])
print('Crafts',len(recipes))
assert len(recipes)>100
hps=[]
for idx,zone,label in re.findall(r'^\s*\[\s*(\d+)\]\s*=.*?xi\.zone\.(\w+).*?--\s*([^\n]+)',read('scripts/globals/homepoint.lua'),re.M):
    z=zones.get(zone)
    if z and era(z) and int(idx)<128:
        hps.append([int(idx),z,label.strip()])
print('Home points',len(hps),'quests with materials',sum(bool(e.get('materials')) for e in quests.values()),'guide points',sum(len(e['guide']) for e in quests.values()))


for key,e in ms.items():
    if key==(1,0):e.update(name='The Zeruhn Report',items=['Zeruhn Report (key item from Makarim)'])
    if e['number']=='':e['number']=e['group']
# Do not advertise later-era entries from NPC scripts that share an original quest area.
rows=[ms[k] for k in sorted(ms)]+[quests[k] for k in sorted(quests)]
print('missions',len(ms),'steps',sum(len(i['steps']) for i in ms.values()),'quests',len(quests),'located',sum(bool(e['at']) for e in quests.values()),'simple',sum(e['plain'] for e in quests.values()))

Path(sys.argv[1]).write_text(json.dumps(dict(recipes=recipes,entries=rows,hps=hps,zones=sorted(z for z in zones.values() if era(z))),ensure_ascii=False,indent=1)+'\n',encoding='utf8',newline='\n')


# Optional review sheet. Keep file paths out of the client asset.
if len(sys.argv)>2:
    import csv
    with Path(sys.argv[2]).open('w',encoding='utf-8-sig',newline='') as out:
        writer=csv.writer(out)
        writer.writerow(['Group','Quest','Log','ID','Needs review','Server script'])
        for k,e in sorted(quests.items()):
            if not e['npc']:
                writer.writerow([e['group'],e['name'],*k,'Map position' if e['npc'] else 'Starting contact',sources[k]])

import journey_catalogue
journey_catalogue.build(globals(), Path(sys.argv[1]).with_name('journey_catalogue.json'))
