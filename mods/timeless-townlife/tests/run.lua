-- Timeless Town Life's tests: lua tests/run.lua (from the mod folder).

local H = dofile("tests/harness.lua")
local n = 0
local function ok(cond, what)
  n = n + 1
  if not cond then error("FAIL " .. what, 2) end
end

H.mod_id = "timeless-townlife"
H.settings = {}
H.player.pos = { x = -190, y = -6, z = -78 }
H.player.zone = 235
H.entities[17000301] = { id = 17000301, index = 301, name = "Ysolde", kind = "npc", pos = { x = -186.5, y = -6, z = -80 } }

dofile("init.lua")
local protocol = require("lib.protocol")
local world = require("lib.world")
local town = require("lib.town")

-- Asks the server ("tl on") soon after loading, and every 20 s
H.run(3)
local sent = H.take_sent()
ok(#sent == 1 and sent[1] == "tl on", "asks with tl on")
H.run(10)
ok(#H.take_sent() == 0, "not again at once")
H.run(11)
ok(H.take_sent()[1] == "tl on", "and again 20 s later")

-- The snapshot, hidden from chat
local snap = {
  "TL1|C|235|Bastok Markets",
  "TL1|L|1|-140.2,-4.0,-107.5|1", "TL1|L|2|-147.6,-4.0,-103.7|1",
  "TL1|S|1|smoke|-190.0,8.0,-147.0|0", "TL1|S|2|hammer|-190.0,2.0,-146.0|28", "TL1|S|3|crowd|-276.1,-13.6,-68.1|35",
  "TL1|T|news|The caravan from Jeuno reached Bastok Markets.",
  "TL1|T|here|Gustaberg Goods: Ysolde until 6:00, then Hrodgar.",
  "TL1|T|caravan|Daily: up the South Gustaberg road from 4:00, in the Markets 7:00-10:00.",
  "TL1|T|market|Market day is every Earthsday, 6:00-20:00.",
  "TL1|T|gossip|Ysolde: Three hundred gil, Hrodgar.",
  "TL1|E",
}
for _, l in ipairs(snap) do ok(H.line(l) == false, "feed line hidden: " .. l:sub(1, 12)) end
ok(H.line("Hrodgar : Have a look.") ~= false, "ordinary chat untouched")
local m = town.model
ok(m.zone == 235 and m.zone_name == "Bastok Markets", "zone")
ok(m.lamps[1] and m.lamps[2] and m.lamps[1].x == -140.2, "lamps lit")
ok(m.scenery[2].kind == "hammer" and m.scenery[2].range == 28, "scenery")
ok(#m.rows == 5, "town rows")

-- No glow sprites floating where no lamp post stands
H.run(0.3)
ok(H.draws.lamp1 == nil and H.draws.lamp1g == nil, "no sprite glows")

-- Sounds by distance: the hammer from 28 yalms is out of range at 68 yalms away; walk closer
ok(#H.sounds == 0, "no sounds far away")
H.player.pos = { x = -190, y = 2, z = -140 }
H.run(0.5)
ok(#H.sounds == 1 and H.sounds[1].path == "sounds/hammer.wav" and H.sounds[1].volume > 0.2, "hammering by the furnaces")
H.run(2)
ok(#H.sounds == 1, "not every frame")
H.run(4)
ok(#H.sounds == 2, "again after the sound's length")
H.settings.sounds = false
H.run(10)
ok(#H.sounds == 2, "sounds setting off")
H.settings.sounds = nil

-- Sounds that come and go: the tavern's music only while the bard plays
H.sounds = {}
H.player.pos = { x = -158, y = -7.5, z = 11 }
H.line("TL1|S|7|music|-160.0,-7.5,11.0|26")
H.line("TL1|O|7|0")
H.run(1)
ok(#H.sounds == 0, "no music while the bard is away")
H.line("TL1|O|7|1")
H.run(0.5)
ok(#H.sounds == 1 and H.sounds[1].path == "sounds/music.wav", "the tavern's lute while he plays")
H.run(13)
ok(#H.sounds == 2, "played again after the tune's length")
H.line("TL1|O|7|0")
H.run(13)
ok(#H.sounds == 2, "and stops when he does")
for _, k in ipairs({ "music", "cards", "docks" }) do
  local f = io.open(("sounds/%s.wav"):format(k), "rb")
  ok(f ~= nil, "the " .. k .. " sound is there")
  if f then f:close() end
end
H.player.pos = { x = -190, y = 2, z = -140 }

-- Smoke near the furnaces
ok(H.draws.smoke1_0 == nil, "no smoke floating where no chimney stands")

-- Speech bubbles
H.player.pos = { x = -190, y = -6, z = -78 }
H.line("TL1|B|301|Go on home, Hrodgar. I've got it from here.")
H.run(0.2)
ok(H.hud.tlb_301 and H.hud.tlb_301.kind == "bubble", "a speech bubble over Ysolde")
ok(H.hud.tlbt_301.text:find("Go on home", 1, true), "with what she said")
H.run(10)
ok(H.hud.tlb_301 == nil, "and it goes")
H.line("TL1|B|999|Nobody here.")
H.run(0.2)
ok(H.hud.tlb_999 == nil, "no bubble for someone out of sight")

-- An apprentice at the furnace
local work = require("lib.work")
H.entities[17000410] = { id = 17000410, index = 410, name = "Brokk", kind = "npc", pos = { x = -184.6, y = 2, z = -148.8 }, heading = 1.2, height = 2.2 }
H.player.pos = { x = -186, y = 2, z = -146 }
H.sounds = {}
ok(H.line("TL1|W|410|35|smith|hammer") == false, "the work line is hidden")
ok(town.model.work[410] and town.model.work[410].pct == 35 and town.model.work[410].craft == "smith", "work read")
H.run(1)
ok(H.hud.tlw_410 and H.hud.tlw_410.kind == "bar" and math.abs(H.hud.tlw_410.value - 0.35) < 1e-6, "a progress bar over him")
ok(H.hud.tlwt_410 and H.hud.tlwt_410.text == "Smithing 35%", "with his craft")
local sparks = 0
for id, d in pairs(H.draws) do if id:match("^tlws_410_") and d.kind == "line" then sparks = sparks + 1 end end
ok(sparks > 0, "sparks fly off the anvil (" .. sparks .. ")")
local played = false
for _, snd in ipairs(H.sounds) do if snd.path == "sounds/hammer.wav" then played = true end end
ok(played, "and he hammers")
H.line("TL1|W|410|80|cook|bubble")
H.run(2)
ok(H.hud.tlwt_410.text == "Cooking 80%", "another craft")
local steam = 0
for id, d in pairs(H.draws) do if id:match("^tlws_410_") then steam = steam + 1 assert(d.colour[4] <= 120) end end
ok(steam > 0, "steam over the pot")
H.settings.workshop = false
H.run(0.3)
ok(H.hud.tlw_410 == nil, "setting off: nothing drawn")
H.settings.workshop = nil
H.run(0.3)
ok(H.hud.tlw_410 ~= nil, "and back")
H.line("TL1|W|410|-")
H.run(0.3)
ok(H.hud.tlw_410 == nil and town.model.work[410] == nil, "he stops: the bar goes")
local left = 0
for id in pairs(H.draws) do if id:match("^tlws_410_") then left = left + 1 end end
ok(left == 0, "and the sparks")
-- Particles on their own: sparks fall, steam rises
math.randomseed(3)
local list = {}
for _ = 1, 30 do list = work.step(list, "sparks", { x = 0, y = 0, z = 0 }, 0.1) end
ok(#list <= work.PARTICLES, "never more than a handful")
local rising = work.step({}, "steam", { x = 0, y = 0, z = 0 }, 0.1)
for _ = 1, 10 do rising = work.step(rising, "steam", { x = 0, y = 0, z = 0 }, 0.1) end
ok(rising[1] == nil or rising[1].y < 0, "steam rises (y down)")
for _, k in ipairs({ "loom", "bubble" }) do
  local f = io.open(("sounds/%s.wav"):format(k), "rb")
  ok(f ~= nil, "the " .. k .. " sound is there")
  if f then f:close() end
end
H.entities[17000410] = nil
H.player.pos = { x = -190, y = -6, z = -78 }

-- The Town window
H.take_sent()
H.command("/town")
ok(ui.is_open("town"), "/town opens the window")
H.run(0.2)
ok(H.take_sent()[1] == "tl town", "and asks for fresh rows")
H.check_draws("town")
local texts = {}
for _, d in ipairs(H.windows.town.el.town.draw) do if d.type == "text" then texts[#texts + 1] = d.text end end
local all = table.concat(texts, " | ")
ok(all:find("Bastok Markets", 1, true) and all:find("Headlines", 1, true) and all:find("Gossip", 1, true), "sections")
ok(all:find("Ysolde until 6:00", 1, true), "who has the stall")
H.click("town", "town", "refresh")
H.run(0.2)
ok(H.take_sent()[1] == "tl town", "Refresh asks again")
H.command("/town")
ok(not ui.is_open("town"), "/town closes it")

-- Real lights (Timeless XI's Night Lighting Modern): the lamp posts on his round, the lantern and torches
local L, Z = {}, {}
render.light = function(id, spec) L[id] = spec end
render.lamp_zone = function(id, spec) Z[id] = spec end
local modern = true
render.night = function() return { modern = modern, amount = 1, darkness = 0.6 } end
-- The zone's lamp posts: one 3 yalms from lamp 1, none near lamp 2
render.lamps = function() return { { x = -142.0, y = -7.0, z = -105.0, level = 1 }, { x = -60.0, y = -7.0, z = -60.0, level = 1 } } end
H.line("TL1|L|3|-320.6,-15.0,-89.0|1")
H.line("TL1|A|301|lantern")
H.line("TL1|A|302|torch")
H.run(0.3)
ok(Z.tlz1 and Z.tlz1.x == -142.0 and Z.tlz1.level == 1, "a lit lamp is the lamp post by it, lit")
ok(Z.tlz3 == nil, "a spot with no lamp post near it shows nothing")
ok(next(L) and L.tlc301 and L.tlc301.entity == 301 and L.tlc301.night_only, "the lamplighter's lantern")
ok(L.tlc302 and L.tlc302.range > L.tlc301.range, "a guard's torch")
H.line("TL1|A|303|candle")
H.run(0.3)
ok(L.tlc303 and L.tlc303.range < L.tlc301.range and L.tlc303.night_only, "the card table's candle")
H.line("TL1|A|303|-")
ok(L.tll1 == nil and L.tll3 == nil, "no lights floating at the lamp spots")
H.line("TL1|L|1|-140.2,-4.0,-107.5|0")
H.run(0.3)
ok(Z.tlz1.level == 0, "put out: the lamp post goes dark")
H.line("TL1|L|1|-140.2,-4.0,-107.5|1")
H.run(0.3)
ok(Z.tlz1.level == 1 and Z.tlz1.fade > 0, "lit again: it fades on")
H.line("TL1|A|301|-")
H.run(0.3)
ok(L.tlc301 == nil, "his lantern goes home with him")
modern = false
H.run(0.3)
ok(next(L) == nil and next(Z) == nil, "Original lighting: the game's own lamps")
modern = true
H.run(0.3)

-- 1.4: Bastok's forges: the gauge, the Town window's section, the hammering and the furnaces' glow by heat
local gauge = require("lib.gauge")
H.line("TL1|F|82|2|120|250")
ok(town.model.forge and town.model.forge.level == 82 and town.model.forge.band == 2, "the forge line: heat 82, roaring")
ok(H.hud.tlg_title and H.hud.tlg_title.text == "Bastok forges: Roaring 82", "the gauge: " .. tostring(H.hud.tlg_title and H.hud.tlg_title.text))
ok(H.hud.tlg_bar and math.abs(H.hud.tlg_bar.value - 0.82) < 0.001 and H.hud.tlg_bar.colour[1] == 255, "its bar, in roaring red")
ok(H.hud.tlg_week and H.hud.tlg_week.text == "Week 120 / 250", "and the week's goal")
local _, metTxt = gauge.text({ level = 50, band = 1, week = 260, target = 250 })
ok(metTxt == "Week's goal met (260)", "the goal met")
-- The furnaces glow with Modern lighting while the forges are hot; none while cold
H.run(0.3)
local glow = 0
for id in pairs(L) do if id:sub(1, 3) == "tlf" then glow = glow + 1 end end
ok(glow >= 1, "the furnaces glow while the forges roar")
-- Hammering: quick and loud while roaring, silent while cold
for i, sc in pairs(town.model.scenery) do if sc.kind == "hammer" then sc.pos = { x = 0, y = 0, z = 0 } end end
H.sounds = {}
H.player.pos = { x = 0, y = 0, z = 0 }
H.run(6)
local hammers = 0
for _, snd in ipairs(H.sounds) do if snd.path:find("hammer", 1, true) then hammers = hammers + 1 end end
H.line("TL1|F|10|0|120|250")
ok(H.hud.tlg_title.text == "Bastok forges: Cold 10" and H.hud.tlg_bar.colour[3] == 230, "cold: the gauge in blue")
H.run(0.3)
glow = 0
for id in pairs(L) do if id:sub(1, 3) == "tlf" then glow = glow + 1 end end
ok(glow == 0, "cold forges: no glow")
H.sounds = {}
H.run(12)
local coldHammers = 0
for _, snd in ipairs(H.sounds) do if snd.path:find("hammer", 1, true) then coldHammers = coldHammers + 1 end end
ok(hammers >= 1 and coldHammers == 0, "roaring: hammering (" .. hammers .. "); cold: silence (" .. coldHammers .. ")")
-- The Town window's forge section
H.line("TL1|T|forge|The forges are cold: heat 10 of 100.")
H.line("TL1|E")
town.toggle()
H.run(0.2)
local twin = H.windows[town.WIN]
local ttexts = {}
for _, d in ipairs(twin.el.town.draw or {}) do if d.type == "text" then ttexts[#ttexts + 1] = d.text end end
ttexts = table.concat(ttexts, " | ")
ok(ttexts:find("The Forges", 1, true) and ttexts:find("heat 10 of 100", 1, true), "the Town window's forge section")
town.toggle()
-- The setting: off hides it
settings.get = function(k) if k == "forge_gauge" then return false end end
H.line("TL1|F|50|1|120|250")
ok(H.hud.tlg_title == nil, "Forge Gauge off: no gauge")
settings.get = nil
H.line("TL1|F|50|1|120|250")
ok(H.hud.tlg_title ~= nil, "back on")

-- 1.5: lights after dark: windows, campfires, outposts, the tavern while the bard plays; fading in and out
local function glowCount() local c = 0 for id in pairs(L) do if id:sub(1, 3) == "tlg" then c = c + 1 end end return c end
H.player.pos = { x = -190, y = -6, z = -78 }
ok(H.line("TL1|G|-") == false, "a glow line is hidden from chat")
H.line("TL1|G|window|-181.6,-4.0,-72.0")
H.line("TL1|G|window|-202.9,-6.0,-65.6")
H.line("TL1|G|camp|-150.0,-4.0,-60.0")
H.line("TL1|G|bogus|-150.0,-4.0,-60.0")
H.run(0.4)
local w = L["tlgwindow__202_9__6_0__65_6"]
ok(w and w.night_only and w.height > 1 and w.intensity > 0 and w.intensity < world.GLOW.window.intensity, "a window starts to fade on")
ok(glowCount() == 3, "three glows (an unknown kind is ignored): " .. glowCount())
H.run(2)
w = L["tlgwindow__202_9__6_0__65_6"]
ok(w and math.abs(w.intensity - world.GLOW.window.intensity) < 0.01, "fully on")
ok(L["tlgcamp__150_0__4_0__60_0"].range > w.range, "a campfire lights further than a window")
-- 1.6.1: the campfire is drawn under its light (owner: "there is nothing for the light to hang on"): a fire pit flat on
-- the ground and flames turned to the camera, flickering through their frames; set on the floor under the spot
local pit, flame = H.draws["tlcpcamp__150_0__4_0__60_0"], H.draws["tlcfcamp__150_0__4_0__60_0"]
ok(pit and pit.kind == "image" and pit.facing == "ground" and pit.path == world.FIRE.pit, "a fire pit under the campfire")
ok(flame and flame.facing == "camera" and flame.at.y < pit.at.y and flame.colour[4] > 200, "flames over it")
local frames = {}
for _ = 1, 12 do H.run(0.2) frames[H.draws["tlcfcamp__150_0__4_0__60_0"].path] = true end
local nf = 0
for _ in pairs(frames) do nf = nf + 1 end
ok(nf >= 3, "the flames flicker: " .. nf .. " frames")
ok(H.draws["tlcpwindow__202_9__6_0__65_6"] == nil and H.draws["tlcfwindow__202_9__6_0__65_6"] == nil, "no fire at a window")
game.floor = function(x, z, y) return -3.5 end
H.line("TL1|G|camp|-160.0,-4.0,-62.0")
H.run(2)
ok(math.abs(L["tlgcamp__160_0__4_0__62_0"].y + 3.5) < 1e-6 and math.abs(H.draws["tlcpcamp__160_0__4_0__62_0"].at.y + 3.53) < 1e-6,
  "set on the ground under the spot")
game.floor = nil
-- The full list again without one window: it fades out and goes
H.line("TL1|G|-")
H.line("TL1|G|window|-202.9,-6.0,-65.6")
H.line("TL1|G|camp|-150.0,-4.0,-60.0")
H.run(0.4)
ok(L["tlgwindow__181_6__4_0__72_0"] and L["tlgwindow__181_6__4_0__72_0"].intensity < world.GLOW.window.intensity, "a window going dark fades")
ok(math.abs(L["tlgwindow__202_9__6_0__65_6"].intensity - world.GLOW.window.intensity) < 0.01, "the others stay lit through the resend")
H.run(2)
ok(L["tlgwindow__181_6__4_0__72_0"] == nil and glowCount() == 2, "and is gone")
-- The tavern glows while its music plays
H.line("TL1|S|9|music|-170.0,-6.0,-90.0|30")
H.line("TL1|O|9|1")
H.run(2)
ok(L["tlgtavern_9"] and L["tlgtavern_9"].night_only, "the tavern glows while the bard plays")
H.line("TL1|O|9|0")
H.run(2)
ok(L["tlgtavern_9"] == nil, "and goes dark at closing")
-- Only the nearest within reach
H.line("TL1|G|post|4000.0,0.0,4000.0")
H.run(2)
ok(L["tlgpost_4000_0_0_0_4000_0"] == nil, "too far away: not lit")
-- The setting
settings.get = function(k) if k == "glow" then return false end return nil end
H.run(2)
ok(glowCount() == 0, "Lights After Dark off: none")
ok(H.draws["tlcpcamp__150_0__4_0__60_0"] == nil and H.draws["tlcfcamp__150_0__4_0__60_0"] == nil, "and no fires")
settings.get = nil
H.run(2)
ok(glowCount() == 2, "back on")
local gm = protocol.new_model()
protocol.feed(gm, "TL1|G|embers|1.0,2.0,3.0", 0)
ok(gm.glow["embers@1.0,2.0,3.0"].pos.z == 3, "the glow line parsed")
ok(protocol.feed(gm, "TL1|G|-", 0) == "glow" and next(gm.glow) == nil, "G|- forgets them")

-- A new zone: everything forgotten, a fresh snapshot asked for
H.fire("zone_change")
H.run(0.3)
ok(H.draws.lamp1 == nil and #town.model.rows == 0, "zone change clears the town")
ok(H.hud.tlg_title == nil and town.model.forge == nil, "and the forge gauge (outside Bastok until the server says)")
ok(next(L) == nil and next(Z) == nil, "and its lights")
H.run(3)
ok(H.take_sent()[1] == "tl on", "and asks again in the new zone")

-- Menu card
local card = H.provided["timeless-townlife"].timeless_menu()
ok(card.title == "Town" and card.open == "//town", "a card on the Timeless menu")

-- Unload
H.fire("unload")
ok(H.take_sent()[1] == "tl off", "tl off on unload")

-- The shift whistle: one, two or three blasts of the game's steam whistle, a pause between, loudest in the Metalworks
local function blasts_heard()
  local n, vol = 0, nil
  for _, snd in ipairs(H.sounds) do if snd.se == world.WHISTLE_SE then n, vol = n + 1, snd.volume end end
  return n, vol
end
H.sounds = {}
H.line("TL1|C|237|Bastok Metalworks")
H.line("TL1|H|3|18")
H.run(0.3)
local n1, v1 = blasts_heard()
ok(n1 == 1 and v1 == 1.0, "the evening whistle: the first blast at once, full in the Metalworks")
H.run(4.5)
ok(blasts_heard() == 2, "the second after a pause")
H.run(5)
ok(blasts_heard() == 3, "and the third")
H.run(10)
ok(blasts_heard() == 3, "and no more")
H.sounds = {}
H.line("TL1|C|236|Port Bastok")
H.line("TL1|H|1|6")
H.run(0.3)
local n2, v2 = blasts_heard()
ok(n2 == 1 and v2 < 0.7, "one long blast in the morning, softer down at the port")
settings.get = function(k) if k == "whistle" then return false end return nil end
H.sounds = {}
H.line("TL1|H|2|12")
H.run(6)
ok(blasts_heard() == 0, "the setting turns it off")
settings.get = nil
local wm = protocol.new_model()
ok(protocol.feed(wm, "TL1|H|9|6", 0) == "whistle" and wm.whistle.blasts == 3, "never more than three blasts")
ok(protocol.feed(wm, "TL1|H|x", 0) == true, "a bad whistle line is ignored")

-- The protocol on its own
local pm = protocol.new_model()
ok(protocol.feed(pm, "TL1|L|x|bad|1", 0) == true, "a bad lamp line is ignored")
ok(protocol.feed(pm, "WM1|E|x", 0) == false, "someone else's line")
ok(protocol.extract("[3] TL1|E\n") == "TL1|E", "extract")
ok(#world.wrap(string.rep("word ", 60), 34) == 3, "bubbles wrap to 3 lines")

io.write(("%d checks passed\n"):format(n))
