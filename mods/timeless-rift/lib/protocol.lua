-- Reads the server's rift panel feed (modules/time_rifts):
--   RF1|S|<kind>|<echo>|<level>|<twist>|<twist text>|<alive>|<echoes>|<seconds left>|<state>|<detail>|<detail s>
--     kind: Time Rift, Ancient Rift or Hero's Rift; state: wait (the echo gathers), fight, won, lost;
--     detail: the twist's progress ("Used", "Faster 2 of 5, next in", "Next slow in") and its countdown (0: none)
--   RF1|X     not in a rift
-- No game or UI code here, so it can be tested on its own.

local P = {}

P.VERSION = "RF1"

function P.extract(message)
  if type(message) ~= "string" then return nil end
  local start = message:find(P.VERSION .. "|", 1, true)
  if not start then return nil end
  return (message:sub(start):gsub("[%c].*$", ""))
end

local function split(line)
  local out = {}
  for v in (line .. "|"):gmatch("([^|]*)|") do out[#out + 1] = v end
  return out
end

-- The rift as of `now` (os.clock), or nil when not in one. Returns "rift", "gone", or false for anything not ours.
function P.feed(model, line, now)
  if type(line) ~= "string" or line:sub(1, #P.VERSION + 1) ~= P.VERSION .. "|" then return false end
  local f = split(line)
  if f[2] == "X" then
    model.rift = nil
    return "gone"
  elseif f[2] == "S" and #f >= 11 then
    model.rift = {
      kind = f[3], echo = f[4], level = tonumber(f[5]) or 0,
      twist = f[6], text = f[7],
      alive = tonumber(f[8]) or 0, echoes = tonumber(f[9]) or 1,
      ends = now + (tonumber(f[10]) or 0), state = f[11],
      detail = f[12] or "", detail_ends = (tonumber(f[13]) or 0) > 0 and now + tonumber(f[13]) or nil,
    }
    return "rift"
  end
  return true
end

function P.seconds_left(r, now) return math.max(0, math.floor((r.ends or now) - now + 0.5)) end

return P
