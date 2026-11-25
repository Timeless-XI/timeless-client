-- The deck (/deck, the Timeless menu): every card you have, the ones still to find as silhouettes, the
-- foils from Champions, a big card with the monster's model turning slowly, your hand of five to pick and save,
-- where Shaali the card shark is today, and challenging another player.

local S = require("lib.style")
local Canvas = require("lib.canvas")
local cards = require("lib.cards")
local Art = require("lib.art")
local R = require("lib.rules")

local B = {}

B.WIN = "tarot_deck"
B.W = 900
B.COLS, B.ROWS, B.S = 5, 2, 0.82
B.state = { tab = 1, page = 1, pick = 1, edit = nil, note = nil, confirm = nil }
B.send = function() end -- "tt ..." to the server, set by init.lua
B.open_reading = function() end -- set by init.lua
B.howto = function() end -- opens How to play, set by init.lua
B.to_table = function() end -- opens the table, set by init.lua
B.RANGE = 15 -- yalms: how close another player must be to challenge (the server's config.pvp.range)

local TABS = {
  { label = "All", tip = "Every card, the ones you have and the ones still to find." },
  { label = "Commons", tip = "Field monsters' cards." },
  { label = "Rares", tip = "Notorious monsters' cards." },
  { label = "Legendaries", tip = "A great wyrm's, and the card players' own (beat one three times)." },
  { label = "Foils", tip = "Champions' foils (Gilded, Nightborne, Rift-touched, Juggernaut) and Reversed cards: the ones you have." },
  { label = "Sets", tip = "A region's (or kind's) cards: own one of each and its crest card is yours." },
  { label = "Quests", tip = "The Card Club, the jobs' masters and the lost cards." },
}

local EL = { fire = "fire", ice = "ice", wind = "wind", earth = "earth", thunder = "thunder", water = "water", light = "light", dark = "dark" }

local function master_of(job)
  for i, m in ipairs(cards.MASTERS) do
    if m[1] == job then return { job = m[1], job_name = m[2], name = (m[3]:gsub("_", " ")), zone = m[4], place = m[5], card = 500 + i } end
  end
end
B.master_of = master_of

local function book() return B.model and B.model.book or {} end

-- Where a card comes from, in a few words (the world's own: when they drop)
function B.where(card)
  if card.job then
    local m = master_of(card.job)
    local ab = cards.ABILITIES[card.ability]
    return ("%s %s, the %s's Arcana: beat %s in %s while you're a %s. %s"):format(cards.roman(card.arcana or 0), card.name, m.job_name,
      m.name, m.place, m.job_name, ab and ab.text or "")
  end
  if card.club then
    local cl = cards.CLUB[card.id - 600]
    local state = (book().club or {})[cl.rank]
    if state == "next" or state == "beaten" then return ("The Card Club's %s: %s"):format(cl.title, cl.hint) end
    return "A Card Club member's own card. Card players talk: win a game somewhere, then beat the club in order."
  end
  if card.lost then
    local l = (book().lost or {})[card.id]
    local who = l and l.holder ~= "" and (l.mine and "You hold it. " or ("Held by " .. (l.holder == "?" and "someone away" or l.holder) .. ": challenge them for it. ")) or "Hidden. "
    return who .. (cards.RIDDLES[card.id] or "")
  end
  if card.crest then
    for _, set in ipairs(cards.SETS) do
      if set.crest == card.id then return ("Own every card of %s: its crest is yours."):format(set.name) end
    end
  end
  if card.nm then return "A notorious monster's: hunt it." end
  if card.key == "shaali" then return "Beat Shaali, the travelling card shark, three times." end
  if card.rarity == 3 then return card.fam == "Townsfolk" and "Beat its owner three times at the Steaming Sheep." or "A legend's: hunt it." end
  local w = card.when
  if w then
    if w.night then return "Its monsters drop it only at night (20:00 to 6:00)." end
    if w.weather then return ("Its monsters drop it only in %s weather."):format(EL[w.weather] or w.weather) end
    if w.beastHeld then return "Its monsters drop it only while the beastmen hold their region (conquest)." end
    if w.region then
      local r = w.region:lower():gsub("_", " "):gsub("^%l", string.upper)
      return ("Its monsters drop it only in %s."):format(r)
    end
  end
  return "Its monsters drop it now and then, or seal one with an Hourglass Seal."
end

-- What Unweaving turns a card back into (the server's ca.modYield), in words; nil when it won't
local CRYSTAL = { fire = "Fire", ice = "Ice", wind = "Wind", earth = "Earth", thunder = "Lightning", water = "Water", light = "Light", dark = "Dark" }
local FOIL_ITEM = { "a gold beastcoin", "a moonstone", "a petrified log", "a darksteel ingot", "a square of rainbow cloth" }
-- Is the big card a foil (its light sweeps across it, so the deck redraws now and then)?
function B.shining()
  local id = B.state.pick
  local c = id and cards.get(id)
  return c ~= nil and c.variant ~= nil and ((B.model and B.model.book.have[id] or 0) > 0)
end

-- Fusing: this many plain copies of a common make one of its foils (as the server's config.fuse)
B.FUSE = 3
function B.can_fuse(id)
  local c = cards.get(id)
  return c ~= nil and c.rarity == 1 and c.variant == nil and not c.job and not c.crest and not c.lost
end

function B.mod_yield(id)
  local c = cards.get(id)
  if not c or c.rarity == 3 or c.crest or c.job then return nil end
  local el = CRYSTAL[c.el] or "Fire"
  local out = c.rarity == 2 and ("a %s cluster"):format(el)
    or ("%d %s crystals"):format(c.level <= 2 and 2 or (c.level <= 4 and 4 or 6), el)
  if c.variant then out = out .. " and " .. FOIL_ITEM[c.variant] end
  return out
end

function B.set_progress(set)
  local h = B.model and B.model.book.have or {}
  local n = 0
  for _, id in ipairs(set.cards) do if (h[id] or 0) > 0 then n = n + 1 end end
  return n, #set.cards
end

local REGULARS = { { "hrodgar", "Hrodgar" }, { "fenwick", "Fenwick" }, { "kipiko", "Kipiko" }, { "dagny", "Dagny" }, { "shaali", "Shaali" } }

local function have() return B.model and B.model.book.have or {} end

-- The cards a tab lists
function B.list()
  local out = {}
  local t = B.state.tab
  if t == 5 then
    for id, n in pairs(have()) do
      if id > 1000 and n > 0 then out[#out + 1] = id end
    end
    table.sort(out, function(a, b) return (a % 1000) * 10 + a // 1000 < (b % 1000) * 10 + b // 1000 end)
    return out
  end
  if t >= 6 then return out end
  for _, c in ipairs(cards.list) do
    local quest = c.crest or c.lost
    if (t == 1 and not quest) or (t > 1 and c.rarity == t - 1 and not quest) then out[#out + 1] = c.id end
  end
  return out
end

function B.hand()
  return B.state.edit or (B.model and B.model.book.hand) or {}
end

local function in_hand(id)
  local n = 0
  for _, d in ipairs(B.hand()) do if d == id then n = n + 1 end end
  return n
end

-- Copies of id in the hand the server has saved (what unweaving and fusing must leave alone)
local function in_saved_hand(id)
  local n = 0
  for _, d in ipairs(B.model and B.model.book.hand or {}) do if d == id then n = n + 1 end end
  return n
end

local function edit()
  if not B.state.edit then
    B.state.edit = {}
    for i, id in ipairs(B.model and B.model.book.hand or {}) do B.state.edit[i] = id end
  end
  return B.state.edit
end

function B.add(id)
  local e = edit()
  if #e >= R.HAND_SIZE then B.state.note = "Your hand has five already: take one out first." B.render() return end
  e[#e + 1] = id
  table.sort(e, function(a, b) return (a % 1000) < (b % 1000) or ((a % 1000) == (b % 1000) and a < b) end)
  B.state.note = nil
  B.render()
end

function B.remove(id)
  local e = edit()
  for i = #e, 1, -1 do
    if e[i] == id then table.remove(e, i) break end
  end
  B.state.note = nil
  B.render()
end

function B.save()
  local e = B.state.edit
  if not e then return end
  local why = R.hand_problem(e, have())
  if why then B.state.note = why B.render() return end
  local ids = {}
  for i, id in ipairs(e) do ids[i] = tostring(id) end
  B.send("tt hand " .. table.concat(ids, ","))
  B.state.note = "Saving..."
  B.render()
end

function B.draw(c)
  local m = B.model
  local h = have()
  local st = B.state
  -- The header: counts and tabs
  local owned, foils = 0, 0
  for id, n in pairs(h) do
    if n > 0 then
      if id > 1000 then foils = foils + 1 else owned = owned + 1 end
    end
  end
  c:text(0, 2, "Tarot deck", { size = 1.3, bold = true, colour = S.GOLD })
  c:text(110, 7, ("%d / %d  ·  %d foils"):format(owned, #cards.list, foils), { size = 0.85, colour = S.MUTED })
  c:switch(B.W - 632, 0, 26, TABS, st.tab, { on = function(i) st.tab, st.page = i, 1 B.render() end, key = "tab" })
  local list = B.list()
  local per = B.COLS * B.ROWS
  local pages = math.max(1, math.ceil(#list / per))
  st.page = math.min(st.page, pages)
  local cw, ch = Art.W * B.S, Art.H * B.S
  local gx, gy = 4, 40
  if st.tab == 6 then
    B.draw_sets(c, gx, gy)
  elseif st.tab == 7 then
    B.draw_quests(c, gx, gy)
  elseif #list == 0 then
    c:para(gx, gy + 20, 560, st.tab == 5 and "No foils yet. Champions drop them (a Gilded, Nightborne, Rift-touched or Juggernaut card of their family), and any card that drops can come Reversed."
      or "Nothing here yet.", { colour = S.MUTED })
  end
  for i = 1, per do
    local id = list[(st.page - 1) * per + i]
    if id then
      local col, row = (i - 1) % B.COLS, (i - 1) // B.COLS
      local x, y = gx + col * (cw + 10), gy + row * (ch + 14)
      local n = h[id] or 0
      local hot = c:region(x, y, cw, ch, { on = function() st.pick = id B.render() end, key = "card" .. id,
        tip = n > 0 and (("You have %d."):format(n)) or "Not found yet.", title = n > 0 and cards.get(id).name or ("No. " .. (id % 1000)) })
      Art.card(c, x, y, B.S, id, { count = n, missing = n == 0, selected = st.pick == id or hot })
    end
  end
  local py = gy + B.ROWS * (ch + 14)
  if pages > 1 then
    c:button(gx, py, 70, 24, "Back", { on = st.page > 1 and function() st.page = st.page - 1 B.render() end or nil, enabled = st.page > 1, key = "prev" })
    c:text(gx + 120, py + 4, ("Page %d of %d"):format(st.page, pages), { size = 0.85, colour = S.MUTED, align = "center" })
    c:button(gx + 170, py, 70, 24, "Next", { on = st.page < pages and function() st.page = st.page + 1 B.render() end or nil, enabled = st.page < pages, key = "next" })
  end
  -- The big card
  local ix = 600
  local pick = cards.get(st.pick) and st.pick or 1
  local n = h[pick] or 0
  local bs = 1.75
  Art.card(c, ix + 26, gy, bs, pick, { portrait = n > 0, missing = n == 0, detail = "big" })
  local iy = gy + Art.H * bs + 10
  if n > 0 then
    c:text(ix + 26, iy, ("You have %d  ·  %d in your hand"):format(n, in_hand(pick)), { size = 0.85, colour = S.TEXT })
    local card = cards.get(pick)
    local can_add = in_hand(pick) < n
    c:button(ix + 26, iy + 22, 110, 26, "Add to hand", { style = "primary", on = can_add and function() B.add(pick) end or nil,
      enabled = can_add, key = "add", tip = can_add and "Puts it in the hand you're picking." or "Every copy you have is in your hand." })
    c:button(ix + 144, iy + 22, 110, 26, "Take out", { on = in_hand(pick) > 0 and function() B.remove(pick) end or nil,
      enabled = in_hand(pick) > 0, key = "out" })
    local yield = B.mod_yield(pick)
    if yield then
      local here = m and m.book.mod_here
      local sure = st.confirm == pick
      local last = n == 1
      local spare = n - in_saved_hand(pick)
      local fusable = B.can_fuse(pick) and n >= B.FUSE
      local bw = fusable and 110 or 228
      -- Unweave: two clicks; your last copy says so plainly (and the server wants the word "last" for it)
      c:button(ix + 26, iy + 54, bw, 26, sure and (last and (fusable and "LAST one! Sure?" or "Your LAST one! Click again") or (fusable and "Sure?" or "Sure? Click again")) or "Unweave",
        { style = sure and "danger" or nil, key = "mod", enabled = here and spare > 0,
        on = here and spare > 0 and function()
          if st.confirm == pick then
            st.confirm = nil
            B.send("tt mod " .. pick .. (last and " last" or ""))
          else
            st.confirm, st.fuse = pick, nil
            B.render()
          end
        end or nil,
        tip = spare < 1 and "Every copy you have is in your saved hand: take one out first."
          or (last and sure) and "This is your only copy. Click again and it's gone for good, back into " .. yield .. "."
          or here and ("Unweaves one copy back into %s, for crafting."):format(yield) or ("In a town, this unweaves one copy back into %s, for crafting."):format(yield) })
      -- Fuse: three plain copies of a common become one of its foils
      if fusable then
        local fsure = st.fuse == pick
        local ok3 = spare >= B.FUSE
        c:button(ix + 144, iy + 54, 110, 26, fsure and "Fuse? Sure?" or "Fuse 3", { style = fsure and "primary" or nil, key = "fuse", enabled = here and ok3,
          on = here and ok3 and function()
            if st.fuse == pick then
              st.fuse = nil
              B.send("tt fuse " .. pick)
            else
              st.fuse, st.confirm = pick, nil
              B.render()
            end
          end or nil,
          tip = not ok3 and ("Fusing takes %d copies that aren't in your saved hand (you have %d spare)."):format(B.FUSE, math.max(0, spare))
            or here and ("Fuses %d copies into one of its foils: Reversed, or now and then Gilded."):format(B.FUSE)
            or ("In a town, this fuses %d copies into one of its foils: Reversed, or now and then Gilded."):format(B.FUSE) })
      end
    elseif card.job then
      local ab = cards.ABILITIES[card.ability]
      local on = book().job == card.job
      c:para(ix + 26, iy + 54, 270, (ab and ab.text or "") .. (on and "" or (" (Only while you're a " .. master_of(card.job).job_name .. ".)")),
        { size = 0.8, colour = on and S.GOOD or S.MUTED })
    elseif card.lost then
      c:para(ix + 26, iy + 54, 270, "A lost card: the only one on the server. Anyone can challenge you for it.", { size = 0.8, colour = S.GOLD })
    elseif card.rarity == 3 and card.fam == "Townsfolk" then
      c:text(ix + 26, iy + 54, "Won from its owner at the table.", { size = 0.8, colour = S.MUTED, w = 270 })
    elseif card.crest then
      c:text(ix + 26, iy + 54, "A set's crest: yours for good.", { size = 0.8, colour = S.MUTED, w = 270 })
    end
  else
    c:para(ix + 26, iy, 260, B.where(cards.get(pick)), { size = 0.85, colour = S.MUTED })
  end
  -- The hand of five you bring to the table
  local dy = 470
  local hand = B.hand()
  local why = R.hand_problem(hand, h)
  c:heading(0, dy, B.W, ("Your hand (%d of %d)"):format(#hand, R.HAND_SIZE), st.edit and "Changed: save it to play with it" or "The five cards you bring to the table")
  local hs = 0.62
  for i = 1, R.HAND_SIZE do
    local x, y = 2 + (i - 1) * (Art.W * hs + 12), dy + 30
    local id = hand[i]
    if id then
      local hot = c:region(x, y, Art.W * hs, Art.H * hs, { on = function() st.pick = id B.render() end, key = "hand" .. i,
        title = cards.get(id).name, tip = "Click to look at it; take it out from the big card." })
      Art.card(c, x, y, hs, id, { selected = hot or st.pick == id, detail = "small" })
    else
      c:rect(x, y, Art.W * hs, Art.H * hs, S.SLOT, { round = 6 })
      c:rect(x, y, Art.W * hs, Art.H * hs, S.EDGE, { round = 6, line = 1 })
    end
  end
  -- Where the card shark is, beside the hand
  local sx = 2 + R.HAND_SIZE * (Art.W * hs + 12) + 10
  if m and m.shark then
    c:text(sx, dy + 34, "On the road", { size = 0.95, bold = true, colour = S.GOLD })
    local ey = c:para(sx, dy + 54, B.W - sx, ("Shaali Nine-Lives, the travelling card shark, has her table in %s today, and goes to %s tomorrow. She plays Open and Elemental with notorious monsters' cards, and hides her hand when she's losing."):format(m.shark.town, m.shark.next), { size = 0.82, colour = S.MUTED })
    local binder = m.book.binder
    c:para(sx, ey + 6, B.W - sx, binder and "You have an Hourglass Seal: fight a monster down to 20% HP and the Seal button by your target stops its time and makes it a card (no experience for it)."
      or ("She sells an Hourglass Seal (%d gil): it stops a weakened monster's time and makes it a card, so you can hunt the card you want."):format(m.book.binder_price or 5000),
      { size = 0.82, colour = binder and S.GOOD or S.MUTED })
    local rd = m.reading
    local live = rd and rd.ends_at and rd.ends_at > os.clock()
    if live then
      c:button(B.W - 150, dy + 30, 150, 24, "Today's reading", { style = "primary", key = "reading", on = function() B.open_reading() end,
        tip = ("Shaali's reading: %d minutes left."):format(math.ceil((rd.ends_at - os.clock()) / 60)) })
    else
      c:text(B.W, dy + 34, "She reads fortunes too: once a day", { size = 0.78, colour = S.FAINT, align = "right" })
    end
  end
  local by = dy + 30 + Art.H * hs + 10
  c:button(0, by, 110, 26, "Save hand", { style = "primary", on = (st.edit and not why) and B.save or nil, enabled = st.edit ~= nil and not why, key = "save" })
  local g = m and m.game
  if g and g.now and not g.now.over and not (m.result) then
    c:button(B.W - 270, by, 140, 26, "Back to the game", { style = "primary", on = function() B.to_table() end, key = "totable",
      tip = "Your game is still on." })
  end
  c:button(B.W - 120, by, 120, 26, "How to play", { on = function() B.howto() end, key = "howto",
    tip = "The rules: capturing, the fronts, house rules, the world's numbers, and collecting cards." })
  c:button(118, by, 110, 26, "Undo changes", { on = st.edit and function() st.edit, st.note = nil, nil B.render() end or nil, enabled = st.edit ~= nil, key = "undo" })
  local note = st.note or (st.edit and why) or (m and m.message and m.message.text)
  if note then c:text(240, by + 5, note, { size = 0.85, colour = (why and st.edit) and S.WARN or S.MUTED, w = B.W - 240 - 280 }) end
  -- The regulars
  local wy = by + 38
  local parts = {}
  for _, r in ipairs(REGULARS) do
    local wins = m and m.book.wins[r[1]] or 0
    parts[#parts + 1] = ("%s %d/3"):format(r[2], math.min(wins, 3))
  end
  c:text(0, wy, "Wins (three for their own card):  " .. table.concat(parts, "  ·  "),
    { size = 0.8, colour = S.MUTED, w = B.W })
  -- Another player: target them (close by) and challenge them
  local cy = wy + 24
  local t = B.target()
  local busy = g and g.now and not g.now.over and not m.result
  if t and t.kind == "player" and not t.me then
    local close = (t.distance or 99) <= B.RANGE
    local on = close and not busy
    c:button(0, cy, 200, 26, "Challenge " .. t.name, { style = "primary", key = "challenge", enabled = on,
      on = on and function() B.send(("tt challenge %d"):format(t.id)) end or nil,
      tip = close and "A friendly game: nothing changes hands." or "Stand closer to them to play." })
    c:button(208, cy, 150, 26, "For a card", { key = "challenge_ante", enabled = on,
      on = on and function() B.send(("tt challenge %d ante"):format(t.id)) end or nil,
      tip = "You each put up the best card in your hand you have a spare of; the winner takes the loser's." })
    local lost
    for id, l in pairs(m and m.book.lost or {}) do
      if l.holder == t.name then lost = id end
    end
    if lost then
      c:button(366, cy, 230, 26, "For " .. cards.get(lost).name, { style = "danger", key = "challenge_lost", enabled = on,
        on = on and function() B.send(("tt challenge %d lost"):format(t.id)) end or nil,
        tip = "Their lost card against your best spare. If they turn down three in a row, it hides again." })
    end
    if not close then c:text(lost and 606 or 370, cy + 5, "Stand closer to " .. t.name .. " to play.", { size = 0.8, colour = S.MUTED }) end
  else
    c:text(0, cy + 5, "To play another player: target them while you stand close by, then challenge them here.", { size = 0.8, colour = S.MUTED, w = B.W })
  end
end

-- The Sets tab: each set, how much of it you have, and its crest (click a set to see its crest big)
function B.draw_sets(c, x, y)
  local st = B.state
  local h = have()
  local rh = 38
  for i, set in ipairs(cards.SETS) do
    local ry = y + (i - 1) * rh
    local n, total = B.set_progress(set)
    local done = (h[set.crest] or 0) > 0
    local missing = {}
    for _, id in ipairs(set.cards) do
      if (h[id] or 0) == 0 then missing[#missing + 1] = cards.get(id).name end
    end
    local hot = c:region(x, ry, 580, rh - 4, { key = "set" .. i, on = function() st.pick = set.crest B.render() end,
      title = set.name, tip = #missing == 0 and "Every card found." or ("Still to find: " .. table.concat(missing, ", ") .. ".") })
    c:rect(x, ry, 580, rh - 4, (hot or st.pick == set.crest) and S.EDGE_HI or S.EDGE, { round = 5, line = 1 })
    c:text(x + 10, ry + 4, (set.name:gsub("^%l", string.upper)), { size = 0.9, bold = true, colour = done and S.GOLD or S.TEXT })
    c:text(x + 10, ry + 20, done and ("Complete: " .. cards.get(set.crest).name .. " is yours") or ("Crest: " .. cards.get(set.crest).name),
      { size = 0.75, colour = done and S.GOOD or S.MUTED })
    c:bar(x + 330, ry + 12, 170, 8, n / total, done and S.GOOD or S.GOLD)
    c:text(x + 570, ry + 9, ("%d / %d"):format(n, total), { size = 0.85, colour = S.TEXT, align = "right" })
  end
end

-- The Quests tab: the Card Club, the jobs' masters, the lost cards
local SUITS = { "Jack", "Clubs", "Diamonds", "Spades", "Hearts", "King" }
function B.draw_quests(c, x, y)
  local st = B.state
  local b = book()
  local W = 580
  -- The Card Club
  local club = b.club or {}
  local beaten = 0
  for r = 1, #cards.CLUB do if club[r] == "beaten" then beaten = beaten + 1 end end
  c:text(x, y, "The Card Club", { size = 1.0, bold = true, colour = S.GOLD })
  c:text(x + 140, y + 3, b.club_locked and "Card players talk: win a game anywhere and you'll hear of it."
    or ("%d of %d beaten"):format(beaten, #cards.CLUB), { size = 0.8, colour = S.MUTED })
  local ry = y + 24
  for r, cl in ipairs(cards.CLUB) do
    local state = club[r]
    local hot = c:region(x, ry, W, 18, { key = "club" .. r, on = function() st.pick = cl.card B.render() end,
      title = state and cl.title or "???", tip = state and cl.hint or "Not yet." })
    local label = state and ("%s  ·  %s, %s"):format(cl.title, cl.name, cl.place) or (SUITS[r] .. "  ·  ???")
    c:text(x + 8, ry, label, { size = 0.82, bold = state == "next", colour = state == "beaten" and S.GOOD or (state == "next" and S.GOLD or S.MUTED) })
    if state == "beaten" then c:text(x + W, ry, "Beaten", { size = 0.78, colour = S.GOOD, align = "right" }) end
    ry = ry + 19
    if state == "next" then
      ry = c:para(x + 20, ry, W - 20, cl.hint .. " Target them and press Play cards.", { size = 0.76, colour = S.TEXT }) + 4
    end
  end
  -- The jobs' masters
  ry = ry + 8
  local got = b.job_cards or {}
  local n = 0
  for _ in pairs(got) do n = n + 1 end
  c:text(x, ry, "The Major Arcana", { size = 1.0, bold = true, colour = S.GOLD })
  c:text(x + 160, ry + 3, ("%d of %d: one from each job's master"):format(n, #cards.MASTERS), { size = 0.8, colour = S.MUTED })
  ry = ry + 22
  local mine = b.job and master_of(b.job)
  if mine then
    local arc = cards.get(mine.card)
    ry = c:para(x + 8, ry, W - 8, got[mine.job] and ("You hold %s, the %s's Arcana. %s still plays you in %s, for fun."):format(arc.name, mine.job_name, mine.name, mine.place)
      or ("As a %s, beat %s in %s for %s, your job's Arcana: target them and press Play cards."):format(mine.job_name, mine.name, mine.place, arc.name),
      { size = 0.78, colour = S.TEXT }) + 4
  end
  -- The 22 in the Arcana's order, 0 The Fool to XXI The World: each its numeral over its job
  local order = {}
  for i, m in ipairs(cards.MASTERS) do order[#order + 1] = { m = m, id = 500 + i, n = cards.get(500 + i).arcana or i } end
  table.sort(order, function(a, b) return a.n < b.n end)
  local cx = x + 8
  for k, o in ipairs(order) do
    local m, have_it = o.m, got[o.m[1]]
    local arc = cards.get(o.id)
    local hot = c:region(cx, ry, 48, 30, { key = "job" .. m[1], on = function() st.pick = o.id B.render() end,
      title = cards.roman(o.n) .. " " .. arc.name, tip = ("The %s's Arcana: %s in %s."):format(m[2], (m[3]:gsub("_", " ")), m[5]) })
    c:rect(cx, ry, 48, 30, have_it and { 170, 128, 72, 150 } or { 255, 255, 255, hot and 30 or 12 }, { round = 4 })
    c:text(cx + 24, ry + 1, cards.roman(o.n), { size = 0.7, bold = true, colour = have_it and S.GOLD or S.MUTED, align = "center" })
    c:text(cx + 24, ry + 15, m[1], { size = 0.6, colour = have_it and S.TEXT or S.FAINT, align = "center" })
    cx = cx + 52
    if k == 11 then cx, ry = x + 8, ry + 34 end
  end
  ry = ry + 12
  ry = ry + 30
  -- The lost cards
  c:text(x, ry, "Lost cards", { size = 1.0, bold = true, colour = S.GOLD })
  c:text(x + 140, ry + 3, "One of each on the whole server. Solve a riddle where you stand:", { size = 0.8, colour = S.MUTED })
  c:button(x + W - 110, ry - 2, 110, 24, "Search here", { style = "primary", key = "search", on = function() B.send("tt search") end,
    tip = "Checks every riddle against where you stand, the hour, the weather, the day, the moon and your hand." })
  ry = ry + 26
  for _, l in ipairs({ 401, 402, 403, 404, 405 }) do
    local card = cards.get(l)
    local info = (b.lost or {})[l] or { holder = "" }
    local who = info.holder == "" and "Hidden" or (info.mine and "Yours" or ("Held by " .. (info.holder == "?" and "someone away" or info.holder)))
    local hot = c:region(x, ry, W, 18, { key = "lost" .. l, on = function() st.pick = l B.render() end, title = card.name, tip = cards.RIDDLES[l] })
    c:text(x + 8, ry, card.name, { size = 0.82, bold = true, colour = (hot or st.pick == l) and S.GOLD or S.TEXT })
    c:text(x + W, ry, who, { size = 0.78, colour = info.mine and S.GOOD or (info.holder == "" and S.MUTED or S.WARN), align = "right" })
    ry = ry + 20
  end
end

-- Your target, as the mod's own timer last saw it (init.lua keeps B.target_now fresh). game.target only answers
-- in the mod's phase: a draw started by a command (the Timeless menu's Open, /deck) runs outside it.
B.target_now = nil
function B.target()
  local ok, t = pcall(function() return game and game.target and game.target() end)
  if ok then
    B.target_now = t
    return t
  end
  return B.target_now
end

function B.setup(model)
  B.model = model
  ui.window(B.WIN, {
    title = "Tarot deck",
    width = B.W + 20,
    help = "Your tarot cards: the ones you have, the ones still to find, Champions' foils, and the hand of five you bring to the table.",
    elements = { { type = "canvas", id = "book", w = B.W, h = 790, draw = {} } },
  })
  Canvas.add(B.WIN, "book", B.W, B.draw)
  ui.on(B.WIN, function(win, e)
    if e.kind == "close" then return end
    Canvas.event(win, e)
  end)
end

-- The server's deck came in: an edit that's now saved is done
function B.on_book()
  local st = B.state
  if st.edit and B.model then
    local same = #st.edit == #B.model.book.hand
    for i, id in ipairs(st.edit) do if B.model.book.hand[i] ~= id then same = false end end
    if same then st.edit = nil st.note = "Hand saved." end
  end
  if st.note == "Saving..." then st.note = nil end
  B.render()
end

function B.render()
  if ui.is_open(B.WIN) then Canvas.render(B.WIN, "book") end
end

function B.toggle()
  if ui.is_open(B.WIN) then
    ui.close(B.WIN)
  else
    ui.open(B.WIN)
    B.send("tt book")
    B.render()
  end
end

return B
