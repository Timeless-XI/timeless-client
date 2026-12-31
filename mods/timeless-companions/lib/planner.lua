-- The guide only produces a draft. All actions come from the current server mask.
local S=require('lib.strategy')
local P={}
function P.known(mask,id)
    return mask and mask:sub(id,id)=='1'
end
function P.action(name)
    for i,a in ipairs(S.actions) do if a.label==name then return i end end
    error('Unknown action '..name)
end
function P.condition(name)
    for i,c in ipairs(S.conditions) do if c.label==name then return i end end
    error('Unknown condition '..name)
end
P.styles={'Balanced','Aggressive','Defensive','Conserve','Support','Chain','Burst','Rescue','Guard','Opener'}
P.intent={
    'Balanced · Cover emergencies, maintain buffs and join bursts.',
    'Aggressive · Favor weapon skills as soon as TP is ready.',
    'Defensive · Heal earlier and use Defender when available.',
    'Conserve · Protect MP and hold TP near the end of a fight.',
    'Support · Group cures and buffs follow urgent care.',
    'Chain · Coordinate TP with your opener. A finish is not guaranteed.',
    'Burst · Save offensive MP between burst windows.',
    'Rescue · Wake a sleeper, clear ailments and stabilize the party.',
    'Guard · Protect the owner. Provoke requires an assigned tank.',
    'Opener · Build TP and spend it on your target outside a chain.',
}
P.thresholds={65,50,80,55,75,60,55,80,70,60}

function P.guide(mask,style,threshold,care,reserve,role,goal)
    local x=S.blank()
    x.reserve=reserve or ({25,10,30,45,25,20,20,40,25,20})[style]
    x.role=role or (style==6 and 3 or style==10 and 2 or 1)
    x.wait=style==6 and 8 or 0
    local function row(t,c,a,c2)
        local id=P.action(a)
        if P.known(mask,id) then
            local r={target=t,action=id,first=P.condition(c),second=P.condition(c2 or 'Always')}
            table.insert(x.rows,r)
            if S.validate(x) then table.remove(x.rows) else return true end
        end
    end
    local function recover()
        row(6,'Silence','Silena')
        row(6,'Paralysis','Paralyna')
    end
    row(6,'Doom','Cursna')
    row(6,'Petrification','Stona')
    row(3,'HP below 35%','Best fit Cure')
    row(7,'Dangerous cast','Interrupt')
    if style==8 then
        row(6,'Sleep','Cure')
        row(6,'Curse','Cursna')
    elseif style==9 then
        row(8,'Attacking owner','Provoke')
        row(1,'HP below 60%','Sentinel')
        row(1,'Always','Defender')
        row(4,'HP below 70%','Best fit Cure')
    elseif style==10 then
        row(1,'My TP below 1000','Meditate')
        row(8,'No chain window','Allow weapon skill','My TP at least 1000')
    end
    if care==2 then recover() end
    if style==5 or style==3 or style==8 then row(1,'3 allies below 65%','Group heal') end
    row(3,'HP below '..(threshold or P.thresholds[style])..'%','Best fit Cure')
    if care~=2 then recover() end
    if style==8 then
        row(6,'Poison','Poisona')
        row(6,'Blindness','Blindna')
        row(6,'Slow','Erase')
    end
    row(7,'Removable buff','Dispel')
    if style==5 or style==1 then
        row(5,'Missing Refresh','Refresh','My MP at least 35%')
        row(4,'Missing Haste','Haste','My MP at least 30%')
    end
    if style==3 then row(1,'Always','Defender') end
    if style==2 then row(1,'Missing Focus','Focus') end
    if style==6 then
        if goal and S.chains[goal] then row(7,'Chain open','Close '..S.chains[goal]) end
        row(7,'Chain open','Allow weapon skill')
        row(7,'Owner ready','Hold TP','My TP below 2500')
    end
    row(7,'Burst open','Magic Burst')
    if style==7 then row(7,'Outside burst','Save offensive MP') end
    if style==2 then row(7,'My TP at least 1000','Allow weapon skill')
    else row(7,'HP below '..(style==4 and '30' or '15')..'%','Hold TP') end
    if #x.rows==0 then row(7,'Always','Allow weapon skill') end
    x.enabled=#x.rows>0
    return x
end

-- Explain the actual draft, including styles that shrink on lower-level jobs.
function P.summary(x,style)
    local included={}
    for _,r in ipairs(x.rows) do included[S.actions[r.action].label]=true end
    if #x.rows==0 then return 'No usable rows. Keep job behavior or choose another style.' end
    if style==8 then
        local parts={}
        if included.Cure then parts[#parts+1]='wake sleepers' end
        if included.Silena or included.Paralyna or included.Cursna or included.Poisona or included.Stona
            or included.Blindna or included.Erase then parts[#parts+1]='treat ailments' end
        if included['Group heal'] then parts[#parts+1]='group heal' end
        if included['Best fit Cure'] then parts[#parts+1]='single cure' end
        if #parts==0 then return 'No rescue skills in this kit. Try another style.' end
        return 'Rescue · '..table.concat(parts,', ')..'.'
    end
    if style==9 and not included.Provoke then return 'Guard · No Provoke. Review available defenses below.' end
    if style==10 and not included.Meditate then return 'Opener · Build TP normally. Review weapon skill timing below.' end
    if style==7 and not included['Magic Burst'] then return 'Burst · No burst action available. Review MP preferences.' end
    return P.intent[style]
end

-- Plan chooses party priorities. Profile supplies the partner's opening draft.
function P.recommend(mask)
    local function has(a) return P.known(mask,P.action(a)) end
    if has('Provoke') then return 4 end
    if has('Group heal') or has('Silena') then return 6 end
    if has('Magic Burst') or has('Sidewinder') then return 5 end
    if has('Meditate') or has('Berserk') then return 2 end
    if has('Best fit Cure') then return 6 end
    return 1
end
P.behavior={
    'Follow job positioning and balance care with offense.',
    'Spend TP early. Emergency care still comes first.',
    'Heal sooner. Casters favor distance when range is Auto.',
    'Cover the tank and protect the owner when able.',
    'Keep casting distance on Auto. Melee jobs keep their normal reach.',
    'Favor maintenance and group care. Casters stay back on Auto.',
    'Conserve resources and wait for the owner to commit before spending TP.',
    'Casters hold in combat on Auto unless avoiding danger. Melee stays mobile.',
}
function P.profile(mask,plan,profile,role,goal)
    profile=profile or P.recommend(mask)
    local function has(label) return P.known(mask,P.action(label)) end
    local style=({1,2,3,9,7,5,4,4})[profile]
    local chain=has('Close Light')
    if plan==2 and chain then style=role==2 and 10 or 6
    elseif plan==3 and has('Magic Burst') then style=7
    elseif plan==4 and profile==6 then style=8
    elseif plan==5 then style=has('Best fit Cure') and 8 or 3
    elseif plan==6 then style=4
    elseif plan==7 and profile==1 then style=2 end
    local x=P.guide(mask,style,nil,style==8 and 2 or 1,nil,chain and role or 1,goal)
    x.profile=profile
    if plan==4 then x.reserve=math.max(x.reserve,30) end
    if plan==7 then x.reserve=math.min(x.reserve,15) end
    if plan==2 and chain then x.wait=8 end
    local function add(t,c,a)
        local r={target=t,first=P.condition(c),second=1,action=P.action(a)}
        if not P.known(mask,r.action) then return end
        local pos=#x.rows+1
        for i,b in ipairs(x.rows) do
            if b.action==r.action and b.first==r.first then return end
            if S.actions[b.action].side=='foe' and S.actions[b.action].kind~='interrupt' then pos=i break end
        end
        table.insert(x.rows,pos,r)
        if S.validate(x) then table.remove(x.rows,pos) end
    end
    if profile==4 then add(8,'Attacking owner','Provoke') add(1,'HP below 60%','Sentinel') end
    if profile==3 then add(1,'Always','Defender') end
    if profile==2 then add(1,'Missing Focus','Focus') end
    if profile==7 or profile==4 or profile==5 then
        local function backup(t,c,c2,a)
            if not has(a) then return end
            local r={target=t,first=P.condition(c),second=P.condition(c2),action=P.action(a)}
            local pos=1
            for i,b in ipairs(x.rows) do
                local c1=S.conditions[b.first].label
                if c1=='Doom' or c1=='Petrification' or c1=='HP below 35%' then pos=i+1 end
            end
            table.insert(x.rows,pos,r)
            if S.validate(x) then table.remove(x.rows,pos) end
        end
        backup(3,'No other ready healer','HP below 75%','Best fit Cure')
        backup(1,'No other ready tank','HP below 70%','Sentinel')
        backup(7,'Targeting healer','No other ready tank','Provoke')
    end
    if profile==7 then add(7,'Owner elsewhere','Hold TP') end
    if profile==5 and has('Sidewinder') and plan~=2 then add(8,'My TP at least 1000','Sidewinder') end
    if #x.rows==1 and x.rows[1].action==P.action('Hold TP') then add(8,'My TP at least 1000','Allow weapon skill') end
    x.enabled=#x.rows>0
    return x
end

-- A party preview and its server rebuild use the same ordered slots.
function P.team(team,plan,goal)
    local hands={}
    local route,opener,closer
    for _,v in ipairs(team) do
        v.role=nil -- A previous preview must not assign roles in a different plan.
        v.profile=v.profile or P.recommend(v.mask)
        if P.known(v.mask,P.action('Close Light')) then hands[#hands+1]=v end
    end
    if plan==2 and #hands>0 then
        -- Preview and server use the same ordered, era-checked weapon skill pairs.
        for _,r in ipairs(require('lib.routes')) do
            if goal==0 or S.chains[goal]==r[3] then
                for _,a in ipairs(hands) do
                    if P.known(a.mask,P.action(r[1])) then
                        for _,b in ipairs(hands) do
                            if a~=b and P.known(b.mask,P.action(r[2])) then
                                route,opener,closer=r,a,b
                                break
                            end
                        end
                    end
                    if route then break end
                end
            end
            if route then break end
        end
        closer=closer or hands[1]
        opener=opener or hands[2]
        closer.role=3
        if opener then opener.role=2 end
    end
    local token=tostring(plan)..tostring(goal)
    for _,v in ipairs(team) do
        local finish=goal
        if route and v==closer then
            for i,label in ipairs(S.chains) do if label==route[3] then finish=i end end
        end
        v.x=P.profile(v.mask,plan,v.profile,v.role or 1,finish)
        if route and v==opener then
            for _,row in ipairs(v.x.rows) do
                if row.action==P.action('Allow weapon skill') and row.first==P.condition('No chain window') then
                    row.action=P.action(route[1])
                end
            end
        end
        local n=0
        local raw=v.mask..S.encode(v.x)
        for i=1,#raw do n=(n*31+raw:byte(i))%16777213 end
        token=token..S.code(v.slot,2)..v.profile..S.code(n,5)
    end
    return token
end

local burstElements={Light='Fire, Wind, Thunder, Light',Darkness='Ice, Water, Earth, Dark',
    Fusion='Fire, Light',Fragmentation='Wind, Thunder',Distortion='Ice, Water',Gravitation='Earth, Dark'}
function P.paths(team,goal)
    local routes={}
    local names={}
    for _,v in ipairs(team) do
        if v.role==2 then names[1]=v elseif v.role==3 then names[2]=v end
    end
    if names[1] and names[2] then
        for _,r in ipairs(require('lib.routes')) do
            if (goal==0 or S.chains[goal]==r[3]) and P.known(names[1].mask,P.action(r[1])) and P.known(names[2].mask,P.action(r[2])) then
                routes[#routes+1]={start=names[1].name..' · '..r[1],finish=names[2].name..' · '..r[2],
                    result=r[3],elements=burstElements[r[3]]}
            end
        end
    end
    return routes
end

-- Count each partner once per duty. Players and unsummoned allies are outside the feed.
function P.readiness(team,plan)
    local heals,tanks,clean,dispel,close,damage=0,0,0,0,0,0
    for _,v in ipairs(team) do
        local seen={}
        for i,a in ipairs(S.actions) do
            if P.known(v.mask,i) then seen[a.kind]=true end
        end
        if seen.fit or seen.heal then heals=heals+1 end
        if P.known(v.mask,P.action('Provoke')) then tanks=tanks+1 end
        if seen.clean then clean=clean+1 end
        if seen.ws or seen.nuke or seen.burst then damage=damage+1 end
        if v.x.role==3 then close=close+1 end
        for _,r in ipairs(v.x.rows) do
            if not r.off and S.actions[r.action].kind=='dispel' then dispel=dispel+1 break end
        end
    end
    local notes={'Kits · Cure '..heals..'   Provoke '..tanks..'   Status removal '..clean..'   WS or magic '..damage}
    if heals==0 then notes[#notes+1]='Plan for healing from a player or another partner.'
    elseif heals==1 then notes[#notes+1]='One healer available. Consider backup for difficult fights.' end
    if tanks==0 then notes[#notes+1]='No Provoke here. Choose who will hold the foe before pulling.' end
    if plan==4 and clean==0 then notes[#notes+1]='No status removal here. Bring medicine or a healer with the right spell.' end
    if plan==2 and close==0 then notes[#notes+1]='No closer selected. Check your party’s weapon skills.' end
    if close>1 then notes[#notes+1]='Several closers may spend TP together.' end
    if dispel>1 then notes[#notes+1]='Dispel overlaps. Consider saving one partner’s MP.' end
    return notes
end

-- A planning aid, never a command queue. Only player-selected skills bypass the
-- partner kit check. Resolve in the same order as FormSkillchain.
function P.sequence(steps)
    local data=require('lib.resonance')
    local result={}
    local props=data.skills[steps[1]]
    if not props then return result end
    for i=2,#steps do
        local nextChain
        for _,a in ipairs(props) do
            for _,b in ipairs(data.skills[steps[i]] or {}) do
                nextChain=data.combine[a..' '..b]
                if nextChain then break end
            end
            if nextChain then break end
        end
        if not nextChain then break end
        result[i-1]=nextChain
        props={nextChain}
    end
    return result
end
function P.skills(mask)
    local choices={}
    for i,a in ipairs(S.actions) do
        if a.kind=='ws' and (not mask or P.known(mask,i)) then choices[#choices+1]=a.label end
    end
    return choices
end

function P.export(x)
    if #x.rows==0 or S.validate(x) then return nil end
    local data=S.encode(x)
    return 'TX68-'..S.tag(data)..'-'..data
end
function P.import(text,mask)
    if type(text)~='string' or #text>220 then return nil end
    local tag,data=text:match('^%s*TX68%-([0-9a-z]+)%-([0-9a-z]+)%s*$')
    if not data or S.tag(data)~=tag then return nil end
    local x=S.decode(data)
    if not x or #x.rows==0 or S.encode(x)~=data then return nil end
    local unavailable=0
    for _,r in ipairs(x.rows) do
        if not r.off and not P.known(mask,r.action) then unavailable=unavailable+1 end
    end
    return x,unavailable
end

function P.row(r)
    local parts={}
    for i,k in ipairs(S.terms) do
        if (r[k] or 1)~=1 then parts[#parts+1]=(S.invert(r,i) and 'Not ' or '')..S.conditions[r[k]].label end
    end
    local wait=S.timers[(r.timer or 0)+1]
    local text=#parts==0 and 'Always' or table.concat(parts,r.any and ' or ' or ' + ')
    return text..(wait==0 and '' or wait<0 and ' · Once per foe' or ' · '..wait..'s')
end
local function unit(name,hp)
    local u={name=name,hp=hp}
    for _,c in ipairs(S.conditions) do
        if c.who=='ally' then u[c.field]=false end
    end
    return u
end
P.scenes={'Pressure','Recovery','Opener','Burst','Boss'}
function P.scene(index)
    local hp=({30,65,90,75,50})[index]
    return {index=index,hp=hp,owner=({40,70,95,85,45})[index],self=80,mp=index==2 and 20 or 75,
        tp=index==3 and 1500 or 2200,foe=index==5 and 25 or 85,cast=index==1,buff=index==5,
        ready=index==3,window=false,burst=index==4,ailment=index==1 and 'SILENCE' or 'NONE',busy=false,
        day=1,weather=0,favored=0,ailmentOn=1,threat=index==1,nm=index==5,enhanced=false,hurt=index==2 and 3 or 1,assist=true}
end
P.ailments={'NONE','SILENCE','PARALYSIS','POISON','PETRIFICATION','DOOM','CURSE_I','BLINDNESS','SLOW','SLEEP'}
function P.preview(x,mask,v)
    local me,owner,tank=unit('Self',v.self),unit('Owner',v.owner),unit('Tank',v.hp)
    local allies={me,owner,tank}
    for i=2,v.hurt do allies[#allies+1]=unit('Ally '..i,v.hp) end
    local affected=({tank,owner,me})[v.ailmentOn or 1]
    affected[v.ailment]=true
    if v.enhanced then
        for _,u in ipairs(allies) do
            for _,c in ipairs(S.conditions) do if c.who=='ally' and c.value==false then u[c.field]=true end end
        end
    end
    table.sort(allies,function(a,b) return a.hp<b.hp or (a.hp==b.hp and a.name<b.name) end)
    local foe={name='Foe',favored=v.favored,hp=v.foe,cast=v.cast,buff=v.buff,window=v.window,burst=v.burst,
        nm=v.nm,threat=v.threat,assist=v.assist,ready=v.ready and v.assist}
    local s={day=v.day,weather=v.weather,tp=v.tp,mp=v.mp,owner=v.owner,low=allies[1].hp,
        targets={{me},{owner},{allies[1]},{tank},{me},allies,{foe},v.assist and {foe} or {}}}
    for n=35,85,10 do
        local count=0
        for _,u in ipairs(allies) do if u.hp<n then count=count+1 end end
        s['hurt'..n]=count
    end
    s.noHealer,s.noTank,s.sleepers,s.primed,s.opening=not v.healer,v.noTank or false,v.sleepers or false,v.ready,v.index==3
    if s.sleepers then owner.SLEEP=true tank.SLEEP=true end
    foe.casting,foe.onHealer,foe.onMe=v.cast,v.onHealer or false,v.onMe or false
    local trace={}
    -- Block one action across all its rows to show which fallback actually wins.

    local i,t=S.choose(x,s,function(r,u)
        if not P.known(mask,r.action) then return false,'Unavailable' end
        local a=S.actions[r.action]
        local k=a.kind
        if v.block==r.action then return false,'Simulated recast' end
        if k=='ja' and a.key=='MEDITATE' and v.tp>=2000 then return false,'TP already high' end
        if k=='ja' and a.side=='self' and u[a.key] then return false,'Already active' end
        if v.busy and k~='hold' and k~='save' and k~='release' and k~='allow' then return false,'Busy' end
        if k=='clean' and not u[a.effect] and not (a.key=='CURSNA' and u.CURSE_I) then return false,'No ailment' end
        if k=='buff' and u[a.effect] then return false,'Already active' end
        if k=='burst' and not v.burst then return false,'No burst' end
        if k=='interrupt' and not v.cast then return false,'No danger' end
        if k=='dispel' and not v.buff then return false,'No buff' end
        if k=='chain' and not (v.window or v.burst) then return false,'No opening' end
        if (k=='chain' or k=='ws') and v.tp<1000 then return false,'Need 1000 TP' end
        if k=='heal' or k=='fit' then
            if u.hp>=100 and not u.SLEEP then return false,'Full HP' end
            if u.hp>=35 and s.low<35 then return false,'Emergency' end
        end
        if k=='group' and s.hurt65<2 and not S.conditions[r.first].field:match('^hurt') and
           not S.conditions[r.second].field:match('^hurt') then return false,'Not enough hurt' end
        if (k=='nuke' or k=='burst') and v.mp<x.reserve then return false,'MP reserve' end
        if s.low<35 and P.known(mask,1) and k~='interrupt' and k~='clean' and
            not ((k=='heal' or k=='fit' or k=='group') and u.hp<35) then return false,'Emergency' end
        return true
    end,trace)
    for n,reason in ipairs(trace) do
        local r=x.rows[n]
        if reason=='Condition unmet' then
            local candidates=s.targets[r.target]
            local u,id=candidates[1],r.first
            for _,candidate in ipairs(candidates) do
                local _,failed=S.matches(r,s,candidate)
                if failed then u,id=candidate,failed break end
            end
            local c=S.conditions[id]
            local value=(c.who=='self' and s or u)[c.field]
            local current=''
            if type(value)=='number' then
                if c.field=='favored' or c.field=='day' or c.field=='weather' then current=S.elements[value] or 'None'
                elseif c.field:match('^hurt') then current=value..' hurt'
                else current=value..(c.field=='tp' and ' TP' or '%') end
            end
            local who=c.who~='self' and u.name..' · ' or ''
            local neg=false
            for j,key in ipairs(S.terms) do if r[key]==id then neg=S.invert(r,j) end end
            trace[n]=who..(neg and 'Not ' or '')..c.label..(current~='' and ' (now '..current..')' or ' unmet')
        end
    end
    for n,r in ipairs(x.rows) do if r.off then trace[n]='Disabled' end end
    return i,t,trace
end
return P
