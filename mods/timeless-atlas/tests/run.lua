-- Timeless NM Atlas's tests: lua tests/run.lua (from the mod folder). tests/sample_feed.txt is real output of the
-- server's nm_atlas module (modules/nm_atlas) for a search, a page and two monsters.
local H = dofile("tests/harness.lua")
local n = 0
local function ok(cond, what)
  n = n + 1
  if not cond then error("FAIL " .. what, 2) end
end

H.mod_id = "timeless-atlas"
local ZONES = { [107] = "South Gustaberg", [127] = "Behemoth's Dominion" }
res.zone = function(id) return ZONES[id] end
local ITEMS = { [926] = { name = "Lizard Tail" }, [15351] = { name = "Bounding Boots" }, [852] = { name = "Lizard Skin" },
  [3341] = { name = "Beastly Shank" }, [3342] = { name = "Savory Shank" } }
res.item = function(id) return ITEMS[id] end
H.player.zone = 107
mod = { model_portraits = true }
dofile("init.lua")
local A = require("lib.atlas")
local P = require("lib.protocol")

local feed = {}
for line in io.lines("tests/sample_feed.txt") do feed[#feed + 1] = line end
local function play(from, to) for i = from, to do ok(H.line(feed[i]) == false, "hidden: " .. feed[i]:sub(1, 10)) end H.run(0.11) end
local function find(prefix) for i, l in ipairs(feed) do if l:sub(1, #prefix) == prefix then return i end end end
local function texts()
  local out = {}
  for _, d in ipairs(H.windows.atlas.el.atlas.draw or {}) do if d.type == "text" then out[#out + 1] = d.text end end
  return table.concat(out, " | ")
end

-- Opened from the menu: asks for the first page
local card = H.provided["timeless-atlas"].timeless_menu()
ok(card.title == "NM Atlas" and card.open == "//nmatlas", "a card on the Timeless menu")
H.command("/nmatlas")
ok(ui.is_open("atlas"), "opens")
H.run(0.2)
local sent = H.take_sent()
ok(sent[1] == "na list2 1 0 0 0 0", "asks for page 1: " .. tostring(sent[1]))

-- Typing a search: asked once, a moment after the last key
H.event("atlas", { kind = "edit", id = "q", text = "liz" })
H.run(0.1)
H.event("atlas", { kind = "edit", id = "q", text = "lizzy" })
H.run(0.2)
ok(#H.take_sent() == 0, "not while typing")
H.run(0.4)
sent = H.take_sent()
ok(#sent == 1 and sent[1] == "na list2 1 0 0 0 0 lizzy", "then the search: " .. tostring(sent[1]))

-- The answer
local e1 = find("NA1|E")
play(1, e1)
ok(#A.model.list.rows >= 1 and A.model.list.rows[1].name == "Leaping Lizzy", "the list")
H.check_draws("atlas")
local t = texts()
ok(t:find("Leaping Lizzy", 1, true) and t:find("South Gustaberg", 1, true) and t:find("Lv10-11", 1, true), "a row: name, zone, level")
ok(t:find("Waiting", 1, true), "legacy state waits for spawn")

-- Pick her
H.click("atlas", "atlas", "row17215868")
H.run(0.2)
ok(H.take_sent()[1] == "na info 17215868", "asks for her detail")
local d1 = find("NA1|D|17215868")
local z1 = d1
while feed[z1] ~= "NA1|Z" do z1 = z1 + 1 end
play(d1, z1)
local i = A.model.info
ok(i and i.name == "Leaping Lizzy" and i.model == 328 and i.spawn.chance == 8, "her detail read")
H.check_draws("atlas")
t = texts()
ok(not t:find("Lottery", 1, true) and not t:find("Rock Lizard", 1, true), "legacy instructions removed: " .. t:sub(1, 600))
ok(t:find("Ice", 1, true) and t:find("Weak", 1, true), "weak to ice")
ok(t:find("Lizard Tail", 1, true) and t:find("24%", 1, true) and t:find("Bounding Boots", 1, true) and t:find("10%", 1, true), "drops with chances")
ok(t:find("Awaiting Respawn", 1, true), "status line")
ok(t:find("steal: ", 1, true), "steal")
local portrait
for _, d in ipairs(H.windows.atlas.el.atlas.draw) do if d.type == "portrait" then portrait = d end end
ok(portrait and portrait.model == 328 and portrait.spin==0 and portrait.w == A.PORTRAIT - 4, "idle model without automatic rotation")
local icons = 0
for _, d in ipairs(H.windows.atlas.el.atlas.draw) do if d.type == "icon" then icons = icons + 1 end end
ok(icons >= 3, "item icons for the drops")
local cards=0
for _,cmd in ipairs(H.windows.atlas.el.atlas.draw) do
  if cmd.type=="tip" and cmd.item then cards=cards+1 end
end
ok(cards>=3,"native tooltip covers each drop")
ok(not texts():find("elements and enfeebles",1,true),"single Weaknesses heading")

-- King Behemoth: a timer, a pop, one-of groups, immunities
local d2 = find("NA1|D|17297441")
local z2 = d2
while feed[z2] ~= "NA1|Z" do z2 = z2 + 1 end
play(d2, z2)
H.run(0.1)
t = texts()
ok(t:find("King Behemoth", 1, true) and t:find("80,000 HP", 1, true), "header with HP")
ok(t:find("Awaiting Respawn · 20:00:00", 1, true), "the countdown")
ok(t:find("Land King", 1, true), "a Land King")
ok(t:find("Savory Shank", 1, true) and t:find("Trade at the ???", 1, true), "what to trade at its ???")
ok(t:find("One of these (100%):", 1, true), "a one-of group")
ok(t:find("Immune", 1, true), "immunities")
H.check_draws("atlas")
-- the countdown runs
H.run(125)
A.render()
ok(texts():find("Refreshing", 1, true), "a missed scan expires")

-- Filters
H.take_sent()
H.click("atlas", "atlas", "up")
H.run(0.2)
ok(H.take_sent()[1] == "na list2 1 1 0 0 0 lizzy", "up only")
H.click("atlas", "atlas", "here")
H.run(0.2)
ok(H.take_sent()[1] == "na list2 1 1 107 0 0 lizzy", "this zone")
H.click("atlas", "atlas", "band5")
H.run(0.2)
ok(H.take_sent()[1] == "na list2 1 1 107 71 0 lizzy", "level 71+")

-- Paging
play(find("NA1|H|1|"), find("NA1|E"))
local second = nil
for k = find("NA1|E") + 1, #feed do if feed[k]:match("^NA1|H|") then second = k break end end
local se = second
while feed[se] ~= "NA1|E" do se = se + 1 end
play(second, se)
ok(A.model.list.pages > 1, "many pages")
H.take_sent()
A.wheel(-3)
H.run(0.2)
ok(H.take_sent()[1]:match("^na list2 2 "), "wheel crosses a server block")

-- Refreshes while open, quiet when closed
H.take_sent()
H.run(8)
local s = H.take_sent()
ok(#s >= 2 and table.concat(s,";"):find("na list") and (table.concat(s,";"):find("na watch ") or table.concat(s,";"):find("na info ")), "page and compact refresh: " .. table.concat(s, "; "))
H.command("/nmatlas")
ok(not ui.is_open("atlas"), "closes")
ok(#A.model.list.rows == 0 and A.model.info == nil, "closed: the answers let go")
ok(A.state.query == "lizzy" and A.state.selected, "but the search and the pick kept")
H.line("NA1|H|1|1|1")
ok(#A.model.list.rows == 0 and H.line("NA1|R|17215868|107|10|11|3|0|Leaping Lizzy") == false and #A.model.list.rows == 0,
  "a late answer after closing: hidden, not kept")
H.run(70)
ok(#H.take_sent() == 0, "quiet while closed")

-- Without the new client: a note instead of the model
mod.model_portraits = nil
H.command("/nmatlas")
H.run(0.2)
local again = H.take_sent()
local asked = table.concat(again, "; ")
ok(asked:find("na list2 ", 1, true) and asked:find("na info 17215868", 1, true), "opened again: the list and her detail asked afresh: " .. asked)
play(d1, z1)
A.render()
ok(texts():find("Update your Timeless", 1, true), "an older client: a note in place of the model")

-- A former lottery NM the server now spawns on a timer (modules/timed_nms), and a scripted window (Roc)
mod.model_portraits = true
local function detail(lines)
  for _, l in ipairs(lines) do ok(H.line(l) == false, "hidden: " .. l:sub(1, 10)) end
  A.render()
  return texts()
end
H.line("NA1|H|1|1|1")
H.line("NA1|R|17187111|100|9|10|4|0|Jaggedy-Eared Jack")
H.line("NA1|E")
A.state.selected = 17187111
t = detail({ "NA1|D|17187111|100|9|10|26|200||||Jaggedy-Eared Jack", "NA1|K|beast|rabbit|forest hare|",
  "NA1|S|timed|180||0|0|Forest Hare|2400-2400", "NA1|X|4|0|-1", "NA1|G|100|926", "NA1|Z" })
ok(A.model.info.spawn.timed and A.model.info.spawn.timer[1] == 2400, "timed and its timer read")
ok(t:find("Respawn timer · about 40m after despawn", 1, true) and not t:find("place of Forest Hare", 1, true),
  "how a timed NM spawns: " .. t)
ok(not t:find("Lottery", 1, true), "no lottery text for it")
ok(t:find("Awaiting Respawn", 1, true), "due")
H.line("NA1|U|17187111|8|0|0|18|-1")
A.render()
ok(texts():find("Burrowed", 1, true), "burrowing is not a respawn")
H.line("NA1|U|17187111|9|0|0|18|-1")
A.render()
ok(texts():find("Temporarily untargetable", 1, true), "non-burrow target lock")
H.line("NA1|U|17187111|4|0|0|18|-1")
A.render()
ok(t:find("Waiting", 1, true) and A.model.list.rows[1].state == 4, "the row says due")
H.check_draws("atlas")
t = detail({ "NA1|D|17268851|120|80|82|300|9000|a||wind||Roc", "NA1|K|bird|roc|roc|sight",
  "NA1|S|scripted|0||0|0||75600-86400", "NA1|X|2|600|-1", "NA1|Z" })
ok(t:find("Respawns 21h 00m to 24h 00m after it", 1, true), "Roc: his window: " .. t)
ok(not t:find("by its own rules", 1, true), "not 'by its own rules' when the timer is known")
-- an older server: no timer field
t = detail({ "NA1|D|17215868|107|10|11|328|230|lc|fire||Leaping Lizzy", "NA1|S||300||8|3600|Rock Lizard", "NA1|X|3|0|-1", "NA1|Z" })
ok(not t:find("Lottery", 1, true) and not t:find("Rock Lizard", 1, true), "an older server's line still reads")

t = detail({ "NA1|D|17215868|107|10|11|328|230|lc|fire||Leaping Lizzy", "NA1|X|5|0|-1|0|16", "NA1|Z" })
ok(t:find("Claimed",1,true), "claimed detail")
t = detail({ "NA1|D|17215868|107|10|11|328|230|lc|fire||Leaping Lizzy", "NA1|X|2|2|-1|65|16", "NA1|Z" })
ok(t:find("00:01:05",1,true), "second precision")
H.run(1.1)
A.render()
ok(texts():find("00:01:04",1,true), "seconds tick")
H.line("NA1|U|17215868|5|0|0|15|0")
A.render()
ok(texts():find("Claimed",1,true), "watch response applied")
H.line("NA1|U|17215888|1|0|0|15|0")
ok(A.model.info.state == 5, "another selection cannot overwrite detail")
-- Native Journal bridge: a deliberate visit, no history churn from polling, then an explicit pin.
mod.journal_sidebar = function() return true end
H.command("//nmatlas 17215868")
local before = #H.ran
for _, line in ipairs({ "NA1|D|17215868|107|10|11|328|230|lc|fire||Leaping Lizzy", "NA1|X|1|0|-1|0|16", "NA1|Z" }) do H.line(line) end
ok(#H.ran == before, "defer Journal access until game state is available")
H.run(0.11)
ok(H.ran[before+1] == "//journalnm seen 17215868 Leaping Lizzy", "record a visit")
H.line("NA1|U|17215868|5|0|0|15|0")
A.render()
ok(#H.ran == before + 1, "updates cannot reorder history")
H.click("atlas", "atlas", "track_nm")
ok(H.ran[before+2] == "//journalnm pin 17215868 Leaping Lizzy", "pin selected NM")
H.check_draws("atlas")
local fav=require("lib.hunts")
H.event("atlas",{kind="press",id="favorite_nm"})
ok(fav.starred(17215868),"controller favorite")
H.event("atlas",{kind="press",id="favorite_nm"})
ok(not fav.starred(17215868),"controller remove favorite")
H.event("atlas",{kind="press",id="track_nm"})
ok(H.ran[#H.ran]=="//journalnm pin 17215868 Leaping Lizzy","controller track")
local start_angle=A.angle or 0
H.event("atlas",{kind="press",id="turn_left"})
ok(A.angle==(start_angle+22.5)%360,"portrait step")
H.event("atlas",{kind="press",id="turn_right"})
ok(A.angle==start_angle,"portrait returns")
-- Every layout keeps the whole chip, even with multiple forms of detection.
local function badges(flags, det)
  local c, row, edge, tags = {}, nil, 0, {}
  function c:rect(x,y,w,h)
    assert(x>=0 and x+w<=304 and (not row or y>=row+23 or (row==y and x>=edge+6)))
    row,edge=y,x+w
  end
  function c:text(_,_,label) tags[#tags+1]=label end
  A.behavior_tags(c,0,0,304,flags,det)
  return table.concat(tags,"|")
end
ok(badges("lc",{"hearing"})=="Passive|Sound|Links|Charmable","Lizzy tags")
ok(badges("atlc",{"sight","hearing","lowhp"})=="Aggressive|Sight|Sound|Low HP|True Sight|Links|Charmable","full tag layout")
ok(badges("t",{"hearing","hearing"})=="Passive|Sound|True Sight","true sight and repeated senses")
ok(badges("a",{"sight"})=="Aggressive|Sight","ordinary sight stays distinct")
if arg and arg[1] then
  local rows = dofile(arg[1])
  assert(#rows>0,"empty Atlas test data")
  for _,e in ipairs(rows) do
    local flags=(e.agg and "a" or "")..(e.link and "l" or "")..(e.td and "t" or "")..(e.charm and "c" or "")
    local tags=badges(flags,e.det)
    local chips="|"..tags.."|"
    ok((chips:find("|True Sight|",1,true)~=nil)==(not not e.td)
      and not chips:find("|True Detection|",1,true),e.name.." true sight")
    local _, count=tags:gsub("|","")
    ok(tags:find(e.agg and "^Aggressive" or "^Passive") and count==#e.det+#flags-(e.agg and 1 or 0),e.name)
  end
  print("Atlas entries checked: "..#rows)
end
-- A held arrow crosses result blocks, preserving the requested absolute row.
local function blockTest(page)
  H.line("NA1|H|"..page.."|2|22")
  for id=(page-1)*20+1,math.min(page*20,22) do
    H.line("NA1|R|"..id.."|107|10|11|1|0|Test "..id)
  end
  H.line("NA1|E")
  H.run(.2)
end
A.refresh()
blockTest(1)
local function arrow(id) H.event("atlas",{kind="press",id=id}) end
arrow("list_first")
ok(A.state.selected==1,"Home selects first")
for k=1,20 do arrow("row_next") end
blockTest(2)
ok(A.state.selected==21,"Down enters next block")
arrow("row_prev")
ok(A.state.selected==20,"Up returns across block")
arrow("list_last")
arrow("row_next")
ok(A.state.selected==22,"End stops on last result")
A.pick(16822459)
for _,line in ipairs({"NA1|D|16822459|11|50|50|718|7600|al|fire||Goblin Wolfman",
  "NA1|P|Scrawled_Writing|4541","NA1|X|6|0|-1|0|16","NA1|Z"}) do H.line(line) end
H.run(.2)
H.click("atlas","atlas","source4541")
H.click("atlas","atlas","artisan73555")
ok(H.ran[#H.ran]=="//journeyrecipe 73555","exact Artisan recipe, no craft request")
H.click("atlas","atlas","backNM")
ok(not A.source and A.state.selected==16822459,"return to the inspected NM")
local function drag(kind,x)
  H.event("atlas",{kind=kind,id="atlas",x=x,y=80})
end
drag("drag_start",710)
drag("drag",754)
ok(A.angle==270,"quarter turn")
drag("drag_end",798)
ok(A.angle==180 and not A.drag,"release keeps the angle")
drag("drag_start",750)
drag("drag_end",838)
ok(A.angle==0,"full turn")
drag("drag_start",750)
drag("drag_end",706)
ok(A.angle==90,"dragging left reverses the turn")
drag("drag_start",706)
drag("drag_end",750)
ok(A.angle==0,"opposite drags restore the original view")
drag("drag_start",500)
drag("drag_end",670)
ok(A.angle==0,"outside drag ignored")
for _,v in ipairs({{0,"0%","0%"},{1,"0.1%","0.3%"},{5,"0.5%","1%"},{10,"1%","2%"},
  {50,"5%","7%"},{100,"10%","15%"},{150,"15%","40%"},{240,"24%","56%"},{1000,"100%","100%"}}) do
  local b,t=A.chances(v[1])
  ok(b==v[2] and t==v[3],"TH2 bracket "..v[1])
end
local b,t=A.chances(1000,25)
ok(b=="25%" and t==b,"guaranteed group keeps weights")
b,t=A.chances(150,50)
ok(b=="7.5%" and t=="20%","TH is applied before group weight")
if arg and arg[2] then
  utils={defaultIfNil=function(v,d) if v==nil then return d end return v end,clamp=function(v,a,b) return math.max(a,math.min(v,b)) end}
  dofile(arg[2])
  for rate=0,1000 do
    local b,t=A.chances(rate)
    local function rateAt(th) return P.percent(xi.combat.treasureHunter.getDropRate(th,rate*10)/10) end
    ok(b==rateAt(0) and t==rateAt(2),"live table match "..rate)
  end
end
-- The protocol
ok(P.percent(240) == "24%" and P.percent(5) == "0.5%" and P.percent(1000) == "100%", "percents")
ok(P.span(1200) == "20h 00m" and P.span(45) == "45m" and P.span(3000) == "2d 2h", "spans")
ok(P.feed(P.new_model(), "WM1|E", 0) == false, "someone else's line")

local hunts=require("lib.hunts")
local prey={id=17215868,zone=107,name="Leaping Lizzy"}
hunts.star(prey)
ok(hunts.starred(prey.id),"favorite stored")
ok(hunts.record("NA1|J|17215868|1798100000|107|Leaping Lizzy"),"kill")
ok(not hunts.record("NA1|J|17215868|1798100000|107|Leaping Lizzy"),"duplicate kill")
ok(hunts.record("NA1|L|17215868|1798100000|15351"),"pool item linked")
ok(not hunts.record("NA1|L|17215868|1798099999|15351"),"ignore unrelated drops")
ok(storage.character.hunts.recent[1].items[1]==15351,"remembered drop")
local original=storage.character
storage.character={}
ok(not hunts.starred(prey.id) and #storage.character.hunts.recent==0,"no leakage to other character")
storage.character=original
mod.canvas_clip=true
ui.open(A.WIN)
A.render()
H.click(A.WIN,"atlas","Favorites")
ok(A.shelf=="Favorites","favorites open")
H.click(A.WIN,"atlas","Hunts")
ok(A.shelf=="Hunts","history open")
H.click(A.WIN,"atlas","hunt172158681798100000")
ok(not A.shelf and A.state.selected==17215868,"return to live monster")

io.write(("%d checks passed\n"):format(n))
