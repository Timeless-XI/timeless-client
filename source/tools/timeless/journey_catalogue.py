"""Build the optional Journey equipment and shopping index alongside field_journal.json.
Inputs are server tables, in-era enabled shops, active mobs, Artisan and reviewed quests.
No online lookup or client database access.
"""
from pathlib import Path
from collections import defaultdict
import csv
import json
import re


def rows(table):
    with Path(f'sql/{table}.sql').open(encoding='utf-8') as stream:
        for line in stream:
            if not line.startswith('INSERT INTO ') or ' VALUES (' not in line:
                continue
            data = line.split(' VALUES (', 1)[1].rsplit(');', 1)[0]
            yield next(csv.reader([data], quotechar="'", escapechar=chr(92)))


def guild_stock(g):
    """Evaluate the same stock patches as Phoenix, without starting any services."""
    lua = r"""
local names = setmetatable({}, {__index=function(_, k) return k end})
xi = { item=names, day=names }
dofile('scripts/data/guild_shops.lua')
function require() end
function super() end
Module = {new=function() return {addOverride=function(_, key, fn)
    assert(key=='xi.server.onServerStart')
    fn()
end} end}
dofile('modules/phoenix/lua/data/era_guild_shops.lua')
local rows={}
for npc,shop in pairs(xi.data.guildShops) do
    local data=shop.sharedStock and xi.data.guildShops[shop.sharedStock] or shop
    for _,row in ipairs(data.stock) do
        if row.maxStock>0 and row.buyMax>0 then
            local mode=(row.initial==0 and row.restockRate==0) and 5 or 4
            table.insert(rows, table.concat({npc,row.id,row.buyMax,mode},'|'))
        end
    end
end
return table.concat(rows,'\n')
"""
    result = defaultdict(list)
    for line in g['lua_rows'](lua.encode()):
        npc, item, price, mode = line.split('|')
        result[npc].append((item, int(price), int(mode)))
    return result


def build(g, output):
    read, zones, era = g['read'], g['zones'], g['era']
    items = g['item_ids']
    with Path('tools/timeless/ah_era/report.csv').open(encoding='utf-8-sig') as stream:
        ah = {int(r['itemid']): r['verdict'] == 'keep' for r in csv.DictReader(stream)}
    shops = defaultdict(list)
    guild = guild_stock(g)
    shared = read('modules/phoenix/lua/zones/era_guild_shared_stocks.lua')
    for path in sorted(Path('scripts/zones').glob('*/npcs/*.lua')):
        z = zones.get(path.parents[1].name.upper())
        if not z or not era(z) or not g['pos'](z, path.stem):
            continue
        script = re.sub(r'--\[\[.*?\]\]|--[^\n]*', '', read(path), flags=re.S)
        if 'xi.guildShops.onTrigger(player, npc)' in script or f'.{path.parents[1].name}.npcs.{path.stem}.onTrigger' in shared:
            for symbol, price, mode in guild.get(path.stem, []):
                if symbol in items:
                    shops[items[symbol]].append([z, g['display'](z, path.stem), g['pos'](z, path.stem), price, mode])
            continue
        calls = re.findall(r'xi\.shop\.(general|nation)\(\s*player,\s*stock\b', script)
        lists = re.findall(r'local\s+stock\s*=\s*\{(.*?)^\s*\}', script, re.S | re.M)
        if len(calls) != 1 or len(lists) != 1:
            continue
        for symbol, price, rank in re.findall(r'\{\s*xi\.item\.(\w+),\s*(\d+)\s*,?\s*([123]?)\s*,?\s*\}', lists[0]):
            if symbol not in items or int(price) == 0 or bool(rank) != (calls[0] == 'nation'):
                continue
            shops[items[symbol]].append([z, g['display'](z, path.stem), g['pos'](z, path.stem),
                                         int(price), int(rank or 0)])
    rewards = defaultdict(list)
    for (area, num), e in g['quests'].items():
        script = re.sub(r'--\[\[.*?\]\]|--[^\n]*', '', read(g['sources'][area, num]), flags=re.S)
        reward = script.partition('quest.reward')[2].partition('quest.sections')[0].split('}', 1)[0]
        for symbol in re.findall(r'^\s*item\s*=\s*xi\.item\.(\w+)', reward, re.M):
            if symbol in items:
                rewards[items[symbol]].append((area << 16) | num)
    import hunt_sites
    drops = hunt_sites.in_era(zones, era, items)
    crafts = defaultdict(list)
    yields = {}
    simple = {r[4] for r in g['recipes']}
    for m in re.finditer(r'^\{(\d+),\d+,\d+,\d+,\d+,\{[\d,]+\},\{[\d,]+\},\{([\d,]+)\}', g['artisan'], re.M):
        rid = int(m[1])
        results = list(map(int, m[2].split(',')))
        if rid in simple:
            yields[rid] = results[:2]
        for j, item in enumerate(results[::2]):
            if item and item not in results[:2*j:2]:
                crafts[item].append([rid, j > 0])
    assert set(yields) == simple
    mods = defaultdict(dict)
    for row in rows('item_mods'):
        mods[int(row[0])][int(row[1])] = int(row[2])
    weapon = {int(r[0]): (int(r[2]), int(r[10]), int(r[9])) for r in rows('item_weapon')}
    base = {int(r[0]): int(r[9]) for r in rows('item_basic') if r[9].isdigit()}
    gear = []
    stats = {1:'DEF', 2:'HP', 5:'MP', 8:'STR', 9:'DEX', 10:'VIT', 11:'AGI', 12:'INT', 13:'MND',
             14:'CHR', 23:'Attack', 24:'Ranged attack', 25:'Accuracy', 26:'Ranged accuracy', 68:'Evasion'}
    for row in rows('item_equipment'):
        iid, name = int(row[0]), row[1]
        level, ilvl, jobs, model, shield, script, slot, locks, _, su = map(int, row[2:12])
        jobs &= (1 << 18) - 1
        if not 1 <= level <= 75 or ilvl or su or not jobs or not slot or ah.get(iid) is False:
            continue
        if not any(s[4]<=3 for s in shops[iid]) and not any(source.get(iid) for source in (rewards, drops, crafts, ah)):
            continue
        if not name or name.startswith('???'):
            continue
        m = mods[iid]
        skill, dmg, delay = weapon.get(iid, (0, 0, 0))
        text = ' \u00b7 '.join(f'{label} {m[k]:+}' for k, label in stats.items() if m.get(k))
        gear.append(dict(id=iid, name=name.replace('_', ' ').title(), level=level, jobs=jobs,
                         slot=slot, locks=locks, race=m.get(276, 0), skill=skill, dmg=dmg, delay=delay,
                         defense=m.get(1, 0), stats=text))
    relevant = {e['id'] for e in gear} | {i for r in g['recipes'] for i, _, _ in r[3]} | {i for i, _ in yields.values()}
    sources = {}
    for i in sorted(relevant):
        sources[i] = dict(shops=sorted([s for s in shops[i] if s[4] <= 3], key=lambda s: (s[3], s[0], s[1])) + sorted([s for s in shops[i] if s[4] > 3], key=lambda s: (s[4],s[3],s[0],s[1])),
                          drops=sorted(drops[i], key=lambda d: (not d[2], d[0], d[1])),
                          crafts=sorted(crafts[i]), quests=sorted(set(rewards[i])),
                          market=ah.get(i, False), sell=base.get(i, 0))
    assert len(gear) == len({e['id'] for e in gear}) > 500
    assert all(1 <= e['level'] <= 75 and 0 <= e['race'] <= 255 for e in gear)
    print('Loadout', len(gear), 'items, sources', {k:sum(bool(v[k]) for v in sources.values())
                                                    for k in ('shops','drops','crafts','quests','market')})
    output.write_text(json.dumps(dict(gear=gear, sources=sources, yields=yields),
                                 ensure_ascii=False, separators=(',', ':')) + '\n', encoding='utf8', newline='\n')
