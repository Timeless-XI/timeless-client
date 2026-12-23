"""Run from the server root with the generated Journal directory as argument.
Run the ignored client sweep_ground test with TL_SWEEP set to that directory,
then repeat with --check. Review floor changes before updating client assets.
"""
from pathlib import Path
import re,json,collections
import sys
o=Path(sys.argv[1])
t=Path(__file__).parent
zones={k:int(v) for k,v in re.findall(r'^\s*([A-Z_0-9]+)\s*=\s*(\d+)',Path('scripts/enum/zone.codegen.lua').read_text(),re.M)}
d=collections.defaultdict(set)
for f in Path('data/zones').glob('*/npcs.yaml'):
 z=zones.get(f.parent.name.upper())
 if not z:continue
 for a in re.split(r'^  \d+:',f.read_text(encoding="utf8"),flags=re.M)[1:]:
  if 'status: cutscene_only' in a:continue
  m=re.search(r'at:\s*\[([-\d.]+),\s*([-\d.]+),\s*([-\d.]+)',a)
  if m:
   x,y,n=map(float,m.groups());d[z,x,n].add(y)
hits=collections.Counter();miss=[]
for e in json.loads((o/'field_journal.json').read_text(encoding="utf8"))['entries']:
 for l in [e]+e.get('guide',[])+e.get('steps',[]):
  if l.get('at'):
   k=l['zone'],*l['at'];hits[k]+=1
   if len(d[k])!=1:miss.append((e['name'],k,l['npc']))
# Region triggers have no actor. Heights match the teahouse and palace approaches.
for point,y in [((50,79.5,-130),-6),((50,27.5,-125),-6),((243,0,36),0)]:
 d[point].add(y)
# Maiden's Spring is a cylindrical trigger without an NPC or a Y requirement.
# Probe near local ground and require the same ground distance check as an NPC.
assert 'registerCylindricalTriggerArea(1, -484, 292, 10)' in Path('scripts/zones/Jugner_Forest/Zone.lua').read_text(encoding='utf8')
d[104,-484,292].add(7.568)
for point in hits:
 if len(d[point])!=1:raise ValueError(('Check missing or ambiguous NPC height',point))
if '--check' not in sys.argv:
 (o/'positions.tsv').write_text(''.join(f'{z}\t{x}\t{y}\t{n}\n' for z,x,n in sorted(hits) for y in sorted(d[z,x,n])),newline='\n')
 sys.exit(0)
import csv
r=json.loads((t/'journal_routes.json').read_text(encoding="utf8"))
heights=d;d=json.loads((o/'field_journal.json').read_text(encoding='utf8'))
p={}
for line in (o/'floors.tsv').read_text().splitlines():
 z,x,y,n,k,good,dy,num=line.split('\t')
 # Davoi's well is an interaction target, not walkable terrain. Verify its
 # server position, single sheet and grid coverage instead of a floor under its center.
 if (int(z),float(x),float(y),float(n))==(149,-33.,4.,-217.) and float(dy)==999:
  assert good=='true' and int(num)==1 and int(k)==0
  print("Davoi Village Well: single sheet, center has no walkable ground")
 else:
  assert float(dy)<=3,line
 p[int(z),float(x),float(n)]=(y,k,good,num)
assert p.keys()==hits.keys() and all(float(v[0]) in heights[k] for k,v in p.items())
out=o
rows=[]
for e in d['entries']:
 code=f"{e['log']}:{e['id']}"
 for i,l in enumerate(e.get('guide',[]),1):
  if code not in r or not l.get('at'):continue
  z=l['zone'];x,n=l['at'];y,k,good,num=p[z,x,n]
  rows.append([code,e['name'],i,l['npc'],z,x,y,n,k,'Mapped' if good=='true' else 'Directions only'])
print(len(rows),sum(x[-1]=='Mapped' for x in rows))
with (out/'Pin verification.csv').open('w',encoding='utf-8-sig',newline='') as f:
 w=csv.writer(f);w.writerow(['Quest','Title','Step','Contact','Zone','X','Y','Z','Ground key','Coverage']);w.writerows(rows)
asset=o
(asset/'journal_floors.tsv').write_text(''.join(f"{z}\t{x}\t{n}\t{k if good=='true' else -1}\n" for (z,x,n),(y,k,good,num) in sorted(p.items()) if int(num)!=1 or good!='true' or int(k)!=0),newline='\n')
assert len(rows)>=953 and len(rows)==sum(1 for e in d['entries'] if f"{e['log']}:{e['id']}" in r for l in e.get('guide',[]) if l.get('at'))
print('Verified actor heights, installed floor data and authored pins')
