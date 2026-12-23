-- Timeless Menu: one menu for every Timeless XI mod (replaces the timelessmenu Ashita addon).
--
--   The hourglass button (drag it anywhere; right-click to hide it) or /tm (also /timeless) opens it.
--   Each Timeless XI mod has a card: what it does, Open, and buttons for its tabs. A mod installed but not running has
--   Load; one not installed yet says so. The Server row says the server's commands (!welcome, !companion status,
--   !guild, ...); the answers come in chat.
--
-- The cards come from the mods (their "timeless_menu" offer), so a new Timeless XI mod shows up without a menu update.

local menu = require("lib.menu")

local BUTTON = "button"
local SIZE = 44 -- the button's size in UI units

local function prefs()
  storage.account.menu = storage.account.menu or {}
  return storage.account.menu
end

menu.run = function(line)
  local ok, err = pcall(commands.run, line)
  if line:sub(1, 5) == "/say " then
    menu.state.note = ok and ("Sent " .. line:sub(6) .. ": the answer is in chat.") or ("Couldn't send it: " .. tostring(err))
    menu.state.note_at = os.clock()
  elseif not ok then
    menu.state.note = "Couldn't run " .. line .. ": " .. tostring(err)
    menu.state.note_at = os.clock()
  end
  menu.state.refresh_at = os.clock() + 0.3
  return ok, err
end

menu.setup()

-- The hourglass button.
local drag = nil
local function place_button()
  local p = prefs()
  if p.hidden then
    hud.remove(BUTTON)
    return
  end
  local s = hud.screen()
  local size = math.floor(SIZE * (s.ui_scale or 1))
  -- Not moved yet: just under Timeless View's minimap, wherever it is (HUD elements draw under the panels, and the
  -- old spot, 18% down the right edge, sat under the minimap on a 1920x1080 screen). Older clients don't know the
  -- minimap's name: then a spot below where it stands.
  local known, r = false, nil
  if p.x == nil and p.y == nil then known, r = pcall(ui.native.rect, "tl_minimap") end
  local mini = known and r and r.shown
  local x = tonumber(p.x) or (s.width - size - 24)
  local y = tonumber(p.y) or math.floor(s.height * 0.30)
  x = math.max(0, math.min(s.width - size, x))
  y = math.max(0, math.min(s.height - size, y))
  local spot = { x = x, y = y }
  if mini then
    spot = { anchor = "tl_minimap", corner = "bottom_right", x = -size, y = math.floor(28 * (s.ui_scale or 1)) }
  end
  hud.image(BUTTON, { x = spot.x, y = spot.y, anchor = spot.anchor, corner = spot.corner, w = size, h = size,
    path = "img/hourglass.png", layer = 5,
    tip = { title = "Timeless Menu", text = "Open the Almanac, Artisan, Companions and Journal.\nShortcut: /tm\nDrag to move it; right-click to hide it." } })
  hud.on(BUTTON, function(_, e)
    if e.kind == "click" and e.button == "left" then
      menu.toggle()
    elseif e.kind == "click" and e.button == "right" then
      ui.menu({ "Open Timeless Menu", "Hide this button" }, function(i)
        if i == 1 then menu.open()
        elseif i == 2 then
          prefs().hidden = true
          storage.save()
          place_button()
          print("Hourglass hidden. In Timeless or Modern, choose System > Timeless Menu > Show hourglass. Shortcut: /tm button")
        end
      end)
    elseif e.kind == "drag_start" then
      drag = { x = x, y = y }
      -- Under the minimap: from where it stands now, on the window from here on.
      local ok, r = false, nil
      if spot.anchor then ok, r = pcall(ui.native.rect, "tl_minimap") end
      if ok and r then
        drag = { x = math.floor(r.x + r.w - size), y = math.floor(r.y + r.h + spot.y) }
        hud.set(BUTTON, { anchor = false, x = drag.x, y = drag.y })
      end
    elseif e.kind == "drag" and drag then
      hud.set(BUTTON, { x = math.max(0, math.min(s.width - size, drag.x + e.dx)),
        y = math.max(0, math.min(s.height - size, drag.y + e.dy)) })
    elseif e.kind == "drag_end" and drag then
      p.x = math.max(0, math.min(s.width - size, drag.x + e.dx))
      p.y = math.max(0, math.min(s.height - size, drag.y + e.dy))
      drag = nil
      storage.save()
      place_button()
    end
  end)
end
place_button()

menu.show_button = function()
  prefs().hidden = false
  storage.save()
  place_button()
  menu.render()
end

local function tm_command(sub)
  sub = (sub or ""):lower()
  if sub == "button" then
    prefs().hidden = not prefs().hidden
    storage.save()
    place_button()
    print(prefs().hidden and "Timeless Menu: button hidden (/tm button shows it)." or "Timeless Menu: button shown.")
  elseif sub == "reset" then
    prefs().x, prefs().y, prefs().hidden = nil, nil, false
    storage.save()
    place_button()
  else
    menu.toggle()
  end
end
commands.register("tm", tm_command)
commands.register("timeless", tm_command)

-- A key from the settings.
local bound
local function apply_key()
  if bound then pcall(binds.unset, bound) bound = nil end
  local ok, key = pcall(settings.get, "key_menu")
  if ok and type(key) == "string" and key ~= "" and pcall(binds.set, key, menu.toggle) then bound = key end
end
apply_key()
events.on("settings_changed", apply_key)

-- A new screen size (or UI scale) moves the button back on screen.
events.on("zone_change", place_button)

-- Once, the first time: where the menu is.
if not prefs().hinted then
  prefs().hinted = true
  storage.save()
  print("Timeless Menu: select the hourglass to open your tools and Getting Started. Shortcut: /tm")
end

-- While the menu is open: redraw after a button (a window opened, a mod loaded) and every 2 s (mods coming and going).
local last = 0
timer.every(0.25, function()
  if not menu.is_open() then return end
  local t = os.clock()
  if (menu.state.refresh_at and t >= menu.state.refresh_at) or t - last >= 2 then
    menu.state.refresh_at = nil
    last = t
    menu.render()
  end
end)
