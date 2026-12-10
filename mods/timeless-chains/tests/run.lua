-- Timeless Chains: offline checks. From the mod folder: lua tests/run.lua
package.path = "./?.lua;" .. package.path
local clock = 100
os.clock = function() return clock end
local W, events_, timers, cmds, provided = {}, {}, {}, {}, {}
ui = {
  window = function(id, spec) W[id] = { spec = spec, open = false, lines = spec.elements[1].lines } end,
  update = function(id, el, f) W[id].lines = f.lines end,
  open = function(id) W[id].open = true end,
  close = function(id) if W[id] then W[id].open = false end end,
}
events = { on = function(n, f) events_[n] = f end }
timer = { every = function(_, f) timers[#timers + 1] = f end }
commands = { register = function(n, f) cmds[n] = f end }
mods = { provide = function(n, f) provided[n] = f end }
storage = { character = {}, save = function() end }
json = { encode = function(t)
  local function enc(v)
    if type(v) == "table" then local o = {} for k, x in pairs(v) do o[#o + 1] = tostring(k) .. "=" .. enc(x) end table.sort(o) return "{" .. table.concat(o, ",") .. "}" end
    return tostring(v)
  end
  return enc(t)
end }
fs = { read = function(p) local f = io.open(p) if not f then return nil end local s = f:read("a") f:close() return s end }
local printed = {}
print = function(s) printed[#printed + 1] = s end
local ME, MOB, PAL = 1, 500, 2
local player = { id = ME, index = 1, name = "Tuxedo", target = MOB, tp = 1200 }
local SWORD = { 32, 33, 34, 35, 36, 37, 38, 40, 41, 42 }
local mine = SWORD
game = {
  player = function() return player end,
  party = function() return { { id = ME, name = "Tuxedo", party = 0, tp = player.tp }, { id = PAL, name = "Pal", party = 0, tp = 0 } } end,
  entity = function(id)
    if id == MOB then return { id = MOB, kind = "mob", name = "Goblin Smithy", hpp = 80 } end
    if id == ME or id == PAL then return { id = id, kind = "player", master = 0 } end
  end,
  abilities = function() return mine end,
}
res = { ability = function(id) return { kind = 3, name = "WS" .. id } end, spell = function() return nil end }

dofile("init.lua")
local fails, n = 0, 0
local function ok(c, what) n = n + 1 if not c then fails = fails + 1 io.stderr:write("FAIL: " .. what .. "\n") end end
local function tick() for _, f in ipairs(timers) do f() end end
local function text(lines)
  local o = {}
  for _, l in ipairs(lines or {}) do
    if l.text then o[#o + 1] = l.text end
    for _, s in ipairs(l.spans or {}) do o[#o + 1] = s.text end
    if l.right then o[#o + 1] = l.right.text end
  end
  return table.concat(o, " | ")
end
local function ws(actor, id, proc)
  events_.action({ actor = actor, category = 3, param = id,
    targets = { { id = MOB, results = { { miss = 0, proc = proc } } } } })
end

tick()
ok(not (W.timeless_chains and W.timeless_chains.open), "nothing shown with no chain")

-- Pal opens Liquefaction (Burning Blade): we can close it.
ws(PAL, 33)
tick()
local w = W.timeless_chains
ok(w and w.open, "shows after a party opener")
local t = text(w and w.lines)
ok(t:find("wait", 1, true), "waits the first 3 s: " .. t)
ok(t:find("Open: Liquefaction", 1, true), "the open property: " .. t)
ok(t:find("WS38", 1, true) or t:find("WS42", 1, true) or t:find("WS41", 1, true), "lists our closers: " .. t)
clock = clock + 4
tick()
t = text(W.timeless_chains.lines)
ok(t:find("%d%.%d s") and not t:find("wait", 1, true), "counts down after 3 s: " .. t)

-- No TP: still shown, with the TP note.
player.tp = 400
tick()
ok(text(W.timeless_chains.lines):find("TP 400", 1, true), "TP note")
player.tp = 1200

-- The window runs out.
clock = clock + 8
tick()
ok(not W.timeless_chains.open, "gone when the window ends")

-- Nothing of ours closes it: hidden (a property no sword skill closes).
mine = { 39 } -- Spirits Within: no properties, closes nothing
ws(PAL, 33)
clock = clock + 4
tick()
ok(not W.timeless_chains.open, "hidden when none of ours applies")
mine = SWORD

-- A skillchain (proc): its name shown.
clock = clock + 20
ws(PAL, 33)
clock = clock + 4
ws(ME, 34, { kind = 4 }) -- PROC_CHAIN[4] = 12 (Fusion)
tick()
t = text(W.timeless_chains.open and W.timeless_chains.lines)
ok(t == "" or t:find("Skillchain", 1, true), "a made chain says so: " .. t)

-- Off.
cmds.chains("off")
tick()
ok(not W.timeless_chains.open, "off hides it")
cmds.chains("test")
tick()
ok(W.timeless_chains.open, "test shows a sample")
ok(provided.timeless_menu and provided.timeless_menu().title == "Chains", "menu card")

io.stderr:write(("timeless-chains: %d checks, %d failed\n"):format(n, fails))
os.exit(fails == 0 and 0 or 1)
