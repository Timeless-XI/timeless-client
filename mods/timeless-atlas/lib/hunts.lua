-- Character-local, from confirmed killer events only. A pool roll is not a lot win.
local H = {}
local function data()
  local t = storage.character
  t.hunts = t.hunts or {stars={}, tally={}, recent={}}
  return t.hunts
end

function H.starred(id) return data().stars[tostring(id)] ~= nil end
function H.star(i)
  local t, k = data(), tostring(i.id)
  if t.stars[k] then t.stars[k]=nil
  else t.stars[k]={id=i.id,zone=i.zone,name=i.name} end
  storage.save()
end

function H.record(line)
  local id,stamp,zone,name=line:match("^NA1|J|(%d+)|(%d+)|(%d+)|([^|]+)$")
  local t=data()
  if id then
    for _,r in ipairs(t.recent) do
      if r.id==tonumber(id) and r.stamp==stamp then return false end
    end
    t.tally[id]=(t.tally[id] or 0)+1
    table.insert(t.recent,1,{id=tonumber(id),stamp=stamp,zone=tonumber(zone),name=name,items={}})
    if #t.recent>40 then table.remove(t.recent) end
    return true
  end
  local item
  id,stamp,item=line:match("^NA1|L|(%d+)|(%d+)|(%d+)$")
  if not item then return false end
  for _,r in ipairs(t.recent) do
    if r.id==tonumber(id) and r.stamp==stamp and #r.items<32 then
      table.insert(r.items,tonumber(item))
      return true
    end
  end
  return false
end

function H.draw(c,x,y,w,A)
  local stars=A.shelf=="Favorites"
  local t=data()
  local list={}
  for _,v in pairs(stars and t.stars or t.recent) do
    list[#list+1]={v=v,region=(mod.hunt_region and mod.hunt_region(v.zone)) or A.zone_name(v.zone)}
  end
  table.sort(list,function(a,b)
    if a.region~=b.region then return a.region<b.region end
    if not stars and a.v.stamp~=b.v.stamp then return tonumber(a.v.stamp)>tonumber(b.v.stamp) end
    return a.v.name<b.v.name
  end)
  y=c:heading(x,y,w,A.shelf)
  y=c:para(x,y,w,stars and "Select a favorite to check its live status." or
    "Last 40 finishing blows on this character. Drops went to the pool. Winning a lot is separate.",{size=.9})+6
  if #list==0 then
    return c:para(x,y,w,stars and "Open a monster and select Favorite to save it here." or "Your next recorded victory will appear here.",{})
  end
  local group
  for _,row in ipairs(list) do
    local v=row.v
    if row.region~=group then group=row.region; y=c:heading(x,y,w,group) end
    local total=t.tally[tostring(v.id)] or 0
    local label=v.name.."  ·  "..A.zone_name(v.zone)
    c:button(x,y,w,26,label,{key="hunt"..v.id..(v.stamp or ""),on=function() A.pick(v.id) end})
    y=y+29
    if not stars then
      local items={}
      for _,it in ipairs(v.items) do items[#items+1]=A.item_name(it) end
      local date=os.date and os.date("%b %d, %H:%M",tonumber(v.stamp)) or ""
      y=c:para(x,y,w,("%s  ·  %d total  ·  %s"):format(date,total,#items>0 and table.concat(items,", ") or "No drops recorded"),{size=.85})+5
    end
  end
  return y
end
return H
