-- Companion Tactics stays inside Kept. A draft never sends an action until Apply.
local T = require("lib.decisions")
local S = require("lib.style")
-- Keep editor initialization off the login path. Opening the editor is a
-- separate input event, after the current rules have already been decoded.
local Advanced={}
for _,name in ipairs({"open","draw","back","drag"}) do
  Advanced[name]=function(...) return require("lib.advanced")[name](...) end
end
local M = {advanced=Advanced}

local function read(e) return T.read(e.ga,e.gb) or {} end
function M.cure(e)
  for _,id in ipairs(read(e)) do if T.rules[id].kit == "c" then return T.rules[id].value end end
end

local scenes = {
  {"Last push", hp=9, tp=2200, owner=35, party=25, mp=18, cast=true, silence=true},
  {"Opener", hp=95, tp=1400, owner=100, party=90, mp=85, ready=true, buff=true},
  {"Chain", hp=48, tp=1300, owner=92, party=80, mp=64, window=true, poison=true},
  {"Burst", hp=44, tp=1700, owner=75, party=60, mp=30, burst=true, paralysis=true},
  {"Pressure", hp=78, tp=2600, owner=48, party=48, mp=47, cast=true, buff=true, silence=true, poison=true},
}
local notes = {
  "Dangerous cast, silence. Emergency care comes first.",
  "Owner ready on this foe. A buff can be removed.",
  "A weapon skill opened a chain. One ally is poisoned.",
  "A skillchain landed. One ally is paralyzed.",
  "Dangerous cast, enemy buff, silence and poison.",
}
local sections = {"Basics","Gambits","Rehearse","Saved sets","Report"}
local groups = {{"tp","Weapon skills"},{"magic","Magic"},{"react","Reactions"},{"care","Care"},{"role","Chains"}}
local function matches(k, group)
  local ids = {}
  for id,r in ipairs(T.rules) do
    if r.group == group and k:find(r.kit,1,true) then ids[#ids+1]=id end
  end
  return ids
end

local function savedSet(blob)
  if type(blob)~="string" or #blob~=23 or not blob:match("^%d+$") then return end
  local rows=T.read(tonumber(blob:sub(1,8)),tonumber(blob:sub(9,16)))
  if not rows then return end
  local n=tonumber(blob:sub(17))
  local ws,mp,cure,first=n%100,math.floor(n/100)%100,math.floor(n/10000)%100,math.floor(n/1000000)
  local info={}
  for _,id in ipairs(rows) do
    if T.rules[id].kit=="c" then cure=T.rules[id].value end
  end
  if ws>0 then info[#info+1]="Save TP < "..ws.."%" end
  if mp>0 then info[#info+1]="Reserve "..mp.."% MP" end
  if cure>0 then info[#info+1]="Cure < "..cure.."%" end
  if first==1 then info[#info+1]="Dispel first" end
  local brief=#info==0 and "Job defaults" or table.concat(info,"   ·   ")
  return rows,brief
end
local function advice(k, model, a)
  local tank, healer = false,false
  for _,m in ipairs(model.party) do
    local role = (model.jobs[m.job] or {}).role
    if (m.hpp or 0)>0 then
      tank = tank or role=="Tank" or role=="TANK"
      healer = healer or role=="Healer" or role=="HEALER"
    end
  end
  if a and a.falls>0 and not tank then return "A fall was recorded. Check who is holding hate before the next pull." end
  if a and a.falls>0 and not healer then return "Check healing coverage. No active healer Companion is listed." end
  if a and a.skills>=3 and a.chains==0 and k.plan.extra.kits:find("l") then
    return "No chains closed here. Rehearse Chain if you want to open for this partner."
  end
  if a and a.heal>0 and k.plan.why=="healer" then return "Conserving MP or yielding cures. Check your healer's MP before pulling." end
  if k.plan.why=="mp" then return "Saving MP. Review the reserve in Basics before lowering it." end
  if not a then return "Fight together, then refresh here. Job rules stay in effect." end
  return "Compare a few fights with similar foes before changing tactics."
end

-- Drag is draft-only. Cancel on release outside, refresh, battle lock or tab/partner change.
function M.drag(state,ev,render)
  local d=state.personal
  if d and d.pro and state.tab==3 then return Advanced.drag(d,ev,render) end
  if not d or state.tab~=3 or d.page~=2 or d.edit or ev.id~="kept" then return false end
  if ev.kind~="drag_start" and ev.kind~="drag" and ev.kind~="drag_end" then return false end
  local i=d.top and math.floor((ev.y-d.top)/30)+1 or 0
  local inside=ev.x>=9 and ev.x<583 and d.rows[i]~=nil and d.movable
  if ev.kind=="drag_start" then
    if not inside then return false end
    d.drag={from=i,rev=d.rev}
  elseif ev.kind=="drag_end" then
    local drag=d.drag
    d.drag,d.over=nil,nil
    if drag and inside and drag.rev==d.rev and drag.from~=i and d.rows[drag.from] then
      table.insert(d.rows,i,table.remove(d.rows,drag.from))
      d.cursor=i
      local a,b=T.pack(d.rows)
      d.dirty=a~=d.a or b~=d.b
    end
  else
    local over=inside and d.drag and i or nil
    if d.over==over then return true end
    d.over=over
  end
  render()
  return true
end

function M.draw(c,y,k,state,locked,command,send,confirm,render,model)
  local p, key = k.plan, tostring(k.slot)
  local e = p.extra
  local d = state.personal
  if not d or d.name~=k.name or d.slot~=k.slot or d.job~=k.job then
    d={name=k.name,slot=k.slot,job=k.job,page=1,scene=1,report="F",cursor=1}
    state.personal=d
  end
  if d.pro then return Advanced.draw(c,y,k,d,locked,send,confirm,render,model) end
  local function refresh()
    d.rows,d.rev,d.dirty,d.edit,d.error=read(e),p.rev,false,nil,nil
    d.drag,d.over,d.a,d.b=nil,nil,e.ga,e.gb
    d.cursor=math.min(d.cursor,math.max(1,#d.rows))
  end
  if not d.rows then refresh() end
  local a,b=T.pack(d.rows)
  if d.rev~=p.rev and (not d.dirty or (a==e.ga and b==e.gb)) then refresh() end
  local stale=d.rev~=p.rev
  local function text(s,col)
    c:text(10,y+3,s,{size=0.86,w=576,colour=col or S.MUTED})
    y=y+23
  end
  local function button(id,x,w,label,fn,enabled,active,tip)
    local action = id=="page1" and "tactics_home" or id=="cancel" and "tactics_return" or "ct"..key..id
    c:button(x,y,w,27,label,{key=action,on=function() fn() render() end,
      style=active and "primary" or "plain",enabled=enabled~=false,tip=tip,size=0.84})
  end
  for i,label in ipairs(sections) do
    button("page"..i,9+(i-1)*116,112,label,function() d.page=i d.drag,d.over=nil,nil end,true,d.page==i)
  end
  y=y+34
  if p.advanced and p.advanced.live and (d.page==1 or (d.page==2 and not d.edit)) then
    local live=require("lib.strategy").decode(p.advanced.live)
    if live then
      button("profiles",9,280,"Choose strategy & profile",function()
        Advanced.open(d,p.advanced,p.rev)
        d.pro.page=6 d.pro.fromQuick=true
      end,not d.dirty and p.advanced.kit~=nil,not live.enabled)
      button("advanced",294,289,live.enabled and "Edit Advanced rules" or "Advanced editor",
        function() Advanced.open(d,p.advanced,p.rev) end,not d.dirty,true)
      y=y+34
      if live.enabled then text("Quick gambits are paused. Basics and safety rules still apply.",S.GOLD) end
    end
  end
  if d.dirty then text(stale and "Partner changed. Reload before applying a new draft." or
     "Draft only. Apply or discard in Gambits before changing Basics or sets.",S.WARN) end
  if d.page==1 then
    if not e.known:find("c") and e.kits:find("c") then
      text("Routine Cure is on standby until this partner takes the healing role.",S.WARN)
    end
    if e.closer==1 then text("Selected to close your skillchains when a suitable weapon skill is ready.",S.BOND) end
    if e.chosen and e.chosen>0 then text("At last refresh, gambit "..e.chosen.." influenced the fight.",S.GOLD) end
    return y,false
  end
  local problem=T.validate(d.rows,e.kits) or T.warning(d.rows)
  local function changed()
    local x,z=T.pack(d.rows)
    d.dirty=x~=e.ga or z~=e.gb
    d.error,d.edit=nil,nil
    d.cursor=math.max(1,math.min(#d.rows,d.cursor))
  end
  if d.page==2 then
    if locked then text("Read only during combat or while this partner is down.",S.WARN) end
    local can=not locked and not stale
    d.movable=can
    if not can then d.drag,d.over=nil,nil end
    if d.edit then
      text("Choose a condition and response for row "..d.edit..". Only this partner's options appear.")
      local x=9
      for _,g in ipairs(groups) do
        if #matches(e.kits,g[1])>0 then
          button("group"..g[1],x,112,g[2],function() d.group=g[1] d.start=1 end,true,d.group==g[1])
          x=x+116
        end
      end
      y=y+32
      local choices=matches(e.kits,d.group)
      for i=d.start,math.min(d.start+5,#choices) do
        local id=choices[i]
        local r=T.rules[id]
        local available=e.known:find(r.kit,1,true)~=nil
        button("pick"..id,9,574,r.label..(available and "" or " (unavailable)"),function()
          local before=d.rows[d.edit]
          d.rows[d.edit]=id
          d.error=T.validate(d.rows,e.kits)
          if d.error then d.rows[d.edit]=before return end
          d.cursor=d.edit
          changed()
        end,can and available,d.rows[d.edit]==id)
        y=y+30
      end
      button("cancel",9,164,"Back to list",function() d.edit,d.error=nil,nil end)
      button("prev",287,142,"Previous",function() d.start=d.start-6 end,d.start>1)
      button("next",436,147,"Next",function() d.start=d.start+6 end,d.start+5<=#choices)
      y=y+34
      text(d.error or "Job, level, support job and current role still determine what can be cast.",d.error and S.WARN)
      return y,true
    end
    text("Start with a preset or add a gambit. First match per type wins. Job safety stays on.")
    for i,item in ipairs(T.styles) do
      button("style"..i,9+(i-1)*145,140,item[1],function()
        d.rows=T.style(i,e.known) d.cursor=1 changed()
      end,can,false,"Preview this set in the list. Apply only when ready.")
    end
    y=y+34
    local function edit(i)
      d.edit,d.start=i,1
      d.group=d.rows[i] and T.rules[d.rows[i]].group or "tp"
      for pos,id in ipairs(matches(e.kits,d.group)) do
        if id==d.rows[i] then d.start=1+6*math.floor((pos-1)/6) break end
      end
    end
    d.top=y
    for i,id in ipairs(d.rows) do
      local r=T.rules[id]
      local suffix=e.known:find(r.kit,1,true) and "" or " (inactive)"
      button("row"..i,9,574,i.."    "..r.label..suffix,function() d.cursor=i end,true,(d.over or d.cursor)==i,"Drag to reorder or select a row and choose Move up or Move down.")
      y=y+30
    end
    if #d.rows==0 then text("Using job behavior. You can add up to eight gambits.",S.BOND) end
    local i=d.cursor
    local function move(j)
      d.rows[i],d.rows[j]=d.rows[j],d.rows[i] d.cursor=j changed()
    end
    button("add",9,112,"Add",function() edit(#d.rows+1) end,can and #d.rows<T.max)
    button("edit",125,112,"Edit",function() edit(i) end,can and d.rows[i]~=nil)
    button("up",241,112,"Move up",function() move(i-1) end,can and i>1)
    button("down",357,112,"Move down",function() move(i+1) end,can and i<#d.rows)
    button("remove",473,110,"Remove",function() table.remove(d.rows,i) changed() end,can and #d.rows>0)
    y=y+34
    if problem then text(problem,S.WARN) end
    button("apply",9,183,"Apply gambits",function() send(command("order",("%08d%08d"):format(a,b)),0) end,can and d.dirty and not problem,true)
    button("reload",199,183,stale and "Reload" or "Discard draft",refresh,d.dirty or stale)
    button("undo",389,194,"Undo last change",function() send(command("undo",1),0) end,can and not d.dirty and p.undo==1)
    y=y+34
    text("Allow returns control to the job. It never overrides safety, orders or a hard reserve.")
  elseif d.page==3 then
    for i,s in ipairs(scenes) do
      button("scene"..i,9+(i-1)*116,112,s[1],function() d.scene=i d.custom=nil end,true,i==d.scene)
    end
    y=y+36
    local s=d.custom or scenes[d.scene]
    text(("Foe %d%% HP    You %d%%    Party low %d%%    Partner %d TP / %d%% MP"):format(s.hp,s.owner,s.party,s.tp,s.mp),S.GOLD)
    if not d.custom then text(notes[d.scene]) end
    local function alter(field,choices)
      local nextState={}
      for k,v in pairs(s) do nextState[k]=v end
      local value=choices[1]
      for _,n in ipairs(choices) do if n>s[field] then value=n break end end
      nextState[field]=value
      d.custom=nextState
    end
    local function toggle(field)
      local nextState={}
      for k,v in pairs(s) do nextState[k]=v end
      nextState[field]=not s[field]
      if field=="burst" then nextState.window=false end
      if field=="window" then nextState.burst=false end
      d.custom=nextState
    end
    local hp={5,10,15,20,25,30,35,40,45,50,55,60,65,70,75,80,85,90,95,100}
    for i,v in ipairs({{"hp","Foe HP"},{"owner","Your HP"},{"party","Party HP"},{"mp","MP"},{"tp","TP"}}) do
      button("stat"..i,9+(i-1)*116,112,v[2].." "..s[v[1]]..(i==5 and "" or "%"),
        function() alter(v[1],i==5 and {0,500,1000,1500,2000,2500,3000} or hp) end,true,false,"Cycle sample values. Select a scene above to reset.")
    end
    y=y+32
    local x=9
    for _,v in ipairs({{"ready","Owner ready"},{"window","Chain"},{"burst","Burst"},{"cast","Cast","d"},{"buff","Buff","d"},
      {"silence","Silence","s"},{"paralysis","Paralysis","p"},{"poison","Poison","a"}}) do
      if not v[3] or e.kits:find(v[3],1,true) then
        if x>473 then x=9 y=y+32 end
        button("flag"..v[1],x,110,v[2],function() toggle(v[1]) end,true,s[v[1]],"Toggle this situation for the sample fight.")
        x=x+116
      end
    end
    y=y+34
    if s.party<30 then text("Emergency care may take priority over the routine rules below.",S.WARN) end
    if problem then text(problem,S.WARN) end
    local rows={}
    for i,id in ipairs(d.rows) do rows[i]=id end
    local result=T.decide(rows,s)
    -- Preserve the original source row while skipping spells this partner has not learned.
    if result.index.care and not e.known:find(T.rules[rows[result.index.care]].kit,1,true) then
      result.index.care=nil
      for i,id in ipairs(rows) do
        local r=T.rules[id]
        if r.group=="care" and e.known:find(r.kit,1,true) and r.test(s) then result.index.care=i break end
      end
    end
    for _,g in ipairs(groups) do
      if #matches(e.kits,g[1])>0 then
        local i=result.index[g[1]]
        local r=i and T.rules[rows[i]]
        local also={}
        for j,id in ipairs(rows) do
          local other=T.rules[id]
          if i and j>i and other.group==g[1] and e.known:find(other.kit,1,true) and other.test(s) then
            also[#also+1]="#"..j
          end
        end
        local suffix=#also>0 and ("    before "..table.concat(also,", ")) or ""
        text(g[2].."   "..(r and ("#"..i.."  "..r.label..suffix) or "Job rules"),r and S.BOND)
        if r and not e.known:find(r.kit,1,true) then text("This spell is currently unavailable.",S.WARN) end
      end
    end
    if p.ws>0 and s.hp<p.ws then text("Basics still holds weapon skills at this enemy HP.",S.WARN) end
    if p.mp>0 and s.mp<p.mp then text("Basics still holds offensive magic at this MP level.",S.WARN) end
    if p.why=="order" then text("A direct order is active and overrides these preferences.",S.WARN) end
    text("Sample only. Range, recasts, job rules and emergency actions still apply.")
  elseif d.page==4 then
    text("Stores applied gambits and Basics for this partner. Memories stay separate.")
    for i=1,3 do
      local full=math.floor(e.sets/2^(i-1))%2==1
      local label="Set "..i
      local saved,brief=savedSet(p.saved and p.saved["set"..i])
      button("inspect"..i,9,165,label..(saved and ("   "..#saved.." gambits") or (full and "   Saved" or "   Empty")),
        function() if d.inspect==i then d.inspect=nil else d.inspect=i end end,saved~=nil,d.inspect==i,"Preview before loading.")
      local can=not locked and not d.dirty
      button("store"..i,181,130,full and "Replace" or "Save",function()
        if full then confirm("Overwrite "..k.name.."'s "..label.."?","Replace",command("store",i),0)
        else send(command("store",i),0) end
      end,can)
      button("load"..i,318,130,"Load",function() send(command("load",i),0) end,can and full)
      button("erase"..i,455,128,"Erase",function()
        confirm("Erase "..k.name.."'s "..label.."? Active tactics stay.","Erase",command("erase",i),0)
      end,can and full)
      y=y+35
      if d.inspect==i and saved then
        text(brief,S.GOLD)
        for pos,id in ipairs(saved) do text(pos.."    "..T.rules[id].label) end
      end
    end
    text("Undo change in Basics restores the previous active tactics after loading.")
  else
    button("fight",9,183,"Latest fight",function() d.report="F" end,true,d.report=="F")
    button("session",199,183,"Session",function() d.report="S" end,true,d.report=="S")
    button("chat",389,194,"Full party in chat",function()
      send(d.report=="S" and "!companion report session" or "!companion report",0,true)
    end)
    y=y+36
    local a=p[d.report]
    if a then
      text(("Damage %d     Healing %d     Falls %d"):format(a.dmg,a.heal,a.falls),S.GOLD)
      text(("Weapon skills %d     Skillchains %d     Bursts %d"):format(a.skills,a.chains,a.bursts),S.BOND)
      text("Last activity "..a.age.."s before refresh. Totals belong to this map process.")
    else text("No recorded activity for this partner here.") end
    if not p.advanced or p.advanced.mute2~="1" then
      text(advice(k,model,a),S.GOLD)
      text("Suggestions never change your settings.")
    end
  end
  return y,true
end
return M
