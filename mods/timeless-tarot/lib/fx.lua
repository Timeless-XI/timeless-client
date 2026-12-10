-- Timeless Tarot: the table's moving parts. Cards turning over when they're taken, a ring where a card lands, a
-- skillchain's pulse in its colours, Light and Darkness flashing the whole board. All drawn over the board for a
-- moment after each move (the canvas redraws while any of it runs; nothing waits on it).
local FX = { list = {} }

local function rgba(r, g, b, a) return { r, g, b, a or 255 } end
local function fade(c, k) return { c[1], c[2], c[3], math.floor((c[4] or 255) * math.max(0, math.min(1, k)) + 0.5) } end

-- How long each takes, in seconds
FX.FLIP, FX.DROP, FX.PULSE, FX.FLASH = 0.42, 0.35, 0.95, 0.7

-- A skillchain's colours: a level-1 chain its property's element, level 2 its two, Light and Darkness their own
local EL = {
  fire = rgba(255, 110, 70), ice = rgba(150, 220, 255), wind = rgba(110, 220, 120), earth = rgba(230, 190, 80),
  thunder = rgba(190, 130, 255), water = rgba(90, 150, 255), light = rgba(255, 252, 235), dark = rgba(120, 80, 170),
}
FX.CHAIN = {
  Liquefaction = { EL.fire }, Induration = { EL.ice }, Detonation = { EL.wind }, Scission = { EL.earth },
  Impaction = { EL.thunder }, Reverberation = { EL.water }, Transfixion = { EL.light }, Compression = { EL.dark },
  Fusion = { EL.fire, EL.light }, Fragmentation = { EL.wind, EL.thunder }, Gravitation = { EL.earth, EL.dark },
  Distortion = { EL.water, EL.ice }, Light = { EL.light, rgba(255, 230, 150) }, Darkness = { EL.dark, rgba(40, 20, 70) },
}

-- After a move: what to play. last: the move (cell, flips {cell, how}, chains); board: cell -> {owner}; t: now
function FX.move(last, board, t)
  FX.list = {}
  if not last or not last.cell then return end
  FX.list[#FX.list + 1] = { kind = "drop", cell = last.cell, t0 = t }
  local plain, chained = 0, 0
  for _, f in ipairs(last.flips or {}) do
    local o = board[f.cell]
    local delay
    if tostring(f.how):sub(1, 3) == "sc-" or f.how == "combo" then
      -- a burst's cards turn after the plain ones, one by one
      chained = chained + 1
      delay = 0.25 + 0.14 * chained
    else
      plain = plain + 1
      delay = 0.1 + 0.05 * plain
    end
    FX.list[#FX.list + 1] = { kind = "flip", cell = f.cell, t0 = t + delay, from = o and (3 - o.owner) or 2, to = o and o.owner or 1 }
  end
  for i, name in ipairs(last.chains or {}) do
    FX.list[#FX.list + 1] = { kind = "pulse", cell = last.cell, t0 = t + 0.08 + 0.3 * (i - 1), name = name }
    if name == "Light" or name == "Darkness" then
      FX.list[#FX.list + 1] = { kind = "flash", t0 = t + 0.1 + 0.3 * (i - 1), name = name }
    end
  end
end

local function ends(e)
  local d = e.kind == "flip" and FX.FLIP or e.kind == "drop" and FX.DROP or e.kind == "pulse" and FX.PULSE or FX.FLASH
  return e.t0 + d
end

-- Anything still to draw?
function FX.busy(t)
  for _, e in ipairs(FX.list) do if ends(e) > t then return true end end
  return false
end

-- Hold the skillchain's name back until its cards have started to turn (the first 0.25 s)
function FX.holding(t)
  for _, e in ipairs(FX.list) do if e.kind == "pulse" and t < e.t0 + 0.25 then return true end end
  return false
end

-- Is cell turning over now (so the board can hold back its own "just flipped" marks)?
function FX.turning(cell, t)
  for _, e in ipairs(FX.list) do if e.kind == "flip" and e.cell == cell and ends(e) > t then return true end end
  return false
end

-- Draws them. rect(cell) -> x, y, w, h of the card on that square; board: x, y, w, h of the whole board; owner:
-- Art.OWNER (each side's colours); bg: the board's own colour (what a turning card shows behind it)
function FX.draw(c, t, rect, board, owner, bg)
  for _, e in ipairs(FX.list) do
    local a = t - e.t0
    if e.kind == "flip" and a < FX.FLIP then
      local x, y, w, h = rect(e.cell)
      local from = owner[e.from] or owner[2]
      local p = math.max(0, a) / FX.FLIP
      if p < 0.5 then
        -- the old face, narrowing to its edge
        local k = 1 - 2 * p
        c:rect(x, y, w, h, bg, { round = 6 })
        local ww = math.max(2, w * k)
        c:rect(x + (w - ww) / 2, y, ww, h, from.top, { round = 6 * k, to = from.bot })
        c:rect(x + (w - ww) / 2, y, ww, h, from.edge, { round = 6 * k, line = 1.5 })
      else
        -- the new face, widening from its edge: the sides still covered
        local k = 2 * p - 1
        local side = (w - w * k) / 2
        if side > 0.5 then
          c:rect(x - 1, y - 1, side + 1, h + 2, bg)
          c:rect(x + w - side, y - 1, side + 1, h + 2, bg)
        end
        local to = owner[e.to] or owner[1]
        c:line(x + side, y + 3, x + side, y + h - 3, fade(to.edge, 1 - k), 2)
        c:line(x + w - side, y + 3, x + w - side, y + h - 3, fade(to.edge, 1 - k), 2)
      end
    elseif e.kind == "drop" and a >= 0 and a < FX.DROP then
      local x, y, w, h = rect(e.cell)
      local p = a / FX.DROP
      local grow = 6 * p
      c:rect(x - grow, y - grow, w + 2 * grow, h + 2 * grow, rgba(255, 240, 190, math.floor(220 * (1 - p))), { round = 8 + grow, line = 2 })
    elseif e.kind == "pulse" and a >= 0 and a < FX.PULSE then
      local x, y, w, h = rect(e.cell)
      local cx, cy = x + w / 2, y + h / 2
      local cols = FX.CHAIN[e.name] or { rgba(255, 220, 140) }
      local reach = math.min(board.w, board.h) * 0.42
      for i = 1, 3 do
        local q = (a - (i - 1) * 0.12) / (FX.PULSE - 0.24)
        if q > 0 and q < 1 then
          local col = cols[(i - 1) % #cols + 1]
          c:circle(cx, cy, 10 + reach * q, fade(col, (1 - q) * 0.9), 3 * (1 - q) + 1)
          c:circle(cx, cy, 10 + reach * q * 0.8, fade(col, (1 - q) * 0.12))
        end
      end
      -- the card that closed it glows
      local g = 1 - a / FX.PULSE
      c:rect(x - 3, y - 3, w + 6, h + 6, fade(cols[1], g), { round = 9, line = 3 })
    elseif e.kind == "flash" and a >= 0 and a < FX.FLASH then
      local k = 1 - a / FX.FLASH
      local col = e.name == "Light" and rgba(255, 252, 235) or rgba(40, 16, 70)
      c:rect(board.x, board.y, board.w, board.h, fade(col, k * k * 0.75), { round = 10 })
    end
  end
end

-- A foil's light, sweeping across the card now and then (every ~3 s): a slanted band inside (x, y, w, h)
function FX.shimmer(c, x, y, w, h, t, col)
  local period, sweep = 3.2, 1.1
  local ph = (t % period)
  if ph > sweep then return end
  local p = ph / sweep
  local band, slant = w * 0.22, w * 0.35
  local cx = x - slant - band + (w + 2 * slant + 2 * band) * p
  local function clampx(v) return math.max(x + 2, math.min(x + w - 2, v)) end
  local x1, x2 = clampx(cx), clampx(cx + band)
  local x3, x4 = clampx(cx + band + slant), clampx(cx + slant)
  local a = math.sin(p * math.pi)
  local white = rgba(255, 255, 255, math.floor(46 * a))
  c:tri(x1, y + h - 2, x2, y + h - 2, x3, y + 2, white)
  c:tri(x1, y + h - 2, x3, y + 2, x4, y + 2, white)
  if col then c:line(clampx(cx + band / 2), y + h - 2, clampx(cx + band / 2 + slant), y + 2, fade(col, 0.5 * a), 2) end
end

return FX
