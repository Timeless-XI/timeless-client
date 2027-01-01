-- Shared by rehearsal and the authoritative evaluator. IDs persist, append only.
local S={targets={'Self','Owner','Lowest HP','Tank','Healer','Any ally','Current foe','Owner target'},
    conditions={},actions={},groups={},max=16}
local function condition(label,field,op,value,who,group)
    local id=#S.conditions+1
    S.conditions[id]={label=label,field=field,op=op,value=value,who=who}
    S.groups[group]=S.groups[group] or {}
    table.insert(S.groups[group],id)
end
condition('Always','always','=',true,'all',1)
for _,v in ipairs({
    {'HP below','hp','<','any',2},{'HP at least','hp','>=','any',2},
    {'My MP below','mp','<','self',3},{'My MP at least','mp','>=','self',3},
    {'Owner HP below','owner','<','self',4},{'Party low below','low','<','self',4}
}) do
    for n=5,95,5 do condition(v[1]..' '..n..'%',v[2],v[3],n,v[4],v[5]) end
end
for _,op in ipairs({'<','>='}) do
    for n=500,3000,250 do
        condition('My TP '..(op=='<' and 'below ' or 'at least ')..n,'tp',op,n,'self',5)
    end
end
for _,name in ipairs({'SILENCE','PARALYSIS','POISON','PETRIFICATION','DOOM','CURSE_I','BLINDNESS','SLOW','SLEEP'}) do
    condition(name=='CURSE_I' and 'Curse' or name:sub(1,1)..name:sub(2):lower(),name,'=',true,'ally',6)
end
for _,name in ipairs({'HASTE','REGEN','REFRESH','PROTECT','SHELL','BLINK','STONESKIN','BERSERK','FOCUS','AGGRESSOR'}) do
    condition('Missing '..name:sub(1,1)..name:sub(2):lower(),name,'=',false,'ally',7)
end
for _,v in ipairs({
    {'Dangerous cast','cast'},{'Removable buff','buff'},{'Chain open','window'},
    {'Burst open','burst'},{'Owner ready','ready'},{'Notorious Monster','nm'},
    {'Attacking owner','threat'},{'Owner on this foe','assist'},
    {'No chain window','window',false},{'Outside burst','burst',false}
}) do condition(v[1],v[2],'=',v[3]~=false,'foe',8) end
for i=2,5 do
    for n=35,85,10 do condition(i..' allies below '..n..'%','hurt'..n,'>=',i,'self',9) end
end
S.elements={'Fire','Ice','Wind','Earth','Thunder','Water','Light','Dark'}
S.weather={4,12,10,8,14,6,16,18}
for i,name in ipairs(S.elements) do
    condition(name..' favored','favored','=',i,'foe',10)
    condition(name..' day','day','=',i,'self',11)
    condition(name..' weather','weather','=',i,'self',11)
end
S.groupNames={'Always','Health','My MP','Team HP','My TP','Ailments','Buffs','Enemy','Group','Elements','World'}
S.groupNames[12]='Party state'
for _,v in ipairs({
    {'Owner elsewhere','assist','foe',false},{'Targeting healer','onHealer','foe'},
    {'No other ready healer','noHealer','self'},{'No other ready tank','noTank','self'},
    {'Two allies asleep','sleepers','self'},{'First 10 seconds','opening','self'},
    {'Enemy targeting me','onMe','foe'},{'Owner ready to chain','primed','self'},
    {'Enemy casting','casting','foe'},
}) do condition(v[1],v[2],'=',v[4]~=false,v[3],12) end
local function action(name,kind,key,side,group,effect)
    S.actions[#S.actions+1]={label=name,kind=kind,key=key,side=side,group=group,effect=effect}
end
action('Best fit Cure','fit',nil,'ally',1)
for i,tier in ipairs({'',' II',' III',' IV',' V'}) do
    action('Cure'..tier,'heal','CURE'..tier:gsub(' ','_'),'ally',1)
end
action('Group heal','group',nil,'self',1)
for _,v in ipairs({{'Silena','SILENCE'},{'Paralyna','PARALYSIS'},{'Poisona','POISON'},{'Stona','PETRIFICATION'},
    {'Cursna','DOOM'},{'Blindna','BLINDNESS'},{'Erase','SLOW'}}) do
    action(v[1],'clean',v[1]:upper(),'ally',2,v[2])
end
for _,name in ipairs({'Haste','Regen','Regen II','Regen III','Refresh','Protect III','Protect IV','Shell III','Shell IV','Blink','Stoneskin'}) do
    local key=name:upper():gsub(' ','_')
    action(name,'buff',key,(name=='Blink' or name=='Stoneskin') and 'self' or 'ally',3,key:match('^[A-Z]+'))
end
action('Dispel','dispel',nil,'foe',4)
action('Interrupt','interrupt',nil,'foe',4)
action('Magic Burst','burst',nil,'foe',4)
action('Hold TP','hold',nil,'foe',4)
action('Allow weapon skill','release',nil,'foe',4)
action('Save offensive MP','save',nil,'foe',4)
action('Allow magic','allow',nil,'foe',4)
for index,v in ipairs({'Provoke','Shield Bash','Weapon Bash','Jump','High Jump','Berserk','Focus','Aggressor','Defender','Sentinel','Third Eye','Meditate'}) do
    local key=v:upper():gsub(' ','_')
    action(v,'ja',key,index<=5 and 'foe' or 'self',5)
end
for _,name in ipairs({'Fast Blade','Flat Blade','Vorpal Blade','Savage Blade','Tachi: Enpi','Tachi: Jinpu','Tachi: Yukikaze','Tachi: Gekko','Tachi: Kasha','Raging Fists','Asuran Fists','Viper Bite','Dancing Edge','Evisceration','Rampage','Raging Rush','Guillotine','Spinning Slash','Penta Thrust','Wheeling Thrust','Blade: Jin','Hexa Strike','True Strike','Full Swing','Sidewinder'}) do
    action(name,'ws',name:upper():gsub(':',''):gsub(' ','_'),'foe',6)
end
for _,name in ipairs({'Fire','Blizzard','Aero','Stone','Thunder','Water','Banish'}) do
    for _,tier in ipairs({'',' II',' III',' IV'}) do
        if name~='Banish' or tier~=' IV' then
            action(name..tier,'nuke',(name..tier):upper():gsub(' ','_'),'foe',7)
        end
    end
end
S.chains={'Light','Darkness','Distortion','Fusion','Fragmentation','Gravitation'}
for i,name in ipairs(S.chains) do action('Close '..name,'chain',i,'foe',8) end
S.categories={'Healing','Cleanse','Buffs','Tactics','Abilities','Weapons','Magic','Chains'}
S.names={'Party','Solo','NM','Sky','Dynamis','Coast','Training','Travel','Boss','Reserve','Chain','Burst','Support','Guard','Hunt','Custom'}
S.suffix={'I','II','III','IV','V','VI','Light','Dark','Dawn','Dusk','A','B','C','D','E','F'}
S.profiles={'Job default','Balanced','Aggressive','Defensive','Guardian','Ranged','Support','Reactive','Hold position'}
S.plans={'Standard','Skillchain','Burst','NM hunt','Survival','Conserve','Farming','Custom'}
S.roles={'Auto','Opener','Closer'}
function S.name(n)
    return S.names[1+math.floor(n/16)]..' '..S.suffix[1+n%16]
end
local abc='0123456789abcdefghijklmnopqrstuvwxyz'
function S.code(value,width)
    local s=''
    for _=1,width do
        local i=1+value%36
        s=abc:sub(i,i)..s
        value=math.floor(value/36)
    end
    assert(value==0)
    return s
end
function S.number(s)
    if not s or not s:match('^[0-9a-z]+$') then return nil end
    local n=0
    for i=1,#s do n=n*36+abc:find(s:sub(i,i),1,true)-1 end
    return n
end
function S.clone(r)
    local copy={}
    for k,v in pairs(r) do copy[k]=v end
    return copy
end
function S.blank()
    return {rows={},role=1,reserve=0,wait=0,enabled=false}
end
function S.pack(r)
    return (((r.target*128+r.action)*256+r.first)*256+r.second)*2+(r.off and 1 or 0)
end
function S.unpack(n)
    return {off=n%2==1,second=math.floor(n/2)%256,first=math.floor(n/512)%256,
        action=math.floor(n/131072)%128,target=math.floor(n/16777216)}
end
function S.meta(x)
    return (x.profile or 0)*2560+(((x.role*20+x.reserve/5)*16+x.wait)*2+(x.enabled and 1 or 0))
end
S.timers={0,5,10,15,30,60,120,-1}
S.terms={'first','second','third','fourth'}
function S.extra(r)
    return (((((r.third or 1)-1)*256+(r.fourth or 1)-1)*16+(r.neg or 0))*2+(r.any and 1 or 0))*8+(r.timer or 0)
end
function S.extend(r,v)
    if v==0 then return r end
    r.third=math.floor(v/65536)+1
    r.fourth=math.floor(v/256)%256+1
    r.neg=math.floor(v/16)%16
    r.any=math.floor(v/8)%2==1
    r.timer=v%8
    return r
end
function S.invert(r,i) return math.floor((r.neg or 0)/2^(i-1))%2==1 end
function S.encode(x)
    local out=S.code(S.meta(x),3)
    for _,r in ipairs(x.rows) do out=out..S.code(S.pack(r),6) end
    local ext=''
    for i,r in ipairs(x.rows) do
        if S.extra(r)>0 then ext=ext..S.code(i,1)..S.code(S.extra(r),5) end
    end
    return out..(ext=='' and '' or 'z'..ext)
end
-- Detect an interrupted or mixed local edit before committing a multi-part command.
function S.tag(raw)
    local n=0
    for i=1,#raw do n=(n*31+raw:byte(i))%16777213 end
    return S.code(n,5)
end
function S.legalTarget(t,a)
    return a and S.targets[t] and ((a.side=='foe' and t>=7) or (a.side=='ally' and t<=6) or (a.side=='self' and t==1))
end
function S.legalCondition(t,id)
    local c=S.conditions[id]
    return c and (c.who=='any' or c.who=='self' or c.who=='all' or c.who==(t>=7 and 'foe' or 'ally'))
end
local function implies(a,b)
    if b==1 or a==b then return true end
    local p,q=S.conditions[a],S.conditions[b]
    if p.field~=q.field or p.op~=q.op then return false end
    return (p.op=='<' and p.value<=q.value) or (p.op=='>=' and p.value>=q.value)
end
function S.validate(x)
    if not S.profiles[(x.profile or 0)+1] or x.role<1 or x.role>3 or #x.rows>S.max then return 'Invalid tactics.' end
    local active=0
    for i,r in ipairs(x.rows) do
        local msg='Row '..i..' '
        if not S.legalTarget(r.target,S.actions[r.action]) then return msg..'needs a compatible target.' end
        if not S.legalCondition(r.target,r.first) or not S.legalCondition(r.target,r.second) then return msg..'needs a compatible condition.' end
        local terms={}
        for j,k in ipairs(S.terms) do
            local id=r[k] or 1
            if not S.legalCondition(r.target,id) or id==1 and S.invert(r,j) then return msg..'needs a valid test.' end
            if id~=1 and terms[id] then return msg..'repeats a condition.' end
            terms[id]=true
        end
        if not r.any then
            local limits,flags={},{}
            for j,k in ipairs(S.terms) do
                local id=r[k] or 1
                local c=S.conditions[id]
                if id~=1 then
                    local neg=S.invert(r,j)
                    if c.op=='=' and type(c.value)=='boolean' then
                        local value=c.value~=neg
                        if flags[c.field]~=nil and flags[c.field]~=value then return msg..'has opposite tests.' end
                        flags[c.field]=value
                    elseif c.op=='<' or c.op=='>=' then
                        local bound=limits[c.field] or {0,math.huge}
                        if (c.op=='<')~=neg then bound[2]=math.min(bound[2],c.value)
                        else bound[1]=math.max(bound[1],c.value) end
                        if bound[1]>=bound[2] then return msg..'has an impossible range.' end
                        limits[c.field]=bound
                    elseif not neg and (c.field=='day' or c.field=='weather') then
                        if flags[c.field] then return msg..'requires two different '..c.field..' values.' end
                        flags[c.field]=true
                    end
                end
            end
            if flags.window and flags.burst then return msg..'cannot open and close a chain at once.' end
            if flags.onMe and flags.threat then return msg..'requires two different enemy targets.' end
        end
        local simple=not r.any and (r.neg or 0)==0
        local p,q=S.conditions[r.first],S.conditions[r.second]
        if simple and p.field==q.field and r.second~=1 and (p.op==q.op or p.op=='=' or
            (p.op=='<' and p.value<=q.value) or (q.op=='<' and q.value<=p.value)) then
            return msg..'has conflicting or repeated conditions.'
        end
        if simple and p.value==true and q.value==true and ((p.field=='window' and q.field=='burst') or (q.field=='window' and p.field=='burst')) then
            return msg..'cannot open and close a chain at once.'
        end
        if not r.off then
            active=active+1
            for j=1,i-1 do
                local b=x.rows[j]
                if S.extra(b)==0 and simple and not b.off and b.target==r.target and b.action==r.action and
                    (implies(r.first,b.first) or implies(r.second,b.first)) and
                    (implies(r.first,b.second) or implies(r.second,b.second)) then
                    return msg..'is covered by row '..j..'. Move or disable it.'
                end
            end
        end
    end
    if active==0 and x.enabled then return 'Enable at least one row or turn Advanced off.' end
end
function S.decode(s)
    if type(s)~='string' or #s<3 or #s>196 or s:find('[^a-z0-9]') then return nil,'Incomplete strategy.' end
    local ext=''
    if #s%6==4 then
        for i=4,#s,6 do
            if s:sub(i,i)=='z' then ext=s:sub(i+1) s=s:sub(1,i-1) break end
        end
        if #ext==0 then return nil,'Incomplete options.' end
    end
    if #s>99 or #s%6~=3 then return nil,'Incomplete strategy.' end
    local n=S.number(s:sub(1,3))
    local x={rows={},enabled=n%2==1,wait=math.floor(n/2)%16,reserve=math.floor(n/32)%20*5,role=math.floor(n%2560/640),profile=math.floor(n/2560)}
    for i=4,#s,6 do x.rows[#x.rows+1]=S.unpack(S.number(s:sub(i,i+5))) end
    local last=0
    for j=1,#ext,6 do
        local id=S.number(ext:sub(j,j))
        local v=S.number(ext:sub(j+1,j+5))
        if id<=last or not x.rows[id] or v<1 or v>=16777216 then return nil,'Invalid options.' end
        last=id
        S.extend(x.rows[id],v)
    end
    local err=S.validate(x)
    if err then return nil,err end
    return x
end
function S.test(id,s,t)
    local c=S.conditions[id]
    if c.who=='all' then return true end
    local v=(c.who=='self' and s or t)[c.field]
    if v==nil then return false end
    if c.field=='favored' and type(v)=='table' then return v[c.value]==true end
    if c.op=='<' then return v<c.value end
    if c.op=='>=' then return v>=c.value end
    return v==c.value
end
function S.conflict(x)
    -- Match advanced rows too. A timed rule can deliberately leave room for fallback.
    for i,r in ipairs(x.rows) do
        if not r.off then
            for j=1,i-1 do
                local b=x.rows[j]
                if not b.off and (b.timer or 0)==0 and b.target==r.target and b.action==r.action and
                    b.first==r.first and b.second==r.second and S.extra(b)==S.extra(r) then
                    return i,j,'duplicate'
                end
            end
        end
    end
    for i,r in ipairs(x.rows) do
        if not r.off and not r.any and (r.neg or 0)==0 then
            for j=1,i-1 do
                local b=x.rows[j]
                if b.target==r.target and not b.off and S.extra(b)==0 then
                    local function covered(id)
                        for _,k in ipairs(S.terms) do if implies(r[k] or 1,id) then return true end end
                    end
                    if covered(b.first) and covered(b.second) then return i,j end
                end
            end
        end
    end
end
function S.matches(r,s,t)
    local count,fail=0,nil
    for i,k in ipairs(S.terms) do
        local id=r[k] or 1
        if id~=1 then
            count=count+1
            local c=S.conditions[id]
            local matches=(c.who=='self' and s or t)[c.field]~=nil and (S.test(id,s,t)~=S.invert(r,i))
            if matches and r.any then return true end
            if not matches then
                fail=fail or id
                if not r.any then return false,id end
            end
        end
    end
    return count==0 or not r.any,fail
end
-- The callback returns false when range, recast, ownership or another native guard blocks the action.
function S.choose(x,s,attempt,trace)
    local skip
    for i,r in ipairs(x.rows) do
        local reason=r.off and 'Disabled' or 'No eligible target'
        if not r.off then
            for _,t in ipairs(s.targets[r.target] or {}) do
                if S.matches(r,s,t) then
                    local ok,why=attempt(r,t,i)
                    if ok then
                        if trace then trace[i]='First usable match' end
                        return i,t
                    end
                    reason=why or 'Not ready'
                elseif reason=='No eligible target' then reason='Condition unmet' end
            end
        end
        if trace then trace[i]=reason end
    end
end
return S
