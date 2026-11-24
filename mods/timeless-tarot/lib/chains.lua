-- Timeless Tarot: skillchains, as the server's tarot_engine has them (engine.PROPERTY, engine.SC), for the table's hints.
-- An enemy card opens (its element's property); the card you place closes. Keep in step with the server.
local C = {}

C.PROPERTY = { fire = "Liquefaction", ice = "Induration", wind = "Detonation", earth = "Scission", thunder = "Impaction",
  water = "Reverberation", light = "Transfixion", dark = "Compression" }

local TABLE = {
  Transfixion = { Compression = "Compression", Scission = "Distortion", Reverberation = "Reverberation" },
  Compression = { Transfixion = "Transfixion", Detonation = "Detonation" },
  Liquefaction = { Scission = "Scission", Impaction = "Fusion" },
  Scission = { Liquefaction = "Liquefaction", Reverberation = "Reverberation", Detonation = "Detonation" },
  Reverberation = { Induration = "Induration", Impaction = "Impaction" },
  Detonation = { Scission = "Scission", Compression = "Gravitation" },
  Induration = { Compression = "Compression", Reverberation = "Fragmentation", Impaction = "Impaction" },
  Impaction = { Liquefaction = "Liquefaction", Detonation = "Detonation" },
  Fusion = { Detonation = "Light", Impaction = "Light" },
  Fragmentation = { Liquefaction = "Light", Transfixion = "Light" },
  Gravitation = { Reverberation = "Darkness", Induration = "Darkness" },
  Distortion = { Scission = "Darkness", Compression = "Darkness" },
}
C.LEVEL = { Fusion = 2, Fragmentation = 2, Gravitation = 2, Distortion = 2, Light = 3, Darkness = 3 }

-- opener (a property) + closer (an element) -> name, level; or nil
function C.sc(opener, closerEl)
  local closer = C.PROPERTY[closerEl]
  local r = TABLE[opener] and closer and TABLE[opener][closer]
  if r then return r, C.LEVEL[r] or 1 end
  return nil
end

-- A square's neighbours: { cell, my side, their side }
C.NEIGHBOURS = {}
for cell = 1, 9 do
  local r, c = math.floor((cell - 1) / 3) + 1, (cell - 1) % 3 + 1
  local list = {}
  if r > 1 then list[#list + 1] = { cell - 3, 1, 3 } end
  if c < 3 then list[#list + 1] = { cell + 1, 2, 4 } end
  if r < 3 then list[#list + 1] = { cell + 3, 3, 1 } end
  if c > 1 then list[#list + 1] = { cell - 1, 4, 2 } end
  C.NEIGHBOURS[cell] = list
end

-- What placing card `id` with numbers `sides` on empty `cell` would take, at a glance:
-- { takes = n, chain = "Fusion" or nil, near = "Fusion" or nil (a chain there, but the numbers fall short) }.
-- board: cell -> { id, owner, sides }; marked: the square's element or nil (+1 for the same element, -1 otherwise);
-- touch: the table plays touching skillchains. A guide only: the server has the last word.
function C.preview(board, cell, id, sides, el, marked, touch)
  local s = {}
  for i = 1, 4 do
    local v = sides[i]
    if marked then v = v + (marked == el and 1 or -1) end
    s[i] = math.max(1, math.min(10, v))
  end
  local out = { takes = 0 }
  for _, nb in ipairs(C.NEIGHBOURS[cell]) do
    local o = board[nb[1]]
    if o and o.owner ~= 1 then
      local mine, theirs = s[nb[2]], o.sides[nb[3]]
      local oc = C.cards and C.cards.get(o.id)
      local name, level
      if touch and oc then name, level = C.sc(C.PROPERTY[oc.el], el) end
      if name and (level >= 3 or mine >= theirs - (level == 2 and 1 or 0)) then
        out.takes = out.takes + 1
        out.chain = out.chain or name
      elseif mine > theirs then
        out.takes = out.takes + 1
      elseif name then
        out.near = out.near or name
      end
    end
  end
  return out
end

return C
