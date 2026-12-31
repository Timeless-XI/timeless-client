-- Companion Tactics v1. Pure decisions shared by the server and the manager's rehearsal.
-- IDs are persisted. Never renumber. Each pair of decimal digits holds one row.
local T = { max = 8, rules = {} }
local function rule(id, kit, group, label, test, value)
    T.rules[id] = { kit = kit, group = group, label = label, test = test, value = value }
end

-- A condition is never permission to spend TP, learn a spell or bypass a job's safety rules.
for i, hp in ipairs({ 10, 15, 20, 30 }) do
    rule(i, 'w', 'tp', 'Foe below ' .. hp .. '% HP / Save TP', function(s) return s.hp < hp end, true)
end
for i, tp in ipairs({ 1500, 2000, 2500, 3000 }) do
    rule(4+i, 'w', 'tp', 'Below ' .. tp .. ' TP / Wait for a chain', function(s) return s.tp < tp and not s.window end, true)
end
rule(9, 'w', 'tp', 'Chain window / Allow weapon skill', function(s) return s.window end, false)
rule(10, 'w', 'tp', 'At 2000 TP / Allow weapon skill', function(s) return s.tp >= 2000 end, false)
rule(11, 'w', 'tp', 'At 3000 TP / Allow weapon skill', function(s) return s.tp >= 3000 end, false)
rule(12, 'w', 'tp', 'Owner below 40% HP / Allow weapon skill', function(s) return s.owner < 40 end, false)
for i, mp in ipairs({ 20, 35, 50, 65 }) do
    rule(12+i, 'm', 'magic', 'Below ' .. mp .. '% MP / Save offensive magic', function(s) return s.mp < mp end, true)
end
rule(17, 'm', 'magic', 'Owner below 50% HP / Save offensive magic', function(s) return s.owner < 50 end, true)
rule(18, 'b', 'magic', 'Burst window / Allow offensive magic', function(s) return s.burst end, false)
rule(19, 'b', 'magic', 'Outside burst windows / Save magic', function(s) return not s.burst end, true)
rule(20, 'd', 'react', 'Dangerous cast / Try interrupt first', function(s) return s.cast end, false)
rule(21, 'd', 'react', 'Removable buff / Try Dispel first', function(s) return s.buff end, true)
rule(22, 'd', 'react', 'Foe below 30% HP / Interrupt first', function(s) return s.hp < 30 end, false)
rule(23, 'd', 'react', 'Owner below 50% HP / Interrupt first', function(s) return s.owner < 50 end, false)
-- Support rows rank only the job's existing routine spells, after emergency and tank care.
for i, hp in ipairs({ 55, 65, 75, 85 }) do
    rule(23+i, 'c', 'care', 'Party below ' .. hp .. '% HP / Cure', function(s) return s.party < hp end, hp)
end
rule(28, 's', 'care', 'Party silenced / Silena', function(s) return s.silence end, 'SILENA')
rule(29, 'p', 'care', 'Party paralyzed / Paralyna', function(s) return s.paralysis end, 'PARALYNA')
rule(30, 'a', 'care', 'Party poisoned / Poisona', function(s) return s.poison end, 'POISONA')
rule(31, 'w', 'tp', 'Owner ready / Wait up to 2500 TP', function(s) return s.ready and not s.window and s.tp < 2500 end, true)
rule(32, 'w', 'tp', 'Foe below 15% HP / Allow weapon skill', function(s) return s.hp < 15 end, false)
rule(33, 'm', 'magic', 'Foe below 20% HP / Save offensive magic', function(s) return s.hp < 20 end, true)
rule(34, 'm', 'magic', 'Above 75% MP / Allow offensive magic', function(s) return s.mp > 75 end, false)

rule(35, 'l', 'role', 'Skillchains / Prefer opening', function() return true end, 'open')
rule(36, 'l', 'role', 'Skillchains / Prefer closing', function() return true end, 'close')

function T.read(a, b)
    if a == nil or b == nil then return nil end
    local rows = {}
    for _, part in ipairs({ a, b }) do
        if type(part) ~= 'number' or part < 0 or part > 99999999 or part ~= math.floor(part) then return nil end
        for i = 1, 4 do
            local id = part % 100
            if id ~= 0 then
                if not T.rules[id] then return nil end
                rows[#rows+1] = id
            end
            part = math.floor(part / 100)
        end
    end
    return rows
end

function T.pack(rows)
    local a, b = 0, 0
    for i = 4, 1, -1 do
        a = 100 * a + (rows[i] or 0)
        b = 100 * b + (rows[i+4] or 0)
    end
    return a, b
end

function T.validate(rows, kits)
    if not rows or #rows > T.max then return 'Use up to eight gambits.' end
    local seen, cure = {}, false
    for i, id in ipairs(rows) do
        local r = T.rules[id]
        if not r or not kits:find(r.kit, 1, true) then return 'This job cannot use row ' .. i .. '.' end
        if seen[id] then return 'Row ' .. i .. ' repeats row ' .. seen[id] .. '.' end
        if r.kit == 'c' then
            if cure then return 'Choose one routine Cure threshold.' end
            cure = true
        end
        if (id == 35 and seen[36]) or (id == 36 and seen[35]) then return 'Choose either opener or closer.' end
        seen[id] = i
    end
end

function T.decide(rows, s, compiled)
    local out = { index = {} }
    for i, id in ipairs(rows) do
        local r = compiled and id.rule or T.rules[id]
        if not out.index[r.group] and r.test(s) then
            out[r.group] = r.value
            out.index[r.group] = compiled and id.source or i
        end
    end
    return out
end

-- Detect fully covered conditions, including opposite choices that would never run.
local covers = { [1]=4,[2]=4,[3]=4,[5]=8,[6]=8,[7]=8,[13]=16,[14]=16,[15]=16 }
function T.warning(rows)
    local burst, outside, window, hold, release = false, false, false, 0, 5
    for i, id in ipairs(rows) do
        local group = T.rules[id].group
        -- The union of two or more otherwise useful rows can cover the entire domain.
        -- Wait rules require a closed window. A lower hold and an adjacent
        -- release already cover them, even without the chain-window row.
        local closedOnly = (id >= 5 and id <= 8) or id == 31
        if (group == 'magic' and burst and outside) or
            (group == 'tp' and (window or closedOnly) and hold >= release) then
            return 'Earlier rows cover every case for row ' .. i .. '. Move or remove it.'
        end
        if id == 18 then burst = true end
        if id == 19 then outside = true end
        if id == 9 then window = true end
        if id >= 5 and id <= 8 then hold = math.max(hold, id - 4) end
        if id == 10 then release = 2 end
        if id == 11 then release = math.min(release, 4) end
        for j = 1, i-1 do
            local prev = rows[j]
            if (covers[id] and prev > id and prev <= covers[id]) or (id==11 and prev==10)
                or (id==31 and (prev==7 or prev==8)) or (id==32 and prev>=2 and prev<=4)
                or (id<=2 and prev==32) then
                return 'Row ' .. j .. ' always wins over row ' .. i .. '. Move or remove one.'
            end
        end
    end
end

T.styles = {
    { 'Explore', { 24, 3, 14, 20, 21 } },
    { 'Protect', { 27, 28, 29, 12, 17, 15, 23, 21 } },
    { 'Chain', { 36, 9, 31, 6, 18, 19, 25, 20 } },
    { 'Conserve', { 26, 30, 4, 7, 16, 33, 21, 20 } },
}
function T.style(index, kits)
    local rows = {}
    for _, id in ipairs(T.styles[index][2]) do
        if kits:find(T.rules[id].kit, 1, true) then rows[#rows+1] = id end
    end
    return rows
end

return T
