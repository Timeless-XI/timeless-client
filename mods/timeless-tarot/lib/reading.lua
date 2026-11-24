-- Shaali's reading: three cards from your own deck, laid out as Past, Present and Future, and what each does for the
-- next hour (the server's tarot_reading.lua). It opens when she reads, and from the deck's "Today's reading".

local S = require("lib.style")
local Canvas = require("lib.canvas")
local cards = require("lib.cards")
local Art = require("lib.art")

local R = {}

R.WIN = "tarot_reading"
R.W = 640
R.model = nil

local STAT = { fire = "STR", ice = "INT", wind = "AGI", earth = "VIT", thunder = "DEX", water = "MND", light = "CHR", dark = "max MP" }

-- The Present's boost: 2 to 5 with the card's level (max MP: twice that, as a percentage)
function R.power(card)
  local p = math.min(5, 2 + math.floor((card.level or 1) / 3))
  if card.el == "dark" then return p * 2, "%" end
  return p, ""
end

-- What each position does, in a line
function R.meaning(pos, card, done)
  if not card then return "No card here: your deck had none of that kind." end
  if pos == 1 then
    return ("The %s follows you: %s drop their cards twice as often."):format(card.species or card.name, R.plural(card.species or "monster"))
  elseif pos == 2 then
    local p, unit = R.power(card)
    return ("%s +%d%s while the reading lasts."):format(STAT[card.el] or "A stat", p, unit)
  end
  if done then return "It came true: you have its card." end
  return ("The first %s you defeat leaves you its card."):format(card.species or "monster of its kind")
end

local LABELS = { "Past", "Present", "Future" }

-- "Bat" -> "bats", "Goblin" -> "goblins" (near enough for the families' names)
function R.plural(name)
  local n = name:lower()
  if n:sub(-1) == "s" or n:sub(-1) == "x" then return n .. "es" end
  if n:sub(-1) == "y" and not n:sub(-2, -2):match("[aeiou]") then return n:sub(1, -2) .. "ies" end
  return n .. "s"
end

function R.draw(c)
  local rd = R.model and R.model.reading
  if not rd then return end
  c:text(0, 0, "Shaali's reading", { size = 1.3, bold = true, colour = S.GOLD })
  local left = rd.ends_at and math.max(0, rd.ends_at - os.clock()) or 0
  c:text(R.W, 6, left > 0 and ("%d minutes left"):format(math.ceil(left / 60)) or "Over: Shaali reads again tomorrow",
    { size = 0.85, colour = left > 0 and S.TEXT or S.MUTED, align = "right" })
  local ids = { rd.past, rd.present, rd.future }
  local s = 1.3
  local cw = (R.W - 2 * 20) / 3
  for i = 1, 3 do
    local x = (i - 1) * (cw + 20)
    local card = ids[i] and ids[i] > 0 and cards.get(ids[i]) or nil
    c:text(x + cw / 2, 34, LABELS[i], { size = 1.05, bold = true, colour = S.GOLD, align = "center" })
    local ax = x + (cw - Art.W * s) / 2
    if card then
      Art.card(c, ax, 58, s, ids[i], { portrait = true, detail = "big" })
    else
      Art.back(c, ax, 58, s)
    end
    local ty = 58 + Art.H * s + 8
    if card then
      c:text(x + cw / 2, ty, card.name, { size = 0.9, bold = true, colour = S.TEXT, align = "center", w = cw })
      ty = ty + 18
    end
    c:para(x, ty, cw, R.meaning(i, card, i == 3 and rd.done), { size = 0.8, colour = (i == 3 and rd.done) and S.GOOD or S.MUTED, align = "center" })
  end
end

function R.setup(model)
  R.model = model
  ui.window(R.WIN, { title = "Timeless Tarot", width = R.W + 20,
    help = "Shaali reads your fortune once a day from your own deck. For an hour: the Past's kind drops its cards twice as often, the Present raises its element's stat, and the first monster of the Future's kind you defeat leaves you its card.",
    elements = { { type = "canvas", id = "reading", w = R.W, h = 470, draw = {} } } })
  Canvas.add(R.WIN, "reading", R.W, R.draw)
  ui.on(R.WIN, function(win, e) Canvas.event(win, e) end)
end

function R.open()
  if not (R.model and R.model.reading) then return end
  ui.open(R.WIN)
  Canvas.render(R.WIN, "reading")
end

function R.render()
  if ui.is_open(R.WIN) then Canvas.render(R.WIN, "reading") end
end

return R
