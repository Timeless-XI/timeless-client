-- Timeless Rift: what the Time Rift you're in is doing, on screen (owner 2026-12-14: Twin Echo's second spawn
-- surprised a party, its explanation lost in chat spam).
--
-- While you're inside a Time, Ancient or Hero's Rift, an edge window shows the rift, the echo and its level, the
-- twist and what it does, the echoes left, the time left and the twist's progress. It goes when you leave.
--
-- The server sends it only when something changes and only to clients that asked: this mod asks with a packet (not
-- chat) a moment after every zone change, and the lines are taken out of the chat log. Needs the server's time_rifts
-- module (its rift panel feed).
--
--   /riftpanel         show or hide the panel

local action = require("lib.action")
local protocol = require("lib.protocol")
local panel = require("lib.panel")

local st = { ask_at = os.clock() + 1, last_draw = 0 }

panel.setup()

filters.chat(function(text)
  if type(text) ~= "string" then return nil end
  local line = protocol.extract(text)
  if not line then return nil end
  if protocol.feed(panel.model, line, os.clock()) == false then return nil end
  st.dirty = true
  return false
end)

events.on("zone_change", function()
  panel.model.rift = nil
  st.dirty = true
  st.ask_at = os.clock() + 2.5
end)
events.on("login", function() st.ask_at = os.clock() + 2.5 end)
events.on("unload", function() pcall(action.send, "rf off") end)

local function toggle()
  local p = panel.prefs()
  p.visible = not p.visible
  storage.save()
  print(p.visible and "Rift panel: shown inside a rift." or "Rift panel: hidden (/riftpanel to show it).")
  st.dirty = true
end
commands.register("riftpanel", toggle)

mods.provide("timeless_menu", function()
  return {
    title = "Rift Panel",
    desc = "Inside a Time Rift: its twist and what it does, the echoes left and the time left.",
    order = 16,
    open = "//riftpanel",
  }
end)

timer.every(0.1, function()
  local t = os.clock()
  if st.ask_at and t >= st.ask_at then
    st.ask_at = nil
    pcall(action.send, "rf on")
  end
  -- At once on news, then twice a second for the clocks
  if st.dirty or (panel.model.rift and t - st.last_draw >= 0.5) then
    st.dirty = false
    st.last_draw = t
    panel.update()
  end
end)
