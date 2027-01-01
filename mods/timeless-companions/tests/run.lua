-- Loads the mod in the stand-in API, feeds it the server's lines, and works both windows.
-- Run from the mod folder: lua tests/run.lua [dump-folder]

local H = dofile("tests/harness.lua")
mod = { id = "timeless-companions", job_icons = true } -- the Timeless fork's client
local OUT = arg and arg[1]
local passed = 0
local function check(cond, what)
  assert(cond, what)
  passed = passed + 1
end

require("init")
local link = require("lib.link")
local view = require("lib.view")
local manager = require("lib.manager")

-- Lines as the server prints them (companions_core.lua sheetLines, companions_manage.lua lines).
local CV = {
  "CV1|B|0|count=3",
  "CV1|M|0|th=1,nuke=0,wardps=0,plddps=0,drktank=0",
  "CV1|H|1801|name=Brokk,mjob=7,mlv=75,sjob=3,slv=37,race=8,tank=1,kept=1,bond=Trusted",
  "CV1|G|1801|main=16594,sub=12345,ranged=0,ammo=0,head=12512,neck=13056,ear1=0,ear2=0",
  "CV1|G|1801|body=12554,hands=0,ring1=13495,ring2=0,back=0,waist=0,legs=12938,feet=0",
  "CV1|S|1801|hp=1180,mhp=1420,mp=210,mmp=380,tp=1250,att=301,def=389,acc=288,eva=241,ratt=0,racc=0",
  "CV1|A|1801|str=72+9,dex=66+4,vit=74-2,agi=58+0,int=50+0,mnd=60+3,chr=62+0",
  "CV1|H|1802|name=Shantotto Junior,mjob=6,mlv=75,sjob=13,slv=37,race=5,tank=0,kept=0,bond=",
  "CV1|G|1802|main=16594,sub=0,ranged=0,ammo=0,head=0,neck=0,ear1=0,ear2=0",
  "CV1|G|1802|body=0,hands=0,ring1=0,ring2=0,back=0,waist=0,legs=0,feet=0",
  "CV1|S|1802|hp=840,mhp=840,mp=0,mmp=0,tp=300,att=320,def=260,acc=310,eva=300,ratt=120,racc=150",
  "CV1|A|1802|str=60+2,dex=70+12,vit=55+0,agi=72+8,int=50+0,mnd=48+0,chr=50+0",
  "CV1|H|1803|name=Mira,mjob=3,mlv=75,sjob=5,slv=37,race=7,tank=0,kept=1,bond=Sworn",
  "CV1|G|1803|main=0,sub=0,ranged=0,ammo=0,head=0,neck=0,ear1=0,ear2=0",
  "CV1|G|1803|body=0,hands=0,ring1=0,ring2=0,back=0,waist=0,legs=0,feet=0",
  "CV1|S|1803|hp=700,mhp=760,mp=900,mmp=1100,tp=0,att=150,def=230,acc=180,eva=200,ratt=0,racc=0",
  "CV1|A|1803|str=50+0,dex=52+0,vit=55+0,agi=50+0,int=60+0,mnd=80+15,chr=70+0",
  "CV1|Z|0|count=3",
}

local CMD = { "war", "mnk", "whm", "blm", "rdm", "thf", "pld", "drk", "bst", "brd", "rng", "sam", "nin", "drg", "smn",
  "blu", "cor", "pup", "dnc", "sch", "geo", "run" }
local ROLE = { [7] = "TANK", [13] = "TANK", [3] = "HEALER", [5] = "HEALER", [20] = "HEALER", [10] = "SUPPORT",
  [15] = "SUPPORT", [17] = "SUPPORT" }

local function cm_lines()
  local l = {
    "CM1|B|0|count=3",
    "CM1|L|0|party=4,partymax=6,keptmax=8,presetmax=5,presetjobs=5,cd=900,downed=300",
    "CM1|C|0|can=1,battle=0,raise=1,reason=",
    "CM1|M|0|th=1,nuke=0,chat=1,wardps=0,plddps=0,drktank=1,engage=attack",
  }
  for j = 1, 22 do
    local wait = (j == 4) and 300 or ((j == 8) and 65 or 0)
    local party = (j == 7 or j == 6 or j == 3) and 1 or 0
    l[#l + 1] = ("CM1|J|%d|cmd=%s,role=%s,wait=%d,sub=%d,party=%d,egp=%d"):format(j, CMD[j], ROLE[j] or "DPS", wait,
      j == 6 and 13 or 0, party, j == 4 and 5 or 0)
  end
  l[#l + 1] = "CM1|X|3|interrupt=on,dispel=off,weakness=on,sleep=on,aoe=never,range=far,mp=20,talk=on"
  l[#l + 1] = "CM1|P|1801|name=Brokk,job=7,lv=75,sjob=3,slv=37,hpp=83,mpp=55,kept=1,bond=Trusted,pe=Stalwart"
  l[#l + 1] = "CM1|P|1802|name=Shantotto Junior,job=6,lv=75,sjob=13,slv=37,hpp=100,mpp=0,kept=0,bond=,pe=Cheeky"
  l[#l + 1] = "CM1|P|1803|name=Mira,job=3,lv=75,sjob=5,slv=37,hpp=92,mpp=81,kept=2,bond=Sworn,pe=Gentle"
  l[#l + 1] = "CM1|K|1|name=Brokk,job=7,race=8,points=320,rank=Trusted,at=300,next=Veteran,nextat=700,where=party,wait=0,pe=Stalwart,kl=212,lg=0"
  l[#l + 1] = "CM1|G|1|rev=0,ws=0,mp=4294967295,cure=4294967295,first=4294967295,recall=0,undo=0,win=,act=0"
  l[#l + 1] = "CM1|K|2|name=Mira,job=3,race=7,points=2400,rank=Sworn,at=2000,next=,nextat=0,where=party,wait=0,pe=Gentle,kl=980,lg=0"
  l[#l + 1] = "CM1|G|2|rev=123,ws=10,mp=-1,cure=65,first=-1,recall=1,undo=1,win=Leaping Lizzy,act=2"
  l[#l + 1] = "CM1|K|3|name=Vex,job=4,race=3,points=40,rank=Acquainted,at=0,next=Friendly,nextat=100,where=wait,wait=300,pe=Fiery,kl=31,lg=0"
  l[#l + 1] = "CM1|K|4|name=Talo,job=11,race=1,points=150,rank=Friendly,at=100,next=Trusted,nextat=300,where=errand,wait=1800,pe=Quiet,kl=77,lg=0"
  l[#l + 1] = "CM1|K|5|name=Iroha,job=12,race=2,points=5000,rank=Legend,at=0,next=,nextat=0,where=back,wait=0,pe=Noble,kl=9,lg=1"
  l[#l + 1] = "CM1|R|1|name=Main,jobs=7.3.10.4.12"
  l[#l + 1] = "CM1|R|2|name=Farm,jobs=6.3.11"
  l[#l + 1] = "CM1|D|1|name=Gorm,job=1,left=120"
  l[#l + 1] = "CM1|Z|0|count=3"
  return l
end

-- Nothing is asked at login
H.run(1)
check(#H.take_sent() == 0, "nothing sent at login")

-- /cv opens the view and asks for the feed
H.commands.cv()
check(ui.is_open(view.WIN), "/cv opens Companion View")
check(#H.windows[view.WIN].el.body.nav > 0, "Companion View exposes controller actions")
H.run(0.2)
local sent = H.take_sent()
check(sent[1] == "data", "asks for the CV feed: " .. tostring(sent[1]))

for _, l in ipairs(CV) do check(H.line(l) == false, "feed line hidden: " .. l) end
check(H.line("Hello there") == "Hello there", "other lines pass")
H.run(0.2)
check(#link.cv.order == 3, "three companions")
check(view.state.selected == nil or link.cv.companions[view.state.selected], "selection valid")
H.run(0.1)
local n = H.check_draws(view.WIN)
check(n > 100, "view drew " .. n .. " commands")
if OUT then H.dump(view.WIN, nil, OUT .. "/view_1.json") end

-- Pick the thief: the gear switch appears; switching sends it quietly
H.click(view.WIN, "body", "card1802")
check(view.state.selected == 1802, "picked the thief")
H.run(0.1)
check(H.region(view.WIN, "body", "th2"), "the thief's Damage switch")
H.click(view.WIN, "body", "th2")
H.run(0.6)
sent = H.take_sent()
check(sent[1] == "-th off", "TH off sent quietly: " .. tostring(sent[1]))
check(view.state.switching_until ~= nil, "switching")
H.check_draws(view.WIN)
if OUT then H.dump(view.WIN, nil, OUT .. "/view_thief.json") end
H.run(9)
sent = H.take_sent()
check(sent[1] == "data", "asks again after the switch: " .. tostring(sent[1]))
check(view.state.switching_until == nil, "switch over")

-- The paladin's role switch
H.click(view.WIN, "body", "card1801")
H.run(0.1)
H.click(view.WIN, "body", "role2")
H.run(0.6)
sent = H.take_sent()
check(sent[1] == "-pld dps", "PLD dps: " .. tostring(sent[1]))
if OUT then H.click(view.WIN, "body", "card1801") H.run(10) H.take_sent() H.dump(view.WIN, nil, OUT .. "/view_pld.json") end

-- Item tooltip
local title, text = view.item_tip("main", 16594)
check(title == "Bastokan Axe" and text:find("DMG:24", 1, true) and text:find("Lv.30 WAR DRK", 1, true), "item tip: " .. text)
title, text = view.item_tip("head", 12512)
check(text:find("All Jobs", 1, true) and text:find("Rare", 1, true), "all jobs, rare")

-- Companion Manager
H.commands.cmgr()
check(ui.is_open(manager.WIN), "/cmgr opens the manager")
H.run(0.2)
sent = H.take_sent()
check(sent[1] == "mdata", "asks for the CM feed: " .. tostring(sent[1]))
check(H.windows[manager.WIN].el.waiting ~= nil, "a waiting note before the feed")
for _, l in ipairs(cm_lines()) do check(H.line(l) == false, "cm line hidden") end
H.run(0.2)
check(link.cm.loaded, "manager loaded")
check(H.windows[manager.WIN].el.tabs ~= nil and ui.is_open(manager.WIN), "tabs after the first feed, still open")

local pages = { "party", "call", "kept", "presets", "tactics", "settings" }
for i, name in ipairs(pages) do
  H.event(manager.WIN, { kind = "set", id = "tabs", index = i })
  H.run(0.1)
  H.check_draws(manager.WIN)
  if OUT then H.dump(manager.WIN, i, OUT .. "/cm_" .. name .. ".json") end
end

-- Party: keep the thief, two-hour, dismiss (asks first)
H.event(manager.WIN, { kind = "set", id = "tabs", index = 1 })
H.click(manager.WIN, "party", "keep1802")
H.run(0.6)
sent = H.take_sent()
check(sent[1] == "keep Shantotto Junior", "keep: " .. tostring(sent[1]))
H.click(manager.WIN, "party", "rel1801")
check(#H.prompts == 1 and H.prompts[1].text:find("Brokk", 1, true), "dismiss asks first")
H.prompts[1].handler(1)
H.run(0.6)
check(#H.take_sent() == 0, "cancel sends nothing")
H.click(manager.WIN, "party", "rel1801")
H.prompts[2].handler(2)
H.run(0.6)
sent = H.take_sent()
check(sent[1] == "release Brokk", "release: " .. tostring(sent[1]))
H.click(manager.WIN, "party", "why1803")
H.run(0.6)
sent = H.take_sent()
check(sent[1] == ">why Mira", "why answers in chat: " .. tostring(sent[1]))
H.click(manager.WIN, "party", "fill")
H.run(0.6)
check(H.take_sent()[1] == "fill", "fill party")
H.click(manager.WIN, "party", "raise1")
H.run(0.6)
check(H.take_sent()[1] == "raise Gorm", "raise")

-- Server answers show at the top while open, in chat while closed
check(H.line("CM1|T|0|text=Brokk has left the party.") == false, "answer hidden while open")
H.run(0.1)
check(link.cm.messages[#link.cm.messages].text == "Brokk has left the party.", "answer kept")
if OUT then H.dump(manager.WIN, 1, OUT .. "/cm_party_msg.json") end

-- Call: a ready job, a job on cooldown with a Star Shard price, one on cooldown without
H.event(manager.WIN, { kind = "set", id = "tabs", index = 2 })
H.run(0.1)
H.click(manager.WIN, "call", "call12")
H.run(0.6)
check(H.take_sent()[1] == "sam", "call SAM")
check(H.region(manager.WIN, "call", "call4").enabled, "BLM on cooldown, callable for Star Shards")
H.click(manager.WIN, "call", "call4")
check(H.prompts[#H.prompts].text:find("Star Shards") and H.prompts[#H.prompts].buttons[1]=="Cancel","price and safe default before paid call")
H.prompts[#H.prompts].handler(1)
H.run(0.6)
check(#H.take_sent()==0,"cancel paid job without sending")
check(not H.region(manager.WIN, "call", "call8").enabled, "DRK on cooldown, not callable")
H.run(70)
H.take_sent()
H.event(manager.WIN, { kind = "set", id = "tabs", index = 2 })
H.run(0.1)
-- (the countdown uses os.time, so it doesn't move in this stand-in; the region stays as sent)

-- Kept: call, errand menu, forget asks, collect
H.event(manager.WIN, { kind = "set", id = "tabs", index = 3 })
H.run(0.1)
H.click(manager.WIN, "kept", "kcall3")
check(H.prompts[#H.prompts].text:find("Vex") and #H.take_sent()==0,"paid recall waits for consent")
H.prompts[#H.prompts].handler(2)
H.run(0.6)
check(H.take_sent()[1] == "paid 5 call Vex", "call a kept companion on cooldown for Star Shards")
check(not H.region(manager.WIN, "kept", "errand4").enabled, "no errand while away")
H.click(manager.WIN, "kept", "errand3")
check(#H.menus == 1 and #H.menus[1].items == 6, "errand menu")
H.menus[1].handler(5)
H.run(0.6)
check(H.take_sent()[1] == "errand Vex dig", "errand dig")
H.click(manager.WIN, "kept", "collect")
H.run(0.6)
check(H.take_sent()[1] == "collect", "collect")

-- Companion Tactics in the Kept tab. The peer must send a matching G record.
check(not H.region(manager.WIN,"kept","plan3"),"legacy row has no plan")
H.click(manager.WIN,"kept","plan2")
H.run(0.2)
H.check_draws(manager.WIN)
check(H.region(manager.WIN,"kept","plan2cure85")~=nil,"healer can choose the 85% rule")
check(not H.region(manager.WIN,"kept","plan2mp35"),"unavailable rules hidden")
check(#H.take_sent()==0,"opening a plan changes nothing")
if OUT then H.dump(manager.WIN,3,OUT.."/plan.json") end
H.click(manager.WIN,"kept","plan2cure85")
H.run(0.6)
check(H.take_sent()[1]=="plan cure 85 s2r123 Mira","only the selected partner")
H.click(manager.WIN,"kept","erase2")
local prompt = H.prompts[#H.prompts]
check(prompt and prompt.text:find("recent memory"),"confirm erasure")
check(prompt.buttons[1]=="Cancel" and prompt.buttons[2]=="Erase memory","default choice protected")
prompt.handler(1)
H.run(0.5)
check(#H.take_sent()==0,"erasure cancelled")
H.click(manager.WIN,"kept","plan1")
H.run(0.2)
check(not H.region(manager.WIN,"kept","erase2"),"one plan expanded")
for _,key in ipairs({"mp35","cure85","first1"}) do
  check(not H.region(manager.WIN,"kept","plan1"..key),"unsigned unavailable option hidden: "..key)
end
H.click(manager.WIN,"kept","remember1")
H.run(0.6)
check(H.take_sent()[1]=="plan recall 1 s1r0 Brokk","remember is opt in")
H.click(manager.WIN,"kept","plan1")
H.run(0.2)

-- A stale combat snapshot can never apply a suggested priority automatically.
local function plan_snapshot(battle, recall)
  for _, l in ipairs(cm_lines()) do
    l = l:gsub("battle=0", "battle="..battle)
    if l:find("CM1|G|2|",1,true) then
      l = "CM1|G|2|rev=448,why=mp,ws=20,mp=35,cure=85,first=1,recall="..recall..",undo=1,win=Daggerclaw Dracos,act=2"
    end
    H.line(l)
  end
  H.run(0.3)
end
plan_snapshot(1,1)
H.click(manager.WIN,"kept","plan2")
H.run(0.2)
check(not H.region(manager.WIN,"kept","plan2ws10").enabled,"tactics locked during party combat")
check(not H.region(manager.WIN,"kept","undo2").enabled,"undo locked in battle")
check(H.region(manager.WIN,"kept","erase2").enabled,"privacy still available in combat")
check(not H.region(manager.WIN,"kept","suggest2"),"no prompts during combat")
plan_snapshot(0,2)
check(not H.region(manager.WIN,"kept","suggest2"),"no prompts during quiet travel")
plan_snapshot(0,1)
H.check_draws(manager.WIN)
check(H.region(manager.WIN,"kept","suggest2")~=nil,"one relevant suggestion")
check(#H.take_sent()==0,"no silent change")
H.click(manager.WIN,"kept","suggest2")
H.run(0.6)
check(H.take_sent()[1]=="plan first 0 s2r448 Mira","explicit suggestion, bound to snapshot")
H.click(manager.WIN,"kept","plan2")
-- Exercise the complete Companion Tactics canvas, including logical command length.
do
  local priorRefresh,start=link.later,H.clock
  link.later={} -- isolate requests already scheduled by the earlier party tests
  local function snapshot(rev,a,b,battle)
    for _,l in ipairs(cm_lines()) do
      H.line(l:gsub("battle=0","battle="..battle):gsub("rev=123","rev="..rev))
      if l:find("CM1|G|2|",1,true) then
        H.line(("CM1|U|2|ga=%d,gb=%d,kits=wcspa,known=wcsp,sets=5,chosen=0,moment=Our first NM,closer=0"):format(a,b))
        H.line("CM1|V|2|set1=00002827000000001005010,set3=00000000000000000000000")
        H.line("CM1|N|2|nm1=Leaping Lizzy,nm2=Daggerclaw Dracos")
        H.line("CM1|N|2|nm4=Argus,nm5=Valkurm Emperor")
        H.line("CM1|F|2|dmg=1500,heal=123,skills=3,chains=1,bursts=0,falls=0,age=9")
        H.line("CM1|S|2|dmg=5500,heal=9876,skills=5,chains=3,bursts=2,falls=1,age=1")
      end
    end
    H.run(0.3)
    H.check_draws(manager.WIN)
  end
  local function control(id)
    return id=="page1" and "tactics_home" or id=="cancel" and "tactics_return" or "ct2"..id
  end
  local function back()
    H.event(manager.WIN,{kind="press",id="back_tactics"})
    H.run(0.1)
  end
  local function hit(id)
    H.click(manager.WIN,"kept",control(id))
    H.run(0.4)
    H.check_draws(manager.WIN)
  end
  local function enabled(id)
    local r=H.region(manager.WIN,"kept",control(id))
    return r and r.enabled
  end
  local function proof(name)
    if OUT then H.dump(manager.WIN,3,OUT.."/ct-"..name..".json") end
  end
  snapshot(410,0,0,0)
  H.click(manager.WIN,"kept","plan2")
  H.click(manager.WIN,"kept","revisit2")
  proof("memory")
  check(link.cm.kept[2].plan.wins[5]=="Valkurm Emperor","continued memory rows")
  hit("page2")
  check(not enabled("apply"),"no empty saves")
  hit("style4")
  for _,id in ipairs(manager.state.personal.rows) do check(id~=30,"preset skips unavailable spell") end
  H.click(manager.WIN,"kept","plan2")
  local discard=H.prompts[#H.prompts]
  check(discard.buttons[1]=="Cancel" and discard.buttons[2]=="Discard","protected draft")
  discard.handler(1)
  check(manager.state.personal.dirty,"cancel retains draft")
  hit("page1")
  check(not H.region(manager.WIN,"kept","plan2ws15").enabled,"draft protects Basics")
  hit("page2") hit("reload")
  hit("add") hit("next") hit("pick9") hit("edit")
  check(enabled("pick9") and enabled("prev"),"edit lands on matching page")
  back()
  check(not manager.state.personal.edit and manager.state.personal.dirty,"Back returns to draft")
  hit("reload")
  hit("add") hit("groupcare")
  proof("picker")
  check(not enabled("pick30"),"unknown spell disabled")
  hit("pick28") hit("add") hit("groupcare") hit("pick27")
  hit("up")
  check(not enabled("up") and enabled("down"),"cursor stays with moved row")
  local function drag(i,j,outside)
    local r=H.region(manager.WIN,"kept","ct2row"..i)
    local t=H.region(manager.WIN,"kept","ct2row"..j)
    H.event(manager.WIN,{id="kept",kind="drag_start",x=50,y=r.y+12})
    H.event(manager.WIN,{id="kept",kind="drag",x=50,y=t.y+12})
    H.event(manager.WIN,{id="kept",kind="drag_end",x=outside and -2 or 50,y=t.y+12})
  end
  drag(1,2,true)
  check(manager.state.personal.rows[1]==27,"outside drop cancelled")
  drag(1,2)
  check(manager.state.personal.rows[1]==28,"drag down")
  drag(2,1)
  check(manager.state.personal.rows[1]==27,"drag up")
  proof("rows")
  hit("page3")
  for i=1,5 do hit("scene"..i) end
  proof("sample")
  for i=1,5 do hit("stat"..i) end
  hit("flagwindow") hit("flagburst")
  check(manager.state.personal.custom.burst and not manager.state.personal.custom.window,"exclusive windows")
  hit("flagsilence")
  hit("scene1")
  check(not manager.state.personal.custom,"sample reset")
  hit("page2")
  local sent=H.take_sent()
  check(#sent==0,"draft and rehearsal send nothing "..table.concat(sent,","))
  hit("apply")
  check(H.take_sent()[1]=="plan order 0000282700000000 s2r410 Mira","whole-list command with leading zeros")
  snapshot(411,2827,0,0)
  check(not enabled("apply"),"fresh server acknowledgement")
  hit("page1")
  check(not H.region(manager.WIN,"kept","plan2cure85"),"no hidden Cure override")
  hit("page2") hit("row1") hit("edit") hit("pick28")
  check(enabled("cancel"),"duplicate stays in editor")
  hit("cancel") hit("remove")
  snapshot(412,2827,0,0)
  check(not enabled("apply") and enabled("reload"),"intervening edit blocks apply")
  hit("reload") hit("page4")
  check(enabled("load1") and not enabled("load2") and enabled("load3"),"set occupancy")
  hit("inspect1")
  proof("sets")
  check(manager.state.personal.inspect==1 and #H.take_sent()==0,"preview set privately")
  back()
  check(not manager.state.personal.inspect and manager.state.personal.page==4,"Back closes preview first")
  hit("store1")
  local prompt=H.prompts[#H.prompts]
  check(prompt.buttons[1]=="Cancel","no destructive default")
  prompt.handler(1)
  H.run(0.5)
  check(#H.take_sent()==0,"cancel overwrite")
  hit("store2")
  check(H.take_sent()[1]=="plan store 2 s2r412 Mira","store applied tactics")
  hit("page5") hit("session") proof("report") hit("chat")
  check(H.take_sent()[1]==">report session","session totals")
  snapshot(413,2827,0,1)
  hit("page4")
  check(not enabled("erase1") and not enabled("store2"),"no saved changes in combat")
  hit("page2")
  check(not enabled("edit") and not enabled("add"),"combat read only")
  hit("page3") hit("scene5")
  check(#H.take_sent()==0,"safe combat rehearsal")
  do
    local S=require('lib.strategy')
    local P=require('lib.planner')
    local function press(id)
      H.click(manager.WIN,'kept','adv2'..id)
      H.run(0.4)
      H.check_draws(manager.WIN)
    end
    local function can(id)
      local r=H.region(manager.WIN,'kept','adv2'..id)
      return r and r.enabled
    end
    local function update(rev,raw,book,battle)
      for _,l in ipairs(cm_lines()) do
        H.line(l:gsub("battle=0","battle="..(battle or 0)):gsub("rev=123","rev="..rev))
        if l:find('CM1|G|2|',1,true) then
          H.line('CM1|U|2|ga=0,gb=0,kits=wcspa,known=wcspa,sets=0,chosen=0,moment=First chain,closer=0')
          H.line('CM1|A|2|live='..raw..',mute2=0,undo2=1')
          H.line('CM1|A|2|kit='..string.rep('1',#S.actions)..',pick=3,skip=1,why2=4')
          H.line('CM1|S|2|dmg=150,heal=990,skills=5,chains=0,bursts=0,falls=1,age=5')
          if book then H.line('CM1|A|2|book1='..book..',title1=32') end
        end
      end
      H.run(0.4)
      H.check_draws(manager.WIN)
    end
    local cm=require('lib.feed_cm')
    local sample=cm.new_model()
    local function feed(s) return cm.feed(sample,'CM1|'..s,0) end
    feed('B|0|count=0') feed('K|2|name=First')
    check(feed('Z|0|count=0,lines=3') and sample.kept[1].name=='First','line count accepted')
    feed('B|0|count=0') feed('K|2|name=Lost')
    check(not feed('Z|0|count=0,lines=4') and sample.kept[1].name=='First','missing middle line rejected')
    feed('B|0|count=0') feed('K|2|name=Legacy')
    check(feed('Z|0|count=0') and sample.kept[1].name=='Legacy','previous server without count accepted')
    local blank=S.encode(S.blank())
    update(414,blank)
    hit('page1')
    H.click(manager.WIN,'kept','plan2') H.run(0.5)
    H.click(manager.WIN,'kept','setup2') H.run(0.5)
    check(manager.state.personal.pro.page==6 and can('useProfile'),'one step from roster')
    back()
    check(not manager.state.personal and not manager.state.plan,'setup back to roster')
    H.click(manager.WIN,'kept','plan2') H.run(0.5)
    hit('advanced')
    local d=manager.state.personal.pro
    check(d and not d.dirty,'advanced opens clean')
    press('profiles')
    for i=1,7 do press('plan'..i) end
    for i=1,8 do press('profile'..i) end
    press('wholeParty') press('assign1') press('review1')
    check(can('applyParty') and not d.dirty,'team preview ready without changes')
    local custom=P.profile(string.rep('1',#S.actions),1,1,1,0)
    update(414,S.encode(custom))
    check(can('protectLists') and not can('applyParty'),'saved tactics protected on entry')
    press('protectLists')
    check(can('applyParty'),'include saved tactics intentionally')
    press('protectLists')
    check(not can('applyParty'),'restore protection before applying')
    update(414,blank)
    press('page5') press('history')
    check(d.page==8,'history')
    back()
    check(d.page==5,'history returns to party')
    press('page1')
    local mask=string.rep('1',#S.actions)
    local team={{name='One',slot=1,mask=mask},{name='Two',slot=2,mask=mask}}
    P.team(team,2,0)
    check(#P.paths(team,0)==80 and #P.paths(team,1)>0,'verified chain table')
    for i=1,8 do
        for j=1,7 do
            local x=P.profile(mask,j,i)
            check(x.enabled and not S.validate(x) and S.decode(S.encode(x)).profile==i,'playable profile '..i..' goal '..j)
        end
    end
    local demo=P.profile(mask,1,3)
    local code=P.export(demo)
    check(S.encode(P.import(code,mask))==S.encode(demo),'portable strategy')
    check(not P.import(code..'a',mask) and not P.import('!companion dismiss',mask),'reject non-strategy')
    local r={first=2,second=1,third=P.condition('HP below 60%'),fourth=P.condition('My MP at least 50%'),any=true,neg=8}
    check(S.matches(r,{mp=30},{hp=90}) and not S.matches(r,{mp=70},{hp=90}),'any test, negated fourth')
    press('page1')
    local long=S.blank()
    for i=1,16 do
      long.rows[i]={target=7,first=1+i,second=1,third=P.condition('Enemy casting'),fourth=P.condition('Owner elsewhere'),
          neg=4,any=true,timer=7,action=P.action('Hold TP')}
    end
    long.enabled=true
    local rawLong=S.encode(long)
    check(#rawLong==196 and S.encode(S.decode(rawLong))==rawLong,'all sixteen extended rows roundtrip')
    feed('B|0|count=0') feed('K|2|name=Full')
    feed('G|2|ws=0,cure=0,mp=0,first=0,recall=1,win=ok,rev=12,undo=0,act=0')
    feed('A|2|morelive='..rawLong:sub(100))
    feed('A|2|live='..rawLong:sub(1,99)..'x')
    feed('Z|0|count=0,lines=6')
    check(sample.kept[1].plan.advanced.live==rawLong,'long feed assembled')
    for _,marker in ipairs({'-1','4294967295'}) do
      feed('B|0|count=0') feed('K|1|name=Odette,job=6')
      feed('G|1|ws=0,cure='..marker..',mp='..marker..',first='..marker..',recall=0,win=,rev=4294967295,undo=0,act=0')
      feed('Z|0|count=0,lines=4')
      local plan=sample.kept[1].plan
      check(plan.mp==-1 and plan.cure==-1 and plan.first==-1 and plan.rev==4294967295,'job defaults and full unsigned revision: '..marker)
    end
    local shadow=S.blank()
    shadow.rows={{target=3,action=4,first=P.condition('HP below 80%'),second=1},{target=3,action=6,first=P.condition('HP below 30%'),second=1}}
    check(S.conflict(shadow)==2,'heal overlap warning')
    local repeated={rows={{target=3,action=4,first=2,second=3,any=true},{target=3,action=4,first=2,second=3,any=true}}}
    local lower,first,reason=S.conflict(repeated)
    check(lower==2 and first==1 and reason=='duplicate','duplicate alternatives')
    repeated.rows[1].timer=2
    check(not S.conflict(repeated),'timer fallback')
    repeated.rows[1].timer=0
    repeated.rows[1].off=true
    check(not S.conflict(repeated),'disabled alternative')
    shadow.rows[1].third=P.condition('HP at least 85%')
    check(S.validate(shadow)~=nil,'detect impossible third clause')
    press('page2')
    for i=1,#P.styles do
      press('style'..i)
      local draft=P.guide(d.mask,i)
      check(d.style==i and not S.validate(draft) and #P.summary(draft,i)>0,'guided style '..i)
    end
    local rescue=P.guide(d.mask,8)
    check(P.summary(rescue,8):find('wake sleepers') and not P.summary(P.guide('',8),8):find('wake'),'kit aware rescue')
    check(not d.dirty,'styles leave the applied plan untouched')
    press('style6') press('goal')
    check(P.guide(d.mask,6,65,1,25,3,d.goal).role==3 and d.goal==1,'guided preferred finish')
    press('style5') press('hp6') press('clean')
    proof('guided')
    press('draft')
    check(d.dirty and d.x.enabled and #d.x.rows>6,'guided draft')
    proof('advanced')
    local before=S.encode(d.x)
    press('row1') press('copy')
    check(d.r~=d.x.rows[1] and S.pack(d.r)==S.pack(d.x.rows[1]),'independent copy')
    back()
    press('try') press('scene1') press('compare')
    check(d.page==3 and d.compare,'compare applied rules')
    press('block')
    local chosen,_,why=P.preview(d.x,d.mask,d.scene)
    check(d.scene.block and (not chosen or d.x.rows[chosen].action~=d.scene.block),'simulate recast across rows')
    press('resetScene')
    check(not d.scene.block and before==S.encode(d.x),'rehearsal leaves draft intact')
    press('compare') press('page1')
    local function proDrag(i,j,x)
      local r=H.region(manager.WIN,'kept','adv2row'..i)
      local t=H.region(manager.WIN,'kept','adv2row'..j)
      H.event(manager.WIN,{id='kept',kind='drag_start',x=50,y=r.y+12})
      H.event(manager.WIN,{id='kept',kind='drag',x=50,y=t.y+12})
      H.event(manager.WIN,{id='kept',kind='drag_end',x=x,y=t.y+12})
    end
    proDrag(1,3,-1)
    check(S.encode(d.x)==before,'cancel advanced drag outside')
    proDrag(1,3,50)
    check(S.encode(d.x)~=before and d.at==3,'drag and keep advanced selection')
    proDrag(3,1,50)
    check(S.encode(d.x)==before,'restore original draft')
    local row=H.region(manager.WIN,'kept','adv2row1')
    H.event(manager.WIN,{id='kept',kind='drag_start',x=50,y=row.y+12})
    H.event(manager.WIN,{id='tabs',kind='set',index=1})
    H.event(manager.WIN,{id='tabs',kind='set',index=3})
    check(not d.drag and not d.over and d==manager.state.personal.pro,'tab change preserves draft and cancels drag')
    press('later') press('up') press('down') press('earlier') press('row1')
    press('off') check(d.x.rows[1].off,'toggle rule')
    press('off') press('edit')
    proof('editor')
    press('target') press('pick4')
    press('first') press('cat2') press('pick8')
    press('second') press('cat3') press('next')
    press('pick'..P.condition('My MP at least 25%'))
    press('action') press('cat1') press('pick5')
    proof('compound')
    press('done')
    check(d.x.rows[1].action==5 and d.x.rows[1].target==4,'tank Cure IV')
    press('edit') press('action')
    back() check(not d.picker and d.edit,'back to edit')
    back() check(not d.edit,'cancel row')
    press('page3')
    for i=1,5 do press('scene'..i) end
    for i=1,6 do press('stat'..i) end
    for i=1,8 do press('flag'..i) end
    press('hurt') press('ailment') press('scene1')
    for i=1,3 do press('world'..i) end
    check(d.scene.day==2 and d.scene.weather==1 and d.scene.favored==1,'element and weather simulation')
    press('affected') press('threat') press('nm')
    check(d.scene.ailmentOn==2 and d.scene.nm and not d.scene.threat,'custom encounter')
    press('affected') press('affected') press('threat') press('nm')
    press('flag1')
    check(not d.scene.assist and not d.scene.ready,'cannot ready on a different target')
    press('flag2')
    check(d.scene.assist and d.scene.ready,'owner opener implies same target')
    press('flag2')
    proof('inspector')
    check(#H.take_sent()==0,'no network action from guided or advanced rehearsal')
    back()
    local raw=S.encode(d.x)
    check(can('apply'),'ready to submit')
    press('apply')
    local packet=H.take_sent()[1]
    check(packet=='ct2 2 414 a'..S.code(#d.x.rows,1)..raw and #packet<=120,'one manager packet')
    update(415,raw,raw)
    check(not d.dirty and not can('apply'),'authoritative reply')
    press('page4') press('prefix') press('suffix')
    proof('books')
    press('inspect1') back()
    check(not d.inspect,'leave saved preview')
    press('store1')
    local prompt=H.prompts[#H.prompts]
    check(prompt.buttons[1]=='Cancel','safe replacement')
    prompt.handler(1)
    press('store6')
    check(H.take_sent()[1]=='ct2 2 415 s6'..S.code(17,2),'named sixth slot')
    press('page5')
    proof('party')
    press('quiet')
    check(H.take_sent()[1]=='ct2 2 415 q1','opt out of hints')
    back() press('role') press('wait') press('reserve')
    update(416,raw,raw)
    check(not can('apply') and can('reload'),'stale advanced draft')
    press('reload')
    press('edit') press('first') press('cat2')
    update(417,raw,raw)
    check(d.edit and d.picker and d.rev==416,'draft survives an external refresh')
    back() back()
    update(418,raw,raw,1)
    check(not can('apply') and not can('edit') and not can('add'),'locked while fighting')
    press('page4')
    check(not can('erase1') and not can('load1'),'saved sets locked')
    back() back()
    check(not manager.state.personal.pro,'returns to Quick')
  end

  back()
  check(not manager.state.personal and not manager.state.plan,"Back returns to Kept")
  for k,t in pairs(priorRefresh) do priorRefresh[k]=t+(H.clock-start) end
  link.later=priorRefresh
end
for _, l in ipairs(cm_lines()) do H.line(l) end
H.run(0.2)

-- Presets: load, edit into the builder, build and save, save the party with a bad and a good name
H.event(manager.WIN, { kind = "set", id = "tabs", index = 4 })
H.run(0.1)
H.click(manager.WIN, "presets", "load1")
H.run(0.6)
check(H.take_sent()[1] == "load Main", "load preset")
H.click(manager.WIN, "presets", "edit2")
check(#manager.state.build.jobs == 3 and manager.state.build_name == "Farm", "edit fills the builder")
H.run(0.1)
H.click(manager.WIN, "builder", "b14")
check(#manager.state.build.jobs == 4, "add DRG")
H.event(manager.WIN, { kind = "change", id = "build_name", text = "Farm" })
H.windows[manager.WIN].el.build_name.text = "Farm"
H.event(manager.WIN, { kind = "press", id = "build", index = 1 })
H.run(0.6)
sent = H.take_sent()
check(sent[1] == "define thf,whm,rng,drg Farm", "define: " .. tostring(sent[1]))
H.windows[manager.WIN].el.save_name.text = "  "
H.event(manager.WIN, { kind = "press", id = "save", index = 1 })
H.run(0.6)
check(#H.take_sent() == 0 and manager.state.note.bad, "an empty name is refused")
H.windows[manager.WIN].el.save_name.text = "Night|Crew!"
H.event(manager.WIN, { kind = "press", id = "save", index = 1 })
H.run(0.6)
sent = H.take_sent()
check(sent[1] == "save NightCrew", "name cleaned: " .. tostring(sent[1]))
H.run(0.1)
H.check_draws(manager.WIN)
if OUT then H.dump(manager.WIN, 4, OUT .. "/cm_presets_note.json") end

-- Tactics: pick WHM (custom), change a rule, MP, defaults
H.event(manager.WIN, { kind = "set", id = "tabs", index = 5 })
H.run(0.1)
H.click(manager.WIN, "tactics", "tj3")
H.run(0.1)
H.click(manager.WIN, "tactics", "t_dispel1")
H.run(0.6)
check(H.take_sent()[1] == "tactics whm dispel on", "tactics rule")
H.click(manager.WIN, "tactics", "t_mp4")
H.run(0.6)
check(H.take_sent()[1] == "tactics whm mp 30", "tactics mp")
H.click(manager.WIN, "tactics", "t_reset")
H.run(0.6)
check(H.take_sent()[1] == "tactics whm reset", "tactics reset")
if OUT then H.dump(manager.WIN, 5, OUT .. "/cm_tactics.json") end

-- Settings: a switch, a sub job from the menu, an in-chat button
H.event(manager.WIN, { kind = "set", id = "tabs", index = 6 })
H.run(0.1)
H.click(manager.WIN, "settings", "engage2")
H.run(0.6)
check(H.take_sent()[1] == "engage retail", "engage retail")
H.click(manager.WIN, "settings", "drk2")
H.run(0.6)
check(H.take_sent()[1] == "drk dps", "drk dps (drktank was on)")
H.click(manager.WIN, "settings", "sub6")
local menu = H.menus[#H.menus]
check(menu.items[1] == "Default", "sub menu starts with Default")
menu.handler(1)
H.run(0.6)
check(H.take_sent()[1] == "sub thf default", "sub default")
H.click(manager.WIN, "settings", "chat_Status")
H.run(0.6)
check(H.take_sent()[1] == ">status", "status in chat")

-- No support job yet (the server's "subs=0"): no sub job menus, the reason in their place
local function has_region(win, canvas, key)
  local e = require("lib.canvas")._entry(win, canvas)
  for _, r in ipairs(e.regions) do if r.key == key then return true end end
  return false
end
local cm = require("lib.link").cm
check(has_region(manager.WIN, "settings", "sub6"), "sub job menus while open")
cm.modes.subs = false
manager.render_all()
check(not has_region(manager.WIN, "settings", "sub6"), "no sub job menus until the player has a support job")
cm.modes.subs = nil
manager.render_all()
check(has_region(manager.WIN, "settings", "sub6"), "an older server (no subs): the menus as before")

-- /cm kept opens on that tab; the window closed: answers go to chat as plain lines
H.commands.cmgr()
check(not ui.is_open(manager.WIN), "/cmgr closes it")
check(H.line("CM1|T|0|text=Vex is on their way.") == "Vex is on their way.", "answer in chat while closed")
H.commands.cmgr("kept")
check(ui.is_open(manager.WIN) and manager.state.tab == 3, "/cmgr kept")

-- A slow action asks both feeds again later
H.take_sent()
link.waiting.cm, link.waiting.cv = nil, nil
link.send("!companion", link.SLOW)
H.run(0.6)
check(H.take_sent()[1] == "fill", "fill")
H.run(9)
sent = H.take_sent()
local asked = table.concat(sent, ",")
check(asked:find("mdata", 1, true) and asked:find("data", 1, true), "asked again after a slow action: " .. asked)

-- No answer: "Updating..." gives up
link.ask("cv")
H.run(6)
check(link.waiting.cv == nil, "gave up waiting")

-- Packets refused (no permission): the status says so
packets.inject_out = function() error("changing or blocking packets needs packets.write (/lua grant)") end
link.ask("cm")
H.run(0.6)
local status, bad = link.status("cm")
check(bad and status:find("packets", 1, true), "permission note: " .. status)


packets.inject_out = H.inject
link.error = nil

-- Live: the party list and entities as the client has them
H.party = {
  { slot = 0, party = 0, id = 100, index = 900, name = "Ryan", hp = 900, hpp = 100, mp = 0, mpp = 0, tp = 0, main_job = 1,
    main_level = 75, sub_job = 0, sub_level = 0, in_zone = true, buffs = {} },
  { slot = 1, party = 0, id = 0x1000701, index = 1801, name = "Brokk", hp = 1000, hpp = 70, mp = 200, mpp = 52, tp = 1800,
    main_job = 7, main_level = 75, sub_job = 3, sub_level = 37, in_zone = true, buffs = { 116, 43, 33 }, hp_max = 1420 },
  { slot = 2, party = 0, id = 0x1000702, index = 1802, name = "Shantotto Junior", hp = 840, hpp = 100, mp = 0, mpp = 0,
    tp = 450, main_job = 6, main_level = 75, sub_job = 13, sub_level = 37, in_zone = true, buffs = {} },
  { slot = 3, party = 0, id = 0x1000703, index = 1803, name = "Mira", hp = 0, hpp = 0, mp = 300, mpp = 27, tp = 0,
    main_job = 3, main_level = 75, sub_job = 5, sub_level = 37, in_zone = true, buffs = {} },
}
H.entities = {
  [0x1000701] = { id = 0x1000701, index = 1801, name = "Brokk", trust = true, status = 1, target_id = 0x2001,
    pos = { x = 10, y = -2, z = 5 }, height = 2.1 },
  [0x1000702] = { id = 0x1000702, index = 1802, name = "Shantotto Junior", trust = true, status = 0,
    pos = { x = 12, y = -1, z = 4 }, height = 1.0 },
  [0x1000703] = { id = 0x1000703, index = 1803, name = "Mira", trust = true, status = 2, pos = { x = 8, y = -1.5, z = 6 },
    height = 1.6 },
  [0x2001] = { id = 0x2001, index = 3001, name = "Goblin Smithy", status = 1, pos = { x = 11, y = -2, z = 6 } },
}
H.fire("action", { actor = 0x1000702, category = 8, param = 24931,
  targets = { { id = 0x1000701, results = { { value = 4 } } } } })
H.fire("action", { actor = 0x1000701, category = 3, param = 42, targets = { { id = 0x2001, results = { { value = 900 } } } } })
local live = require("lib.live")
local a1 = live.activity(0x1000702, H.entities[0x1000702])
check(a1 == "Casting Cure IV → Brokk", "casting line: " .. tostring(a1))
local a2 = live.activity(0x1000701, H.entities[0x1000701])
check(a2 == "Savage Blade! → Goblin Smithy", "weapon skill line: " .. tostring(a2))
H.run(0.5)

-- The world: plates, rings, bubbles
check(H.looks[0x1000701] and H.looks[0x1000701].name_colour, "role name plate")
check(H.draws["ring_" .. 0x1000701], "ring under Brokk")
H.fire("chat_message", "Watch out, it's casting!", "Brokk", 4, false)
H.run(0.2)
check(H.hud["bub_" .. 0x1000701] and H.hud["bubt_" .. 0x1000701].text:find("Watch out", 1, true), "speech bubble")
H.run(12)
check(not H.hud["bub_" .. 0x1000701], "bubble gone")
H.settings.rings = false
H.run(0.2)
check(not H.draws["ring_" .. 0x1000701], "rings off")
H.settings.rings = true

-- Keys from the settings
H.settings.key_view = "ctrl+v"
H.fire("settings_changed")
check(type(H.binds["ctrl+v"]) == "function", "key bound")
H.settings.key_view = ""
H.fire("settings_changed")
check(H.binds["ctrl+v"] == nil, "key unbound")

-- Companion View and the Party tab show the live HP
if not ui.is_open(view.WIN) then H.commands.cv() end
view.state.selected = 1801
H.fire("action", { actor = 0x1000701, category = 3, param = 42, targets = { { id = 0x2001, results = { { value = 900 } } } } })
H.run(0.5)
local found = false
for _, d in ipairs(H.windows[view.WIN].el.body.draw) do
  if d.type == "text" and d.text == "1000 / 1420" then found = true end
end
check(found, "view shows the live HP")
found = false
for _, d in ipairs(H.windows[view.WIN].el.body.draw) do
  if d.type == "text" and d.text:find("Savage Blade", 1, true) then found = true end
end
check(found, "view shows what Brokk is doing")
local jobicon = false
for _, d in ipairs(H.windows[view.WIN].el.body.draw) do
  if d.type == "icon" and d.kind == "job" and d.id == 7 then jobicon = true end
end
check(jobicon, "the view draws the client's PLD job icon")
-- A stock client (no job icons): a lettered badge stands in, never an icon of an unknown kind
local J = require("lib.jobicons")
J.native = false
local fake = { draw = {}, circle = function(self, ...) self.draw[#self.draw + 1] = { type = "circle" } end,
  text = function(self, x, y, t) self.draw[#self.draw + 1] = { type = "text", text = t } end,
  icon = function(self) self.draw[#self.draw + 1] = { type = "icon" } end }
J.draw(fake, 0, 0, 28, 7)
local kinds = {}
for _, d in ipairs(fake.draw) do kinds[#kinds + 1] = d.type .. (d.text and (":" .. d.text) or "") end
check(table.concat(kinds, ",") == "circle,circle,text:PLD", "stock client badge: " .. table.concat(kinds, ","))
J.native = true
H.click(view.WIN, "body", "target")
check(H.targeted == 0x1000701, "Target button")
H.check_draws(view.WIN)
if OUT then H.dump(view.WIN, nil, OUT .. "/view_live.json") end

do
    local planner=require('lib.planner')
    local chain=planner.sequence({'Tachi: Enpi','Fast Blade','Evisceration'})
    check(chain[1]=='Distortion' and chain[2]=='Darkness','three-step resonance')
    check(#planner.sequence({'unknown','Fast Blade'})==0,'no unknown opener')
    for _,pair in ipairs(require('lib.routes')) do
        check(planner.sequence(pair)[1]==pair[3],'chain drift '..pair[1]..' '..pair[2])
    end
end

check(#H.log == 0, "no render errors: " .. table.concat(H.log, " | "))
print(("ok: %d checks"):format(passed))
