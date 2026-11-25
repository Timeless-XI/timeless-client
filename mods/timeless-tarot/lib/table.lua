-- The table: a game of Timeless Tarot. Their hand down the left (shown with Open), the 3x3 board in the middle with a
-- front at the head of each column, your hand down the right, and a big card with the monster's model turning
-- slowly. On your turn, pick a card from your hand, then an empty square; cards it beats flip blue. The cards that
-- just flipped flash. Own two squares of a column to take its front; two fronts win.

local S = require("lib.style")
local Canvas = require("lib.canvas")
local cards = require("lib.cards")
local Art = require("lib.art")
local chains = require("lib.chains")
local FX = require("lib.fx")
chains.cards = cards

local T = {}

T.WIN = "tarot_table"
T.W = 1000
T.CS = 0.8  -- the board's cards
T.HS = 0.6  -- the hands'
T.state = { pick = nil, waiting = false, look = nil, note = nil, rev = false }
T.send = function() end
T.howto = function() end

local DAY = { fire = "Firesday", earth = "Earthsday", water = "Watersday", wind = "Windsday", ice = "Iceday",
  thunder = "Lightningday", light = "Lightsday", dark = "Darksday" }
local RULE_NAMES = { open = "Open", skillchain = "Skillchains", same = "Same", plus = "Plus", elemental = "Elemental", finale = "Last card +1" }

-- A card laid reversed: its numbers turned round, 1 off each (a Reversed card plays either way for free)
function T.turned(id, sides)
  local s = { sides[3], sides[4], sides[1], sides[2] }
  local c = cards.get(id)
  if c and c.variant ~= 5 then
    for i = 1, 4 do s[i] = math.max(1, s[i] - 1) end
  end
  return s
end

local function how_text(how)
  local sc = how and how:match("^sc%-(%a+)")
  if sc then return "Skillchain: " .. sc:sub(1, 1):upper() .. sc:sub(2) end
  return how
end

-- Where things go
local BX, BY = 130, 104                         -- the board's corner
local CW, CH = Art.W * 0.8 + 8, Art.H * 0.8 + 8 -- a square
local HX = BX + 3 * CW + 22                     -- your hand's column
local RX = HX + Art.W * 0.6 + 28                -- the right-hand panel

local function now() return T.model and T.model.game and T.model.game.now end

function T.reset()
  T.state.pick, T.state.waiting, T.state.look, T.state.note, T.state.rev = nil, false, nil, nil, false
end

-- Your last card, at a table with the finale (+1 on every side)?
function T.last_card(g, n)
  return g and g.rules.finale and n and #n.hand == 1 or false
end

-- Your move now? (in a pair game, your side's turn and yours, not your partner's)
function T.my_move(n)
  return n and n.mine and not n.over and (n.turn == nil or n.turn.who == "you")
end

function T.place(cell)
  local st, n = T.state, now()
  if not T.my_move(n) or st.waiting or not st.pick or n.board[cell] then return end
  local key = n.hand[st.pick] and n.hand[st.pick].key or st.pick
  T.send(("tt place %d %d%s"):format(key, cell, st.rev and " r" or ""))
  st.pick, st.waiting, st.note, st.rev = nil, true, nil, false
  T.render()
end

-- The board's colour under the cards (a turning card shows it behind)
local BOARD_BG = { 16, 20, 32, 255 }

-- The clock the effects run on (tests set it)
function T.clock() return os.clock() end

-- A new move came in: play it
function T.animate(n)
  if not (n and n.last) then return end
  FX.move(n.last, n.board, T.clock())
  -- A capture, on a client whose model portraits move (mod.portrait_motion): the capturing card comes forward in
  -- the big card and its monster attacks
  local o = n.board[n.last.cell]
  if o and #(n.last.flips or {}) > 0 and mod and mod.portrait_motion and cards.get(o.id) and cards.get(o.id).model then
    T.state.look = o.id
    T.state.play = (T.state.play or 0) + 1
    T.state.playing = o.id
  end
end

-- Effects still running, or a foil in the big card: the table wants redrawing
function T.moving()
  if FX.busy(T.clock()) then return true end
  local look = T.state.look and cards.get(T.state.look)
  return look ~= nil and look.variant ~= nil
end

local function square_rect(cell)
  local col, row = (cell - 1) % 3, (cell - 1) // 3
  return BX + col * CW, BY + row * CH
end

function T.draw(c)
  local m = T.model
  local g = m and m.game
  local n = g and g.now
  local st = T.state
  if not g or not n or not n.placed then
    c:para(0, 10, T.W, "No game on. Visit the Steaming Sheep in Port Bastok after dark, or find Shaali the card shark on her travels, and sit down to play.", { colour = S.MUTED })
    return
  end
  -- Across the top: them, the stakes, the house rules, the world
  c:text(0, 0, g.pair and ("You and %s  vs  %s"):format(g.pair.ally, g.opponent) or g.opponent, { size = 1.25, bold = true, colour = S.GOLD })
  local rules = {}
  for _, k in ipairs({ "open", "skillchain", "same", "plus", "elemental", "finale" }) do if g.rules[k] then rules[#rules + 1] = RULE_NAMES[k] end end
  if g.rules.same or g.rules.plus then rules[#rules + 1] = "Combo" end
  c:text(T.W, 0, "House rules: " .. (#rules > 0 and table.concat(rules, " · ") or "none"), { size = 0.9, bold = true, colour = S.TEXT, align = "right" })
  c:text(T.W, 20, g.stakes == "ante" and "For a card: the winner takes the loser's best" or "A friendly game", { size = 0.75, colour = S.MUTED, align = "right" })
  local w = g.world or {}
  local parts = {}
  if w.day then parts[#parts + 1] = ("%s: %s cards +1"):format(DAY[w.day] or w.day, Art.ELEMENT_NAME[w.day] or w.day) end
  if w.moon then parts[#parts + 1] = w.moon end
  if w.night then parts[#parts + 1] = "Night: Nightborne +1" end
  parts[#parts + 1] = "A marked square: its element +1, others -1"
  c:text(0, 26, table.concat(parts, "  ·  "), { size = 0.78, colour = { 200, 214, 236, 255 }, w = RX - 20 })

  -- Their hand, down the left
  local hs = T.HS
  local step = 70
  local hiddenNow = g.rules.open and #n.theirs > 0
  for _, id in ipairs(n.theirs) do if id ~= 0 then hiddenNow = false end end
  c:text(0, 52, (g.pair and n.turn and n.turn.who == "opp" and ("%s (%d)"):format(n.turn.name, #n.theirs) or ("Theirs (%d)"):format(#n.theirs)) .. (hiddenNow and "  hidden!" or ""), { size = 0.8, colour = S.MUTED })
  for i, id in ipairs(n.theirs) do
    local y = 72 + (i - 1) * step
    if id and id > 0 then
      local hot = c:region(0, y, Art.W * hs, step, { on = function() st.look = id T.render() end, key = "their" .. i, title = cards.get(id) and cards.get(id).name })
      Art.card(c, 0, y, hs, id, { owner = 2, selected = hot, detail = "small" })
    else
      Art.back(c, 0, y, hs)
    end
  end

  -- The fronts at the head of the columns, and who holds each
  for f = 1, 3 do
    local fr = g.fronts[f] or {}
    local fx = BX + (f - 1) * CW
    c:rect(fx + 2, 52, CW - 4, 46, { 0, 0, 0, 80 }, { round = 6 })
    c:text(fx + CW / 2, 55, Canvas.fit(fr.name or "", CW - 8, 0.82, true), { size = 0.82, bold = true, colour = S.TEXT, align = "center" })
    c:text(fx + CW / 2, 73, Canvas.fit(fr.twist or "", CW - 8, 0.66), { size = 0.66, colour = S.MUTED, align = "center" })
    local mine, theirs = 0, 0
    for r = 0, 2 do
      local o = n.board[r * 3 + f]
      if o then if o.owner == 1 then mine = mine + 1 else theirs = theirs + 1 end end
    end
    local held = mine >= 2 and "Yours" or (theirs >= 2 and "Theirs" or "Open")
    local sy = BY + 3 * CH + 4
    c:rect(fx + 2, sy, CW - 4, 26, mine >= 2 and { 52, 92, 170, 160 } or (theirs >= 2 and { 160, 52, 60, 160 } or { 0, 0, 0, 80 }), { round = 6 })
    c:text(fx + CW / 2, sy + 5, ("%s  ·  %d-%d"):format(held, mine, theirs), { size = 0.82, bold = true, colour = S.TEXT, align = "center" })
  end

  -- The board
  local flipped = {}
  if n.last then for _, fl in ipairs(n.last.flips) do flipped[fl.cell] = fl.how end end
  local canPlace = T.my_move(n) and not st.waiting and st.pick ~= nil
  local hints = {}
  if canPlace and n.hand[st.pick] then
    local hc = n.hand[st.pick]
    local sides = st.rev and T.turned(hc.id, hc.sides) or { hc.sides[1], hc.sides[2], hc.sides[3], hc.sides[4] }
    if T.last_card(g, n) then for i = 1, 4 do sides[i] = math.min(10, sides[i] + 1) end end
    local card = cards.get(hc.id)
    for cell = 1, 9 do
      if not n.board[cell] and card then hints[cell] = chains.preview(n.board, cell, hc.id, sides, card.el, g.squares[cell], g.rules.touch) end
    end
  end
  for cell = 1, 9 do
    local x, y = square_rect(cell)
    local o = n.board[cell]
    local el = g.squares[cell]
    if o then
      local hot = c:region(x + 4, y + 4, CW - 8, CH - 8, { on = function() st.look = o.id T.render() end, key = "sq" .. cell,
        title = cards.get(o.id) and cards.get(o.id).name, tip = (flipped[cell] and ("Just flipped (" .. how_text(flipped[cell]) .. ").") or "") .. (o.rev and " Laid reversed." or "") })
      Art.card(c, x + 4, y + 4, T.CS, o.id, { owner = o.owner, sides = o.sides, flipped = flipped[cell] ~= nil, selected = hot, detail = "mini" })
      if o.rev then
        c:rect(x + CW - 38, y + 52, 26, 16, { 60, 30, 90, 220 }, { round = 4 })
        c:text(x + CW - 25, y + 53, "R", { size = 0.7, bold = true, colour = { 230, 200, 255, 255 }, align = "center" })
      end
      if n.last and n.last.cell == cell then
        c:rect(x + 2, y + 2, CW - 4, CH - 4, { 255, 240, 190, 200 }, { round = 9, line = 2 })
      end
      if el then Art.element_icon(c, x + CW - 14, y + CH - 18, 18, el) end
    else
      local hot = c:region(x + 4, y + 4, CW - 8, CH - 8, { on = canPlace and function() T.place(cell) end or nil, enabled = canPlace, key = "sq" .. cell,
        tip = el and ("Marked: %s cards +1 here, others -1."):format(Art.ELEMENT_NAME[el] or el) or nil })
      c:rect(x + 4, y + 4, CW - 8, CH - 8, canPlace and { 140, 190, 255, hot and 60 or 22 } or { 0, 0, 0, 70 }, { round = 8 })
      c:rect(x + 4, y + 4, CW - 8, CH - 8, canPlace and { 140, 190, 255, 160 } or S.EDGE, { round = 8, line = 1 })
      if el then
        Art.element_icon(c, x + CW / 2, y + CH / 2 - 8, 36, el, 0.85)
        c:text(x + CW / 2, y + CH / 2 + 18, Art.ELEMENT_NAME[el] or el, { size = 0.72, colour = S.MUTED, align = "center" })
      end
      -- With a card picked: what it would take here, and any skillchain
      local p = canPlace and hints[cell]
      if p and (p.takes > 0 or p.near) then
        if p.chain then
          c:rect(x + 4, y + 4, CW - 8, CH - 8, { 255, 200, 90, 230 }, { round = 8, line = 2 })
          c:rect(x + 10, y + CH - 52, CW - 20, 22, { 40, 26, 6, 220 }, { round = 5 })
          c:text(x + CW / 2, y + CH - 49, p.chain, { size = 0.78, bold = true, colour = S.GOLD, align = "center" })
        elseif p.near then
          c:rect(x + 10, y + CH - 52, CW - 20, 22, { 0, 0, 0, 140 }, { round = 5 })
          c:text(x + CW / 2, y + CH - 49, p.near .. " (short)", { size = 0.7, colour = S.FAINT, align = "center" })
        end
        if p.takes > 0 then
          c:text(x + CW / 2, y + 12, ("Takes %d"):format(p.takes), { size = 0.85, bold = true, colour = S.GOOD, align = "center" })
        end
      end
    end
  end

  -- The move's moving parts: cards turning over, the landing, a skillchain's pulse (lib/fx.lua)
  FX.draw(c, T.clock(), function(cell)
    local x, y = square_rect(cell)
    return x + 4, y + 4, Art.W * T.CS, Art.H * T.CS
  end, { x = BX, y = BY, w = 3 * CW, h = 3 * CH }, Art.OWNER, BOARD_BG)

  -- A skillchain this move: its name over the board
  if n.last and n.last.chains and #n.last.chains > 0 and not FX.holding(T.clock()) then
    local word = table.concat(n.last.chains, "  ·  ")
    c:rect(BX + 8, BY + 3 * CH / 2 - 20, 3 * CW - 16, 40, { 20, 14, 4, 200 }, { round = 8 })
    c:text(BX + 3 * CW / 2, BY + 3 * CH / 2 - 12, "Skillchain!  " .. word, { size = 1.15, bold = true, colour = S.GOLD, align = "center" })
  end

  -- Your hand, down the right of the board
  c:text(HX, 52, ("Yours (%d)"):format(#n.hand), { size = 0.8, colour = S.MUTED })
  for i, hc in ipairs(n.hand) do
    local y = 72 + (i - 1) * step
    local hot = c:region(HX, y, Art.W * hs, i == #n.hand and Art.H * hs or step, { on = function()
      if st.pick ~= i then st.rev = false end
      st.pick = (st.pick == i) and nil or i
      st.look = hc.id
      T.render()
    end, key = "hand" .. i, title = cards.get(hc.id) and cards.get(hc.id).name })
    local sides = (st.pick == i and st.rev) and T.turned(hc.id, hc.sides) or hc.sides
    if T.last_card(g, n) then
      local up = {}
      for k = 1, 4 do up[k] = math.min(10, sides[k] + 1) end
      sides = up
    end
    Art.card(c, HX + (st.pick == i and -10 or 0), y, hs, hc.id, { owner = 1, sides = sides, selected = st.pick == i or hot, detail = "small" })
    if st.pick == i and st.rev then
      c:rect(HX - 10 + Art.W * hs - 34, y + 46, 26, 16, { 60, 30, 90, 220 }, { round = 4 })
      c:text(HX - 10 + Art.W * hs - 21, y + 47, "R", { size = 0.7, bold = true, colour = { 230, 200, 255, 255 }, align = "center" })
    end
  end

  -- The big card, then whose turn it is, or how it ended
  local look = st.look or (st.pick and n.hand[st.pick] and n.hand[st.pick].id) or (n.hand[1] and n.hand[1].id)
  local bs = 1.7
  local picked = st.pick and n.hand[st.pick]
  local lookSides = picked and look == picked.id and (st.rev and T.turned(picked.id, picked.sides) or picked.sides) or nil
  if look then
    Art.card(c, RX, 52, bs, look, { portrait = true, detail = "big", sides = lookSides,
      motion = st.playing == look and "ati" or nil, play = st.playing == look and st.play or nil })
  end
  local by = 52 + Art.H * bs + 14
  if m.result then
    local r = m.result
    c:text(RX + Art.W * bs / 2, by, r.winner == 1 and "You win!" or (r.winner == 2 and (g.opponent .. " wins") or "A draw"),
      { size = 1.3, bold = true, colour = r.winner == 1 and S.GOOD or (r.winner == 2 and S.BAD or S.TEXT), align = "center" })
    local ey = c:para(RX, by + 28, T.W - RX, r.text, { size = 0.82, colour = S.TEXT })
    c:button(RX, ey + 10, 110, 28, "Close", { on = function() ui.close(T.WIN) end, key = "close" })
    c:button(RX + 120, ey + 10, 120, 28, "How to play", { on = function() T.howto() end, key = "howto" })
  else
    local pvp = g.key == "pvp"
    local turn
    local mine = T.my_move(n) and not st.waiting
    if mine then
      turn = st.note or (st.pick and "Now pick an empty square, or turn the card upside down first. Squares show what it would take." or "Your turn: pick a card from your hand.")
      if T.last_card(g, n) then turn = turn .. " Your last card: +1 on every side." end
    elseif pvp then
      turn = ("Waiting for %s..."):format(g.opponent)
    elseif n.turn and n.turn.who == "ally" then
      turn = ("%s, your partner, is thinking..."):format(n.turn.name)
    else
      turn = ("%s is thinking..."):format(n.turn and n.turn.name ~= "" and n.turn.name or g.opponent)
    end
    c:text(RX, by, mine and "Your turn" or (n.turn and n.turn.who == "ally" and "Your partner's turn" or "Their turn"), { size = 1.1, bold = true, colour = mine and S.GOOD or S.TEXT })
    local ty = c:para(RX, by + 22, T.W - RX, turn, { size = 0.82, colour = S.MUTED })
    if mine and st.pick then
      c:button(RX, ty + 6, 230, 28, st.rev and "Reversed: turn it back" or "Turn upside down", { key = "turn", style = st.rev and "on" or nil,
        on = function() st.rev = not st.rev T.render() end,
        tip = "Lay it reversed: its numbers turn round (top for bottom, right for left), 1 off each; a Reversed card turns for free." })
      ty = ty + 36
    end
    if n.ally and #n.ally.ids > 0 then
      local names = {}
      for _, id in ipairs(n.ally.ids) do names[#names + 1] = cards.get(id) and cards.get(id).name or "?" end
      ty = c:para(RX, ty + 4, T.W - RX, ("%s holds: %s"):format(n.ally.name, table.concat(names, ", ")), { size = 0.75, colour = S.FAINT })
    end
    c:button(RX, ty + 10, 110, 28, "Fold", { style = "danger", on = function() T.send("tt concede") end, key = "fold",
      tip = g.stakes == "ante" and "Give up the game, and the card you put up." or "Give up the game." })
    c:button(RX + 120, ty + 10, 120, 28, "How to play", { on = function() T.howto() end, key = "howto",
      tip = "The rules: capturing, skillchains, laying a card reversed, the fronts, the world's numbers." })
  end
end

function T.setup(model)
  T.model = model
  ui.window(T.WIN, {
    title = "Timeless Tarot",
    width = T.W + 20,
    help = "A game of Timeless Tarot: on your turn, pick a card from your hand (turn it upside down if you like), then an empty square. A higher touching number flips an enemy card; next to an enemy card whose element chains with yours, a tie (or more) is enough, and the card bursts further. Two squares of a column take its front; two fronts win.",
    elements = { { type = "canvas", id = "table", w = T.W, h = BY + 3 * CH + 40, draw = {} } },
  })
  Canvas.add(T.WIN, "table", T.W, T.draw)
  ui.on(T.WIN, function(win, e)
    if e.kind == "close" then return end -- the game waits: the deck's Back to the game opens it again
    Canvas.event(win, e)
  end)
end

function T.render()
  if ui.is_open(T.WIN) then Canvas.render(T.WIN, "table") end
end

return T
