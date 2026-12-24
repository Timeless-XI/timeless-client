from pathlib import Path
import re,collections,json,sys
S=Path(sys.argv[1])
A=Path(sys.argv[2]).resolve()
t=(S/'modules/nm_atlas/lua/nm_atlas_data.lua').read_text(encoding='utf8')
ids=set(map(int,re.findall(r'\d+',' '.join(re.findall(r'items = \{([^}]*)',t)))))
def rows(table):
 for l in (S/'sql'/(table+'.sql')).read_text(encoding='utf8').splitlines():
  if l.startswith('INSERT') and 'VALUES (' in l:yield l.split('VALUES (')[1].split(',')
names={int(r[0]):r[2].strip("'") for r in rows('item_basic') if r[0].isdigit() and int(r[0]) in ids}
groups=collections.defaultdict(list)
for r in rows('mob_groups'):
 if len(r)>7 and r[6].isdigit() and int(r[6])>0:groups[int(r[6])].append((int(r[2]),r[3].strip("'").replace('_',' ')))
drops=collections.defaultdict(set)
for r in rows('mob_droplist'):
 if len(r)>5 and r[4].isdigit() and int(r[4]) in ids and not r[5].startswith('0)'):drops[int(r[4])].update(groups[int(r[0])])
for l in t.splitlines():
 if 'drops = ' in l:
  for i in re.findall(r'\bi = (\d+)',l.split('drops = ')[-1]):
   if int(i) in ids:drops[int(i)].add((int(re.search(r'zone = (\d+)',l)[1]),re.search(r"key = '([^']+)",l)[1].replace('_',' ')))

zones={r[3].split("'")[1].lower().replace("-","_"):int(r[0]) for r in rows('zone_settings') if r[0].isdigit()}
byname={v:k for k,v in names.items() if k!=5793}
for path in sorted((S/'data/zones').glob('*/mobs.yaml')):
 zone=zones.get(path.parent.name.lower())
 if not zone:continue
 doc=path.read_text(encoding='utf8')
 scripts=dict(re.findall(r"^    template:\s+(\S+)\n    script:\s+(\S+)",doc,re.M))
 for key,body in re.findall(r"^  ([^ \n][^:\n]*):\s*\n((?:(?:    .*)?\n)*)",doc.split('\nspawns:')[0],re.M):
  key=scripts.get(key,key)
  for item in re.findall(r"^ +([\w-]+): +[1-9]\d*\s*$",body,re.M):
   if item in byname:drops[byname[item]].add((zone,key.replace('_',' ').strip("'")))
  for item in re.findall(r"^\s*(?:- )?item:\s+(\S+)",body,re.M):
   if item in byname:
    drops[byname[item]].add((zone,key.replace('_',' ').strip("'")))
recipes={}
for line in (A.parent/'timeless-artisan/lib/data.lua').read_text(encoding='utf8').splitlines():
 m=re.match(r'\{(\d+),(\d+),(\d+),(\d+),\d+,\{[^}]+\},\{([^}]+)\},\{([^}]+)\}',line)
 if not m: continue
 rid,skill,cap,crystal,ings,out=m.groups()
 for n,item in enumerate(list(map(int,out.split(',')))[::2]):
  if item in ids: recipes.setdefault(item,[int(skill),int(cap),int(crystal),list(map(int,ings.split(','))),n,int(rid)])
for item in drops:
 drops[item]={(z,re.sub(r" \d+$","",mob)) for z,mob in drops[item]}
lines=['-- Atlas trade sources from server drop tables and the Artisan recipe book.','return {']
for i in sorted(ids):
 parts=[]
 if i in recipes:parts.append('recipe='+json.dumps(recipes[i]).replace('[','{').replace(']','}'))
 if drops[i]:parts.append('drops='+json.dumps(sorted(drops[i])).replace('[','{').replace(']','}'))
 if parts:lines.append(f'  [{i}] = {{'+', '.join(parts)+'},')
lines.append('}')
(A/'lib/pop_sources.lua').write_text('\n'.join(lines)+'\n',encoding='utf8',newline='\n')
print('No recipe/drop:',sorted(ids-set(recipes)-{i for i,v in drops.items() if v}-set(range(2572,2603))))
