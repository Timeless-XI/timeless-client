-- The town in the world: speech bubbles over townsfolk, the lamplighter's lamps, carried lights and sounds by place. (The chimney smoke
-- it once drew floated where no chimney stands: the zone has its own.)

local W = {}

W.BUBBLE_SECONDS = 5
W.SOUND_EVERY = { hammer = 5, crowd = 4.5, gulls = 6, music = 12, cards = 6, docks = 5 } -- seconds between plays (about the sound's length)
W.SOUND_VOLUME = { hammer = 0.45, crowd = 0.35, gulls = 0.4, music = 0.5, cards = 0.55, docks = 0.5 }

-- Real lights (Timeless XI's Night Lighting Modern: render.lamp_zone / render.light): the zone's lamp posts by the
-- lamplighter's round stay dark at night until he lights them, then fade on; his lantern and the guards' torches give
-- light. Without them (Original lighting, an older client) the lamps are the game's own.
W.LAMP_FADE = 1.5 -- seconds a lamp takes to come on
W.CARRY = {
  lantern = { colour = { 255, 196, 120 }, range = 7, intensity = 7, halo = 0.45, height = 1.3 },
  torch = { colour = { 255, 150, 70 }, range = 9, intensity = 10, halo = 0.6, height = 2.0 },
  candle = { colour = { 255, 180, 100 }, range = 4, intensity = 4, halo = 0.3, height = 0.9 }, -- on the card table
}
-- Bastok's forges (TL1|F): the hammering by the furnaces goes quiet while they're cold and quickens while they
-- roar, and the furnaces glow (a real light at each hammer spot, with Modern night lighting) as hot as they are
W.FORGE_PACE = { [0] = nil, [1] = 1, [2] = 0.6 }   -- times the usual gap between hammer blows (nil: silent)
W.FORGE_VOLUME = { [0] = 0, [1] = 1, [2] = 1.3 }
W.FORGE_GLOW = { [1] = { intensity = 6, range = 6, halo = 0.4 }, [2] = { intensity = 14, range = 9, halo = 0.8 } }
-- Lights after dark (TL1|G): the townsfolk's windows, campfires, outposts (embers under the beastmen), and the
-- tavern while the bard plays. They fade in and out, and only the nearest show (a mod has 128 lights).
W.GLOW = {
  window = { colour = { 255, 176, 96 }, range = 5, intensity = 7, halo = 0.35, height = 1.8 },
  camp = { colour = { 255, 130, 50 }, range = 9, intensity = 12, halo = 0.45, height = 0.35 },
  post = { colour = { 255, 150, 70 }, range = 10, intensity = 13, halo = 0.7, height = 2.2 },
  embers = { colour = { 200, 70, 30 }, range = 4, intensity = 3, halo = 0.3, height = 0.5 },
  tavern = { colour = { 255, 170, 90 }, range = 10, intensity = 10, halo = 0.6, height = 2.0 },
}
-- A campfire's light had nothing under it (owner 2026-12-16: "there is nothing for the light to hang on"): each lit
-- camp is set on the ground (game.floor) and drawn as a fire pit (a ring of stones, charred logs and embers, flat on
-- the ground) with flames over it (four frames, turned to the camera). Only the nearest few, within reach.
W.FIRE = { pit = "img/camp_pit.png", flames = { "img/camp_flame1.png", "img/camp_flame2.png", "img/camp_flame3.png",
  "img/camp_flame4.png" }, size = 1.3, flame_w = 0.55, flame_h = 0.8, fps = 8, reach = 45, max = 8 }
W.GLOW_FADE = 1.5   -- seconds to fade in or out
W.GLOW_MAX = 60     -- the nearest this many
W.GLOW_REACH = 90   -- yalms
W.SNAP = 8          -- yalms: a lamplighter's lamp is the zone's own lamp post this close to it (none: nothing shows)
W.ZONE_RADIUS = 1.5 -- yalms round that lamp post's glow

local drawn = {}    -- draw id -> true
local lights = {}   -- render.light id -> true
local zones = {}    -- render.lamp_zone id -> true
local bubbled = {}  -- index -> true
local next_sound = {} -- scenery n -> clock
local glows = {}    -- key -> { kind, pos, level, sent }
local fires = {}    -- key -> { pit = alpha drawn, frame = flame frame drawn, flame = alpha drawn }

local function setting(k)
  local ok, v = pcall(settings.get, k)
  if not ok or v == nil then return true end
  return v
end

local function dist(a, b)
  local dx, dy, dz = a.x - b.x, a.y - b.y, a.z - b.z
  return math.sqrt(dx * dx + dy * dy + dz * dz)
end

function W.wrap(text, n)
  local lines, line = {}, ""
  for word in text:gmatch("%S+") do
    if line == "" then
      line = word
    elseif (utf8.len(line) or #line) + 1 + (utf8.len(word) or #word) <= n then
      line = line .. " " .. word
    else
      lines[#lines + 1] = line
      line = word
    end
  end
  if line ~= "" then lines[#lines + 1] = line end
  if #lines > 3 then lines = { lines[1], lines[2], lines[3] .. "…" } end
  return lines
end

local function clear_bubble(index)
  if bubbled[index] then
    hud.remove("tlb_" .. index)
    hud.remove("tlbt_" .. index)
    bubbled[index] = nil
  end
end

function W.bubbles(model, now)
  local u = 1
  local okS, sc = pcall(hud.screen)
  if okS and sc then u = sc.ui_scale or 1 end
  local on = setting("bubbles")
  for index, b in pairs(model.bubbles) do
    local n = utf8.len(b.text) or #b.text
    local until_ = b.at + W.BUBBLE_SECONDS + math.min(4, n / 30)
    local p
    if on and now < until_ then
      local ok, e = pcall(game.entity, index)
      if ok and e and e.pos then
        local top = { x = e.pos.x, y = e.pos.y - (e.height or 1.6) - 0.3, z = e.pos.z }
        local okp, sp = pcall(draw.to_screen, top)
        if okp and sp and sp.on_screen ~= false then p = sp end
      end
    end
    if not p then
      clear_bubble(index)
      if now >= until_ then model.bubbles[index] = nil end
    else
      local lines = W.wrap(b.text, 34)
      local longest = 0
      for _, l in ipairs(lines) do longest = math.max(longest, utf8.len(l) or #l) end
      local w = math.floor((longest * 6.6 + 24) * u)
      local h = math.floor((#lines * 15 + 12) * u)
      local x, y = p.x - w / 2, p.y - h - 26 * u
      hud.bubble("tlb_" .. index, { x = x, y = y, w = w, h = h, round = 9 * u, colour = { 250, 244, 228, 235 },
        edge = { 150, 110, 60, 220 }, edge_w = 1.5 * u, tail = { x = p.x, y = p.y - 6 * u }, layer = 4 })
      hud.text("tlbt_" .. index, { x = p.x, y = y + 5 * u, text = table.concat(lines, "\n"), align = "center", size = 0.82,
        colour = { 48, 36, 24, 255 }, layer = 5 })
      bubbled[index] = true
    end
  end
end

-- Real lights to use: the client has them and Night Lighting is Modern
function W.real_lights()
  if type(render) ~= "table" or type(render.light) ~= "function" or type(render.night) ~= "function" then return false end
  local ok, n = pcall(render.night)
  return ok and type(n) == "table" and n.modern == true
end

-- The lamplighter's lamps and the carried lights as real lights; drops the ones gone
function W.lights(model, now)
  local keep_l, keep_z = {}, {}
  if W.real_lights() and setting("lamps") then
    -- Each of the lamplighter's lamps is the zone's own lamp post nearest it (its glow): out until he lights it,
    -- then fading on. A spot with no lamp post near it shows nothing (no light floating in the air).
    local glows = {}
    if type(render.lamps) == "function" then
      local ok, list = pcall(render.lamps)
      if ok and type(list) == "table" then glows = list end
    end
    for i, pos in pairs(model.all_lamps or {}) do
      local best, bd = nil, W.SNAP
      for _, g in ipairs(glows) do
        local dx, dz = g.x - pos.x, g.z - pos.z
        local d = math.sqrt(dx * dx + dz * dz)
        if d <= bd then best, bd = g, d end
      end
      if best then
        local zid = "tlz" .. i
        pcall(render.lamp_zone, zid, { x = best.x, y = best.y, z = best.z, radius = W.ZONE_RADIUS,
          level = model.lamps[i] ~= nil and 1 or 0, fade = W.LAMP_FADE })
        keep_z[zid] = true
      end
    end
    -- The furnaces' glow, as hot as the forges
    local hot = model.forge and W.FORGE_GLOW[model.forge.band]
    if hot then
      for i, s in pairs(model.scenery) do
        if s.kind == "hammer" then
          local id = "tlf" .. i
          pcall(render.light, id, { x = s.pos.x, y = s.pos.y + 1, z = s.pos.z, colour = { 255, 120, 40 }, range = hot.range,
            intensity = hot.intensity, halo = hot.halo })
          keep_l[id] = true
        end
      end
    end
    for index, kind in pairs(model.carry or {}) do
      local c = W.CARRY[kind]
      if c then
        local id = "tlc" .. index
        pcall(render.light, id, { entity = index, height = c.height, colour = c.colour, range = c.range,
          intensity = c.intensity, halo = c.halo, night_only = true })
        keep_l[id] = true
      end
    end
  end
  for id in pairs(lights) do
    if not keep_l[id] then pcall(render.light, id, nil) end
  end
  for id in pairs(zones) do
    if not keep_z[id] then pcall(render.lamp_zone, id, nil) end
  end
  lights, zones = keep_l, keep_z
end

-- What should glow now: the server's list, and the tavern while its music plays
function W.glow_wanted(model)
  local want = {}
  for key, g in pairs(model.glow or {}) do
    if W.GLOW[g.kind] then want[key] = g end
  end
  for i, s in pairs(model.scenery or {}) do
    if s.kind == "music" and not s.off then want["tavern@" .. i] = { kind = "tavern", pos = s.pos } end
  end
  return want
end

-- Fades each glow toward on (wanted and near) or off, every call (dt seconds since the last)
function W.glows(model, dt, me)
  local on = W.real_lights() and setting("glow")
  local want = on and W.glow_wanted(model) or {}
  -- Only the nearest
  if me and me.pos then
    local list = {}
    for key, g in pairs(want) do
      local d = dist(g.pos, me.pos)
      if d <= W.GLOW_REACH then list[#list + 1] = { key = key, d = d } end
    end
    table.sort(list, function(a, b) return a.d < b.d end)
    local near = {}
    for i = 1, math.min(#list, W.GLOW_MAX) do near[list[i].key] = want[list[i].key] end
    want = near
  end
  local step = dt / W.GLOW_FADE
  for key, g in pairs(want) do
    local cur = glows[key]
    if not cur then
      cur = { kind = g.kind, pos = W.grounded(g), level = 0 }
      glows[key] = cur
    end
    cur.level = math.min(1, cur.level + step)
  end
  for key, cur in pairs(glows) do
    if not want[key] then cur.level = cur.level - step end
    local id = "tlg" .. key:gsub("[^%w]", "_")
    if cur.level <= 0 then
      pcall(render.light, id, nil)
      glows[key] = nil
    elseif cur.sent ~= cur.level then
      local st = W.GLOW[cur.kind]
      pcall(render.light, id, { x = cur.pos.x, y = cur.pos.y, z = cur.pos.z, height = st.height, colour = st.colour,
        range = st.range, intensity = st.intensity * cur.level, halo = st.halo * cur.level, night_only = true })
      cur.sent = cur.level
    end
  end
end

-- Where a glow stands: a campfire on the ground under the server's spot (its camp's middle can be in the air on a
-- slope), the rest where the server says
function W.grounded(g)
  if g.kind ~= "camp" or type(game) ~= "table" or type(game.floor) ~= "function" then return g.pos end
  local ok, y = pcall(game.floor, g.pos.x, g.pos.z, g.pos.y - 2)
  if ok and type(y) == "number" and math.abs(y - g.pos.y) < 6 then return { x = g.pos.x, y = y, z = g.pos.z } end
  return g.pos
end

local function fire_ids(key)
  local k = key:gsub("[^%w]", "_")
  return "tlcp" .. k, "tlcf" .. k
end

-- The campfires drawn: each lit camp near enough gets its pit and its flames, faded with its light
function W.fires(now, me)
  local list = {}
  if setting("glow") and me and me.pos then
    for key, cur in pairs(glows) do
      if cur.kind == "camp" and cur.level > 0 then
        local d = dist(cur.pos, me.pos)
        if d <= W.FIRE.reach then list[#list + 1] = { key = key, d = d } end
      end
    end
    table.sort(list, function(a, b) return a.d < b.d end)
  end
  local keep = {}
  for i = 1, math.min(#list, W.FIRE.max) do
    local key = list[i].key
    local cur, f = glows[key], fires[key] or {}
    local pit_id, flame_id = fire_ids(key)
    local p = cur.pos
    local seed = 0
    for c in key:gmatch(".") do seed = (seed * 31 + c:byte()) % 1000 end
    local pit_a = math.floor(255 * math.min(1, cur.level * 2) / 16 + 0.5) * 16
    if f.pit ~= pit_a then
      -- The stones and logs in the fire's own light, not the moonlit grass's
      pcall(draw.image, pit_id, { path = W.FIRE.pit, at = { x = p.x, y = p.y - 0.03, z = p.z }, w = W.FIRE.size,
        h = W.FIRE.size, facing = "ground", yaw = seed / 1000 * 2 * math.pi, colour = { 150, 120, 100, math.min(255, pit_a) } })
      f.pit = pit_a
    end
    local frame = math.floor(now * W.FIRE.fps + seed) % #W.FIRE.flames + 1
    local flame_a = math.floor(235 * cur.level / 16 + 0.5) * 16
    if f.frame ~= frame or f.flame ~= flame_a then
      pcall(draw.image, flame_id, { path = W.FIRE.flames[frame], at = { x = p.x, y = p.y - W.FIRE.flame_h * 0.42, z = p.z },
        w = W.FIRE.flame_w, h = W.FIRE.flame_h, facing = "camera", colour = { 255, 255, 255, math.min(255, flame_a) } })
      f.frame, f.flame = frame, flame_a
    end
    fires[key], keep[key] = f, true
  end
  for key in pairs(fires) do
    if not keep[key] then
      local pit_id, flame_id = fire_ids(key)
      pcall(draw.remove, pit_id)
      pcall(draw.remove, flame_id)
      fires[key] = nil
    end
  end
end

function W.fire_count()
  local n = 0
  for _ in pairs(fires) do n = n + 1 end
  return n
end

function W.glow_count()
  local n = 0
  for _ in pairs(glows) do n = n + 1 end
  return n
end

-- The lamplighter's lamps and the carried lights, a few times a second
function W.scene(model, now, me)
  W.glows(model, now - (W.last_glow or now), me)
  W.last_glow = now
  W.fires(now, me)
  W.lights(model, now)
  -- Anything an older version drew (lamp glows, smoke) goes.
  for id in pairs(drawn) do draw.remove(id) end
  drawn = {}
end

-- Sounds by place: louder the closer you are
function W.sounds(model, now, me)
  if not (me and me.pos) or not setting("sounds") then return end
  for i, s in pairs(model.scenery) do
    local every = W.SOUND_EVERY[s.kind]
    local volume = W.SOUND_VOLUME[s.kind]
    if every and s.kind == "hammer" and model.forge then
      local pace = W.FORGE_PACE[model.forge.band]
      every = pace and every * pace or nil
      volume = volume * (W.FORGE_VOLUME[model.forge.band] or 1)
    end
    if every and s.range > 0 and not s.off then
      local d = dist(s.pos, me.pos)
      if d <= s.range and now >= (next_sound[i] or 0) then
        next_sound[i] = now + every
        local vol = volume * (1 - d / s.range) ^ 1.5
        if vol > 0.02 then pcall(audio.play, ("sounds/%s.wav"):format(s.kind), vol) end
      end
    end
  end
end

-- The shift whistle: the game's own steam whistle (sound effect 8331), once for each blast, a pause between, as loud as
-- the zone is near the Metalworks where it stands
W.WHISTLE_SE = 8331
W.WHISTLE_GAP = 4.2
W.WHISTLE_VOLUME = { [237] = 1.0, [234] = 0.8, [235] = 0.7, [236] = 0.55 }
local blasts = {}

function W.whistle(model, now)
  if not setting("whistle") or not model.whistle then return end
  local vol = W.WHISTLE_VOLUME[model.zone] or 0.6
  blasts = {}
  for i = 1, model.whistle.blasts do
    blasts[#blasts + 1] = { at = now + (i - 1) * W.WHISTLE_GAP, volume = vol }
  end
end

-- Plays the blasts as they come due
function W.whistle_tick(now)
  while blasts[1] and now >= blasts[1].at do
    local b = table.remove(blasts, 1)
    pcall(audio.play_se, W.WHISTLE_SE, b.volume)
  end
end

function W.clear()
  blasts = {}
  for id in pairs(lights) do pcall(render.light, id, nil) end
  for id in pairs(zones) do pcall(render.lamp_zone, id, nil) end
  lights, zones = {}, {}
  for key in pairs(glows) do pcall(render.light, "tlg" .. key:gsub("[^%w]", "_"), nil) end
  glows, W.last_glow = {}, nil
  for key in pairs(fires) do
    local pit_id, flame_id = fire_ids(key)
    pcall(draw.remove, pit_id)
    pcall(draw.remove, flame_id)
  end
  fires = {}
  for id in pairs(drawn) do draw.remove(id) end
  for index in pairs(bubbled) do clear_bubble(index) end
  drawn, bubbled, next_sound = {}, {}, {}
end

return W
