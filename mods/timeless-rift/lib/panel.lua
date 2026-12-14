-- The rift panel: an edge window while you're inside a Time Rift (or an Ancient or Hero's Rift), with what it is, the
-- echo and its level, the twist in large letters with what it does, how many echoes are left, the time left, and the
-- twist's progress (Rewind used, Accelerating's stacks, Time Drag's next slow).

local S = require("lib.style")
local Canvas = require("lib.canvas")
local protocol = require("lib.protocol")

local R = {}

R.WIN = "rift"
R.W = 250
R.model = { rift = nil }

local TEAL = { 82, 219, 204, 255 }
local ANCIENT = { 228, 192, 119, 255 }
local HERO = { 255, 150, 90, 255 }
local TWIST = { 214, 170, 255, 255 }
local SHADOW = { 0, 0, 0, 220 }

function R.prefs()
  storage.character.rift = storage.character.rift or {}
  local p = storage.character.rift
  if p.visible == nil then p.visible = true end
  return p
end

local function kind_colour(kind)
  if kind == "Ancient Rift" then return ANCIENT end
  if kind == "Hero's Rift" then return HERO end
  return TEAL
end

-- Words wrapped to lines that fit w units.
local function wrap(text, w, size)
  local lines, cur = {}, ""
  for word in tostring(text or ""):gmatch("%S+") do
    local try = cur == "" and word or (cur .. " " .. word)
    if Canvas.measure(try, size) > w and cur ~= "" then
      lines[#lines + 1] = cur
      cur = word
    else
      cur = try
    end
  end
  if cur ~= "" then lines[#lines + 1] = cur end
  return lines
end

R.wrap = wrap

function R.draw(c)
  local r = R.model.rift
  if not r then return end
  local now = os.clock()
  local w = R.W
  local kc = kind_colour(r.kind)
  local y = 0
  -- The rift and the time left
  c:text(0, y, r.kind, { bold = true, colour = kc, w = w - 60 })
  local left = protocol.seconds_left(r, now)
  local clock_colour = left <= 60 and r.state ~= "won" and S.BAD or S.TEXT
  local label = r.state == "won" and "Home in " .. S.clock(left) or S.clock(left)
  c:text(w, y, label, { align = "right", bold = true, colour = clock_colour })
  y = y + 18
  c:text(0, y, "Echo of " .. r.echo .. "  \u{b7}  Lv. " .. r.level, { size = 0.9, colour = S.MUTED, w = w })
  y = y + 20
  -- The twist
  if r.twist ~= "" then
    c:rect(0, y, w, 1, { 255, 255, 255, 30 })
    y = y + 6
    c:text(0, y, "Twist", { size = 0.78, colour = S.FAINT })
    c:text(34, y - 2, r.twist, { size = 1.1, bold = true, colour = TWIST, outline = SHADOW, w = w - 34 })
    y = y + 20
    for _, l in ipairs(wrap(r.text, w, 0.9)) do
      c:text(0, y, l, { size = 0.9, colour = S.TEXT })
      y = y + 15
    end
    if r.detail ~= "" then
      local d = r.detail
      if r.detail_ends then d = d .. " " .. S.clock(math.max(0, r.detail_ends - now)) end
      c:text(0, y + 1, d, { size = 0.85, colour = S.WARN })
      y = y + 16
    end
    y = y + 2
  end
  -- The echoes
  c:rect(0, y, w, 1, { 255, 255, 255, 30 })
  y = y + 6
  local status
  if r.state == "wait" then
    status, kc = r.echoes > 1 and string.format("%d echoes are gathering...", r.echoes) or "The echo is gathering...", S.MUTED
  elseif r.state == "won" then
    status, kc = "Cleared! Lot on what it left.", S.GOOD
  elseif r.state == "lost" then
    status, kc = "The rift is casting you out.", S.BAD
  elseif r.echoes > 1 then
    status, kc = string.format("Echoes left: %d of %d", r.alive, r.echoes), S.TEXT
  else
    status, kc = "Defeat the echo.", S.TEXT
  end
  c:text(0, y, status, { bold = r.state ~= "wait", colour = kc, w = w - (r.echoes > 1 and 40 or 0) })
  if r.echoes > 1 and (r.state == "fight" or r.state == "wait") then
    for i = 1, r.echoes do
      local up = i <= r.alive or r.state == "wait"
      c:rect(w - (r.echoes - i + 1) * 16, y + 2, 12, 12, up and S.BAD or { 255, 255, 255, 40 }, { round = 6 })
    end
  end
end

function R.setup()
  ui.window(R.WIN, {
    title = "Time Rift",
    heading = "Time Rift",
    edge = true,
    help = "The rift you're in: its twist and what it does, the echoes left and the time left. /riftpanel hides it.",
    elements = { { type = "canvas", id = "panel", w = R.W, h = 40, draw = {} } },
  })
  Canvas.add(R.WIN, "panel", R.W, R.draw)
  ui.on(R.WIN, function(win, e) Canvas.event(win, e) end)
end

function R.update()
  local want = R.prefs().visible and R.model.rift ~= nil
  if want and not ui.is_open(R.WIN) then
    ui.show(R.WIN)
  elseif not want and ui.is_open(R.WIN) then
    ui.close(R.WIN)
  end
  if ui.is_open(R.WIN) then Canvas.render(R.WIN, "panel") end
end

return R
