-- Champions on the zone map and minimap (render.map_pin), in a colour by rank, so they are easy to track down
-- (alpha suggestion 2026-12-14). The server lists every Champion in your zone (WM1|P, k = C roaming, c the rest, G
-- Gilded); a pinned monster in range gets the colour on its own dot. Needs a client with render.map_pin.

local P = {}

P.COLOURS = {
  [1] = { 247, 204, 97, 255 },  -- Champion: gold
  [2] = { 255, 160, 60, 255 },  -- Elite: amber
  [3] = { 255, 96, 72, 255 },   -- Legendary: red-orange
}
P.GILDED = { 255, 240, 170, 255 } -- Gilded: pale gold
P.RANKS = { "Champion", "Elite Champion", "Legendary Champion" }

P.pinned = {} -- key -> true

local function supported() return render ~= nil and type(render.map_pin) == "function" end

function P.label(h)
  if h.k == "G" then return ("Gilded Champion (Lv. %d)"):format(h.l or 0) end
  return ("%s (Lv. %d)"):format(P.RANKS[h.c] or P.RANKS[1], h.l or 0)
end

function P.colour(h)
  if h.k == "G" then return P.GILDED end
  return P.COLOURS[h.c] or P.COLOURS[1]
end

-- Where it is now: the live entity when the client knows it, else where the server last saw it.
local function position(h)
  local ok, e = pcall(game.entity, h.index)
  if ok and e and e.pos then return e.pos end
  return { x = h.x, z = h.z }
end

function P.update(here, enabled)
  if not supported() then return end
  local keep = {}
  if enabled then
    for _, h in ipairs(here or {}) do
      if (h.k == "C" or h.k == "c" or h.k == "G") and h.index then
        local key = "champ" .. h.index
        local pos = position(h)
        render.map_pin(key, { x = pos.x, z = pos.z, colour = P.colour(h), label = P.label(h), index = h.index })
        keep[key] = true
      end
    end
  end
  for key in pairs(P.pinned) do
    if not keep[key] then render.map_pin(key, nil) end
  end
  P.pinned = keep
end

function P.clear()
  if supported() then
    for key in pairs(P.pinned) do render.map_pin(key, nil) end
  end
  P.pinned = {}
end

return P
