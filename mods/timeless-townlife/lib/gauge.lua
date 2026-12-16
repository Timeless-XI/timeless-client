-- Bastok's forges on screen: a small gauge while you're in a Bastok zone (the server sends TL1|F there), the forge
-- heat 0-100 coloured cold blue, working orange or roaring red, and the week's goal. Off with the Forge Gauge setting.

local G = {}

G.X, G.Y = -250, 190   -- window pixels from the right and top (hud: negative x from the right edge)
G.W, G.H = 220, 46
G.BAND = {
  [0] = { name = "Cold", colour = { 110, 160, 230, 255 } },
  [1] = { name = "Working", colour = { 240, 160, 60, 255 } },
  [2] = { name = "Roaring", colour = { 255, 80, 40, 255 } },
}
G.IDS = { "tlg_bg", "tlg_edge", "tlg_title", "tlg_bar", "tlg_week" }

local shown = false

local function setting()
  local ok, v = pcall(settings.get, "forge_gauge")
  if not ok or v == nil then return true end
  return v
end

function G.hide()
  if not shown then return end
  for _, id in ipairs(G.IDS) do pcall(hud.remove, id) end
  shown = false
end

-- What the gauge says, without the HUD (tested on its own)
function G.text(f)
  local b = G.BAND[f.band] or G.BAND[1]
  return ("Bastok forges: %s %d"):format(b.name, f.level),
    f.week >= f.target and ("Week's goal met (%d)"):format(f.week) or ("Week %d / %d"):format(f.week, f.target)
end

function G.update(model)
  local f = model.forge
  if not f or not setting() then G.hide() return end
  local b = G.BAND[f.band] or G.BAND[1]
  local title, week = G.text(f)
  local x, y = G.X, G.Y
  pcall(hud.rect, "tlg_bg", { x = x, y = y, w = G.W, h = G.H, colour = { 18, 14, 10, 200 }, round = 6 })
  pcall(hud.rect, "tlg_edge", { x = x, y = y, w = G.W, h = G.H, colour = { b.colour[1], b.colour[2], b.colour[3], 150 }, line = 1, round = 6 })
  pcall(hud.text, "tlg_title", { x = x + 10, y = y + 5, text = title, size = 0.85, colour = { 240, 228, 200, 255 } })
  pcall(hud.bar, "tlg_bar", { x = x + 10, y = y + 25, w = G.W - 20, h = 6, value = math.max(0, math.min(1, f.level / 100)), colour = b.colour })
  pcall(hud.text, "tlg_week", { x = x + G.W - 10, y = y + 31, text = week, size = 0.62, align = "right", colour = { 190, 180, 160, 255 } })
  shown = true
end

return G
