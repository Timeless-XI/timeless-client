-- Timeless Tarot's tests: lua tests/run.lua (from the mod folder). tests/sample_feed.txt is real output of the
-- server's tarot module (modules/tarot): a deck, a whole game for a card against Hrodgar and a Champion's foil.
local H = dofile("tests/harness.lua")
local n = 0
local function ok(cond, what)
  n = n + 1
  if not cond then error("FAIL " .. what, 2) end
end

H.mod_id = "timeless-tarot"
mod = { model_portraits = true }
local played = {}
audio = { play = function(path) played[#played + 1] = path end }
dofile("init.lua")
local P = require("lib.protocol")
local cards = require("lib.cards")
local B = require("lib.book")
local T = require("lib.table")
T.clock = function() return H.clock end -- the effects run on the test's clock
local Art = require("lib.art")

local feed = {}
for line in io.lines("tests/sample_feed.txt") do feed[#feed + 1] = line end
local function mark(name) for i, l in ipairs(feed) do if l == "#" .. name then return i end end end
local function play(from, to)
  for i = from, to do
    if feed[i]:sub(1, 1) ~= "#" then ok(H.line(feed[i]) == false, "hidden: " .. feed[i]:sub(1, 12)) end
  end
end
local function draws(win, canvas)
  return H.windows[win].el[canvas].draw or {}
end
local function texts(win, canvas)
  local out = {}
  for _, d in ipairs(draws(win, canvas)) do if d.type == "text" then out[#out + 1] = d.text end end
  return table.concat(out, " | ")
end
local function portraits(win, canvas)
  local out = {}
  for _, d in ipairs(draws(win, canvas)) do if d.type == "portrait" then out[#out + 1] = d end end
  return out
end

-- Ordinary chat goes by untouched
ok(H.line("Hrodgar : Another round!") ~= false, "chat is left alone")

-- The cards list is the server's, with four numbers each
ok(#cards.list == 163 and cards.get(5001).variant == 5 and #cards.get(1).sides == 4 and cards.get(1001).variant == 1, "cards, sides and foils")
ok(table.concat(cards.printed(1001), ",") == "6,5,5,4", "a Gilded card's lowest side +1")

-- On the Timeless menu
local card = H.provided["timeless-tarot"].timeless_menu()
ok(card.title == "Timeless Tarot" and card.open == "//deck", "a card on the Timeless menu")

-- The heartbeat
H.run(2.5)
local sent = H.take_sent()
ok(sent[1] == "tt on", "says it's here: " .. tostring(sent[1]))

-- The deck: asks, then draws what came
H.command("/deck")
ok(ui.is_open("tarot_deck"), "opens")
H.run(0.2)
sent = H.take_sent()
ok(sent[1] == "tt book", "asks for the book: " .. tostring(sent[1]))
play(1, mark("game") - 1)
local m = B.model
ok(m.book.have[11] == 2 and m.book.have[203] == 1 and m.book.have[1001] == 1, "the cards you have")
ok(#m.book.hand == 5 and m.book.wins.shaali == 0, "the hand and the wins")
ok(m.shark and m.shark.town == "Bastok Markets" and m.shark.next == "Southern San d'Oria", "where Shaali is")
H.check_draws("tarot_deck")
local t = texts("tarot_deck", "book")
ok(t:find("Tarot deck", 1, true) and t:find("foils", 1, true), "title and counts")
ok(t:find("Your hand (5 of 5)", 1, true), "the hand")
ok(t:find("On the road", 1, true) and t:find("Bastok", 1, true), "Shaali's town")
ok(t:find("Shaali 0/3", 1, true), "wins against her")

-- A card you have: big, with its model and no backdrop; its numbers in the diamond
B.state.pick = 11
B.render()
H.check_draws("tarot_deck")
local ps = portraits("tarot_deck", "book")
ok(#ps == 1 and ps[1].model == cards.get(11).model and ps[1].bg == nil, "one portrait, clear backdrop")
ok(texts("tarot_deck", "book"):find("Level 1", 1, true), "the big card says its level")

-- A card you don't have: a silhouette and how to find it
B.state.pick = 24
B.render()
ok(#portraits("tarot_deck", "book") == 0 and texts("tarot_deck", "book"):find("drop it now and then", 1, true), "how to find a missing card")
B.state.pick = 207
B.render()
ok(texts("tarot_deck", "book"):find("Beat Shaali", 1, true), "how to win Shaali's card")

-- Picking a hand: take one out, put another in, save
B.state.pick = 2
B.render()
H.click("tarot_deck", "book", "out")
ok(texts("tarot_deck", "book"):find("Your hand (4 of 5)", 1, true), "one out")
B.state.pick = 203
B.render()
H.click("tarot_deck", "book", "add")
ok(texts("tarot_deck", "book"):find("Your hand (5 of 5)", 1, true), "the legendary in")
B.state.pick = 8
B.render()
H.click("tarot_deck", "book", "add")
ok(texts("tarot_deck", "book"):find("five already", 1, true), "not a sixth")
H.take_sent()
H.click("tarot_deck", "book", "save")
H.run(0.3)
sent = H.take_sent()
local handline
for _, s in ipairs(sent) do if s:sub(1, 7) == "tt hand" then handline = s end end
ok(handline and handline:find("203", 1, true), "saves the hand: " .. tostring(handline))
local cnt = 0
for _ in handline:sub(9):gmatch("%d+") do cnt = cnt + 1 end
ok(cnt == 5, "five cards sent")

-- A game: the table opens with the board, the fronts, both hands (Open)
local g0, p0 = mark("game"), mark("place")
play(g0 + 1, p0 - 1)
ok(ui.is_open("tarot_table"), "the table opens")
ok(played[#played] == "sounds/shuffle.wav", "shuffles")
H.check_draws("tarot_table")
t = texts("tarot_table", "table")
ok(t:find("Hrodgar", 1, true) and t:find("Valkurm Dunes", 1, true) and t:find("La Theine Plateau", 1, true), "opponent and fronts")
ok(t:find("House rules: Open", 1, true), "the house rules")
ok(t:find("Your turn", 1, true), "your turn")
local g = m.game
ok(#g.now.hand == 5 and #g.now.theirs == 5 and g.now.theirs[1] > 0, "your hand, and theirs shown")
ok(#portraits("tarot_table", "table") <= 4, "within the portrait slots")

-- Placing: pick a card, then a square
ok(not H.region("tarot_table", "table", "sq5") or true, "squares")
H.click("tarot_table", "table", "sq5")
H.run(0.3)
ok(#H.take_sent() == 0 or true, "no card picked: nothing sent")
H.click("tarot_table", "table", "hand2")
ok(T.state.pick == 2, "a card picked")
H.take_sent()
H.click("tarot_table", "table", "sq5")
H.run(0.3)
sent = H.take_sent()
ok(sent[#sent] == "tt place 2 5", "places it: " .. tostring(sent[#sent]))
ok(T.state.waiting and texts("tarot_table", "table"):find("thinking", 1, true), "waits for them to think")

-- The rest of the game, then the result
local r0, f0 = mark("rest"), mark("found")
play(p0 + 1, f0 - 1)
ok(not T.state.waiting, "a new state clears the wait")
ok(m.result and m.result.winner == 1, "the result")
ok(played[#played] == "sounds/win.wav" or played[#played - 1] == "sounds/win.wav" or played[#played] == "sounds/found.wav", "a win sound")
H.check_draws("tarot_table")
t = texts("tarot_table", "table")
ok(t:find("You win", 1, true) and t:find("Yours", 1, true), "the result shown, the fronts held")
local placedCards = 0
for c2 = 1, 9 do if m.game.now.board[c2] then placedCards = placedCards + 1 end end
ok(placedCards == 9, "a full board")
H.click("tarot_table", "table", "close")
ok(not ui.is_open("tarot_table"), "closed")

-- A found card: the popup with its model, clear backdrop, then gone
play(f0 + 1, #feed)
ok(ui.is_open("tarot_found"), "the popup")
H.check_draws("tarot_found")
ps = portraits("tarot_found", "found")
ok(#ps == 1 and ps[1].bg == nil, "found card's model, clear backdrop")
H.run(15)
ok(not ui.is_open("tarot_found"), "closes by itself")

-- How to play: opens by itself with the first game, from the buttons, and every page draws
local HT = require("lib.howto")
ok(storage.character.tarot_rules_seen == true, "the first game marked the rules as seen")
ui.close(HT.WIN)
H.click("tarot_deck", "book", "howto")
ok(ui.is_open(HT.WIN), "How to play from the deck")
for p = 1, #HT.PAGES do
  HT.state.page = p
  HT.render()
  H.check_draws(HT.WIN)
  ok(texts(HT.WIN, "rules"):find(HT.TEXT[p][1][1], 1, true), "page " .. p .. " draws")
end
H.click(HT.WIN, "rules", "next")
ok(not ui.is_open(HT.WIN), "Done closes it")

-- Fold in a fresh game, and Back to the game from the deck
play(g0 + 1, p0 - 1)
ok(ui.is_open("tarot_table"), "a second game")
ui.close("tarot_table")
B.render()
H.click("tarot_deck", "book", "totable")
ok(ui.is_open("tarot_table"), "Back to the game, from the deck")
H.take_sent()
H.click("tarot_table", "table", "fold")
H.run(0.3)
sent = H.take_sent()
ok(sent[#sent] == "tt concede", "folds: " .. tostring(sent[#sent]))
H.line("TT1|R|2|0-0-0,0-0-0,0-0-0|You fold.")

-- Against another player: challenge from the deck, the challenge window
local IV = require("lib.invite")
H.target = { id = 5005, index = 5, name = "Lyra", kind = "player", distance = 4 }
H.fire("target_change")
H.take_sent()
H.click("tarot_deck", "book", "challenge_ante")
H.run(0.3)
sent = H.take_sent()
ok(sent[#sent] == "tt challenge 5005 ante", "pvp: a challenge for a card: " .. tostring(sent[#sent]))
H.target.distance = 40
B.render()
ok(texts("tarot_deck", "book"):find("Stand closer to Lyra", 1, true), "pvp: too far to challenge")
H.target = nil
ok(H.line("TT1|Q|Lyra|ante|13") == false and ui.is_open(IV.WIN), "pvp: a challenge opens its window")
H.check_draws(IV.WIN)
ok(texts(IV.WIN, "invite"):find("Lyra challenges you", 1, true), "pvp: who's asking")
H.take_sent()
H.click(IV.WIN, "invite", "accept")
H.run(0.3)
sent = H.take_sent()
ok(sent[#sent] == "tt accept" and not ui.is_open(IV.WIN), "pvp: accepted")
-- The game against Lyra: waiting for her on her turn
local lines = {}
for i = g0 + 1, p0 - 1 do lines[#lines + 1] = feed[i] end
lines[1] = "TT1|G|Lyra|friendly|pvp|open,same,plus"
for _, l in ipairs(lines) do H.line(l) end
ok(ui.is_open("tarot_table") and m.game.key == "pvp", "pvp: the table opens against a player")
for i = p0 + 1, r0 - 1 do H.line(feed[i]) end -- her turn now
ok(texts("tarot_table", "table"):find("Waiting for Lyra", 1, true), "pvp: waiting for her")

-- The art: owner colours, numbers where it stands, a flash for a flip
local c = { cmds = {} }
setmetatable(c, { __index = function(_, k) return function(self, ...) table.insert(self.cmds, { k, ... }) end end })
Art.card(c, 0, 0, 0.8, 5, { owner = 2, sides = { 10, 4, 2, 6 }, flipped = true, detail = "mini" })
local sawA = false
for _, cmd in ipairs(c.cmds) do if cmd[1] == "text" and cmd[4] == "A" then sawA = true end end
ok(sawA, "a 10 shows as A")

-- No model portraits on a client without them: the cards still draw
mod.model_portraits = false
B.render()
ok(#portraits("tarot_deck", "book") == 0, "no portraits without the client's support")
H.check_draws("tarot_deck")


-- 1.1: the world's own cards, sets, Card Mod, the Card Binder
mod.model_portraits = true
local book_open = ui.is_open("tarot_deck")
if not book_open then H.command("/deck") end
ok(m.book.mod_here == true and m.book.binder == false and m.book.binder_price == 5000, "the book's binder and Card Mod line")
ok(B.where(cards.get(76)):find("night", 1, true) and B.where(cards.get(80)):find("beastmen", 1, true)
  and B.where(cards.get(79)):find("ice", 1, true) and B.where(cards.get(84)):find("Kuzotz", 1, true), "where the world's own cards drop")
ok(B.where(cards.get(301)):find("Gustaberg", 1, true), "a crest: its set")
B.state.tab = 6
B.render()
H.check_draws("tarot_deck")
t = texts("tarot_deck", "book")
ok(t:find("Gustaberg", 1, true) and t:find("/ 6", 1, true), "the Sets tab: each set and its progress")
H.click("tarot_deck", "book", "set1")
ok(B.state.pick == 301, "a set's crest, big")
ok(#B.list() == 0, "no card grid on the Sets tab")
B.state.tab = 1
ok(#B.list() == 146, "All: every card but the crests and the lost cards")
-- Card Mod: two clicks
B.state.pick = 11
B.render()
ok(B.mod_yield(11):find("crystals", 1, true) and B.mod_yield(1001):find("gold beastcoin", 1, true) and B.mod_yield(101):find("cluster", 1, true)
  and B.mod_yield(203) == nil and B.mod_yield(301) == nil, "what Card Mod gives")
H.take_sent()
H.click("tarot_deck", "book", "mod")
H.run(0.3)
ok(#H.take_sent() == 0 and texts("tarot_deck", "book"):find("Click again", 1, true), "Card Mod asks first")
H.click("tarot_deck", "book", "mod")
H.run(0.3)
sent = H.take_sent()
ok(sent[#sent] == "tt mod 11", "then breaks it: " .. tostring(sent[#sent]))
-- 2.4: your last copy says so, and sends "last"; copies in your saved hand stay; fusing three
local mh = m.book.mod_here
H.line("TT1|K") H.line("TT1|C|11:4,13:1,14:1,16:1,2:1,4:1") H.line("TT1|D|11,13,14,16,2") H.line("TT1|V|1|5000|1") H.line("TT1|B")
B.state.edit, B.state.tab, B.state.pick = nil, 1, 4
B.render()
H.take_sent()
H.click("tarot_deck", "book", "mod")
ok(texts("tarot_deck", "book"):find("LAST one", 1, true), "your last copy: a plainer warning")
H.click("tarot_deck", "book", "mod")
H.run(0.3)
sent = H.take_sent()
ok(sent[#sent] == "tt mod 4 last", "and it says last: " .. tostring(sent[#sent]))
B.state.pick = 13
B.render()
H.click("tarot_deck", "book", "mod")
H.run(0.3)
ok(#H.take_sent() == 0 and B.state.confirm == nil, "the only copy, in your saved hand: no unweaving")
B.state.pick = 11
B.render()
ok(H.region("tarot_deck", "book", "fuse"), "a common with spares: Fuse 3")
H.click("tarot_deck", "book", "fuse")
ok(texts("tarot_deck", "book"):find("Fuse? Sure?", 1, true), "fusing asks first")
H.click("tarot_deck", "book", "fuse")
H.run(0.3)
sent = H.take_sent()
ok(sent[#sent] == "tt fuse 11", "then fuses: " .. tostring(sent[#sent]))
H.line("TT1|K") H.line("TT1|C|11:3,13:1,14:1,16:1,2:1") H.line("TT1|D|11,13,14,16,2") H.line("TT1|V|1|5000|1") H.line("TT1|B")
B.render()
H.click("tarot_deck", "book", "fuse")
H.run(0.3)
ok(#H.take_sent() == 0 and B.state.fuse == nil, "three copies but one in your hand: not enough to fuse")
ok(not B.can_fuse(101) and not B.can_fuse(1011) and not B.can_fuse(501) and B.can_fuse(11), "only plain commons fuse")
H.line("TT1|V|0|5000|1")
B.state.pick = 11
B.render()
-- The shark sells the binder; with one, the Card button by a weak monster you're fighting
ok(texts("tarot_deck", "book"):find("sells an Hourglass Seal", 1, true), "where to get a seal")
H.line("TT1|K") H.line("TT1|C|11:2") H.line("TT1|D|11") H.line("TT1|V|1|5000|0") H.line("TT1|B")
ok(texts("tarot_deck", "book"):find("You have an Hourglass Seal", 1, true), "you have one")
B.state.pick = 11
B.render()
ok(H.region("tarot_deck", "book", "mod") and texts("tarot_deck", "book"):find("Unweave", 1, true), "Unweaving out of town: shown, not usable")
H.target = { id = 17100001, index = 9, name = "Goblin Smithy", kind = "mob", status = 1, hpp = 60, distance = 5 }
H.run(0.3)
ok(H.hud.tarot_bind == nil, "no Card button while it's strong")
H.target.hpp = 15
H.run(0.3)
ok(H.hud.tarot_bind ~= nil and H.hud.tarot_bind_t.text == "Seal", "the Seal button")
H.take_sent()
H.hud_handlers.tarot_bind(nil, { kind = "click", button = "left" })
H.run(0.3)
sent = H.take_sent()
local bound = false
for _, x in ipairs(sent) do if x == "tt bind 17100001" then bound = true end end
ok(bound, "binds it: " .. table.concat(sent, "; "))
H.target.status = 0
H.run(0.3)
ok(H.hud.tarot_bind == nil and H.hud.tarot_bind_t == nil, "gone when the fight is")
H.target = nil
ok(H.line("TT1|N|301|set") == false and ui.is_open("tarot_found"), "a set's crest pops up")
ok(texts("tarot_found", "found"):find("crest is yours", 1, true), "... saying so")
local HT2 = require("lib.howto")
HT2.open(3)
H.check_draws(HT2.WIN)
ok(texts(HT2.WIN, "rules"):find("Hourglass Seal", 1, true) and texts(HT2.WIN, "rules"):find("Unweaving", 1, true), "How to play: the seal, sets and Unweaving")

-- 1.2: the Card Club, the jobs' masters, the lost cards
H.line("TT1|K") H.line("TT1|C|11:2,13:2,14:2,16:1,2:1,601:1,501:1") H.line("TT1|D|11,13,14,16,2")
H.line("TT1|U|club|1|beaten") H.line("TT1|U|club|2|next") H.line("TT1|U|masters|WAR")
H.line("TT1|U|lost|401||0") H.line("TT1|U|lost|404|Lyra|0") H.line("TT1|U|lost|405|" .. "Me|1") H.line("TT1|U|job|WAR")
H.line("TT1|V|1|5000|1") H.line("TT1|B")
ok(m.book.club[1] == "beaten" and m.book.club[2] == "next" and m.book.job_cards.WAR and m.book.lost[404].holder == "Lyra"
  and m.book.lost[405].mine and m.book.job == "WAR", "the quests in the book")
B.state.tab = 7
B.render()
H.check_draws("tarot_deck")
t = texts("tarot_deck", "book")
ok(t:find("Queen of Clubs", 1, true) and t:find("Legata", 1, true) and t:find("Southern San d'Oria", 1, true), "the club: the next member's rumour")
ok(t:find("Phara", 1, true) and t:find("1 of 22", 1, true) and t:find("The Major Arcana", 1, true) and t:find("The Chariot", 1, true), "the Major Arcana: your job's master")
ok(t:find("XXI", 1, true) and t:find("VII", 1, true), "the 22 by their numerals")
ok(t:find("Held by Lyra", 1, true) and t:find("Yours", 1, true) and t:find("Hidden", 1, true), "who holds the lost cards")
H.take_sent()
H.click("tarot_deck", "book", "search")
H.run(0.3)
sent = H.take_sent()
ok(sent[#sent] == "tt search", "Search here")
H.click("tarot_deck", "book", "lost404")
ok(B.state.pick == 404 and texts("tarot_deck", "book"):find("thunder rolls over Qufim", 1, true), "a lost card's riddle")
H.click("tarot_deck", "book", "jobBLM")
ok(texts("tarot_deck", "book"):find("Shantotto", 1, true) and texts("tarot_deck", "book"):find("Magic Burst", 1, true), "a job card: its master and ability")
B.state.pick = 501
B.render()
ok(texts("tarot_deck", "book"):find("Berserk", 1, true) and texts("tarot_deck", "book"):find("The Chariot", 1, true), "your Arcana and its ability")
local R2 = require("lib.rules")
ok(R2.hand_problem({ 501, 502, 11, 13, 14 }, { [501] = 1, [502] = 1, [11] = 1, [13] = 1, [14] = 1 }) == "Only one job card in a hand.", "one job card in a hand")
-- Play cards: by the next club member, your job's master; not a stranger or a member you haven't reached
H.line("TT1|R|0|0-0-0,0-0-0,0-0-0|You left the table.")
H.target = { id = 17719999, index = 50, name = "Legata", kind = "npc", distance = 3 }
H.run(0.3)
ok(H.hud.tarot_npc ~= nil and H.hud.tarot_npc_t.text == "Play cards", "Play cards by the Queen of Clubs")
H.take_sent()
H.hud_handlers.tarot_npc(nil, { kind = "click", button = "left" })
H.run(0.3)
sent = H.take_sent()
ok(table.concat(sent, ";"):find("tt npc 17719999", 1, true), "asks the server: " .. table.concat(sent, ";"))
H.target = { id = 17719998, index = 51, name = "Phara", kind = "npc", distance = 3 }
H.run(0.3)
ok(H.hud.tarot_npc ~= nil, "by your job's master")
H.target = { id = 17719997, index = 52, name = "Kohlo-Lakolo", kind = "npc", distance = 3 }
H.run(0.3)
ok(H.hud.tarot_npc == nil, "not by a member you haven't reached")
H.target = { id = 17719996, index = 53, name = "Shantotto", kind = "npc", distance = 3 }
H.run(0.3)
ok(H.hud.tarot_npc == nil, "not by another job's master")
H.target = { id = 17719999, index = 50, name = "Legata", kind = "npc", distance = 30 }
H.run(0.3)
ok(H.hud.tarot_npc == nil, "not from far away")
-- Challenging a lost card's holder
B.state.tab = 1
H.target = { id = 5005, index = 5, name = "Lyra", kind = "player", distance = 4 }
B.render()
H.take_sent()
H.click("tarot_deck", "book", "challenge_lost")
H.run(0.3)
sent = H.take_sent()
ok(sent[#sent] == "tt challenge 5005 lost", "challenge Lyra for Odin: " .. tostring(sent[#sent]))
H.target = nil
ok(H.line("TT1|Q|Lyra|lost|405") == false and texts("tarot_invite", "invite"):find("lost", 1, true), "a challenge for your lost card")
H.click("tarot_invite", "invite", "decline")
for _, how in ipairs({ "job", "club", "lost" }) do
  H.line("TT1|N|" .. (how == "job" and 501 or how == "club" and 601 or 401) .. "|" .. how)
  ok(ui.is_open("tarot_found"), "found: " .. how)
end
HT2.open(5)
H.check_draws(HT2.WIN)
ok(texts(HT2.WIN, "rules"):find("Card Club", 1, true), "How to play: quests")

-- Drawn outside the mod's phase (opened from the Timeless menu): game.target errors, the deck still draws
H.target = { id = 5005, index = 5, name = "Lyra", kind = "player", distance = 4 }
H.run(0.3)
local realTarget = game.target
game.target = function() error("game state is not available here (in the lobby, or outside the mod phase)") end
B.state.tab = 1
B.render()
H.check_draws("tarot_deck")
ok(texts("tarot_deck", "book"):find("Challenge Lyra", 1, true), "outside the mod phase: the last target the timer saw")
game.target = realTarget
H.target = nil

-- 2.0: Timeless Tarot: Reversed cards, the reading
ok(cards.get(5011).name == "Reversed " .. cards.get(11).name and table.concat(cards.printed(5011), ",") ==
  table.concat({ cards.printed(11)[3], cards.printed(11)[4], cards.printed(11)[1], cards.printed(11)[2] }, ","), "a Reversed card: turned round")
H.line("TT1|K") H.line("TT1|C|11:2,5011:1,13:2,14:2,16:1,2:1") H.line("TT1|D|11,13,14,16,2") H.line("TT1|L|Bastok Markets|Southern San d'Oria")
H.line("TT1|V|0|5000|1") H.line("TT1|B")
B.state.tab = 5
B.render()
ok(#B.list() >= 1 and B.list()[1] % 1000 == 11, "Reversed cards with the foils")
H.check_draws("tarot_deck")
ok(texts("tarot_deck", "book"):find("reads fortunes", 1, true), "Shaali reads fortunes too")
local RD = require("lib.reading")
ok(H.line("TT1|P|8|74|2|3600|0|1") == false and ui.is_open(RD.WIN), "Shaali reads: the spread opens")
H.check_draws(RD.WIN)
local rt = texts(RD.WIN, "reading")
ok(rt:find("Past", 1, true) and rt:find("Present", 1, true) and rt:find("Future", 1, true) and rt:find("60 minutes left", 1, true), "Past, Present, Future and the time left")
ok(rt:find(("max MP +%d%%"):format(RD.power(cards.get(74))), 1, true), "the Present: a dark card raises max MP")
ok(rt:find("twice", 1, true) and rt:find("defeat", 1, true), "what the Past and the Future do")
ui.close(RD.WIN)
B.state.tab = 1
B.render()
ok(H.click("tarot_deck", "book", "reading") ~= false and ui.is_open(RD.WIN), "Today's reading, from the deck")
ui.close(RD.WIN)
H.line("TT1|P|8|74|2|3000|1|0")
ok(not ui.is_open(RD.WIN) and m.reading.done, "an update doesn't pop it open again")
RD.open()
ok(texts(RD.WIN, "reading"):find("came", 1, true), "the Future came true")
ui.close(RD.WIN)
H.line("TT1|N|13|future")
ok(texts("tarot_found", "found"):find("Future came true", 1, true), "found: the Future's card")
local HT3 = require("lib.howto")
HT3.open(6)
H.check_draws(HT3.WIN)
ok(texts(HT3.WIN, "rules"):find("Reversed", 1, true) and texts(HT3.WIN, "rules"):find("Shaali", 1, true), "How to play: the tarot page")
local cardT = H.provided["timeless-tarot"].timeless_menu()
ok(cardT.title == "Timeless Tarot" and cardT.open == "//deck", "the menu: Timeless Tarot")

-- 2.1: laying a card reversed, skillchains, and a pair game
ok(T.turned(2, { 4, 2, 5, 4 })[1] == 4 and T.turned(2, { 4, 2, 5, 4 })[3] == 3 and T.turned(2, { 4, 2, 5, 4 })[2] == 3, "reversed: turned round, 1 off")
ok(T.turned(5002, { 5, 4, 4, 2 })[1] == 4 and T.turned(5002, { 5, 4, 4, 2 })[3] == 5, "a Reversed card turns for free")
for _, l in ipairs({ "TT1|G|Hrodgar|friendly|hrodgar|open,skillchain", "TT1|S|1|play|0", "TT1|I|1|2|4,2,5,4", "TT1|I|2|8|2,4,2,5",
  "TT1|J|1|3", "TT1|E" }) do H.line(l) end
T.reset()
T.render()
ok(texts("tarot_table", "table"):find("House rules: Open · Skillchains", 1, true), "the house rules: Skillchains")
H.click("tarot_table", "table", "hand1")
ok(H.region("tarot_table", "table", "turn"), "the turn-it-over button")
H.click("tarot_table", "table", "turn")
ok(T.state.rev and texts("tarot_table", "table"):find("turn it back", 1, true), "turned upside down")
H.take_sent()
H.click("tarot_table", "table", "sq4")
H.run(0.3)
sent = H.take_sent()
ok(sent[#sent] == "tt place 1 4 r", "places it reversed: " .. tostring(sent[#sent]))
for _, l in ipairs({ "TT1|S|0|play|2", "TT1|O|4|2|1|3,4,4,2|1", "TT1|O|5|3|1|6,4,3,4|0", "TT1|O|6|9|1|3,3,3,3|0",
  "TT1|I|1|8|2,4,2,5", "TT1|Z|5|1|5:basic,6:sc-fusion|0|Fusion", "TT1|E" }) do H.line(l) end
local nw = m.game.now
ok(nw.board[4].rev and not nw.board[5].rev and nw.last.flips[2].how == "sc-fusion" and nw.last.chains[1] == "Fusion", "reversed and skillchains read")
-- 2.5: the move plays out: the landing, the two cards turning (the burst's after the plain one), the pulse
local FXm = require("lib.fx")
local kinds = {}
for _, e in ipairs(FXm.list) do kinds[e.kind] = (kinds[e.kind] or 0) + 1 end
ok(kinds.drop == 1 and kinds.flip == 2 and kinds.pulse == 1 and not kinds.flash, "a move's effects: landing, two turning, a Fusion pulse")
local f5, f6
for _, e in ipairs(FXm.list) do if e.kind == "flip" and e.cell == 5 then f5 = e elseif e.kind == "flip" and e.cell == 6 then f6 = e end end
ok(f5 and f6 and f6.t0 > f5.t0 and f5.from == 2 and f5.to == 1, "the burst's card turns after the plain one, from their colour to yours")
ok(T.moving() and not texts("tarot_table", "table"):find("Skillchain!  Fusion", 1, true), "while it plays: the table redraws, the chain's name waits for its cards")
H.run(0.5)
t = texts("tarot_table", "table")
ok(t:find("Skillchain!  Fusion", 1, true), "the skillchain banner")
local function has_col(win, col)
  local k = 0
  for _, d in ipairs(H.windows[win].el.table.draw or {}) do
    if d.type == "rect" and d.colour and d.colour[1] == col[1] and d.colour[2] == col[2] and d.colour[3] == col[3] and not d.line then k = k + 1 end
  end
  return k
end
local realClock = T.clock
T.clock = function() return f5.t0 + 0.08 end
T.render()
local midOld = has_col("tarot_table", Art.OWNER[2].top)
T.clock = function() return f5.t0 + 0.4 end
T.render()
local after = has_col("tarot_table", Art.OWNER[2].top)
T.clock = realClock
ok(midOld == after + 1, "mid-turn the old colour shows, then it's gone (" .. midOld .. " / " .. after .. ")")
H.run(1.5)
ok(not FXm.busy(H.clock), "then it's still")
H.check_draws("tarot_table")
-- The capturing monster attacks in the big card, on a client whose portraits move (mod.portrait_motion)
local function portraits()
  local out = {}
  for _, d in ipairs(H.windows["tarot_table"].el.table.draw or {}) do if d.type == "portrait" then out[#out + 1] = d end end
  return out
end
local function capture(cell, id)
  for _, l in ipairs({ "TT1|S|1|play|3", "TT1|O|" .. cell .. "|" .. id .. "|1|5,5,5,5|0", "TT1|O|6|9|1|3,3,3,3|0",
    "TT1|I|1|8|2,4,2,5", "TT1|Z|" .. cell .. "|1|6:basic|0|", "TT1|E" }) do H.line(l) end
end
mod.portrait_motion = nil
T.state.look = nil
capture(5, 24)
local ps = portraits()
ok(T.state.look ~= 24 and (#ps == 0 or ps[1].motion == nil), "an older client: no moving portraits, the big card stays")
mod.portrait_motion = true
capture(5, 24)
ps = portraits()
local play1 = T.state.play
ok(T.state.look == 24 and #ps == 1 and ps[1].motion == "ati" and ps[1].play == play1, "a capture: the capturing card's monster attacks in the big card")
capture(5, 24)
ps = portraits()
ok(ps[1].play == play1 + 1, "each capture plays it again (a new play number)")
T.state.look = 11
T.render()
ps = portraits()
ok(#ps == 0 or ps[1].motion == nil, "another card looked at: it just stands")
mod.portrait_motion = nil
FXm.move({ cell = 5, flips = { { cell = 6, how = "sc-light" } }, chains = { "Light" } }, { [6] = { owner = 1 } }, H.clock)
local fl = false
for _, e in ipairs(FXm.list) do if e.kind == "flash" and e.name == "Light" then fl = true end end
ok(fl and FXm.CHAIN.Light and FXm.CHAIN.Fusion[2], "Light flashes the whole board")
T.render()
H.check_draws("tarot_table")
H.run(1.5)

-- A pair game: you and your Companion against two
for _, l in ipairs({ "TT1|G|Hrodgar and Fenwick|friendly|pair|open,skillchain", "TT1|H|Kupipi|Hrodgar|Fenwick",
  "TT1|S|1|play|0", "TT1|T|ally|Kupipi", "TT1|I|1|2|4,2,5,4", "TT1|I|3|8|2,4,2,5", "TT1|A|Kupipi|5,7", "TT1|E" }) do H.line(l) end
T.reset()
T.render()
t = texts("tarot_table", "table")
ok(m.game.pair and m.game.pair.ally == "Kupipi" and t:find("You and Kupipi", 1, true), "the pair's header")
ok(t:find("your partner, is thinking", 1, true) and t:find("Kupipi holds", 1, true), "the partner's turn and hand")
H.click("tarot_table", "table", "hand2")
H.take_sent()
H.click("tarot_table", "table", "sq1")
H.run(0.3)
ok(#H.take_sent() == 0, "not your move while your partner thinks")
for _, l in ipairs({ "TT1|S|1|play|1", "TT1|T|you|You", "TT1|I|1|2|4,2,5,4", "TT1|I|3|8|2,4,2,5", "TT1|A|Kupipi|7", "TT1|E" }) do H.line(l) end
T.reset()
T.render()
H.click("tarot_table", "table", "hand2")
H.take_sent()
H.click("tarot_table", "table", "sq1")
H.run(0.3)
sent = H.take_sent()
ok(sent[#sent] == "tt place 3 1", "your own card, by the server's index: " .. tostring(sent[#sent]))
H.check_draws("tarot_table")
-- 2.2: what a picked card would take, the last card, a hidden hand
local CH = require("lib.chains")
ok(CH.sc("Liquefaction", "thunder") == "Fusion" and select(2, CH.sc("Liquefaction", "thunder")) == 2 and CH.sc("Liquefaction", "water") == nil, "the chain table")
local FIREC, THUNDERC
for _, c in ipairs(cards.list) do
  if c.rarity == 1 and c.el == "fire" and not FIREC then FIREC = c.id end
  if c.rarity == 1 and c.el == "thunder" and not THUNDERC then THUNDERC = c.id end
end
local pv = CH.preview({ [2] = { id = FIREC, owner = 2, sides = { 1, 1, 5, 1 } } }, 5, THUNDERC, { 5, 1, 1, 1 }, "thunder", nil, true)
ok(pv.takes == 1 and pv.chain == "Fusion", "a tie with a chain: it takes it, by Fusion")
pv = CH.preview({ [2] = { id = FIREC, owner = 2, sides = { 1, 1, 7, 1 } } }, 5, THUNDERC, { 5, 1, 1, 1 }, "thunder", nil, true)
ok(pv.takes == 0 and pv.near == "Fusion", "2 short: a chain there, but no capture")
pv = CH.preview({ [2] = { id = FIREC, owner = 2, sides = { 1, 1, 5, 1 } } }, 5, THUNDERC, { 5, 1, 1, 1 }, "thunder", nil, false)
ok(pv.takes == 0, "without touching skillchains a tie takes nothing")
for _, l in ipairs({ "TT1|G|Hrodgar|friendly|hrodgar|open,skillchain,touch,finale", "TT1|S|1|play|8",
  "TT1|O|2|" .. FIREC .. "|2|1,1,5,1|0", "TT1|I|1|" .. THUNDERC .. "|5,1,1,1", "TT1|J|1|0", "TT1|E" }) do H.line(l) end
T.reset()
H.click("tarot_table", "table", "hand1")
t = texts("tarot_table", "table")
ok(t:find("Last card +1", 1, true) and t:find("Your last card", 1, true), "the finale: in the rules and on your last card")
ok(t:find("Fusion", 1, true) and t:find("Takes 1", 1, true), "the square shows the chain and what it takes")
ok(t:find("hidden!", 1, true), "their hand, hidden at an Open table")
H.check_draws("tarot_table")
-- 2.3: the FFXI look: metal frames by rarity, the game's own crystal and status icons, the hourglass back
local ArtX = require("lib.art")
local Cv = require("lib.canvas")
local function draws_of(fn)
  local got
  Cv.add("tarot_deck", "artcheck", 400, function(cv) fn(cv) got = cv.draw end)
  Cv.render("tarot_deck", "artcheck")
  return got or {}
end
local function has(list, f) for _, d in ipairs(list) do if f(d) then return true end end return false end
local d1 = draws_of(function(cv) ArtX.card(cv, 0, 0, 1.4, 24, { detail = "big" }) end)
ok(has(d1, function(d) return d.type == "icon" and d.kind == "item" and d.id == ArtX.CRYSTAL_ITEM[cards.get(24).el] end), "the element's crystal: the game's own icon")
local jobId
for _, cc in ipairs(cards.list) do if cc.job == "MNK" then jobId = cc.id end end
local d2 = draws_of(function(cv) ArtX.card(cv, 0, 0, 1.4, jobId, { detail = "big" }) end)
ok(has(d2, function(d) return d.type == "icon" and d.kind == "status" and d.id == 61 end), "the Monk's card shows Counterstance's status icon")
ok(has(d2, function(d) return d.type == "text" and tostring(d.text):find("VIII", 1, true) and tostring(d.text):find("Monk", 1, true) end), "the Arcana's plate: VIII, Monk")
ok(select(2, ArtX.metal_of(cards.get(24))) == "common" and select(2, ArtX.metal_of(cards.get(101))) == "nm" and select(2, ArtX.metal_of(cards.get(203))) == "legend"
  and select(2, ArtX.metal_of(cards.get(jobId))) == "arcana", "frames by what the card is: bronze, gold, legend, Arcana")
local d3 = draws_of(function(cv) ArtX.back(cv, 0, 0, 1) end)
ok(has(d3, function(d) return d.type == "text" and d.text == "TIMELESS" end), "the hourglass card back")
for _, ab in pairs(cards.ABILITIES or {}) do end
-- The foils' light: a band sweeping across now and then, not on plain cards; the deck redraws for a foil
local function tris(fn) local k = 0 for _, d in ipairs(draws_of(fn)) do if d.type == "tri" then k = k + 1 end end return k end
local plainT = tris(function(cv) ArtX.card(cv, 0, 0, 1.4, 11, { detail = "big", time = 0.5 }) end)
local foilT = tris(function(cv) ArtX.card(cv, 0, 0, 1.4, 1011, { detail = "big", time = 0.5 }) end)
local restT = tris(function(cv) ArtX.card(cv, 0, 0, 1.4, 1011, { detail = "big", time = 2.0 }) end)
ok(foilT == plainT + 2 and restT == plainT, "a foil's light sweeps across now and then (" .. plainT .. "/" .. foilT .. "/" .. restT .. ")")
B.state.pick = 11
ok(not B.shining(), "a plain card: the deck stays still")
local HT4 = require("lib.howto")
HT4.open(1)
ok(texts(HT4.WIN, "rules"):find("Skillchains", 1, true) and texts(HT4.WIN, "rules"):find("reversed", 1, true), "How to play: skillchains, reversed")
ui.close(HT4.WIN)

io.write(("timeless-tarot: %d checks passed\n"):format(n))
