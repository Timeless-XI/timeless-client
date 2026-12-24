-- The NM Atlas window: a search box and filters, the list of notorious monsters (up now, a timer, can pop, unknown),
-- and the one picked: its model turning slowly (Timeless XI client), where and how it spawns, whether it's up, what
-- it's weak to and what it drops.

local Canvas = require("lib.canvas")
local S = require("lib.style")
local P = require("lib.protocol")

local A = {}

A.WIN = "atlas"
A.W = 800
A.LIST_W = 290
A.ROW_H = 34
A.PORTRAIT = 176

A.model = nil
A.state = { query = "", up = false, here = false, band = 1, page = 1, selected = nil }
A.ask = nil -- set by init.lua: ask(text)

A.BANDS = { { "All", 0, 0 }, { "1-30", 1, 30 }, { "31-50", 31, 50 }, { "51-70", 51, 70 }, { "71+", 71, 0 } }

A.STATE = {
  [0] = { "Refreshing", { 150, 156, 166, 255 } },
  [1] = { "Available", { 120, 214, 140, 255 } },
  [2] = { "Timer", { 240, 190, 90, 255 } },
  [5] = { "Claimed", { 235, 150, 135, 255 } },
  [6] = { "Trigger", { 143, 178, 230, 255 } },
  [8] = { "Burrowed", { 153, 190, 231, 255 } },
  [9] = { "Untargetable", { 153, 190, 231, 255 } },
  [4] = { "Waiting", { 240, 190, 90, 255 } },
}

A.ELEMENTS = {
  { "fire", "Fire", { 232, 96, 72, 255 } }, { "ice", "Ice", { 130, 200, 240, 255 } },
  { "wind", "Wind", { 120, 214, 140, 255 } }, { "earth", "Earth", { 200, 160, 90, 255 } },
  { "thunder", "Thunder", { 190, 130, 240, 255 } }, { "water", "Water", { 80, 140, 230, 255 } },
  { "light", "Light", { 245, 240, 200, 255 } }, { "dark", "Dark", { 140, 110, 170, 255 } },
}

A.STATUSES = {
  { "light_sleep", "Sleep" }, { "dark_sleep", "Sleepga II" }, { "bind", "Bind" }, { "gravity", "Gravity" },
  { "paralyze", "Paralyze" }, { "slow", "Slow" }, { "silence", "Silence" }, { "blind", "Blind" },
  { "poison", "Poison" }, { "stun", "Stun" },
}

local IMMUNE = {
  light_sleep = "Sleep", dark_sleep = "Sleep", sleep = "Sleep", bind = "Bind", gravity = "Gravity", paralyze = "Paralyze",
  slow = "Slow", silence = "Silence", blind = "Blind", poison = "Poison", stun = "Stun", petrify = "Petrify",
  terror = "Terror", plague = "Plague", elegy = "Elegy", requiem = "Requiem", aspir = "Aspir", dispel = "Dispel",
  curse = "Curse", addle = "Addle",
}

local TYPES = {
  at_night = "only at night (20:00-4:00)", at_evening = "only in the evening", weather = "only in its weather",
  fog = "only in fog (early morning)", moonphase = "only at certain moon phases", windowed = "only at certain hours",
  scripted = "by its own rules (a pop, a quest or an event)",
}

local function title_case(s)
  return ((s or ""):gsub("(%a)([%w']*)", function(a, b) return a:upper() .. b end))
end

function A.zone_name(id)
  local ok, n = pcall(res.zone, id)
  if ok and type(n) == "string" and n ~= "" then return n end
  return "Zone " .. tostring(id)
end

function A.item_name(id)
  local ok, it = pcall(res.item, id)
  if ok and it and it.name then return it.name end
  return "Item " .. tostring(id)
end

local function now() return os.clock() end
local function live(r, at)
  local age = math.max(0, math.floor(now() - (at or 0)))
  if age >= (r.ttl or 18) then return 0 end
  return r.state, math.max(0, (r.seconds or r.mins * 60) - age)
end

local function clock(left)
  return ("%02d:%02d:%02d"):format(left // 3600, left // 60 % 60, left % 60)
end


function A.commas(n)
  local s = tostring(math.floor(n))
  local out = s:reverse():gsub("(%d%d%d)", "%1,"):reverse()
  return (out:gsub("^,", ""))
end

-----------------------------------------------------------------------------------------------------------------------
-- The bar: filters and pages
-----------------------------------------------------------------------------------------------------------------------
local Hunts=require("lib.hunts")
local function bar(c)
  local st = A.state
  local x = 0
  c:button(x, 0, 78, 24, "Available", { key = "up", style = st.up and "on" or "off",
    tip = "Only unclaimed, targetable monsters.", on = function() st.up = not st.up; st.page = 1; A.refresh() end })
  x = x + 84
  c:button(x, 0, 88, 24, "This zone", { key = "here", style = st.here and "on" or "off",
    tip = "Only the ones in the zone you're in.", on = function() st.here = not st.here; st.page = 1; A.refresh() end })
  x = x + 100
  for i, b in ipairs(A.BANDS) do
    c:button(x, 0, 54, 24, b[1], { key = "band" .. i, style = st.band == i and "on" or "off",
      tip = i == 1 and "Every level." or ("Level " .. b[1] .. "."), on = function() st.band = i; st.page = 1; A.refresh() end })
    x = x + 58
  end
  local l = A.model and A.model.list or { page = 1, pages = 1, total = 0 }
  for _,shelf in ipairs({"Favorites","Hunts"}) do
    local w=shelf=="Hunts" and 68 or 88
    c:button(x,0,w,24,shelf,{key=shelf,style=A.shelf==shelf and "on" or "off",on=function()
      if A.shelf==shelf then A.shelf=nil else A.shelf=shelf end
      A.scroll=0; A.render()
    end})
    x=x+w+5
  end
  local right = A.W
  c:text(right - 4, 4, ("%d found"):format(l.total or 0), { size = 0.9, colour = S.MUTED, align = "right" })
end

-- The server sends 20 at a time. Only fetch blocks intersecting the viewport.
local block, visible = 20, 14
local pages, first, remainder = {}, 0, 0
local pending, requested, target
local function reset()
  pages, first, remainder, pending, target = {}, 0, 0, nil, nil
  A.state.page = 1
end
function A.received()
  local l = A.model.list
  if pending and l.page == pending then pending = nil end
  pages[l.page] = l
  first = math.min(first, math.max(0, l.total-visible))
  for n, page in pairs(pages) do
    if page.total ~= l.total or math.abs(n-1-first//block)>1 then pages[n]=nil end
  end
end

local function move(n)
  first = math.max(0, math.min(math.max(0,A.model.list.total-visible), n))
  A.state.page = first//block + 1
  A.render()
end

local function row(idx)
  local page = pages[idx//block+1]
  return page and page.rows[idx%block+1]
end

-- Use absolute result positions. A held arrow can run past a network boundary.
function A.resolve()
  if target == nil then return end
  if A.model.list.total==0 then target=nil;return end
  target=math.min(target,A.model.list.total-1)
  local r=row(target)
  if r then A.pick(r.id) end
end

local jump={row_next=1,row_prev=-1,list_prev=-visible,list_next=visible,list_first=0,list_last=0}
function A.navigate(key)
  local delta=jump[key]
  local total=A.model.list.total
  if not delta or total==0 then return end
  local at=target
  if not at then
    for idx=first,math.min(first+visible,total)-1 do
      local r=row(idx)
      if r and r.id==A.state.selected then at=idx; break end
    end
  end
  local idx=at and at+delta or (delta<0 and first+visible-1 or first)
  if key=="list_first" then idx=0 elseif key=="list_last" then idx=total-1 end
  target=math.max(0,math.min(total-1,idx))
  if target<first then move(target) elseif target>=first+visible then move(target-visible+1) end
  A.resolve()
end

function A.wheel(delta)
  target=nil
  remainder = remainder - delta * 3
  local steps = remainder >= 0 and math.floor(remainder) or math.ceil(remainder)
  if steps ~= 0 then
    remainder = remainder - steps
    move(first + steps)
  end
end

function A.fetch()
  if pending and now()-requested < 1.5 then return end
  local last = math.min(A.model.list.total,first+visible)
  for n = first//block+1, math.ceil(last/block) do
    if not pages[n] or now()-pages[n].at >= 4 then
      pending, requested = n, now()
      A.ask(A.list_query(n))
      return
    end
  end
end

local function list(c, y0)
  local total = A.model.list.total
  if total == 0 then
    c:para(0, y0 + 6, A.LIST_W, A.model.list.at > 0 and "Nothing matches. Try another filter." or "Asking the server...", {colour=S.MUTED})
    return y0+60
  end
  local y = y0
  local bottom = y0 + visible*A.ROW_H
  if total > visible then
    local x, h = A.LIST_W - 4, bottom-y0
    local thumb = math.max(22,h*visible/total)
    c:rect(x,y0,4,h,S.EDGE)
    c:rect(x,y0+(h-thumb)*first/(total-visible),4,thumb,S.GOLD)
    c:region(x-4,y0,12,h,{key="scroll",on=function(ev)
      move(math.floor((ev.y-y0-thumb/2)/(h-thumb)*(total-visible)+0.5))
    end})
  end
  local seen = {}
  for idx=first, math.min(total,first+visible)-1 do
    local l=pages[idx//block+1]
    local r=l and l.rows[idx%block+1]
    if not r or seen[r.id] then
      c:text(22,y+6,"Refreshing", {colour=S.MUTED,size=0.85})
    else
    seen[r.id]=true
    local sel = A.state.selected == r.id
    local hot = c:region(0, y, A.LIST_W-10, A.ROW_H - 2, { key = "row" .. r.id, on = function() A.pick(r.id) end })
    if sel or hot then
      c:rect(0, y, A.LIST_W-10, A.ROW_H - 2, sel and S.CARD_HI or S.CARD, { round = 5 })
    end
    -- Reuse the newest watch reply so the row and details agree between page refreshes.
    local detail = A.model.info
    local watched = sel and detail and detail.id == r.id and (detail.at or 0) >= (l.at or 0)
    local state, left = live(watched and detail or r, watched and detail.at or l.at)
    local st = A.STATE[state] or A.STATE[0]
    c:circle(10, y + 11, 4.5, st[2])
    c:text(22, y + 1, r.name, { bold = true, size = 0.9, w = A.LIST_W - 80 })
    local lv = r.lv[1] == r.lv[2] and ("Lv%d"):format(r.lv[1] or 0) or ("Lv%d-%d"):format(r.lv[1] or 0, r.lv[2] or 0)
    c:text(A.LIST_W - 14, y + 1, lv, { size = 0.82, colour = S.MUTED, align = "right" })
    c:text(22, y + 17, A.zone_name(r.zone), { size = 0.68, colour = S.FAINT, w = A.LIST_W - 80 })
    local label = state == 2 and left > 0 and clock(left) or st[1]
    c:text(A.LIST_W - 14, y + 17, label, { size = 0.68, colour = st[2], align = "right" })
    end
    y = y + A.ROW_H
  end
  c:button(0,bottom+2,42,22,"Up",{key="upList",enabled=first>0,on=function() move(first-visible) end})
  c:text(138,bottom+5,("%d – %d of %d"):format(first+1,math.min(first+visible,total),total),{align="center",size=0.82,colour=S.MUTED})
  c:button(228,bottom+2,60,22,"Down",{key="downList",enabled=first+visible<total,on=function() move(first+visible) end})
  return bottom+24
end

-----------------------------------------------------------------------------------------------------------------------
-- The detail
-----------------------------------------------------------------------------------------------------------------------
local senses = { hearing="Sound", sound="Sound", sight="Sight", lowhp="Low HP",
  ability="Ability", magic="Magic", scent="Scent" }

-- Aggression belongs to the encounter. Detection comes from the species.
-- Reserve the full label plus padding before placing it beside the portrait.
function A.behavior_tags(c, x, y, width, flags, detects)
  local next_x = x
  local function tag(label, colour)
    local w = math.ceil(Canvas.measure(label, 1, true)) + 18
    if next_x > x and next_x + w > x + width then
      next_x, y = x, y + 23
    end
    c:rect(next_x, y, w, 20, S.fade(colour, 0.22), { round = 9 })
    c:text(next_x + w / 2, y + 2, label, { align = "center", size = 0.82, colour = colour })
    next_x = next_x + w + 6
  end
  if flags:find("a", 1, true) then
    tag("Aggressive", { 246, 144, 120, 255 })
  else
    tag("Passive", { 162, 215, 198, 255 })
  end
  local seen = {}
  for _, method in ipairs(detects or {}) do
    local label = senses[method] or title_case(method)
    if label ~= "" and not seen[label] then
      tag(label, { 168, 202, 244, 255 })
      seen[label] = true
    end
  end
  if flags:find("t", 1, true) then tag("True Detection", { 204, 166, 251, 255 }) end
  if flags:find("l", 1, true) then tag("Links", { 240, 190, 90, 255 }) end
  if flags:find("c", 1, true) then tag("Charmable", { 120, 214, 140, 255 }) end
  return y + 27
end

local function rank_word(v)
  if v == nil then return "?", S.MUTED end
  if v <= -2 then return "Weak", { 236, 120, 100, 255 } end
  if v < 0 then return "A little weak", { 240, 170, 120, 255 } end
  if v == 0 then return "Normal", S.MUTED end
  if v < 4 then return "Resists", { 140, 180, 236, 255 } end
  return "Resists strongly", { 110, 150, 240, 255 }
end

local function status_word(v)
  if v == nil then return "?", S.MUTED end
  if v <= -2 then return "Easily", { 120, 214, 140, 255 } end
  if v < 0 then return "Fairly easily", { 160, 214, 150, 255 } end
  if v == 0 then return "Normally", S.MUTED end
  if v < 4 then return "Resists", { 240, 170, 120, 255 } end
  return "Rarely", { 236, 120, 100, 255 }
end

local function spawn_text(i)
  local sp = i.spawn or {}
  local lines = {}
  if i.flags:find("k", 1, true) then
    lines[#lines + 1] = "A Land King: it appears on its zone's own timer (a window of about a day), or is popped with the items below."
  end
  local function span_text(t)
    local a, b = math.floor(t[1] / 60), math.floor(t[2] / 60)
    if b - a < 5 then return "about " .. P.span(a) end
    return P.span(a) .. " to " .. P.span(b)
  end
  if sp.timed then
    local every = sp.timer and span_text(sp.timer) or "a set time"
    lines[#lines + 1] = ("Respawn timer · %s after despawn. Appears automatically when conditions allow."):format(every)
  elseif (sp.chance or 0) > 0 then
    lines[#lines + 1] = "Appears automatically when conditions allow."
  elseif sp.timer and not i.flags:find("k", 1, true) then
    lines[#lines + 1] = ("Respawns %s after it's defeated."):format(span_text(sp.timer))
  elseif (sp.respawn or 0) > 0 then
    lines[#lines + 1] = ("Respawns about %s after it's defeated."):format(P.span(math.floor(sp.respawn / 60)))
  end
  for _, t in ipairs(sp.types or {}) do
    if t ~= "lottery" and TYPES[t] and not (t == "scripted" and (#i.pops > 0 or sp.timer or i.flags:find("k", 1, true))) then
      lines[#lines + 1] = "Spawns " .. TYPES[t] .. "."
    end
  end
  if sp.window then
    local a, b = sp.window:match("(%d+)%-(%d+)")
    if a then lines[#lines + 1] = ("Only between %s:00 and %s:00 Vana'diel time."):format(a, b) end
  end
  return lines
end

local function state_line(i)
  local state, left = live(i, i.at)
  local st = A.STATE[state] or A.STATE[0]
  local text = st[1]
  if state == 2 then
    text = left > 0 and ("Awaiting Respawn · " .. clock(left)) or "Awaiting Respawn"
  elseif state == 4 then
    text = "Awaiting Respawn"
  elseif state == 8 then
    text = "Burrowed · Wait for it to surface"
  elseif state == 9 then
    text = "Alive · Temporarily untargetable"
  elseif state == 6 then
    text = "Trigger required · Check the spawn details"
  end
  if i.since and i.since >= 0 then
    text = text .. ("   ·   last defeated %s ago"):format(P.span(i.since))
  end
  return text, st[2]
end

local sources = require("lib.pop_sources")
local trades = {"Woodworking","Smithing","Goldsmithing","Clothcraft","Leathercraft","Bonecraft","Alchemy","Cooking"}
local routes = {
  [613]="Trade one standard elemental crystal to a Telepoint, such as the one in Xarcabard.",
  [1183]="Examine the moving ??? in the Temple of Uggalepih.",
  [1184]="Examine the ??? in the Temple of Uggalepih.",
  [1190]="Examine the ??? in Quicksand Caves.",
  [1266]="Examine the ??? in the Temple of Uggalepih.",
  [1851]="Defeat Ix’aern (Monk) in the Grand Palace of Hu’Xzoi.",
  [1854]="Defeat Ix’aern (Dark Knight) in the Garden of Ru’Hmet.",
  [1870]="Defeat Ix’aern (Dragoon) in the Garden of Ru’Hmet.",
  [16575]="Examine the ??? in Ve’Lugannon Palace.",
  [3339]="Early Bird Catches the Wyrm · Balga’s Dais",
  [3341]="Horns of War · Horlais Peak",
  [3343]="The Hills Are Alive · Waughroon Shrine",
  [4530]="Trade a Rolanberry 881 C.E. in Crawlers’ Nest and defeat Drone Crawler.",
  [4365]="Buy from Gekko in Port Jeuno or Champalpieu in Upper Jeuno.",
  [15066]="Hunt in Dynamis – Jeuno for a Relic Shield.",
  [5793]="Either Quus works. For the standard Quus, hunt Sahagin in Sea Serpent Grotto.",
  [1827]="Synthesize with a Wind Crystal. Leathercraft 62, Goldsmithing 57 and Clothcraft 54."

}
local function acquire(c,x,y,w,id)
  c:button(x,y,144,26,"< Back to NM",{key="backNM",on=function() A.source=nil; A.scroll=0; A.render() end})
  y=y+38
  c:icon(x,y,28,"item",id)
  y=c:para(x+36,y+2,w-38,A.item_name(id),{size=1.2,colour=S.GOLD,bold=true})+14
  local src=sources[id] or {}
  local r=src.recipe
  if r then
    y=c:heading(x,y,w,trades[r[1]].." · Skill cap "..r[2], r[5]>0 and "High-quality result" or "Recipe")
    local function ingredient(item,n)
      c:icon(x,y,22,"item",item)
      y=math.max(y+26,c:para(x+30,y+3,w-34,A.item_name(item).." × "..n,{size=.94})+5)
    end
    ingredient(r[3],1)
    for k=1,#r[4],2 do ingredient(r[4][k],r[4][k+1]) end
    c:button(x,y+8,172,30,"View in Artisan",{style="primary",key="artisan"..r[6],
      on=function() commands.run("//journeyrecipe "..r[6]) end})
    y=y+44
  end
  if src.drops then
    y=c:heading(x,y,w,"Drops from")
    for _,v in ipairs(src.drops) do y=c:para(x,y,w,v[2].." · "..A.zone_name(v[1]),{size=.92})+4 end
  end
  local note=routes[id]
  if id>=2572 and id<=2602 then note="Visit Sanraku in Aht Urhgan Whitegate. Exchange Zeni and any required seals for this trigger." end
  if id>=18247 and id<=18252 then note="This sachet is a reward from the encounter. Check the ??? during your race’s equipment window." end
  if note or not (r or src.drops) then
    y=c:para(x,y,w,note or "No source recorded for this item. Search the Atlas by item name to check listed drops.",{size=.96})+8
  end
  return y+10
end

-- Same roll brackets as scripts/combat/basic/treasure_hunter.lua and tools/build_nms.py.
-- Apply TH to the group roll once, before the conditional item weight.
local brackets={{240,560},{150,400},{100,150},{50,70},{10,20},{5,10},{0,3}}
function A.chances(rate,weight)
  local base,boosted=rate,rate
  if rate>0 and rate<1000 then
    for _,b in ipairs(brackets) do
      if rate>=b[1] then base,boosted=math.max(1,b[1]),b[2]; break end
    end
  end
  local function pct(v)
    local n=v*(weight or 100)/100
    if n>0 and n<.5 then return "<0.1%" end
    return P.percent(math.floor(n+.5))
  end
  return pct(base),pct(boosted)
end

local function detail(c, x0, y0, w)
  if A.shelf then return Hunts.draw(c,x0,y0,w,A) end
  local i = A.model and A.model.info
  if not i then
    c:para(x0, y0 + 6, w, A.state.selected and "Looking it up..." or
      "Pick a notorious monster to see where it lives, how it spawns, what it drops and what it's weak to.",
      { colour = S.MUTED })
    return y0 + 60
  end
  if A.source then return acquire(c,x0,y0,w,A.source) end
  local pw = (i.family=="wyrm" or i.family=="hydra") and 268 or A.PORTRAIT
  A.viewSize=pw
  local tw = w - pw - 14
  -- Keep the idle animation. Only a left drag changes the viewing angle.
  local px = x0 + w - pw
  if mod and mod.model_portraits and i.model > 0 then
    -- No box behind it: the model stands on the window itself, in a soft pool of light with a shadow at its feet.
    local cx, cy = px + pw / 2, y0 + pw / 2
    for k = 5, 1, -1 do c:circle(cx, cy, pw * 0.1 * k, { 228, 192, 119, 7 }) end
    for k = 3, 1, -1 do c:rect(cx - pw * 0.12 * k, y0 + pw * 0.86 - k * 2, pw * 0.24 * k, k * 4, { 0, 0, 0, 34 }, { round = k * 2 }) end
    c:portrait(px + 2, y0 + 2, pw - 4, pw - 4, { model = i.model, spin = 0, turn=A.angle or 0 })
    if c:over(px,y0,pw,pw) and not A.drag then
      c:text(cx,y0+pw-8,"Drag to rotate",{size=.74,align="center",colour=S.MUTED})
    end
  else
    c:rect(px, y0, pw, pw, { 12, 14, 22, 230 }, { round = 8 })
    c:para(px + 12, y0 + pw / 2 - 18, pw - 24, i.model > 0 and "Update your Timeless XI client to see the monster here."
      or "No model to show.", { size = 0.8, colour = S.FAINT })
    c:rect(px, y0, pw, pw, S.EDGE, { round = 8, line = 1 })
  end
  -- Name, place, level
  local y = y0
  y = c:para(x0,y,tw,i.name,{bold=true,size=1.25,colour=S.GOLD}) + 4
  local lv = i.lv[1] == i.lv[2] and ("Level %d"):format(i.lv[1] or 0) or ("Level %d-%d"):format(i.lv[1] or 0, i.lv[2] or 0)
  y = c:para(x0, y, tw, ("%s  ·  %s"):format(A.zone_name(i.zone), lv), { size = 0.92 }) + 2
  local kind = title_case(i.species ~= "" and i.species or i.family or "")
  local more = {}
  if kind ~= "" then more[#more + 1] = kind end
  if i.jobs ~= "" then more[#more + 1] = i.jobs end
  if i.hp > 0 then more[#more + 1] = A.commas(i.hp) .. " HP" end
  y = c:para(x0, y, tw, table.concat(more, "  ·  "), { size = 0.85, colour = S.MUTED }) + 6
  y = A.behavior_tags(c, x0, y, tw, i.flags, i.detects)
  -- Up or not
  local text, colour = state_line(i)
  c:circle(x0 + 6, y + 8, 5, colour)
  y = c:para(x0 + 18, y, tw - 18, text, { size = 0.9, colour = colour })
  if mod and mod.journal_sidebar and mod.journal_sidebar() and commands.run then
    c:button(x0, y + 4, 144, 24, "Track NM", {key = "track_nm", on = function() A.remember("pin", i) end})
    local fx,fy=x0+152,y+4
    if tw<258 then fx=x0; fy=fy+28; y=y+28 end
    c:button(fx,fy,104,24,Hunts.starred(i.id) and "Unfavorite" or "Favorite",{key="star",on=function()
      Hunts.star(i); A.render()
    end})
    y = y + 30
  end
  y = math.max(y + 6, y0 + pw + 8)

  -- How it spawns
  y = c:heading(x0, y, w, "How it spawns")
  local sp = spawn_text(i)
  if #sp == 0 and #i.pops == 0 then sp = { "Nothing special known: it simply respawns." } end
  for _, line in ipairs(sp) do
    y = c:para(x0, y, w, line, { size = 0.88 }) + 2
  end
  for _, p in ipairs(i.pops) do
    local npc = (p.npc or ""):gsub("_"," ")
    if npc == "" or npc:lower():match("^qm") then npc="???" end
    -- A single ??? can summon different monsters. Only show this one's trade.
    local triggers={Behemoth=3341,["King Behemoth"]=3342,Adamantoise=3343,Aspidochelone=3344,
      Fafnir=3339,Nidhogg=3340,["Chaos Elemental"]=613}
    local items=p.items
    if #items>1 and triggers[i.name] then items={triggers[i.name]} end
    local hint="Trade at the "..npc
    if #items>1 then
      local oneOf=({[18014]=true,[12370]=true,[4514]=true,[4468]=true})[items[1]]
      hint=oneOf and ("Trade either item at the "..npc) or ("Trade together at the "..npc)
    end
    if items[1]==18247 then
      y=c:para(x0,y,w,"Check the ??? during your race’s equipment window. The sachet is a reward, not a required trade.",{size=.88})+4
      items={}
    else
      y=c:para(x0,y,w,hint.." · Select an item for sources",{size=.85,colour=S.MUTED})+4
    end
    local ix=x0
    for _,it in ipairs(items) do
      local name=A.item_name(it)
      local width=math.min(w,math.ceil(Canvas.measure(name,1,true))+64)
      if ix+width>x0+w then ix=x0; y=y+30 end
      c:button(ix,y,width,26,"      "..name.."  >",{key="source"..it,on=function() A.source=it; A.scroll=0; A.render() end})
      c:icon(ix+4,y+3,20,"item",it)
      ix=ix+width+6
    end
    y=y+30
  end
  y = y + 6

  -- Weak to
  y = c:heading(x0, y, w, "Weaknesses")
  local ew = w / 2
  for k, e in ipairs(A.ELEMENTS) do
    local col, row = (k - 1) % 2, (k - 1) // 2
    local ex, ey = x0 + col * ew, y + row * 18
    local v = i.weak.el and i.weak.el[e[1]]
    local word, wc = rank_word(v)
    c:circle(ex + 7, ey + 8, 6, e[3])
    c:text(ex + 18, ey, e[2], { size = 0.85, w = 60 })
    c:text(ex + 92, ey, word, { size = 0.8, colour = wc, w = ew - 96 })
    c:tip(ex, ey, ew - 4, 18, e[2], v and ("Its " .. e[2]:lower() .. " resistance rank: " .. v .. " (below 0: it takes more).") or "")
  end
  y = y + 78
  local sw = w / 2
  for k, s in ipairs(A.STATUSES) do
    local col, row = (k - 1) % 2, (k - 1) // 2
    local sx, sy = x0 + col * sw, y + row * 18
    local v = i.weak.st and i.weak.st[s[1]]
    local word, wc = status_word(v)
    local immune = false
    for _, im in ipairs(i.weak.im or {}) do if IMMUNE[im] == s[2] or im == s[1] then immune = true end end
    if immune then word, wc = "Immune", { 236, 120, 100, 255 } end
    c:text(sx, sy, s[2], { size = 0.82, colour = S.MUTED, w = 90 })
    c:text(sx + 92, sy, word, { size = 0.82, colour = wc, w = sw - 96 })
  end
  y = y + 5 * 18 + 4
  local extra = {}
  for _, im in ipairs(i.weak.im or {}) do
    local n = IMMUNE[im] or title_case(im:gsub("_", " "))
    local listed = false
    for _, s in ipairs(A.STATUSES) do if s[2] == n then listed = true end end
    if not listed then extra[#extra + 1] = n end
  end
  if #extra > 0 then
    y = c:para(x0, y, w, "Also immune to: " .. table.concat(extra, ", ") .. ".", { size = 0.82, colour = { 236, 150, 130, 255 } }) + 2
  end
  local phys = {}
  for _, k in ipairs({ "slashing", "piercing", "blunt", "h2h" }) do
    local v = i.weak.ph and i.weak.ph[k]
    if v and v ~= 0 then
      phys[#phys + 1] = ("%s %s%d%%"):format(k == "h2h" and "Hand-to-hand" or title_case(k), v > 0 and "+" or "", v)
    end
  end
  if i.weak.mg and i.weak.mg.all and i.weak.mg.all ~= 0 then
    phys[#phys + 1] = ("Magic %s%d%%"):format(i.weak.mg.all > 0 and "+" or "", i.weak.mg.all)
  end
  if #phys > 0 then
    y = c:para(x0, y, w, "Damage taken: " .. table.concat(phys, ",  ") .. ".", { size = 0.82, colour = S.MUTED }) + 2
  end
  y = y + 8

  -- Drops
  y = c:heading(x0, y, w, "Drops", #i.steal > 0 and ("steal: " .. A.item_name(i.steal[1])) or nil)
  if #i.drops == 0 then
    y = c:para(x0, y, w, "Nothing listed.", { size = 0.85, colour = S.MUTED })
  end
  if #i.drops>0 then
    c:text(x0,y,"Item",{size=.82,colour=S.MUTED})
    c:text(x0+w-114,y,"Base",{size=.82,colour=S.MUTED,align="right"})
    c:text(x0+w-8,y,"TH2",{size=.82,colour=S.GOLD,align="right"})
    c:tip(x0+w-104,y,100,19,"Treasure Hunter II","Comparison only. A guaranteed group keeps its original odds.")
    y=y+19
  end
  local function drop_row(item,base,boosted,indent)
    local dx=x0+(indent or 0)
    c:icon(dx,y,20,"item",item)
    local name=A.item_name(item)
    local bottom=c:para(dx+26,y+2,w-212-(indent or 0),name,{size=.9})+3
    c:text(x0+w-114,y+2,base,{size=.88,align="right"})
    c:text(x0+w-8,y+2,boosted,{size=.88,colour=S.GOLD,align="right"})
    local h=math.max(23,bottom-y)
    c:tip(dx,y,w-(indent or 0),h,name,"Base "..base.." · TH2 "..boosted,item)
    y=y+h
  end
  for _,d in ipairs(i.drops) do
    local base,boosted=A.chances(d.rate)
    if d.item then
      drop_row(d.item,base,boosted)
    elseif d.one then
      local label="One of these ("..base.."):"
      if base~=boosted then label="One of these · Base "..base.." · TH2 "..boosted end
      c:text(x0,y+2,label,{size=.82,colour=S.MUTED})
      y=y+20
      for _,o in ipairs(d.one) do
        local b,t=A.chances(d.rate,o.w)
        drop_row(o.item,b,t,8)
      end
    end
  end
  return y + 6
end

function A.draw(c)
  bar(c)
  local y0 = 34
  local ly = list(c, y0)
  c:line(A.LIST_W + 7, y0, A.LIST_W + 7, math.max(ly, y0 + visible * A.ROW_H), { 255, 255, 255, 24 }, 1)
  local x=A.LIST_W+16
  if not (mod and mod.canvas_clip and (not mod.journal_sidebar or mod.journal_sidebar())) then
    c:grow(math.max(ly,detail(c,x,y0,A.W-x),y0+visible*A.ROW_H))
    return
  end
  local limit=math.max(ly,y0+visible*A.ROW_H)
  local h=limit-y0
  local offset=A.scroll or 0
  local start=#c.regions
  c.draw[#c.draw+1]={type="clip",x=x,y=y0,w=A.W-x,h=h}
  local bottom=detail(c,x,y0-offset,A.W-x-10)
  for k=start+1,#c.regions do
    local r=c.regions[k]
    local stop=math.min(limit,r.y+r.h)
    r.y=math.max(y0,r.y)
    r.h=math.max(0,stop-r.y)
  end
  A.maxScroll=math.max(0,bottom+offset-limit)
  A.scroll=math.min(offset,A.maxScroll)
  if A.maxScroll>0 then
    local thumb=math.max(24,h*h/(h+A.maxScroll))
    c:rect(A.W-6,y0,5,h,S.TRACK)
    c:rect(A.W-6,y0+(h-thumb)*A.scroll/A.maxScroll,5,thumb,S.GOLD)
    A.thumb={h=h,thumb=thumb}
  else A.thumb=nil end
  c.h=limit
end

-----------------------------------------------------------------------------------------------------------------------
-- Asking
-----------------------------------------------------------------------------------------------------------------------
function A.list_query(page)
  local st = A.state
  local band = A.BANDS[st.band] or A.BANDS[1]
  local zone = 0
  if st.here then
    local ok, z = pcall(game.zone)
    zone = ok and tonumber(z) or 0
  end
  local q = (st.query or ""):lower():gsub("[^%w%s']", " "):gsub("%s+", " ")
  local text = ("na list2 %d %d %d %d %d %s"):format(page or st.page, st.up and 1 or 0, zone, band[2], band[3], q)
  return (text:gsub("%s+$", ""))
end

function A.refresh()
  reset()
  A.model.list = {page=1,pages=1,total=0,rows={},at=0}
  if A.ask then A.ask(A.list_query()) end
  A.render()
end

function A.remember(kind, info)
  if mod and mod.journal_sidebar and mod.journal_sidebar() and commands.run then
    commands.run("//journalnm " .. kind .. " " .. info.id .. " " .. info.name)
  end
end

function A.pick(id)
  A.shelf=nil; A.scroll=0
  target=nil
  if A.state.selected~=id then A.angle=0; A.scroll=0 end
  A.drag=nil
  A.source = nil
  A.inspect = id
  A.state.selected = id
  if A.model then A.model.info = nil end
  if A.ask then A.ask("na info " .. id) end
  A.render()
end

function A.setup(model)
  A.model = model
  ui.window(A.WIN, {
    title = "NM Atlas",
    width = A.W + 20,
    help = "Every notorious monster of the open world: search by name, by family or by what it drops; see whether it's up, how it spawns, what it's weak to and what it drops.",
    elements = {
      { type = "input", id = "q", label = "Search", text = "", filter = true,
        tip = "Find by name, drop or family. Left/right turn. X / F6 Favorite    Y / F7 Track" },
      { type = "canvas", id = "atlas", w = A.W, h = 560, draw = {} },
    },
  })
  Canvas.add(A.WIN, "atlas", A.W, A.draw)
  ui.on(A.WIN, function(win, e)
    if e.kind == "close" then A.forget() return end
    if e.id == "q" and (e.kind == "edit" or e.kind == "change") then
      A.state.query = e.text or ""
      A.state.page = 1
      A.state.typed_at = now()
      if e.kind == "change" then A.state.typed_at = nil; A.refresh() end
      return
    end
    if e.id=="atlas" and e.kind=="drag_start" then
      A.drag=nil
      local pw=A.viewSize or A.PORTRAIT
      if A.thumb and e.x>=A.W-10 and e.y>=34 then
        A.drag={detail=true}
      elseif not A.shelf and not A.source and A.model.info and A.model.info.model>0 and e.x>=A.W-pw
        and e.x<=A.W and e.y>=34 and e.y<=34+pw-(A.scroll or 0) then
        A.drag={x=e.x, angle=A.angle or 0,width=pw}
      elseif e.x>=A.LIST_W-8 and e.x<=A.LIST_W+4 and e.y>=34 and e.y<=34+visible*A.ROW_H then
        A.drag={list=true}
      end
      return
    end
    if e.id=="atlas" and A.drag and (e.kind=="drag" or e.kind=="drag_end") then
      if A.drag.detail then
        if A.thumb then
          A.scroll=math.max(0,math.min(A.maxScroll,(e.y-34-A.thumb.thumb/2)*A.maxScroll/(A.thumb.h-A.thumb.thumb)))
          A.render()
        end
      elseif A.drag.list then
        local total=A.model.list.total
        if total>visible then
          local h=visible*A.ROW_H
          local thumb=math.max(22,h*visible/total)
          move(math.floor((e.y-34-thumb/2)/(h-thumb)*(total-visible)+0.5))
        end
      else
        A.angle=(A.drag.angle-(e.x-A.drag.x)*360/A.drag.width)%360
        A.render()
      end
      if e.kind=="drag_end" then A.drag=nil end
      return
    end
    if e.kind=="press" and not A.shelf and not A.source and A.model.info then
      local i=A.model.info
      if e.id=="track_nm" then A.remember("pin",i); return end
      if e.id=="favorite_nm" then Hunts.star(i); A.render(); return end
      if e.id=="turn_left" or e.id=="turn_right" then
        A.angle=((A.angle or 0)+(e.id=="turn_left" and 22.5 or -22.5))%360
        A.render(); return
      end
    end
    if e.kind=="press" and jump[e.id] then A.navigate(e.id); return end
    if e.kind == "wheel" then
      if e.id=="detail" then
        A.scroll=math.max(0,math.min(A.maxScroll or 0,(A.scroll or 0)-e.notches*45))
        A.render()
      else A.wheel(e.notches) end
      return
    end
    Canvas.event(win, e)
  end)
end

-- Closed: let go of the answers (the list, the detail); the search and the pick stay, and are asked again on opening.
-- The model turning in the portrait goes too (the client drops a preview no window has asked for).
function A.forget()
  A.shelf=nil; A.scroll=0
  A.drag=nil
  reset()
  A.source = nil
  local m = A.model
  if not m then return end
  m.list = { page = 1, pages = 1, total = 0, rows = {}, at = 0 }
  m.pending_list, m.info, m.pending_info = nil, nil, nil
  A.state.typed_at = nil
  if A.on_forget then A.on_forget() end
end

function A.render()
  if ui.is_open(A.WIN) then Canvas.render(A.WIN, "atlas") end
end

function A.toggle()
  if ui.is_open(A.WIN) then
    ui.close(A.WIN)
    A.forget()
  else
    ui.open(A.WIN)
    A.refresh()
    if A.state.selected and A.ask then A.ask("na info " .. A.state.selected) end
  end
end

return A
