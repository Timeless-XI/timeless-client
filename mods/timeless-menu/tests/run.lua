-- TimelessMenu's tests: lua tests/run.lua (from the mod folder).

local H = dofile("tests/harness.lua")
local n = 0
local function ok(cond, what)
  n = n + 1
  if not cond then error("FAIL " .. what, 2) end
end

-- The other mods: Journal running and giving its own card, Gauges installed but off, Companions running (an older
-- version that gives no card), and someone else's mod giving a card.
H.installed = {
  { id = "timeless-menu", name = "TimelessMenu", version = "1.0.0", loaded = true, enabled = true },
  { id = "timeless-companions", name = "Timeless Companions", version = "1.4.0", loaded = true, enabled = true },
  { id = "timeless-journal", name = "Timeless Journal", version = "1.0.0", loaded = true, enabled = true },
  { id = "timeless-gauges", name = "Timeless Gauges", version = "1.0.0", loaded = false, enabled = false },
  { id = "fishtracker", name = "Fish Tracker", version = "0.3", loaded = true, enabled = true },
}
H.provided["timeless-journal"] = { timeless_menu = function()
  return { title = "Journal", desc = "Your missions and quests.", order = 20, open = "//ql",
    buttons = { { label = "Missions", command = "//ql missions" }, { label = "Tracker", command = "//ql tracker" } } }
end }
H.provided["fishtracker"] = { timeless_menu = function()
  return { cards = { { title = "Fish Tracker", desc = "What bites where.", order = 90, open = "//fish" } } }
end }

H.mod_id = "timeless-menu"
dofile("init.lua")
local M = require("lib.menu")

ok(H.commands.tm and H.commands.timeless, "commands")
ok(H.hud.button and H.hud.button.kind == "image" and H.hud.button.path == "img/hourglass.png", "hourglass button")
ok(H.hud_handlers.button ~= nil, "button takes clicks")
ok(H.printed[1] and H.printed[1]:find("/tm", 1, true), "first-time hint")
ok(storage.account.menu.hinted, "hint only once")

-- Click the button: the menu opens with a card per mod, in order
H.hud_handlers.button("button", { kind = "click", button = "left", x = 1, y = 1, dx = 0, dy = 0 })
ok(ui.is_open("timeless_menu"), "click opens the menu")
local function texts()
  local out = {}
  for _, d in ipairs(H.windows.timeless_menu.el.cards.draw) do if d.type == "text" then out[#out + 1] = d.text end end
  return table.concat(out, " | ")
end
local function region(key)
  for _, r in ipairs(require("lib.canvas")._entry("timeless_menu", "cards").regions) do
    if r.key == key then return r end
  end
  error("Missing " .. key)
end
local stops = {}
for _, t in ipairs(H.windows.timeless_menu.el.cards.nav) do
  local r = region(t.key)
  assert(r.on and r.enabled and t.x == r.x and t.y == r.y and t.w == r.w and t.h == r.h)
  stops[t.key] = true
end
ok(stops.tool4 and stops.cat3, "controller can reach tools and categories")
ok(not stops.tool2, "controller skips disabled Artisan")
local function press(key)
  local r = region(key)
  H.event("timeless_menu", { kind="click", id="cards", x=r.x+r.w/2, y=r.y+r.h/2, button="left" })
end
local function category(name)
  for i,k in ipairs(M.CATEGORIES) do
    if k.key == name then press("cat"..i); H.check_draws("timeless_menu"); return texts() end
  end
  error("Missing category "..name)
end
local t = texts()
ok(t:find("Companion Manager",1,true) < t:find("Companion View",1,true), "companion cards in order")
ok(not t:find("/cmgr",1,true), "commands aren't primary labels")
ok(category("World"):find("Missions",1,true), "journal card in World")
ok(category("Combat"):find("installed, not running",1,true), "gauges: off")
ok(category("Other"):find("Fish Tracker",1,true), "third party card")
ok(category("Server"):find("Welcome",1,true), "server row")
ok(not region("tool2").enabled, "uninstalled Artisan disabled")
H.ran = {}
press("tool2")
ok(#H.ran==0 and M.is_open(), "missing mod does not dispatch")
H.installed[6] = {id="timeless-artisan", name="Artisan", version="1", loaded=false, enabled=false}
M.render()
ok(not region("tool2").enabled, "disabled Artisan disabled")
H.installed[6].loaded=true
H.installed[6].enabled=true
M.render()
for key,cmd in pairs({tool1="/almanac", tool2="//artisan", tool3="//cmgr", tool4="//ql",
  getting_started="/gettingstarted", journey="/journey", report="/bugreport"}) do
  H.ran={}
  local dispatch = M.run
  M.run = function(line)
    ok(not M.is_open(), "launcher closed before dispatch of "..cmd)
    dispatch(line)
  end
  press(key)
  ok(H.ran[1]==cmd and #H.ran==1 and not M.is_open(), "launch "..cmd)
  -- A second queued click on a disappearing row must not reopen the menu or toggle the tool off.
  press(key)
  ok(#H.ran==1 and not M.is_open(), "discard queued click after launching "..cmd)
  M.run = dispatch
  M.open()
end
local original = M.run
M.run = function() return false, "needs the actions permission" end
press("journey")
ok(M.is_open() and M.state.note:find("Settings > Mods", 1, true), "permission failure stays visible")
M.run = original
category("World")
-- Buttons run their commands
local Canvas = require("lib.canvas")
local function click_label(label)
  local e = Canvas._entry("timeless_menu", "cards")
  for _, d in ipairs(H.windows.timeless_menu.el.cards.draw) do
    if d.type == "text" and d.text == label then
      for _, r in ipairs(e.regions) do
        if d.x >= r.x and d.x <= r.x + r.w and d.y >= r.y and d.y <= r.y + r.h then
          H.event("timeless_menu", { kind = "click", id = "cards", x = r.x + r.w / 2, y = r.y + r.h / 2, button = "left" })
          return true
        end
      end
    end
  end
  return false
end
H.ran = {}
ok(click_label("Missions"), "Missions button there")
ok(H.ran[1] == "//ql missions", "runs //ql missions: " .. tostring(H.ran[1]))
ok(not M.is_open(), "Journal tab transfers focus")
M.open()
category("Companions")
ok(click_label("Settings") and H.ran[2] == "//cmgr settings", "companions' known tabs work without its card")
ok(not M.is_open(), "Companion tab transfers focus")
M.open()
category("Combat")
ok(click_label("Load") and H.ran[3] == "/lua load timeless-gauges", "Load starts the mod")
category("Server")
ok(click_label("Welcome") and H.ran[4] == "/say !welcome", "server command said")
H.run(0.5)
ok(texts():find("Sent !welcome: the answer is in chat.", 1, true), "note after a server command")

ok(click_label("Sands of Time") and H.ran[5] == "/say !sand offer" and not M.is_open(), "reopen the pending offer")
M.open()

-- Every Open button runs its mod's command
local opens = 0
for _, cat in ipairs({"Companions","World","Other"}) do
category(cat)
for _, d in ipairs(H.windows.timeless_menu.el.cards.draw) do if d.type == "text" and d.text == "Open" then opens = opens + 1 end end
end
ok(opens == 4, "Open on the running cards (Manager, View, Journal, Fish): " .. opens)

-- Gauges loads and gives its card: the menu picks it up within 2 s
category("Combat")
H.installed[4].loaded = true
H.provided["timeless-gauges"] = { timeless_menu = function()
  return { title = "Job Gauges", desc = "Meters.", order = 30, open = "//gauges", buttons = { { label = "Demo", command = "//gauges demo" } } }
end }
H.run(2.5)
ok(not texts():find("installed, not running", 1, true) and texts():find("Demo", 1, true), "loaded mod shows its card")

-- A mod not installed says so, without buttons
category("World")
table.remove(H.installed, 3) -- journal gone
H.provided["timeless-journal"] = nil
H.run(2.5)
ok(texts():find("not installed yet", 1, true), "missing mod noted")
H.check_draws("timeless_menu")

-- A card that errors doesn't break the menu
category("Companions")
H.provided["fishtracker"].timeless_menu = function() error("boom") end
H.run(2.5)
ok(texts():find("Companion Manager", 1, true) and #M.grouped().Other == 0, "a broken card is left out")

-- Drag the button: it moves and remembers where
local x0 = H.hud.button.x
H.hud_handlers.button("button", { kind = "drag_start", button = "left", x = 0, y = 0, dx = 0, dy = 0 })
H.hud_handlers.button("button", { kind = "drag", button = "left", x = 0, y = 0, dx = -300, dy = 120 })
ok(H.hud.button.x == x0 - 300, "follows the drag")
H.hud_handlers.button("button", { kind = "drag_end", button = "left", x = 0, y = 0, dx = -300, dy = 120 })
ok(storage.account.menu.x == x0 - 300 and storage.account.menu.y, "place saved")
H.hud_handlers.button("button", { kind = "drag_start", button = "left", x = 0, y = 0, dx = 0, dy = 0 })
H.hud_handlers.button("button", { kind = "drag_end", button = "left", x = 0, y = 0, dx = -99999, dy = 99999 })
ok(H.hud.button.x == 0 and H.hud.button.y + H.hud.button.h <= 1080, "kept on screen")

-- Right-click: hide it; /tm button brings it back; /tm toggles the menu
H.hud_handlers.button("button", { kind = "click", button = "right", x = 0, y = 0, dx = 0, dy = 0 })
local m = H.menus[#H.menus]
ok(m and m.items[2] == "Hide this button", "right-click menu")
m.handler(2)
ok(H.hud.button == nil and storage.account.menu.hidden, "hidden")
M.render()
press("restore")
ok(H.hud.button and not storage.account.menu.hidden, "hidden hourglass can be recovered from the menu")
H.command("/tm button")
H.command("/tm button")
ok(H.hud.button ~= nil and not storage.account.menu.hidden, "/tm button shows it")
H.command("/tm")
ok(not ui.is_open("timeless_menu"), "/tm closes")
H.command("/timeless")
ok(ui.is_open("timeless_menu"), "/timeless opens")
H.command("/tm reset")
ok(storage.account.menu.x == nil, "reset")

for _, title in ipairs({"Journal","Artisan","Job Gauges","Companion Manager","Journal"}) do M.remember(title) end
ok(#M.prefs().recent == 4 and M.prefs().recent[1]=="Journal","recent order and unique titles")
M.remember("Other")
ok(#M.prefs().recent==4 and M.prefs().recent[4]=="Job Gauges","recents stay bounded")
local recent=M.grouped().Recent
ok(#recent>=1 and recent[1].card.title=="Companion Manager","unavailable cards skipped")
category("Recent")
H.check_draws("timeless_menu")
M.remember("Angler's Almanac")
M.render()
ok(M.grouped().Recent[1].card.open=="/almanac", "native tools can be found in Recent")
press("pin1")
ok(M.grouped().Pinned[1].card.title=="Angler's Almanac", "native tools can be pinned")
ok(click_label("Open") and not M.is_open() and H.ran[#H.ran]=="/almanac","a recent tool takes focus")
M.open()
M.remember("Getting Started")
M.render()
category("Recent")
press("pin1")
category("Pinned")
local original_mod=mod
mod={journal_sidebar=function() return true end}
M.render()
H.check_draws("timeless_menu")
mod=original_mod
press("up2")
ok(M.grouped().Pinned[1].card.title=="Getting Started","player can reorder favorites")
category("Recent")
press("clear_recent")
ok(#M.grouped().Recent==0 and #M.grouped().Pinned==2, "clearing history preserves favorites")
press("pin1")
ok(M.grouped().Pinned[1].card.title=="Angler's Almanac", "unpin after reordering")
H.check_draws("timeless_menu")
io.stdout:write(("ok: %d checks\n"):format(n))
