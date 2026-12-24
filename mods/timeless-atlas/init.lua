-- Timeless NM Atlas: every notorious monster of the open world, on the Timeless menu.
--
-- Search by name, by drop or family; filter to the ones up now, the ones in your zone or a
-- level band. Pick one to see its interactive model (Timeless XI client build 6 and up), where it lives, its level
-- and family, how it spawns (a timer, the items to trade at its ???), whether it is up or
-- how long until it can spawn, what it is weak to (elements, enfeebles, immunities, damage types) and what it drops,
-- with each item's chance.
--
-- It asks the server with a packet (not chat) and the answers are taken out of the chat log. Needs the server's
-- nm_atlas module.

local action = require("lib.action")
local protocol = require("lib.protocol")
local atlas = require("lib.atlas")

local hunts=require("lib.hunts")
local inbox={}
local REFRESH = 4

local model = protocol.new_model()
local st = { queue = {} }

local function ask(text)
  -- One list question at a time in the queue (the newest search wins)
  if text:sub(1, 9) == "na list2 " then
    if not st.last_info then st.last_info = os.clock() end
    for i = #st.queue, 1, -1 do
      if st.queue[i]:sub(1, 9) == "na list2 " then table.remove(st.queue, i) end
    end
  end
  if text:match("^na info ") then
    for n=#st.queue,1,-1 do
      if st.queue[n]:match("^na info ") then table.remove(st.queue,n) end
    end
  end
  st.queue[#st.queue + 1] = text
end

atlas.setup(model)
atlas.ask = ask
atlas.on_forget = function() st.queue, st.checked, st.watching = {}, nil, nil end

filters.chat(function(text)
  if type(text) ~= "string" then return nil end
  local line = protocol.extract(text)
  if not line then return nil end
  if line:match("^NA1|[JL]|") and text:sub(1,4)=="NA1|" then
    if #inbox<100 then inbox[#inbox+1]=line end
    return false
  end
  if not ui.is_open(atlas.WIN) then return false end -- a late answer after closing: hidden, not kept
  local what = protocol.feed(model, line, os.clock())
  -- Chat filters run outside the game-state loan. Resolve zones, Journal
  -- capabilities and history on the next timer frame, never in the filter.
  if what == "list" then atlas.received() end
  if what == "list" or what == "info" then st.dirty = true end
  return false
end)

-- Opened from the Timeless menu's card (and a key, if you set one)
commands.register("nmatlas", function(arg)
  local id = tonumber(arg or "")
  if id and id > 0 and id % 1 == 0 and id <= 2147483647 then
    if not ui.is_open(atlas.WIN) then atlas.toggle() end
    atlas.pick(id)
  else
    atlas.toggle()
  end
end)

local bound
local function apply_key()
  if bound then pcall(binds.unset, bound) bound = nil end
  local ok, key = pcall(settings.get, "key_atlas")
  if ok and type(key) == "string" and key ~= "" and pcall(binds.set, key, atlas.toggle) then bound = key end
end
apply_key()
events.on("settings_changed", apply_key)

mods.provide("timeless_menu", function()
  return {
    title = "NM Atlas",
    order = 17,
    open = "//nmatlas",
    desc = "Every notorious monster: whether it's up, how it spawns, what it's weak to and what it drops. Search by name or item.",
  }
end)

local function subscribe()
  st.subscribe=3
end
events.on("zone_change",subscribe)
events.on("login",function() inbox={};subscribe() end)
if mod.hunt_region then subscribe() end
timer.every(0.1, function()
  if st.subscribe then
    st.subscribe=st.subscribe-1
    if st.subscribe==0 then st.subscribe=nil;ask("na history") end
  end
  if #inbox>0 then
    local changed=false
    for _,line in ipairs(inbox) do changed=hunts.record(line) or changed end
    inbox={}
    if changed then storage.save();st.dirty=true end
  end
  -- Closed with nothing to send: nothing to do
  if #st.queue == 0 and not atlas.state.typed_at and not ui.is_open(atlas.WIN) then return end
  local t = os.clock()
  -- A search typed: asked a moment after the last key
  if atlas.state.typed_at and t - atlas.state.typed_at >= 0.35 then
    atlas.state.typed_at = nil
    atlas.refresh()
  end
  -- Fresh statuses while the window is open
  if ui.is_open(atlas.WIN) then
    if st.dirty then
      st.dirty = false
      atlas.resolve()
      if model.info and atlas.inspect == model.info.id then
        atlas.inspect = nil
        atlas.remember("seen", model.info)
      end
      st.last_draw = t
      atlas.render()
    end
    -- Keep compact claim updates independent of full page refreshes.
    local id, i = atlas.state.selected, model.info
    if st.watching ~= id then
      for k = #st.queue, 1, -1 do
        if st.queue[k]:match("^na watch ") then table.remove(st.queue,k) end
      end
      st.checked, st.watching = t, id
    end
    if t - (st.last_info or 0) >= REFRESH then
      st.last_info=t
      if model.list.total==0 then ask(atlas.list_query()) end
      if id then
        ask((i and i.id == id and "na watch " or "na info ") .. id)
        st.checked = t
      end
    elseif id and i and i.id == id and #st.queue == 0 and t - (st.checked or -10) >= 0.25 then
      ask("na watch " .. id)
      st.checked = t
    end
    if #st.queue==0 and not atlas.state.typed_at then atlas.fetch() end
    -- The countdowns tick every second
    if t - (st.last_draw or 0) >= 1 then
      st.last_draw = t
      atlas.render()
    end
  end
  if #st.queue > 0 then pcall(action.send, table.remove(st.queue, 1)) end
end)
