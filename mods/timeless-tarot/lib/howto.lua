-- How to play: Timeless Tarot's rules in a window of five pages (the game, house rules and the world, collecting, where to
-- play, quests), opened from the table and the deck. What it says is what the server's rules do
-- (modules/tarot/lua/tarot_engine.lua and tarot.lua).

local S = require("lib.style")
local Canvas = require("lib.canvas")
local Art = require("lib.art")

local H = {}

H.WIN = "tarot_rules"
H.W = 640
H.H = 660
H.state = { page = 1 }

local PAGES = {
  { label = "The game" },
  { label = "Rules & world" },
  { label = "Collecting" },
  { label = "Where to play" },
  { label = "Quests" },
  { label = "Tarot" },
}

-- Each page: a list of { heading, text } blocks
local TEXT = {
  {
    { "Take two of three fronts",
      "The board is 3 squares by 3. Each column is a front, a real place in Vana'diel, named at its head. When the board is full, owning two of a column's three squares takes that front; take two fronts and you win." },
    { "Taking turns",
      "Each of you brings a hand of five. On your turn, pick a card from your hand, then an empty square. Whoever goes first plays five cards, the other four." },
    { "Upright or reversed",
      "Before you place a card you can turn it upside down: its top and bottom numbers swap, and its left and right, and each loses 1. A card drawn Reversed plays either way with no loss. The right way up isn't always the right way." },
    { "Capturing",
      "A card has four numbers: top, right, bottom and left (A is 10). When you place it next to an enemy card, compare the numbers that touch: if yours is higher, their card flips to your colour (blue). Captured cards can be taken back the same way." },
    { "Skillchains",
      "Every card has an element, and every element a skillchain property (fire Liquefaction, earth Scission, water Reverberation, wind Detonation, ice Induration, thunder Impaction, light Transfixion, dark Compression). Place a card next to an enemy card whose element opens a skillchain that yours closes, as in battle (fire's Liquefaction then thunder's Impaction makes Fusion), and you take it more easily: a level-1 chain takes it on a tie, a level-2 chain (Fusion, Fragmentation, Gravitation, Distortion) even when you are 1 short, Light or Darkness whatever the numbers. The card you take then bursts and flips its own weaker enemy neighbours, and bursts can chain on. The enemy card opens, yours closes: order matters. When you pick a card, the board shows what it would take on each square, and the skillchain it would make." },
    { "The last card",
      "Each player's last card has +1 on every side. Keep a good one back: the last placements can still turn a game." },
    { "Playing as a pair",
      "At the Steaming Sheep, or with Shaali, you can play as a pair: you and a Companion in your party against two card players, for fun. The hands are ten each; you take turns with your partner, and your partner plays its own cards (you can see them)." },
  },
  {
    { "House rules",
      "Each table has its own, shown at the top of the board. Every table plays Skillchains and Last card +1. Most play Open (both hands shown); Shaali and some of the Card Club add Elemental (two more marked squares), and two Card Club queens hide their hands." },
    { "The world moves the numbers",
      "The line under your opponent's name says what is in play. Numbers never go below 1 or above A." },
    { "The day", "Cards of the day's element get +1 on every side (Firesday: fire cards, and so on)." },
    { "Weather: marked squares", "A front with weather marks its middle square with that element: a card of the element gets +1 there, any other card -1." },
    { "Conquest", "Where the beastmen hold a front's region, Beastman cards get +1 in that column." },
    { "The moon", "At full moon, Beastman cards get +1. At new moon, Undead cards get +1." },
  },
  {
    { "Your deck and hand",
      "Every card you own is in your deck, with the ones you haven't found as silhouettes. Click a card to see it big, with the monster turning in it. Pick the five cards you bring to the table (one legendary at most) and press Save hand." },
    { "Levels",
      "Cards go from level 1 to 10: field monsters 1 to 5, notorious monsters 6 and 7, legends 8 to 10. Higher levels have bigger numbers." },
    { "Monsters drop them",
      "Monsters of a card's family drop it now and then, when they are within 10 levels of you; a notorious monster can drop its own card. Some cards follow the world: they drop only at night, in their weather, while the beastmen hold the region, or in one region (the deck says which)." },
    { "The Hourglass Seal",
      "Shaali sells one. Fight a monster down to 20% HP and press the Seal button by your target: its time stops and it becomes its card (a Champion its foil), and you get no experience for it. Not notorious monsters." },
    { "Sets and Unweaving",
      "Own every card of a set (the Sets tab) and its crest card is yours, with some gil. In a town, Unweaving turns a spare card back into crystals (a rare into a cluster; a foil adds a rare material). It won't touch a copy your saved hand needs, and your last copy only goes after a plainer second warning." },
    { "Fusing",
      "In a town, three plain copies of a common fuse into one of its foils: usually its Reversed card, now and then its Gilded one. Copies in your saved hand don't count." },
    { "Foils",
      "Champions drop foils: Gilded (lowest side +1), Nightborne (every side +1 at night), Rift-touched (the world's numbers don't touch it) and Juggernaut (highest side +2)." },
    { "Legendaries", "Beat a card player three times and they give you their own card." },
  },
  {
    { "Where to play",
      "The card players sit in the Steaming Sheep in Port Bastok after dark, from 19:00 to 4:00: Hrodgar is the gentlest (he never turns a card over), then Fenwick (always after the middle square) and Kipiko (who hunts skillchains); Dagny plays to win and loves a corner. Shaali Nine-Lives, the travelling card shark, spends a day in each town and hides her hand when she's losing; the deck says where she is. Lose to one and they'll often let slip which cards would beat them." },
    { "Friendly or for a card",
      "A friendly game costs nothing. For a card, you put up the best card in your hand you have a spare of (never a legendary): win, and you take your opponent's best card that isn't a legendary; lose, and they take yours." },
    { "Against another player",
      "Target a player standing close by, open your deck and challenge them. They accept or decline. Each turn waits 60 seconds, then a card is played for whoever is slow. Folding, leaving the zone or logging out loses the game." },
    { "Leaving", "Closing the table doesn't end the game: Back to the game in the deck opens it again. Fold gives up the game (and the card you put up)." },
  },
  {
    { "The Card Club",
      "Some townsfolk are secretly card players. Win a game anywhere and you'll hear of the club's Jack; beat each member in turn (Jack, Clubs, Diamonds, Spades, Hearts) and you hear where the next one is, up to the King. Target a member and press Play cards. Each gives you their own card." },
    { "The Major Arcana",
      "Every job has a master (the Quests tab says who and where). On that job, target them and press Play cards: beat them once and their Arcana (the job card) is yours. One in a hand; its ability works only while you're on that job (the card says what it does). Masters play their own." },
    { "Lost cards",
      "Five cards, one of each on the whole server. Each has a riddle: stand where it says, when it says, with the hand it asks for, and press Search here. The whole server hears who found it." },
    { "Holding a lost card",
      "Anyone can challenge you for it (your lost card against their best spare). Turn down three in a row, or stay away for two weeks, and it hides again." },
  },
  {
    { "The Major Arcana",
      "The 22 job cards are the tarot's Major Arcana, from 0 The Fool (Dancer) to XXI The World (Blue Mage): VII The Chariot is the Warrior's, XVI The Tower the Black Mage's, XVIII The Moon the Thief's. Hold all 22 for the Crest of the Fool's Journey." },
    { "Reversed cards",
      "Any common or rare that drops can come Reversed: drawn upside down, its top and bottom numbers swap, and its left and right. The same monster, a different shape on the board. Unweaving one gives a square of rainbow cloth." },
    { "Shaali's reading",
      "Once a day Shaali reads your fortune from your own deck (her menu: Read my fortune). For an hour: the Past's kind drops its cards twice as often, the Present raises its element's stat, and the first monster of the Future's kind you defeat leaves you its card." },
  },
}

function H.draw(c)
  local st = H.state
  c:text(0, 2, "How to play Timeless Tarot", { size = 1.25, bold = true, colour = S.GOLD })
  c:switch(0, 34, 26, PAGES, st.page, { on = function(i) st.page = i H.render() end, key = "page" })
  local y = 76
  for _, block in ipairs(TEXT[st.page] or {}) do
    c:text(0, y, block[1], { size = 0.95, bold = true, colour = S.TEXT })
    y = c:para(0, y + 20, H.W - 4, block[2], { size = 0.85, colour = S.MUTED }) + 8
  end
  -- An example card on the last page
  if st.page == 1 then
    Art.card(c, H.W - Art.W * 0.9 - 4, H.H - Art.H * 0.9 - 44, 0.9, 1, { detail = "small" })
  end
  c:button(H.W - 110, H.H - 30, 110, 28, st.page < #PAGES and "Next" or "Done", { style = "primary", key = "next",
    on = function() if st.page < #PAGES then st.page = st.page + 1 H.render() else ui.close(H.WIN) end end })
end

function H.setup()
  ui.window(H.WIN, { title = "Timeless Tarot", width = H.W + 20, help = "Timeless Tarot's rules: the game, house rules and the world's numbers, collecting cards, and where to play.",
    elements = { { type = "canvas", id = "rules", w = H.W, h = H.H, draw = {} } } })
  Canvas.add(H.WIN, "rules", H.W, H.draw)
  ui.on(H.WIN, function(win, e)
    if e.kind == "close" then return end
    Canvas.event(win, e)
  end)
end

function H.open(page)
  H.state.page = page or H.state.page or 1
  ui.open(H.WIN)
  H.render()
end

function H.render()
  if ui.is_open(H.WIN) then Canvas.render(H.WIN, "rules") end
end

H.TEXT, H.PAGES = TEXT, PAGES
return H
