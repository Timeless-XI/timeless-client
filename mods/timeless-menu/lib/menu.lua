-- Timeless Menu's window: the Timeless XI mods by category (Pinned, Companions, World, Combat, Crafting & Shops,
-- Games, Other), each a compact row (what it does, Open and its tab buttons), and the server's commands.
--
-- The cards come from the mods themselves: a loaded mod that offers "timeless_menu" (mods.provide) gives its card(s)
-- when the menu draws, so a new mod shows up here without a change to the menu. The Timeless XI mods the menu knows
-- also get a card when they are installed but not running (with Load) or not installed yet.

local S = require("lib.style")
local Canvas = require("lib.canvas")

local M = {}

M.WIN = "timeless_menu"
M.WIDTH = 720
local CW = 696

-- The Timeless XI mods: their cards when they aren't running to give their own.
M.KNOWN = {
  {
    id = "timeless-companions", order = 10,
    cards = {
      { title = "Companion Manager", open = "//cmgr", command = "/cmgr",
        desc = "Call, keep, save and set up your companions.",
        buttons = {
          { label = "Party", command = "//cmgr party" }, { label = "Call", command = "//cmgr call" },
          { label = "Kept", command = "//cmgr kept" }, { label = "Presets", command = "//cmgr presets" },
          { label = "Tactics", command = "//cmgr tactics" }, { label = "Settings", command = "//cmgr settings" },
        } },
      { title = "Companion View", open = "//cv", command = "/cv",
        desc = "Your companions' gear, stats and role." },
    },
  },
  {
    id = "timeless-journal", order = 20,
    cards = { { title = "Journal", open = "//ql", command = "/ql",
      desc = "Your missions and quests, and what to do next." } },
  },
  {
    id = "timeless-artisan", order = 44,
    cards = { { title = "Artisan", open = "//artisan", command = "/artisan", category = "Crafting & Shops",
      desc = "Recipes with your chances, favorites, today's guild items, a craft queue and your crafting storage.",
      buttons = {
        { label = "Recipes", command = "//artisan recipes" }, { label = "Favorites", command = "//artisan favorites" },
        { label = "Guilds", command = "//artisan guilds" }, { label = "Storage", command = "//artisan storage" },
        { label = "Queue", command = "//artisan queue" },
      } } },
  },
  {
    id = "timeless-gauges", order = 30,
    cards = { { title = "Job Gauges", open = "//gauges", command = "/gauges",
      desc = "Your job's own meters (Faith, Essence, Ki, Hot Streak...) on the screen's edge." } },
  },
}

-- The server's commands, said in /say; the answers come in chat.
M.SERVER = {
  { label = "Welcome", command = "/say !welcome", tip = "What Timeless XI adds, and where to start." },
  { label = "Companions", command = "/say !companion status", tip = "Your companions, bond and Star Shards." },
  { label = "Guild", command = "/say !guild", tip = "The Artisan Guild: your standing and its stock." },
  { label = "Expedition", command = "/say !expedition", tip = "The guild's gathering expeditions." },
  { label = "Dig", command = "/say !dig", tip = "Chocobo digging: your skill and today's finds." },
  { label = "Chocobo", command = "/say !chocobo", tip = "Your chocobo: training, color and whistle." },
  { label = "Sands of Time", command = "/say !sand offer", tip = "Reopen a pending Eternal Sand choice. The original timer still applies.",
    after = function() M.state.note = nil; M.toggle() end },
  { label = "Journal", command = "/say !journal", tip = "Your progress, in chat." },
}

M.state = { note = nil, note_at = 0 }

-- Runs a command line (set by init.lua; commands.run in the game).
M.run = function(line) commands.run(line) end

-- A card list from what a mod's "timeless_menu" gave: one card, or a list of them.
local function as_cards(v)
  if type(v) ~= "table" then return {} end
  if v.title then return { v } end
  local out = {}
  for _, c in ipairs(v.cards or v) do
    if type(c) == "table" and c.title then out[#out + 1] = c end
  end
  return out
end

-- Every mod's entry: { id, name, order, state = "running" | "off" | "missing", cards }.
function M.entries()
  local installed, running = {}, {}
  for _, m in ipairs(mods.installed()) do installed[m.id] = m end
  for _, m in ipairs(mods.list()) do running[m.id] = m end
  local out, seen = {}, {}
  -- Running mods that give their own cards (any mod, Timeless XI's or not)
  for id, m in pairs(running) do
    local gives = false
    for _, name in ipairs(m.provides or {}) do
      if name == "timeless_menu" then gives = true end
    end
    if gives and id ~= "timeless-menu" then
      local okc, v = pcall(mods.call, id, "timeless_menu")
      local cards = okc and as_cards(v) or {}
      if #cards > 0 then
        out[#out + 1] = { id = id, name = m.name, order = tonumber(cards[1].order) or 50, state = "running", cards = cards }
        seen[id] = true
      end
    end
  end
  -- Timeless XI's mods that didn't give one: running (an older version), off, or not installed
  for _, k in ipairs(M.KNOWN) do
    if not seen[k.id] then
      local state = running[k.id] and "running" or (installed[k.id] and "off" or "missing")
      out[#out + 1] = { id = k.id, name = installed[k.id] and installed[k.id].name or k.id, order = k.order,
        state = state, cards = k.cards }
    end
  end
  table.sort(out, function(a, b)
    if a.order ~= b.order then return a.order < b.order end
    return a.id < b.id
  end)
  return out
end

-----------------------------------
-- The layout: categories down the left, the chosen one's mods on the right as compact rows (title, one line of
-- what it does with the rest in its tip, Open and its tabs). A mod names its category in its card
-- (category = "Combat"); the menu knows Timeless XI's own; anything else goes under Other. Pin a mod (the star)
-- and it's also under Pinned, which opens first. The window keeps one height: its tallest category's.
-----------------------------------
M.CATEGORIES = {
  { key = "Pinned", tip = "Use Pin on a tool, then Move up to reorder favorites." },
  { key = "Recent", tip = "The last four tools opened here. Pin one to keep it." },
  { key = "Companions", tip = "Your companions." },
  { key = "World", tip = "The world around you: maps, towns, notorious monsters, your quests and fame." },
  { key = "Combat", tip = "In a fight: your gauges, enmity, monsters' moves and casts, Champions." },
  { key = "Crafting & Shops", tip = "Shops, crafting (Artisan) and Masterworks." },
  { key = "Games", tip = "Cardian and other games." },
  { key = "Other", tip = "Mods that don't name a category." },
  { key = "Server", tip = "The server's commands; the answers come in chat." },
}

-- Timeless XI's mods, by card title, for cards that don't say (older versions)
M.CATEGORY_OF = {
  ["Companion Manager"] = "Companions", ["Companion View"] = "Companions",
  ["World Map"] = "World", ["Town"] = "World", ["NM Atlas"] = "World", ["Journal"] = "World", ["Reputation"] = "World",
  ["Job Gauges"] = "Combat", ["Enmity"] = "Combat", ["Telegraphs"] = "Combat", ["Champions"] = "Combat", ["Cast Bars"] = "Combat",
  ["Shops"] = "Crafting & Shops", ["Masterworks"] = "Crafting & Shops", ["Artisan"] = "Crafting & Shops",
  ["Timeless Tarot"] = "Games", ["Cardian"] = "Games",
}

local SIDE = 150  -- the categories' column
local GAP = 12
local RX = SIDE + GAP
local RW = CW - RX
local PAD = 10
local BH = 24 -- button height

local function prefs()
  storage.account.menu = storage.account.menu or {}
  local p = storage.account.menu
  p.recent = p.recent or {}
  p.order = p.order or {}
  p.pinned = p.pinned or {}
  return p
end
M.prefs = prefs

local function remember(title)
  if not title then return end
  local recent = prefs().recent
  for i = #recent, 1, -1 do
    if recent[i] == title then table.remove(recent, i) end
  end
  table.insert(recent, 1, title)
  while #recent > 4 do table.remove(recent) end
  pcall(storage.save)
end
M.remember = remember

local function category(card)
  local c = card.category or M.CATEGORY_OF[card.title]
  for _, k in ipairs(M.CATEGORIES) do
    if k.key == c and c ~= "Recent" and c ~= "Pinned" and c ~= "Server" then return c end
  end
  return "Other"
end
M.category = category

-- Every card with its entry, by category: { [category] = { { card, entry }, ... } }
function M.grouped()
  local out = {}
  for _, k in ipairs(M.CATEGORIES) do out[k.key] = {} end
  local by_title = {}
  local pinned = prefs().pinned
  -- Native tools have no Lua entry. Keep the same launch path in Recent and Pinned.
  for _,card in ipairs({
    {title="Angler's Almanac", open="/almanac", desc="Local waters, fishing conditions and your catch records."},
    {title="Adventurer's Journey", open="/journey", desc="Plan your next goal, equipment or craft."},
    {title="Getting Started", open="/gettingstarted", desc="Revisit the guided tour."},
  }) do
    by_title[card.title]={card=card,entry={state="running",id="native"}}
    if pinned[card.title] then table.insert(out.Pinned,by_title[card.title]) end
  end
  for _, entry in ipairs(M.entries()) do
    for _, card in ipairs(entry.cards) do
      table.insert(out[category(card)], { card = card, entry = entry })
      if entry.state == "running" then by_title[card.title] = { card = card, entry = entry } end
      if pinned[card.title] then table.insert(out.Pinned, { card = card, entry = entry }) end
    end
  end
  for _, title in ipairs(prefs().recent) do
    if by_title[title] then table.insert(out.Recent, by_title[title]) end
  end
  -- Keep the default order stable until a player moves a pin.
  if #prefs().order > 0 then
    local rank = {}
    for i, name in ipairs(prefs().order) do rank[name] = i end
    for i, it in ipairs(out.Pinned) do
      it.position = rank[it.card.title] or (#prefs().order + i)
    end
    table.sort(out.Pinned, function(a,b) return a.position < b.position end)
  end
  return out
end

local function button_w(it) return math.max(52, Canvas.measure(it.label, 0.85, it.primary) + 18) end

-- How many rows a row of buttons takes in w.
local function rows(items, w)
  if #items == 0 then return 0 end
  local cx, n = 0, 1
  for _, it in ipairs(items) do
    local bw = button_w(it)
    if cx > 0 and cx + bw > w then cx, n = 0, n + 1 end
    cx = cx + bw + 5
  end
  return n
end

-- A row of buttons from x, wrapping onto new rows. Returns the y below.
local launch
local function button_row(c, x, y, w, items, enabled, key, title)
  local cx, cy = x, y
  for i, it in ipairs(items) do
    local bw = button_w(it)
    if cx > x and cx + bw > x + w then
      cx, cy = x, cy + BH + 5
    end
    c:button(cx, cy, bw, BH, it.label, { style = it.primary and "primary" or "plain", enabled = enabled, tip = it.tip,
      bold = it.primary, size = 0.85, key = key .. i, on = function()
        if title and (it.primary or it.command:match("^//cmgr ") or it.command:match("^//artisan ") or it.command:match("^//ql ")) then
          launch(it.command,title)()
        elseif M.run(it.command) ~= false then
          remember(title)
        end
        if it.after then it.after() end
      end })
    cx = cx + bw + 5
  end
  return cy + BH
end

-- A card's buttons: Open and its own when the mod runs, Load when it's installed but off, none when it's missing.
local function card_items(card, entry)
  local items = {}
  if entry.state == "running" then
    if card.open then items[#items + 1] = { label = "Open", command = card.open, primary = true, tip = "Show or hide " .. card.title .. "." .. (card.command and ("\nShortcut: " .. card.command) or "") } end
    for _, b in ipairs(card.buttons or {}) do items[#items + 1] = b end
  elseif entry.state == "off" then
    items[1] = { label = "Load", primary = true, command = "/lua load " .. entry.id,
      tip = "Start " .. (entry.name or entry.id) .. " now.", after = function() M.state.refresh_at = os.clock() + 1 end }
  end
  return items
end

local function row_height(card, entry)
  local r = rows(card_items(card, entry), RW - PAD * 2)
  local h = PAD + 18 + 16
  if r > 0 then h = h + 6 + r * BH + (r - 1) * 5 end
  return h + PAD
end

local function draw_row(c, y, card, entry, n, favorites)
  local h = row_height(card, entry)
  local pewter = mod and mod.journal_sidebar and mod.journal_sidebar()
  c:card(RX, y, RW, h, pewter and {round=2,edge={107,120,146,145}} or nil)
  if pewter and favorites then
    c:line(RX+3,y+6,RX+3,y+h-6,{143,178,230,175},1)
  end
  local x, inner = RX + PAD, RW - PAD * 2
  local ty = y + PAD
  local p = prefs()
  local pinned = p.pinned[card.title]
  -- The pin: a small button at the right
  c:button(RX + RW - PAD - 46, ty - 2, 46, 20, pinned and "Pinned" or "Pin", { style = pinned and "primary" or "plain", size = 0.72,
    key = "pin" .. n, tip = pinned and "Take it out of Pinned." or "Keep this tool in Pinned.",
    on = function()
      p.pinned[card.title] = not pinned or nil
      if pinned then
        for i=#p.order,1,-1 do
          if p.order[i] == card.title then table.remove(p.order,i) end
        end
      end
      pcall(storage.save)
      M.render()
    end })
  local move = favorites and n > 1 and entry.state == "running"
  if move then
    c:button(RX+RW-PAD-122,ty-2,70,20,"Move up",{style="plain",size=0.72,key="up"..n,
      tip="Move this favorite one place higher.",on=function()
        local order={}
        for i,it in ipairs(favorites) do order[i]=it.card.title end
        order[n-1],order[n]=order[n],order[n-1]
        p.order=order
        pcall(storage.save)
        M.render()
      end})
  end
  local tw = c:text(x, ty, card.title, { bold = true, colour = entry.state == "running" and (pewter and {214,225,240,255} or S.GOLD) or S.MUTED, w = inner - (move and 130 or 120) })
  local right = ""
  if entry.state == "off" then right = "installed, not running"
  elseif entry.state == "missing" then right = "not installed yet" end
  c:text(RX + RW - PAD - 54, ty + 1, right, { size = 0.8, colour = S.FAINT, align = "right", w = inner - tw - 70 })
  -- What it does: one line here, all of it in the tip
  local desc = card.desc or ""
  local line = Canvas.fit(desc, inner, 0.85)
  c:region(x, ty + 18, inner, 16, { key = "desc" .. n, title = card.title, tip = line ~= desc and desc or nil })
  c:text(x, ty + 18, line, { size = 0.85, colour = S.MUTED, w = inner })
  local items = card_items(card, entry)
  if #items > 0 then button_row(c, x, ty + 40, inner, items, true, "c" .. n .. "_", entry.state == "running" and card.title) end
  return y + h + 6
end

-- The height of a category's list, to keep the window one size
local function list_height(list)
  local h = 0
  for _, it in ipairs(list) do h = h + row_height(it.card, it.entry) + 6 end
  return h
end

local function server_height()
  return 26 + rows(M.SERVER, RW) * (BH + 5) + 40
end

-- The category shown: the one picked; Pinned first when anything is pinned
function M.current(groups)
  local p = prefs()
  local cur = M.state.category or p.category
  if cur == nil or (cur ~= "Server" and #(groups[cur] or {}) == 0) then
    cur = #groups.Pinned > 0 and "Pinned" or "Companions"
    if #(groups[cur] or {}) == 0 then
      for _, k in ipairs(M.CATEGORIES) do
        if k.key ~= "Server" and #groups[k.key] > 0 then cur = k.key break end
      end
    end
  end
  return cur
end

-- Keep the symbols and names in sync with the client's tool_button module.
-- Only the built-in Almanac is independent of the installed mods.
local tools = {
  { "Almanac", "/almanac", "Angler's Almanac" },
  { "Artisan", "//artisan", "Timeless Artisan", "timeless-artisan" },
  { "Companions", "//cmgr", "Companion Manager", "timeless-companions" },
  { "Journal", "//ql", "Journal", "timeless-journal" },
}

local function symbol(c, x, y, name, ink)
  local function path(p)
    for i = 3, #p, 2 do c:line(x+p[i-2], y+p[i-1], x+p[i], y+p[i+1], ink, 1.6) end
  end
  if name == "Almanac" then
    path({-6,0, -1,-5, 5,-5, 10,0, 5,5, -1,5, -6,0, -10,-5, -10,5, -6,0})
    c:circle(x+5,y-1,1,ink)
  elseif name == "Artisan" then
    path({-4,-9, 4,-9})
    path({-2,-9, -2,-3, -8,7, -7,8, 7,8, 8,7, 2,-3, 2,-9})
    path({-5,2, 5,2})
  elseif name == "Companions" then
    for _, dx in ipairs({-5,5}) do
      c:circle(x+dx,y-4,3,ink,1.6)
      path({dx-5,7, dx-4,3, dx,1, dx+4,3, dx+5,7})
    end
  else
    path({0,-5, -4,-7, -9,-7, -9,6, -4,6, 0,8, 4,6, 9,6, 9,-7, 4,-7, 0,-5, 0,8})
  end
end

launch = function(line, title)
  return function()
    -- Transfer focus once. A late click on the old canvas cannot reopen it.
    if not ui.is_open(M.WIN) then return end
    ui.close(M.WIN)
    local ok, err = M.run(line)
    if ok ~= false then remember(title) end
    if ok == false then
      local denied = tostring(err):find("permission", 1, true)
      M.state.note = denied and "Allow Actions for Timeless Menu in Settings > Mods."
        or "Couldn’t open this shortcut. Check Settings > Mods."
      M.state.note_at = os.clock()
      M.open()
    end
  end
end

local function draw_tools(c, groups)
  local states = {}
  for _, list in pairs(groups) do
    for _, it in ipairs(list) do states[it.entry.id] = it.entry.state end
  end
  local w = (RW - 18) / 4
  for i, tool in ipairs(tools) do
    local label, cmd, title, id = table.unpack(tool)
    local x = RX + (i - 1) * (w + 6)
    local enabled = not id or states[id] == "running"
    local tip = enabled and (title .. "\nShortcut: " .. cmd:gsub("^//", "/"))
      or (states[id] == "off" and ("Choose Load on the " .. title .. " card.") or (title .. " isn't installed."))
    c:button(x, 0, w, 49, "", { key = "tool" .. i, style = "primary", enabled = enabled,
      tip = tip, on = enabled and launch(cmd, label == "Artisan" and label or title) or nil })
    symbol(c, x+w/2, 15, label, enabled and S.GOLD or S.FAINT)
    c:text(x+w/2, 28, label, { align = "center", size = 0.86, bold = true, colour = enabled and S.TEXT or S.FAINT, w = w-4 })
  end
end

function M.draw(c)
  local groups = M.grouped()
  local cur = M.current(groups)
  -- The categories: the ones with something in them (and Server)
  local y = 0
  local tallest = 0
  for i, k in ipairs(M.CATEGORIES) do
    local list = groups[k.key] or {}
    if k.key == "Server" or #list > 0 then
      local lit = k.key == cur
      c:button(0, y, SIDE, 30, k.key, { style = lit and "on" or "off", key = "cat" .. i, tip = k.tip,
        sub = nil, on = function()
          if lit then return end
          M.state.category = k.key
          local p = prefs()
          p.category = k.key
          pcall(storage.save)
          M.render()
        end })
      if k.key ~= "Server" then
        c:text(SIDE - 10, y + 7, tostring(#list), { size = 0.78, colour = lit and S.TEXT or S.FAINT, align = "right" })
      end
      y = y + 34
      tallest = math.max(tallest, k.key == "Server" and server_height() or list_height(list))
    end
  end
  for _, link in ipairs({
    { "Getting Started", "/gettingstarted", "getting_started" },
    { "Adventurer's Journey", "/journey", "journey" },
    { "Report a bug", "/bugreport", "report" },
  }) do
    c:button(0, y, SIDE, 30, link[1], { style = "plain", key = link[3],
      tip = "Shortcut: " .. (link[3] == "report" and "!bug" or link[2]), on = launch(link[2], link[3] ~= "report" and link[1]) })
    y = y + 34
  end
  if prefs().hidden then
    c:button(0, y, SIDE, 30, "Show hourglass", { style = "primary", key = "restore", on = M.show_button })
  else
    c:para(0, y + 6, SIDE, "Drag the hourglass to move it. Right-click to hide.", { size = 0.72, colour = S.FAINT })
  end
  draw_tools(c, groups)
  local ry = 56
  if cur == "Server" then
    ry = c:heading(RX, ry, RW, "Server", "answers come in chat")
    ry = button_row(c, RX, ry, RW, M.SERVER, true, "srv")
  else
    if cur == "Recent" then
      c:button(RX+RW-94,ry-1,94,19,"Clear recent",{style="plain",size=0.76,key="clear_recent",
        tip="Clear this account’s recent tools. Keep your pins.",on=function()
          prefs().recent={}
          M.state.category=nil
          prefs().category=nil
          pcall(storage.save)
          M.render()
        end})
      ry = c:heading(RX, ry, RW-102, cur, "last opened first")
    elseif cur == "Pinned" then
      ry = c:heading(RX, ry, RW, cur, "your favorites")
    end
    for n, it in ipairs(groups[cur] or {}) do
      ry = draw_row(c, ry, it.card, it.entry, n, cur == "Pinned" and groups.Pinned or nil)
    end
  end
  if M.state.note and os.clock() - M.state.note_at < 8 then
    c:text(RX, ry + 8, M.state.note, { size = 1, colour = S.TEXT, w = RW })
  end
  -- One height for every category, so the window doesn't jump about
  c:grow(math.max(tallest + 86, y + 60))
end

function M.setup()
  ui.window(M.WIN, {
    title = "Timeless Menu",
    width = M.WIDTH,
    help = "Select an icon or browse by category. Pin a favorite, use Move up to reorder it or revisit your last four tools in Recent.",
    elements = { { type = "canvas", id = "cards", w = CW, h = 200, draw = {} } },
  })
  Canvas.add(M.WIN, "cards", CW, M.draw)
  ui.on(M.WIN, function(win, e) Canvas.event(win, e) end)
end

function M.render()
  if ui.is_open(M.WIN) then Canvas.render(M.WIN, "cards") end
end

function M.is_open() return ui.is_open(M.WIN) end

function M.open()
  ui.open(M.WIN)
  M.render()
end

function M.toggle()
  if ui.is_open(M.WIN) then ui.close(M.WIN) else M.open() end
end

return M
