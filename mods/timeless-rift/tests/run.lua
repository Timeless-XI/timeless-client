-- Timeless Rift's tests: lua tests/run.lua (from the mod folder).

local H = dofile("tests/harness.lua")
local n = 0
local function ok(cond, what)
  n = n + 1
  if not cond then error("FAIL " .. what, 2) end
end

H.mod_id = "timeless-rift"
dofile("init.lua")
local R = require("lib.panel")
local protocol = require("lib.protocol")

local function texts()
  local out = {}
  for _, d in ipairs(H.windows.rift.el.panel.draw or {}) do if d.type == "text" then out[#out + 1] = d.text end end
  return table.concat(out, " | ")
end

ok(H.commands.riftpanel, "the command")
ok(H.windows.rift.spec.edge == true, "an edge window")
ok(not ui.is_open("rift"), "hidden outside a rift")
ok(H.provided["timeless-rift"].timeless_menu().open == "//riftpanel", "a Timeless Menu card")

-- Asking a moment after load, and again after a zone change
H.run(1.2)
local s = H.take_sent()
ok(#s == 1 and s[1] == "rf on", "asks after load: " .. table.concat(s, ","))
H.fire("zone_change")
H.run(1)
ok(#H.take_sent() == 0, "not at once after zoning")
H.run(2)
s = H.take_sent()
ok(#s == 1 and s[1] == "rf on", "asks again after zoning")

-- The parser
local m = { rift = nil }
local line = "RF1|S|Time Rift|Leaping Lizzy|43|Twin Echo|Two echoes answer, each a little weaker. Both must fall.|2|2|1500|wait||0"
ok(protocol.feed(m, protocol.extract("\30\1" .. line .. "\127"), 10) == "rift", "S parsed (colour codes stripped)")
ok(m.rift.echo == "Leaping Lizzy" and m.rift.level == 43 and m.rift.twist == "Twin Echo" and m.rift.echoes == 2, "fields")
ok(protocol.seconds_left(m.rift, 70) == 1440, "counts down")
ok(protocol.feed(m, "RF1|X", 11) == "gone" and m.rift == nil, "X clears")
ok(protocol.feed(m, "WM1|D|v=4", 11) == false, "other feeds aren't ours")

-- The feed: hidden from chat, shows the panel
ok(H.line(line) == false, "hidden from chat")
ok(H.line("Just chatting") == "Just chatting", "chat untouched")
H.run(0.1)
ok(ui.is_open("rift"), "inside a rift: the panel shows")
local t = texts()
ok(t:find("Time Rift", 1, true) and t:find("Echo of Leaping Lizzy", 1, true) and t:find("Twin Echo", 1, true), "what it is: " .. t)
ok(t:find("Both must fall.", 1, true) and t:find("2 echoes are gathering", 1, true), "what the twist does, the echoes")
H.check_draws("rift")

H.line("RF1|S|Time Rift|Leaping Lizzy|43|Twin Echo|Two echoes answer, each a little weaker. Both must fall.|1|2|1400|fight||0")
H.run(0.1)
ok(texts():find("Echoes left: 1 of 2", 1, true), "one of two left")

H.line("RF1|S|Ancient Rift|Fafnir|78|Time Drag|Time drags around you: every so often everyone is slowed.|1|1|2400|fight|Next slow in|25")
H.run(0.1)
t = texts()
ok(t:find("Ancient Rift", 1, true) and t:find("Next slow in 0:2", 1, true) and t:find("Defeat the echo.", 1, true), "progress: " .. t)

H.line("RF1|S|Time Rift|Leaping Lizzy|43|Rewind|Once, when it falls to a quarter of its HP, time rewinds and it recovers.|0|1|90|won|Used|0")
H.run(0.1)
ok(texts():find("Cleared!", 1, true) and texts():find("Home in 1:30", 1, true), "won")

-- Hiding it
H.command("/riftpanel")
H.run(0.1)
ok(not ui.is_open("rift"), "/riftpanel hides it")
H.command("/riftpanel")
H.run(0.1)
ok(ui.is_open("rift"), "and shows it again")

-- Leaving
H.line("RF1|X")
H.run(0.1)
ok(not ui.is_open("rift"), "out of the rift: gone")
H.line("RF1|S|Time Rift|Leaping Lizzy|43|Hastened|Time runs fast around it: it attacks much faster.|1|1|100|fight||0")
H.fire("zone_change")
H.run(0.1)
ok(not ui.is_open("rift"), "zoning clears it until the server says again")

io.stdout:write(("ok: %d checks\n"):format(n))
