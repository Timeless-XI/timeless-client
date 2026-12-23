"""Check the generated Timeless Journal graph and authored first-review examples."""
import json,sys
from pathlib import Path
from collections import defaultdict,deque
import re
base=Path(sys.argv[1])
data=json.loads((base/'field_journal.json').read_text(encoding='utf8'))
quests={(e['log'],e['id']):e for e in data['entries'] if 'steps' not in e}
missions={(e['log'],e['id']):e for e in data['entries'] if 'steps' in e}
assert len(quests)+len(missions)==len(data['entries'])
assert len(set(data['zones']))==len(data['zones'])
visited=set()
missing=set()
def walk(id,previous=()):
    if id in visited:return
    if id not in quests:
        missing.add(id)
        return
    assert id not in previous,(*previous,id)
    for log,q,name in quests[id].get('requires',[]):
        assert 0<=log<=6 and q<256 and name
        walk((log,q),(*previous,id))
    visited.add(id)
for q,e in quests.items():
    walk(q)
    assert not e['plain'] or (not e.get('requires') and not e.get('fame'))
for e in data['entries']:
    assert e['name'].strip().lower() not in ('','none')
    for place in [e,*e.get('steps',[]),*e.get('guide',[])]:
        assert not re.fullmatch(r'_?\d\w\w',place['npc']),place
        assert place['npc']!='Objective',place
        assert place['zone']==0 or place['zone'] in data['zones']
        if place['at'] is not None:
            assert place['zone'] and len(place['at'])==2
print(len(visited),'quests, no cycles;',len(missing),'prerequisite IDs without a matching detail page')
print('Mandatory prerequisite links',sum(len(e.get('requires',[])) for e in quests.values()))
print('Missing prerequisites',sorted(missing))
assert not missing
assert all(m['id']!=65535 for m in missions.values())
assert quests[0,10]['at']==[-138.332,65.76]  # Balasiel, excluding the cutscene copy
assert quests[0,88]['npc']=="Prince Regent's Room (door)" and quests[0,88]['at']
assert any(step['npc']=='Oaken Door' for m in missions.values() for step in m['steps'])
print('Quest pins',sum(bool(q['at']) for q in quests.values()))
print('Incomplete starts',sum(not e.get('npc') for e in quests.values()))
assert quests[1,10]['items']==['1 × Dangruf Stone']
assert missions[1,0]['npc']=='Rashid'
assert quests[4,24]['level']==quests[4,10]['level']==18
edges=defaultdict(list)
for line in (base/'zonelines.tsv').read_text().splitlines():
    if not line or line.startswith('#'):continue
    src,tag,dst,*_=line.split('\t')
    edges[int(src)].append(int(dst))
def route(source,target):
    seen={source}; todo=deque([[source]])
    while todo:
        path=todo.popleft()
        if path[-1]==target:return path
        for z in edges[path[-1]]:
            if z not in seen:
                seen.add(z);todo.append(path+[z])
assert route(103,234)==[103,108,106,107,234]
assert route(103,248)==[103,248]
for a,b in [(234,172),(172,237),(103,234),(103,248)]:
    assert route(a,b) and route(b,a)
print('Route checks passed in both directions.')


# 75-era regression checks for the Timeless guide.
assert not any((3,q) in quests for q in (95,96,97,98,133,134,135,136,137,167,170,179))
assert (4,34) not in quests
assert all(q.get('level',0)<=75 for q in quests.values())
for i,level in enumerate((50,51,56,61,66)):
    q=quests[3,128+i]
    assert q['level']==level and q['reward']==f'Level cap {55+5*i}'
    assert not q.get('outline') and q['guide'][-1]['npc']=='Maat'
assert len(quests[3,128]['materials'])==3
assert all(s['zone']==112 and s['at'] for s in quests[3,129]['guide'][1:4])
assert all(s['at'] for s in quests[3,130]['guide'][1:4])
assert quests[0,19]['level']==10 and quests[0,19]['requires'][0][:2]==[0,10]
assert quests[0,60]['name']!=quests[0,0]['name']
assert quests[0,8]['materials'][0][1:3]==[4370,5]
assert quests[1,28]['level']==30
print('Level 75 gate and walkthrough checks passed.')# Regression checks for the script-reviewed quest routes.
for key in [(1,86),(0,114),(3,77)]:
    assert key not in quests, key  # past-era gates or disabled hand-in
for key in [(0,113),(1,84),(2,94),(3,90)]:
    stops=quests[key]['guide'][1:-1]
    assert len(stops)==20 and len({s['npc'] for s in stops if s['at']})==20,key
for key,contact in [((3,4),'Brutus'),((1,51),'Oggbi'),((0,75),'Gallijaux'),((0,76),'Joulet')]:
    assert quests[key]['npc']==contact and quests[key]['at'],key
assert quests[1,2]['name']!=quests[1,3]['name']
assert '45 seconds' in str(quests[3,4]['guide'])
for code,rec in json.loads(Path(__file__).with_name('journal_routes.json').read_text(encoding='utf8')).items():
    if rec.get('exclude'):continue
    e=quests[tuple(map(int,code.split(':')))]
    assert not e.get('outline') and len(e['guide'])>=2,code
    assert [s['text'] for s in e['guide']]==rec['steps'],code
    assert all(s['text'].strip() and not re.fullmatch(r'(qm|blank)\d+',s['npc']) for s in e['guide']),code
print('Reviewed routes, first contacts and Wildcat pin checks passed.')

for e in quests.values():
    for step in [e.get('after_accept'), e.get('turn_in'), *[n for _,n in e.get('proofs',[])]]:
        if step:
            assert 1<=step<=len(e['guide']) and e['guide'][step-1]['zone'],e['name']
    if e.get('job'):assert 1<=e['job'][0]<=18
    if e.get('standing'):assert 0<=e['standing'][0]<6 and 1<=e['standing'][1]<=9
    for _,item,qty,_ in e.get('materials',[]):assert item and qty>0
assert len({row[-1] for row in data['recipes']})==len(data['recipes'])
for skill,cap,name,needs,rid in data['recipes']:
    assert 49<=skill<=56 and 1<=cap<=100 and name and rid
    assert all(i and q>0 and label for i,q,label in needs)
for zone,sites,pages in data['camps']:
    assert zone in data['zones'] and sites and pages
    assert all(0<lo<=hi for lo,hi in pages)
print('Journey recipe, training, job, fame and step checks passed.')
