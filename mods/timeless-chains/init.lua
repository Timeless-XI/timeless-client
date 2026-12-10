-- Timeless Chains: the weapon skills that finish a skillchain, while there is one to finish.
--
-- In the spirit of Ashita's Chains (Ivaar's Skillchains): when you, your party or your companions land a weapon
-- skill (or a skillchain) on your target, a small window lists the weapon skills you have that continue it, with the
-- chain each one makes, and a clock: wait while the window isn't open yet (3 s), then the seconds left to close it.
-- It shows only while one of your weapon skills applies, and goes away when the chain ends or nothing of yours fits.
--
--   /chains          on or off
--   /chains test     a sample on your target (Liquefaction: what closes it)
--
-- The tracking and LandSandBoat's skill properties (lib/tracker.lua, lib/sc.lua, data/skillchains.txt) come from
-- vana-client's Skillchain Helper mod.

local SC = require("lib.sc")
local T = require("lib.tracker")

local WIN = "timeless_chains"
local MAX_ROWS = 6

local st = { made = false, shown = nil, open = false }

local function prefs()
  storage.character.chains = storage.character.chains or {}
  local p = storage.character.chains
  if p.enabled == nil then p.enabled = true end
  return p
end

local function level_tone(c)
  local l = SC.level(c)
  if l == 3 or l == 4 then return "text" end
  if l == 2 then return "gold" end
  return "bronze"
end

-- Our weapon skills with skillchain properties, and our TP.
local function me()
  local ms = T.members()
  return ms[1]
end

-- What the window shows now, or nil: the resonance on our target and the weapon skills of ours that close it.
local function view()
  if not prefs().enabled then return nil end
  local focus = game.player().target
  local r = focus and T.on[focus]
  if not r or T.left(r) <= 0 then return nil end
  local mine = me()
  if not mine or #mine.skills == 0 then return nil end
  local closers = T.closers({ mine }, r)
  if #closers == 0 then return nil end
  local e = game.entity(focus)
  local props = {}
  for _, p in ipairs(r.props) do
    if p ~= 0 then props[#props + 1] = p end
  end
  local list = {}
  for i = 1, math.min(MAX_ROWS, #closers) do
    local c = closers[i]
    list[#list + 1] = { skill = T.name(c[2]), chain = c[3] }
  end
  return { mob = e and e.name or "", chain = r.chain, props = props, age = T.age(r), left = T.left(r), life = r.life,
    tp = mine.tp or 0, closers = list, more = #closers - #list }
end

-- The window's lines: the clock, what is open on the monster, the bar, then each weapon skill and its chain.
local function lines_of(v)
  local out = {}
  local waiting = v.age < T.WAIT
  local clock
  if waiting then
    clock = { text = ("wait %.1f s"):format(T.WAIT - v.age), tone = "muted" }
  else
    clock = { text = ("%.1f s"):format(math.max(0, v.left)), tone = v.left < 2 and { 0xe0, 0x60, 0x50, 0xff } or "gold",
      strong = true }
  end
  out[#out + 1] = { spans = { { text = v.mob, tone = "muted" } }, right = clock }
  if v.chain then
    out[#out + 1] = { spans = { { text = "Skillchain: ", tone = "gold", strong = true },
      { text = SC.NAMES[v.chain], tone = level_tone(v.chain), strong = true, elements = SC.elements(v.chain) } } }
  else
    local names = {}
    for _, p in ipairs(v.props) do names[#names + 1] = SC.NAMES[p] end
    out[#out + 1] = { text = "Open: " .. table.concat(names, " \u{b7} "), strong = true }
  end
  local f = waiting and v.age / T.WAIT or v.left / math.max(v.life - T.WAIT, 0.1)
  out[#out + 1] = { bar = math.max(0, math.min(1, f)), tone = waiting and "muted" or "gold", gap = 4 }
  local ready = v.tp >= 1000
  for _, c in ipairs(v.closers) do
    out[#out + 1] = {
      spans = { { text = c.skill, tone = ready and "text" or "muted", strong = ready } },
      right = { text = SC.NAMES[c.chain], tone = ready and level_tone(c.chain) or "muted", elements = SC.elements(c.chain) },
    }
  end
  if v.more > 0 then out[#out + 1] = { text = ("and %d more"):format(v.more), tone = "muted" } end
  if not ready then out[#out + 1] = { text = ("TP %d: 1000 to use them"):format(v.tp), tone = "muted", gap = 3 } end
  return out
end

local function close()
  if st.open then ui.close(WIN) end
  st.open, st.shown = false, nil
end

local function refresh()
  T.tick()
  local ok, v = pcall(view)
  if not ok or not v then
    close()
    return
  end
  local lines = lines_of(v)
  local key = json.encode(lines)
  if not st.made then
    ui.window(WIN, { title = "Skillchain", width = 230, hud = true, fit = true,
      elements = { { type = "lines", id = "view", lines = lines } } })
    st.made = true
  elseif key ~= st.shown then
    ui.update(WIN, "view", { lines = lines })
  end
  if not st.open then ui.open(WIN) end
  st.open, st.shown = true, key
end

events.on("action", function(a) T.on_action(a) end)
timer.every(0.1, refresh)

local function command(args)
  local a = (type(args) == "table" and args[1] or args or ""):lower():match("^%s*(%S*)")
  local p = prefs()
  if a == "test" then
    local t = game.player().target
    if not t then print("Chains: target a monster first.") return end
    -- Liquefaction (3), opened by us a moment ago.
    T.on[t] = { props = { 3, 0, 0 }, start = os.clock() - 1, life = T.LIFE, links = 0, by = game.player().id,
      skill = { kind = "weapon", id = 33 } }
    p.enabled = true
    print("Chains: a sample Liquefaction on your target.")
  elseif a == "on" or a == "off" or a == "" then
    if a == "" then p.enabled = not p.enabled else p.enabled = (a == "on") end
    print("Chains " .. (p.enabled and "on: the weapon skills that finish a skillchain show while there is one."
      or "off. /chains turns them back on."))
  else
    print("Chains: /chains [on | off | test]")
    return
  end
  storage.save()
  refresh()
end
commands.register("chains", command)

-- The Timeless menu's card.
mods.provide("timeless_menu", function()
  local p = prefs()
  return {
    title = "Chains",
    desc = "The weapon skills that finish a skillchain on your target, with the seconds left to use them.",
    category = "Combat",
    order = 36,
    open = "//chains test",
    buttons = {
      { label = p.enabled and "Turn off" or "Turn on", command = "//chains", tip = "Chains on or off." },
      { label = "Test", command = "//chains test", tip = "A sample skillchain on your target." },
    },
  }
end)
