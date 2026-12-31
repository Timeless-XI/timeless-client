-- Inline Companion Tactics workspace. All changes stay local until Apply.
local S=require('lib.strategy')
local P=require('lib.planner')
local Style=require('lib.style')
local A={}
local transfer
local accents={Style.GOOD,Style.FOCUS,Style.BOND,Style.GOLD,Style.WARN,Style.HP,Style.MP,Style.GOLD}
local function refresh(d,feed,rev)
    d.raw,d.rev,d.pending,d.top=feed.live,rev,nil,nil
    d.x=S.decode(d.raw)
    if (d.x.profile or 0)>0 then d.profile=d.x.profile end
    d.edit,d.picker,d.inspect,d.drag=nil,nil,nil,nil
    d.at=math.min(d.at or 1,math.max(#d.x.rows,1))
    d.dirty=false
end
function A.open(parent,feed,rev)
    local d={plan=1,profile=P.recommend(feed.kit),page=1,at=1,view=1,style=1,threshold=65,care=1,role=1,reserve=25,
        goal=0,name=0,bank=1,scene=P.scene(1)}
    refresh(d,feed,rev)
    parent.pro=d
end
function A.back(parent,redraw)
    local d=parent.pro
    if d.picker then d.picker=nil
    elseif d.edit then d.edit=nil
    elseif d.inspect then d.inspect=nil
    elseif d.page==7 then d.page=d.teamFrom or 5
    elseif d.page==6 and d.fromQuick then
        parent.pro=nil parent.dirty=false
        if d.closeSetup then d.closeSetup() end
    elseif d.page==9 then d.page=4 d.incoming=nil d.shareNote=nil
    elseif d.page==10 then d.page=7
    elseif d.page==11 then d.page=3
    elseif d.page==8 then d.page=5
    elseif d.page~=1 then d.page=1
    elseif d.dirty then
        ui.prompt('Discard your advanced draft?',{'Cancel','Discard'},function(i)
            if i==2 and parent.pro==d then parent.pro=nil parent.dirty=false end
            redraw()
        end)
    else parent.pro=nil parent.dirty=false end
end
local function cycle(x,options)
    for i,v in ipairs(options) do if x==v then return options[1+i%#options] end end
    return options[1]
end
local function selection(d)
    d.at=math.min(math.max(1,d.at),math.max(1,#d.x.rows))
    d.view=1+math.floor((d.at-1)/6)*6
end
local function swap(d,a,b)
    local rows=d.x.rows
    if not rows[a] or not rows[b] or a==b then return end
    table.insert(rows,b,table.remove(rows,a))
    d.at=b
    selection(d)
end
function A.drag(parent,e,render)
    local d=parent.pro
    if not d or d.page~=1 or d.edit or not d.top or not d.can or e.id~='kept' then return false end
    if e.kind~='drag_start' and e.kind~='drag' and e.kind~='drag_end' then return false end
    if e.kind~='drag_start' and not d.drag then return false end
    local i=math.floor((e.y-d.top)/38)+d.view
    local valid=e.x>=9 and e.x<585 and i>=d.view and i<d.view+6 and d.x.rows[i]~=nil
    if e.kind=='drag_start' then
        if not valid then return false end
        d.drag={i=i,rev=d.rev}
    elseif e.kind=='drag_end' then
        if d.drag and valid and d.drag.rev==d.rev then swap(d,d.drag.i,i) end
        d.drag,d.over=nil,nil
    else
        d.over=valid and d.drag and i or nil
    end
    render()
    return true
end
local why={'No matching action','Skill unavailable','Safety or reserve','Waiting on requirements','Another partner is helping','Row cooldown'}
local function preference(d)
    return P.guide(d.mask,d.style,d.threshold,d.care,d.reserve,d.role,d.goal)
end
local function sceneCopy(d,x)
    d.x=x
    d.at,d.view,d.page=1,1,1
end
local function edit(d,index)
    d.drag,d.over,d.top=nil,nil,nil
    d.insert=nil
    d.edit=index
    local r=d.x.rows[index]
    if r then
        d.r=S.clone(r)
    elseif P.known(d.mask,P.action('Best fit Cure')) then
        d.r={target=3,first=P.condition('HP below 50%'),second=1,action=P.action('Best fit Cure')}
    else
        d.r={target=7,first=P.condition('My TP at least 1000'),second=1,action=P.action('Allow weapon skill')}
    end
end

function A.draw(c,y,k,parent,locked,send,confirm,render,model)
    local d=parent.pro
    local p=k.plan
    local f=p.advanced
    if not f or not S.decode(f.live) then
        c:button(9,y,574,28,'Refresh needed · Back to Quick',{key='tactics_home',on=function() parent.pro=nil parent.dirty=false render() end})
        return y+34,true
    end
    if d.rev~=p.rev and not d.edit and (not d.dirty or (d.pending==f.live and S.encode(d.x)==f.live)) then refresh(d,f,p.rev) end
    local stale=d.rev~=p.rev
    local x=d.x
    local rows=x.rows
    local oldMask=d.mask
    d.mask=f.kit or ''
    d.dirty=S.encode(x)~=d.raw
    parent.dirty=d.dirty or d.edit~=nil
    d.can=not locked and not stale
    if not d.can or oldMask~=d.mask then d.drag,d.over=nil,nil end
    local can=d.can
    local canChain=P.known(d.mask,P.action('Close Light'))
    local function hasChoice(t)
        for i,a in ipairs(S.actions) do
            if S.legalTarget(t,a) and P.known(d.mask,i) then return true end
        end
        return false
    end
    local function pauseEmpty()
        for _,r in ipairs(rows) do if not r.off then return end end
        x.enabled=false
    end
    local function stats(id)
        for n=1,6 do
            local raw=f['info'..n]
            if not raw then break end
            for pos=1,#raw-5,6 do
                if S.number(raw:sub(pos,pos+1))==id then
                    local value=S.number(raw:sub(pos+2,pos+5))
                    if value then
                        local cost=math.floor(value/4096)
                        return (cost>0 and cost..' MP · ' or '')..(value%4096)..'s'
                    end
                end
            end
        end
    end
    local function line(s,col)
        local function draw(text)
            c:text(10,y+3,text,{size=0.86,w=575,colour=col or Style.MUTED})
            y=y+23
        end
        local text=''
        for word in tostring(s):gmatch('%S+') do
            if #text+#word>79 then draw(text) text='' end
            text=text=='' and word or text..' '..word
        end
        draw(text)
    end
    local function btn(id,x0,w,title,fn,yes,on,tip,small)
        local key=(id=='home' and 'tactics_home') or (id=='back' and 'tactics_return') or 'adv'..k.slot..id
        c:button(x0,y,w,28,title,{key=key,style=on and 'primary' or 'plain',enabled=yes~=false,
            tip=tip,size=small or 0.84,on=function() fn() render() end})
    end
    local function row(n,i,...)
        local width=math.floor(580/n)
        local id,title,fn,yes,on,tip=...
        btn(id,9+(i-1)*width,width-5,title,fn,yes,on,tip)
    end
    local function cmd(op) return '!companion ct2 '..k.slot..' '..p.rev..' '..op end
    local function applyRules(value)
        d.pending=S.encode(value)
        local data=S.code(#value.rows,1)..d.pending
        if #data<=100 then send(cmd('a'..data),0) return end
        for i=1,#data,80 do
            local last=i+79>=#data
            local part=cmd((last and 'c' or 'b')..S.tag(data)..(1+math.floor(i/80))..data:sub(i,i+79))
            if last then send(part,0) else require('lib.link').send(part,0,false,true) end
        end
    end
    local function back() A.back(parent,render) end
    local function reload() refresh(d,f,p.rev) selection(d) end
    local function changePage(i)
        if i~=7 then d.fromQuick=nil end
        d.page=i d.top=nil d.inspect,d.drag,d.over=nil,nil,nil
    end
    local function pick(kind)
        d.picker=kind
        d.start=1
        d.cat=1
        if kind=='action' then d.cat=S.actions[d.r.action].group end
        if kind~='action' and kind~='target' then
            for i,ids in ipairs(S.groups) do
                for _,id in ipairs(ids) do if id==d.r[kind] then d.cat=i end end
            end
        end
    end
    local function choose(id)
        local r=d.r
        local kind=d.picker
        r[kind]=id
        for j,key in ipairs(S.terms) do if key==kind and id==1 and S.invert(r,j) then r.neg=r.neg-2^(j-1) end end
        if kind=='target' then
            if not S.legalTarget(id,S.actions[r.action]) or not P.known(d.mask,r.action) then
                for j,a in ipairs(S.actions) do if P.known(d.mask,j) and S.legalTarget(id,a) then r.action=j break end end
            end
            for j,key in ipairs(S.terms) do
                if not S.legalCondition(id,r[key] or 1) then
                    r[key]=1
                    if S.invert(r,j) then r.neg=r.neg-2^(j-1) end
                end
            end
        end
        d.picker=nil
    end
    if d.edit or d.inspect then
        row(3,1,'back',d.picker and 'Back to row' or d.edit and 'Cancel row' or 'Back to sets',back)
        row(3,2,'home','Return to Rules',function() d.picker,d.edit,d.inspect=nil,nil,nil changePage(1) end,true)
        y=y+33
    else
        for i,title in ipairs({'Quick','Rules','Guided','Rehearse','Sets','Party'}) do
            row(6,i,i==1 and 'home' or 'page'..(i-1),title,function()
                if i==1 then d.page=1 back() else changePage(i-1) end
            end,true,i==d.page+1)
        end
        y=y+34
    end
    if stale then line('Changed elsewhere. Reload the partner before applying.',Style.WARN)
    elseif locked then line('Read only during combat. You can still rehearse.',Style.WARN)
    elseif d.dirty then line('Unapplied draft · Rehearse freely. Apply in Rules when ready.',Style.GOLD)
    elseif not f.kit then line('Call this partner to check skills and apply new gambits.',Style.WARN)
    else line(x.enabled and 'Advanced active · First usable match, then normal job behavior.' or 'Quick active · Advanced rows stay here until you enable and apply.',Style.BOND) end
    if d.picker then
        local kind=d.picker
        local items={}
        if kind=='target' then
            line('Choose who to act on. Changing sides resets incompatible choices.',Style.GOLD)
            for i,v in ipairs(S.targets) do items[i]={i,v,hasChoice(i)} end
            line('Gray targets have no compatible action. Owner target requires the same foe.')
        else
            local cats=kind=='action' and S.categories or S.groupNames
            local choices={}
            for i=1,#cats do choices[i]={} end
            if kind=='action' then
                for i,a in ipairs(S.actions) do
                    if S.legalTarget(d.r.target,a) and P.known(d.mask,i) then table.insert(choices[a.group],{i,a.label}) end
                end
            else
                for i,ids in ipairs(S.groups) do
                    for _,id in ipairs(ids) do if S.legalCondition(d.r.target,id) then table.insert(choices[i],{id,S.conditions[id].label}) end end
                end
            end
            if not choices[d.cat] or #choices[d.cat]==0 then
                for i,options in ipairs(choices) do if #options>0 then d.cat=i break end end
            end
            line(kind=='action' and 'Current kit · Base MP cost and recast where available.' or
                (d.cat==10 and 'Favored is the strongest element above neutral with current conditions.' or
                d.cat==11 and 'Use the current day or weather, including strong weather.' or
                'HP is the selected target. My MP and TP belong to the Companion.'),Style.GOLD)
            local j=0
            for i,title in ipairs(cats) do
                if #choices[i]>0 then
                    j=j+1
                    row(5,(j-1)%5+1,'cat'..i,title,function() d.cat=i d.start=1 end,true,d.cat==i)
                    if j%5==0 then y=y+32 end
                end
            end
            if j%5~=0 then y=y+32 end
            items=choices[d.cat]
        end
        if #items==0 then line('No usable choices. Check the target or call this partner.',Style.WARN) end
        if d.start>#items then d.start=1 end
        for i=d.start,math.min(#items,d.start+11) do
            local v=items[i]
            local detail=kind=='action' and stats(v[1])
            row(2,(i-d.start)%2+1,'pick'..v[1],detail and v[2]..'  ·  '..detail or v[2],function() choose(v[1]) end,v[3]~=false,d.r[kind]==v[1])
            if (i-d.start)%2==1 or i==#items then y=y+32 end
        end
        if #items>12 then
            row(3,1,'prev','Previous',function() d.start=d.start-12 end,d.start>1)
            row(3,2,'range',d.start..'–'..math.min(#items,d.start+11)..' of '..#items,nil,false)
            row(3,3,'next','Next',function() d.start=d.start+12 end,d.start+12<=#items)
            y=y+32
        end
    elseif d.edit then
        local r=d.r
        line('Row '..d.edit..' · All tests refer to the same target.',Style.GOLD)
        local function label(j)
            local id=r[S.terms[j]] or 1
            return id==1 and 'No test' or (S.invert(r,j) and 'Not ' or '')..S.conditions[id].label
        end
        for i,v in ipairs({{'target','Who',S.targets[r.target]},{'first','When',label(1)},
            {'second',r.any and 'Or' or 'And',label(2)},
            {'third',r.any and 'Or' or 'And',label(3)},{'fourth',r.any and 'Or' or 'And',label(4)},
            {'action','Do',S.actions[r.action].label}}) do
            c:text(15,y+6,v[2],{colour=Style.BOND,size=0.9})
            btn(v[1],145,434,v[3],function() pick(v[1]) end,true,true)
            y=y+34
        end
        row(5,1,'logic',r.any and 'Match any' or 'Match all',function() r.any=not r.any end)
        for j,key in ipairs(S.terms) do
            row(5,j+1,'invert'..j,'Not '..j,function()
                r.neg=(r.neg or 0)+(S.invert(r,j) and -1 or 1)*2^(j-1)
            end,(r[key] or 1)~=1,S.invert(r,j))
        end
        y=y+33
        local wait=S.timers[(r.timer or 0)+1]
        row(1,1,'timer',wait<0 and 'Once per foe' or wait==0 and 'Repeat · Normal recast' or 'Repeat · Wait at least '..wait..'s',function() r.timer=((r.timer or 0)+1)%8 end)
        y=y+33
        local known=P.known(d.mask,r.action) and S.legalTarget(r.target,S.actions[r.action])
        local detail=stats(r.action)
        if detail then line('Base cost and recast · '..detail) end
        if S.actions[r.action].kind=='chain' then line('Needs 1000 TP, a legal weapon skill and an open chain.') end
        if r.first==P.condition('Sleep') or r.second==P.condition('Sleep') then
            line('A cure can wake a sleeping ally, even at full HP.')
        end
        if not known then line('Choose an available action or disable this row.',Style.WARN) end
        if r.action==P.action('Hold TP') then line('Use the wait limit in Rules to release TP after a delay.') end
        row(3,1,'toggle',r.off and 'Disabled' or 'Enabled',function() r.off=not r.off end,can,not r.off)
        row(3,2,'clear','Clear second condition',function() r.second=1 if S.invert(r,2) then r.neg=r.neg-2 end end,can and r.second~=1)
        row(3,3,'done','Keep row',function()
            if d.insert then table.insert(rows,d.edit,r) else rows[d.edit]=r end
            d.insert=nil d.at=d.edit d.edit=nil selection(d)
            if #rows==1 and not r.off then x.enabled=true end
            pauseEmpty()
        end,can and (known or r.off) and S.legalTarget(r.target,S.actions[r.action]),true)
        y=y+34
        line('Back cancels this row. Keep row returns to the draft.')
    elseif d.page==10 then
        local people={{name='You',skills=P.skills()}}
        for _,other in ipairs(model.kept) do
            local data=other.plan and other.plan.advanced
            if data and data.kit then
                local skills=P.skills(data.kit)
                if #skills>0 then people[#people+1]={name=other.name,skills=skills} end
            end
        end
        line('Plan a skillchain · Preview only',Style.GOLD)
        line('Your choices assume a learned skill and the correct weapon. Partners use the last refreshed kit.')
        d.sequence=d.sequence or {{1,1},{2,1},{3,1}}
        local steps={}
        for i,v in ipairs(d.sequence) do
            local person=people[v[1]] or people[1]
            local choices=person.skills
            local pos=math.min(v[2],#choices)
            steps[i]=choices[pos]
            row(3,1,'who'..i,i..' · '..person.name,function() v[1]=v[1]%#people+1 v[2]=1 end,#people>1)
            row(3,2,'priorSkill'..i,'Previous',function() v[2]=(pos-2)%#choices+1 end,#choices>1)
            row(3,3,'skill'..i,steps[i],function() v[2]=pos%#choices+1 end,#choices>1,true,'Next weapon skill')
            y=y+32
        end
        local results=P.sequence(steps)
        for i=1,2 do
            local result=results[i]
            line('Step '..(i+1)..' · '..(result and result:gsub('Ii$',' II') or 'No continuation'),result and Style.GOLD or Style.WARN)
            local matches={}
            local selected=people[d.sequence[i+1][1]] or people[1]
            for _,v in ipairs(selected.skills) do
                local r=P.sequence(i==1 and {steps[1],v} or {steps[1],steps[2],v})
                if r[i] then matches[#matches+1]=v end
            end
            if #matches>0 then line('Possible finishes · '..table.concat(matches,', ',1,math.min(3,#matches))) end
            if not result then break end
        end
        line('Check TP and timing in battle. Repeating a partner requires fresh TP.')
        row(1,1,'chainBack','Back to party strategy',back)
        y=y+34
    elseif d.page==11 then
        line('Training · All five situations · No combat or rewards',Style.GOLD)
        for i,name in ipairs(P.scenes) do
            local v=P.scene(i)
            local n,target=P.preview(x,d.mask,v)
            local r=n and rows[n]
            local label=r and (n..' · '..S.actions[r.action].label..' → '..target.name) or 'Job fallback'
            row(1,1,'testScene'..i,name..' · '..label,function() d.scene=v changePage(3) end)
            y=y+32
            if r then
                v.block=r.action
                local alt=P.preview(x,d.mask,v)
                v.block=nil
                line('On recast · '..(alt and S.actions[rows[alt].action].label or 'Job fallback'))
            end
        end
        line('Select a situation to adjust HP, timing and enemy actions.')
        row(1,1,'trainingBack','Return to rehearsal',back)
        y=y+32
    elseif d.page==9 then
        line('Share rules only · No character name, memories or combat history.',Style.GOLD)
        local function preview(text)
            if parent.pro~=d or d.page~=9 then return end
            d.incoming,d.missing=P.import(text,d.mask)
            d.shareNote=d.incoming and ('Preview · '..#d.incoming.rows..' rules · '..d.missing..' unavailable') or 'Invalid or incomplete TX68 code. No changes made.'
            d.shareOffset=1
        end
        row(3,1,'export','Copy strategy',function()
            transfer=P.export(x)
            local ok=pcall(function() client.copy(transfer) end)
            d.incoming=nil
            d.shareNote=ok and 'Strategy copied. Share it or open another companion.' or 'Ready to copy between companions.'
        end,P.export(x)~=nil)
        row(3,2,'localImport','Use last copy',function() preview(transfer) end,transfer~=nil)
        row(3,3,'paste','Paste code',function()
            local ok=pcall(function() client.paste(function(text) preview(text) render() end) end)
            if not ok then d.shareNote='Allow clipboard in Settings > Mods > Permissions, or use last copy.' end
        end)
        y=y+33
        if storage and storage.character then
            local shelf=storage.character.tacticsShelf or {}
            local slot=d.shelf or 1
            local saved=shelf['slot'..slot]
            row(3,1,'shelfSlot','Shared builds · '..slot..' / 8',function() d.shelf=slot%8+1 end)
            row(3,2,'shelfRead',saved and 'Preview saved' or 'Empty',function() preview(saved) end,saved~=nil)
            row(3,3,'shelfWrite',saved and 'Replace or erase' or 'Save draft here',function()
                local code=P.export(x)
                local function save(i)
                    if parent.pro~=d or d.page~=9 or storage.character.tacticsShelf~=nil and storage.character.tacticsShelf~=shelf then return end
                    if i==2 and code then shelf['slot'..slot]=code
                    elseif i==3 and saved then shelf['slot'..slot]=nil
                    else return end
                    storage.character.tacticsShelf=shelf
                    storage.save()
                    d.shareNote=i==2 and 'Saved on this character.' or 'Removed from this character.'
                    render()
                end
                if saved then ui.prompt('Change shared build '..slot..'?',{'Cancel','Replace with draft','Erase'},save)
                else save(2) end
            end,saved~=nil or P.export(x)~=nil)
            y=y+32
            line('Only the current draft is saved. Import a shared code as a draft first.')
        end
        if d.shareNote then line(d.shareNote,Style.BOND) end
        local v=d.incoming
        if v then
            line(S.profiles[v.profile+1]..' · '..S.roles[v.role]..' · MP reserve '..v.reserve..'%')
            local start=d.shareOffset
            for i=start,math.min(#v.rows,start+3) do
                local r=v.rows[i]
                line(i..' · '..S.targets[r.target]..' → '..S.actions[r.action].label..(r.off and ' (off)' or not P.known(d.mask,r.action) and ' (unavailable)' or ''),Style.GOLD)
                line(P.row(r))
            end
            row(2,1,'shareNext','More rules',function() d.shareOffset=start+4>#v.rows and 1 or start+4 end,#v.rows>4)
            row(2,2,'import','Use as draft',function()
                local function use()
                    if parent.pro==d and d.page==9 and d.incoming==v and d.can then
                        sceneCopy(d,v) d.incoming=nil d.shareNote=nil render()
                    end
                end
                if d.dirty then ui.prompt('Replace your draft?',{'Cancel','Replace'},function(i) if i==2 then use() end end) else use() end
            end,can and f.kit~=nil,true)
            y=y+33
            if d.missing>0 then line('Change unavailable actions or disable those rows before applying.',Style.WARN) end
        end
        row(1,1,'backSets','Return to sets',back)
        y=y+32
    elseif d.page==8 then
        row(1,1,'toParty','Return to party',function() changePage(5) end)
        y=y+33
        line(k.name..' · '..Style.job_short(k.job)..' · '..(k.kl or 0)..' victories together',Style.GOLD)
        if k.pe and k.pe~='' then
            local wins=tonumber(k.kl) or 0
            local stage=wins>=100 and 'Veteran' or wins>=25 and 'Seasoned' or wins>0 and 'Learning together' or 'New partnership'
            line(k.pe..' · '..stage,Style.BOND)
        end
        row(1,1,'stories','Open Journal · Companion Stories',function() commands.run('//ql stories') end)
        y=y+32
        local sheets=require('lib.link').cv
        for _,rec in pairs(sheets and sheets.companions or {}) do
            if rec.name==k.name and rec.gear then
                local weapon=require('lib.view').item_tip('main',rec.gear.main)
                line('Last equipment check · '..weapon,Style.BOND)
                local skills=P.skills(d.mask)
                if #skills>0 then line('Available weapon skills · '..table.concat(skills,', ',1,math.min(#skills,4)))
                elseif #d.mask>0 then line('No listed weapon skills. Review job actions in Guided.') end
                break
            end
        end
        local last=p.F
        if last then
            if last.falls>0 then line('Review protection and healing before the next fight.',Style.WARN)
            elseif last.bursts>0 then line('Burst landed. Keep this pairing for similar enemies.',Style.BOND)
            elseif last.chains>0 then line('A chain landed. Check which elements can burst on it.',Style.BOND)
            elseif last.skills>1 then line('Try a different skill order in the party chain planner.') end
        end
        for _,view in ipairs({'F','S'}) do
            local a=p[view]
            if a then
                line(view=='F' and 'Fight' or 'Session',Style.GOLD)
                line('Damage '..a.dmg..' · Healing '..a.heal..' · Falls '..a.falls)
                line('Weapon skills '..a.skills..' · Chains '..a.chains..' · Bursts '..a.bursts)
            end
        end
        if p.recall and p.recall>0 then
            line('Shared memories · '..(p.recall==2 and 'Quiet travel' or 'On'),Style.GOLD)
            if p.extra and p.extra.moment and p.extra.moment~='' then line(p.extra.moment,Style.BOND) end
            local history={}
            for i,name in ipairs({'Victories','NM wins','Skillchains','Champion wins','Rescues'}) do
                if f['best'..i] then history[#history+1]=name..' '..f['best'..i] end
            end
            if #history>0 then
                line('Highest remembered milestones · Not lifetime totals',Style.GOLD)
                for i=1,#history,3 do line(table.concat(history,' · ',i,math.min(i+2,#history))) end
            end
            if p.win and p.win~='' then line('Recent victory · '..p.win) end
            for n=1,5 do if p.wins and p.wins[n] then line('Atlas · '..p.wins[n]) end end
            line('Manage or erase recent memories under Tactics.')
        else line('Shared memory is off. Turn it on under Tactics to remember victories.') end
    elseif d.page==7 then
        d.assign=d.assign or {}
        local team,protected={},0
        for _,other in ipairs(model.kept) do
            local feed=other.plan and other.plan.advanced
            if feed and feed.kit then
                local saved=S.decode(feed.live)
                if not saved or (#saved.rows>0 and feed.adapt~='1' and not d.includeSaved) then
                    protected=protected+1
                else
                    table.insert(team,{slot=other.slot,mask=feed.kit,name=other.name,profile=d.assign[other.slot]})
                end
            end
        end
        if #team>1 and d.plan==2 then
            for _=1,(d.rotate or 0)%#team do table.insert(team,table.remove(team,1)) end
        end
        local token=P.team(team,d.plan,d.goal)
        row(1,1,'chainLab','Plan a 3-step skillchain with your party',function() changePage(10) end)
        y=y+32
        if protected>0 or d.includeSaved then
            row(1,1,'protectLists',d.includeSaved and 'Include saved lists · Switch to protect' or 'Protect saved lists ('..protected..') · Include in plan',function()
                d.includeSaved=not d.includeSaved
                d.member=1 d.teamPage=1 d.rotate=0
            end)
            y=y+32
        end
        row(4,1,'encounter1','Long fights',function() d.plan=6 d.teamPage=1 end,true,d.plan==6,'Conserve MP and avoid spending TP on a nearly defeated foe.')
        row(4,2,'encounter2','Ailments',function() d.plan=4 d.teamPage=1 end,true,d.plan==4,'Favor cleansing on support profiles.')
        row(4,3,'encounter3','Heavy damage',function() d.plan=5 d.teamPage=1 end,true,d.plan==5,'Prefer earlier recovery.')
        row(4,4,'encounter4','Fast pulls',function() d.plan=7 d.teamPage=1 end,true,d.plan==7,'Lower offensive MP reserves.')
        y=y+32
        row(2,1,'partyGoal','Party · '..S.plans[d.plan],function() d.plan=d.plan%7+1 d.teamPage=1 end)
        row(2,2,'finishGoal','Finish · '..(S.chains[d.goal] or 'Auto'),function() d.goal=(d.goal+1)%7 end,d.plan==2)
        y=y+33
        line(d.includeSaved and 'Applying replaces listed tactics. Save favorites first.' or 'Only listed partners change. Applying freezes adaptive rules.',Style.GOLD)
        if #team>0 then
            for _,text in ipairs(P.readiness(team,d.plan)) do line(text,Style.BOND) end
        end
        if d.plan==2 then
            row(1,1,'rotate','Change opener and closer',function()
                d.rotate=((d.rotate or 0)+1)%math.max(1,#team)
                d.path=1 d.member=1 d.teamPage=1
            end,#team>1)
            y=y+32
        end
        for i,v in ipairs(team) do
            row(2,1,'assign'..i,v.name..' · '..S.profiles[v.profile+1],function() d.assign[v.slot]=v.profile%8+1 d.teamPage=1 end)
            row(2,2,'review'..i,'Review '..#v.x.rows..(#v.x.rows==1 and ' rule · ' or ' rules · ')..S.roles[v.x.role],function() d.member=i d.teamPage=1 end,true,i==(d.member or 1))
            y=y+32
        end
        if d.plan==2 then
            local paths=P.paths(team,d.goal)
            if #paths>0 then
                local index=math.min(d.path or 1,#paths)
                local path=paths[index]
                row(3,1,'prevPath','Previous',function() d.path=(index-2)%#paths+1 end,#paths>1)
                row(3,2,'pathGoal',path.result..' · '..index..' / '..#paths,function()
                    d.goal=P.action('Close '..path.result)-P.action('Close Light')+1
                    d.path=1
                end,true,true,'Set this finish as a preference')
                row(3,3,'nextPath','Next',function() d.path=index%#paths+1 end,#paths>1)
                y=y+32
                line(path.start..' → '..path.finish,Style.BOND)
                line('Possible burst · '..path.elements..' · Timing and TP matter.')
            else line('No matching pair in these kits. You can open a chain yourself.',Style.WARN) end
        end
        local member=team[d.member or 1] or team[1]
        if member then
            line(member.name..' · '..P.behavior[member.profile],Style.BOND)
            local offset=d.teamPage or 1
            if offset>#member.x.rows then offset=1 end
            for i=offset,math.min(offset+3,#member.x.rows) do
                local r=member.x.rows[i]
                line(i..'   '..S.targets[r.target]..' · '..P.row(r)..' → '..S.actions[r.action].label)
            end
            row(2,1,'moreParty','More rules',function() d.teamPage=offset+4>#member.x.rows and 1 or offset+4 end,#member.x.rows>4)
            row(2,2,'applyParty','Apply to party',function()
                confirm('Replace tactics for '..#team..' listed partners? Undo separately per partner.','Apply',cmd('p'..token),0)
            end,can and not d.dirty and #team<=5,true)
            y=y+33
        else line(protected>0 and 'All lists protected. Include saved lists to preview changes.' or 'Call a kept companion to begin.',Style.WARN) end
    elseif d.page==6 then
        row(1,1,'wholeParty','Set up the whole party',function() d.includeSaved=false d.teamFrom=d.page changePage(7) end,not d.dirty)
        y=y+32
        local kit=d.mask
        local profile=d.profile
        local draft=P.profile(kit,d.plan,profile,d.plan==2 and (profile==2 and 2 or 3) or 1,d.goal)
        line('1   Pick a strategy for '..k.name..'. Preview only until you apply.',Style.GOLD)
        for i,title in ipairs(S.plans) do
            row(4,1+(i-1)%4,'plan'..i,title,function()
                if i==8 then changePage(2) else d.plan=i d.offset=1 end
            end,true,d.plan==i)
            if i%4==0 then y=y+32 end
        end
        line('2   Behavior · Recommended for this kit · '..S.profiles[P.recommend(kit)+1],Style.GOLD)
        for i=1,8 do
            row(4,1+(i-1)%4,'profile'..i,S.profiles[i+1],function() d.profile=i d.offset=1 end,true,i==profile)
            if i%4==0 then y=y+32 end
        end
        line(P.behavior[profile],Style.BOND)
        if profile==4 and not P.known(kit,P.action('Provoke')) then line('No Provoke in this kit. Only the listed defenses apply.',Style.WARN) end
        if profile==5 and not P.known(kit,P.action('Magic Burst')) and not P.known(kit,P.action('Sidewinder')) then
            line('This profile grants no ranged attacks. Check the listed actions.',Style.WARN)
        end
        line('3   First usable rule wins · '..S.roles[draft.role]..' · '..draft.reserve..'% offensive reserve',Style.GOLD)
        local offset=d.offset or 1
        if offset>#draft.rows then offset=1 end
        for i=offset,math.min(offset+3,#draft.rows) do
            local r=draft.rows[i]
            line(i..'   '..S.targets[r.target]..' · '..P.row(r)..' → '..S.actions[r.action].label)
        end
        if #draft.rows>4 then
            row(2,1,'prevRules','Previous rules',function() d.offset=offset-4 end,offset>1)
            row(2,2,'nextRules','More rules',function() d.offset=offset+4 end,offset+4<=#draft.rows)
            y=y+32
        end
        local function use(apply)
            local function finish()
                if parent.pro~=d or d.rev~=p.rev or not d.can then return end
                sceneCopy(d,draft)
                if apply then applyRules(draft) end
                render()
            end
            if d.dirty or (apply and #rows>0) then
                ui.prompt(apply and 'Replace current rules and apply this profile?' or 'Replace your draft?',{'Cancel','Replace'},function(i) if i==2 then finish() end end)
            else finish() end
        end
        row(2,1,'useProfile','Apply to '..k.name,function() use(true) end,can and #draft.rows>0,true)
        row(2,2,'editProfile','Customize rules',function() use(false) end,can and #draft.rows>0)
        y=y+34
        if f.adapt and f.future then
            local linked=f.adapt=='1'
            line('Adaptive updates Standard on recall and level changes.',Style.BOND)
            row(2,1,'adapt',linked and 'Freeze current rules' or 'Use adaptive rules',function()
                if linked then send(cmd('r0'),0)
                elseif #rows>0 then confirm('Replace these rules with adaptive recommendations?', 'Replace',cmd('r1'),0)
                else send(cmd('r1'),0) end
            end,can and not d.dirty and #kit>0)
            local nextMode=({['0']='1',['1']='2',['2']='0'})[f.future]
            row(2,2,'future','New partners · '..(({['0']='Ask',['1']='Adaptive',['2']='Job defaults'})[f.future] or 'Ask'),function()
                if nextMode=='1' then confirm('Automatically prepare future partners when kept?', 'Enable',cmd('f1'),0)
                elseif nextMode then send(cmd('f'..nextMode),0) end
            end,can and not d.dirty)
            y=y+32
            if f.spacing and tonumber(f.spacing) then
                local space=tonumber(f.spacing)
                row(1,1,'spacing','Caster spacing · '..({'Profile','Close','Middle','Far'})[space+1],function()
                    send(cmd('d'..((space+1)%4)),0)
                end,can and not d.dirty,false,'Auto range only. Danger, melee and ranged positioning take priority.')
                y=y+32
            end
            if linked then line('Manual changes end automatic updates. Saved sets stay intact.') end
        end
    elseif d.page==1 then
        row(2,1,'profiles','Choose a profile',function() changePage(6) end)
        row(2,2,'currentProfile',S.profiles[(x.profile or 0)+1]..' · '..#rows..(#rows==1 and ' rule' or ' rules'),nil,false)
        y=y+32
        local problem=S.validate(x)
        for i,r in ipairs(rows) do
            if not problem and x.enabled and not r.off and not P.known(d.mask,r.action) then problem='Row '..i..' is unavailable. Disable or edit it.' end
        end
        selection(d)
        row(4,1,'mode',x.enabled and 'Advanced on' or 'Advanced off',function() x.enabled=not x.enabled end,can,x.enabled)
        row(4,2,'role',S.roles[x.role],function() x.role=x.role%3+1 end,can and (canChain or x.role~=1),false,'Skillchain role for eligible jobs. One designated closer per owner.')
        row(4,3,'reserve','Reserve '..x.reserve..'% MP',function() x.reserve=(x.reserve+5)%100 end,can,false,'Minimum MP before offensive magic. Other safety rules still apply.')
        row(4,4,'wait',x.wait>0 and 'TP limit '..x.wait..'s' or 'No TP limit',function() x.wait=(x.wait+1)%16 end,can,false,'Maximum hold once at 1000 TP. Zero waits for the condition to end.')
        y=y+34
        if #rows==0 then
            line('Choose a profile for ready-to-use rules, or start with Add row.',Style.GOLD)
        end
        d.top=y
        for i=d.view,math.min(#rows,d.view+5) do
            local r=rows[i]
            local title=('%02d  %s  →  %s'):format(i,S.targets[r.target],S.actions[r.action].label)
            local active=not r.off and P.known(d.mask,r.action)
            if not active then title=title..(r.off and '  ·  Off' or '  ·  Unavailable') end
            local sub=P.row(r)
            local full=sub
            if #sub>72 then
                local count=0
                for _,field in ipairs(S.terms) do if (r[field] or 1)~=1 then count=count+1 end end
                sub=(r.any and 'Any of ' or 'All of ')..count..' checks · Review in Details'
            end
            c:button(9,y,574,35,title,{sub=sub,size=0.85,key='adv'..k.slot..'row'..i,
                style=(d.over or d.at)==i and 'primary' or 'plain',tip=full,on=function() d.at=i render() end})
            c:rect(9,y+3,3,29,active and accents[S.actions[r.action].group] or Style.FAINT)
            y=y+38
        end
        if #rows>6 then
            row(3,1,'earlier','Earlier',function() d.at=d.view-1 end,d.view>1)
            row(3,2,'position',d.view..'–'..math.min(#rows,d.view+5)..' of '..#rows,nil,false)
            row(3,3,'later','Later',function() d.at=d.view+6 end,d.view+6<=#rows)
            y=y+32
        end
        local selected=rows[d.at]
        if not problem then
            local lower,earlier,reason=S.conflict(x)
            if lower then
                row(1,1,'conflict','Row '..earlier..(reason=='duplicate' and ' duplicates row ' or ' may take priority over ')..lower..' · Inspect '..lower,function() d.at=lower selection(d) d.details=true end)
                y=y+32
            end
        end
        row(6,1,'add','Add row',function() edit(d,#rows+1) end,can and #rows<16 and f.kit~=nil)
        row(6,2,'edit','Edit',function() edit(d,d.at) end,can and selected~=nil)
        row(6,3,'up','Move up',function() swap(d,d.at,d.at-1) end,can and d.at>1)
        row(6,4,'down','Move down',function() swap(d,d.at,d.at+1) end,can and d.at<#rows)
        row(6,5,'off',selected and selected.off and 'Enable' or 'Disable',function() selected.off=not selected.off pauseEmpty() end,can and selected~=nil)
        row(6,6,'remove','Remove',function() table.remove(rows,d.at) pauseEmpty() selection(d) end,can and selected~=nil)
        y=y+34
        if selected then
            row(3,1,'copy','Copy as new row',function()
                edit(d,#rows+1)
                d.r=S.clone(selected)
            end,can and #rows<S.max)
            row(3,2,'try','Test priority',function() d.scene.block=nil changePage(3) end)
            row(3,3,'why','Details & fallback',function() d.details=not d.details end,true,d.details)
            y=y+33
            if d.details then
                row(1,1,'fallback','Add fallback after this row',function()
                    edit(d,d.at+1)
                    d.insert=true
                    d.r=S.clone(selected)
                    pick('action')
                end,can and #rows<S.max)
                y=y+32
                line(S.categories[S.actions[selected.action].group]..' · '..P.row(selected),Style.BOND)
                local a=S.actions[selected.action]
                line('Row '..d.at..' · '..a.label..' on '..S.targets[selected.target]..' · '..(stats(selected.action) or 'Job rules apply'),Style.GOLD)
                if a.key=='PROVOKE' then line('Requires tank duty. An order to hold taunts takes priority.')
                elseif a.key=='MEDITATE' then line('Skipped at 2000 TP or higher.')
                elseif a.kind=='hold' then line(x.wait==0 and 'Wait until the conditions change.' or 'Release after '..x.wait..'s at 1000 TP or more.')
                elseif a.kind=='nuke' or a.kind=='burst' then line('Check MP before casting. Personal limits can raise the '..x.reserve..'% floor.')
                elseif a.kind=='chain' or a.kind=='ws' then line('Needs 1000 TP and a usable weapon skill. Hold orders take priority.')
                elseif a.kind=='heal' or a.kind=='fit' then line('Can wake a sleeper. Urgent care takes priority below 35% HP.')
                else line('Both checks must pass for one target. Busy actions yield to the next row.') end
            end
        end
        if problem then line(problem,Style.WARN) end
        row(3,1,'apply','Apply rules',function() applyRules(x) end,can and d.dirty and not problem,true)
        row(3,2,'reload',stale and 'Reload' or 'Discard draft',reload,d.dirty or stale)
        row(3,3,'undo','Undo last apply',function() send(cmd('u1'),0) end,can and not d.dirty and f.undo2=='1')
        y=y+34
    elseif d.page==2 then
        line('1   Choose a starting strategy. Only available actions are included.',Style.GOLD)
        for i,v in ipairs(P.styles) do
            row(4,(i-1)%4+1,'style'..i,v,function()
                d.style=i d.guidedStart=1
                d.care=i==8 and 2 or 1
                local preset=P.guide(d.mask,i)
                d.reserve,d.role=preset.reserve,canChain and preset.role or 1
                d.threshold=P.thresholds[i]
            end,true,d.style==i)
            if i%4==0 or i==#P.styles then y=y+33 end
        end
        local preview=preference(d)
        line(P.summary(preview,d.style),Style.BOND)
        line('2   When should routine cures start? What comes first after emergencies?',Style.GOLD)
        for i,v in ipairs({50,55,60,65,70,75,80,85}) do
            row(8,i,'hp'..i,v..'%',function() d.threshold=v end,true,d.threshold==v)
        end
        y=y+33
        row(2,1,'cure','Healing first',function() d.care=1 end,true,d.care==1)
        row(2,2,'clean','Status removal first',function() d.care=2 end,true,d.care==2)
        y=y+33
        line('3   Set an offensive MP reserve and a skillchain role.',Style.GOLD)
        row(2,1,'mp','Reserve '..d.reserve..'% MP',function() d.reserve=(d.reserve+5)%100 end)
        row(2,2,'chain',S.roles[d.role],function() d.role=d.role%3+1 end,canChain==true)
        y=y+34
        if d.style==6 and canChain then
            row(1,1,'goal','Preferred finish · '..(S.chains[d.goal] or 'Auto'),function() d.goal=(d.goal+1)%(#S.chains+1) end)
            y=y+33
            line('A different finish can still occur through normal job behavior.')
        end
        if d.style==10 and not canChain then line('No chain role in this kit. Auto stays selected.',Style.WARN) end
        line('Preview · '..#preview.rows..' rows. Review before applying.',Style.BOND)
        local start=d.guidedStart or 1
        if start>#preview.rows then start=1 end
        for i=start,math.min(start+3,#preview.rows) do
            local r=preview.rows[i]
            line(i..'   '..S.targets[r.target]..' · '..P.row(r)..' → '..S.actions[r.action].label)
        end
        if #preview.rows>4 then
            row(2,1,'guideBack','Previous rules',function() d.guidedStart=start-4 end,start>1)
            row(2,2,'guideNext','Next rules',function() d.guidedStart=start+4 end,start+4<=#preview.rows)
            y=y+32
        end
        btn('draft',9,574,d.dirty and 'Replace draft with these rules' or 'Use as draft',function()
            if d.dirty then
                ui.prompt('Replace your unapplied draft?',{'Cancel','Replace'},function(i)
                    if i==2 and parent.pro==d and d.can and d.rev==p.rev then sceneCopy(d,preview) render() end
                end)
            else sceneCopy(d,preview) end
        end,can and #preview.rows>0,true)
        y=y+34
    elseif d.page==3 then
        row(1,1,'training','Compare all training situations',function() changePage(11) end)
        y=y+32
        local v=d.scene
        for i,name in ipairs(P.scenes) do row(5,i,'scene'..i,name,function() d.scene=P.scene(i) end,true,v.index==i) end
        y=y+34
        for i,opt in ipairs({{'hp','Tank'},{'owner','Owner'},{'self','Self'},{'foe','Foe'},{'mp','MP'},{'tp','TP'}}) do
            local field=opt[1]
            row(6,i,'stat'..i,opt[2]..' '..v[field]..(i==6 and '' or '%'),function()
                v[field]=i==6 and (v[field]+250-v[field]%250)%3250 or v[field]%100+5
            end)
        end
        y=y+33
        for i,opt in ipairs({{'assist','Same foe'},{'ready','Owner ready'},{'window','Chain open'},{'burst','Burst open'},{'cast','Dangerous cast'},{'buff','Enemy buff'},{'busy','Busy'},{'enhanced','Allies buffed'}}) do
            local field=opt[1]
            row(4,(i-1)%4+1,'flag'..i,opt[2],function()
                v[field]=not v[field]
                if field=='window' then v.burst=false elseif field=='burst' then v.window=false end
                if field=='assist' and not v.assist then v.ready=false end
                if field=='ready' and v.ready then v.assist=true end
            end,true,v[field])
            if i%4==0 then y=y+32 end
        end
        row(3,1,'affected','Ailment on '..({'tank','owner','self'})[v.ailmentOn],function() v.ailmentOn=v.ailmentOn%3+1 end)
        row(3,2,'ailment',v.ailment=='NONE' and 'No ailment' or v.ailment=='CURSE_I' and 'Curse' or
            v.ailment:sub(1,1)..v.ailment:sub(2):lower(),function() v.ailment=cycle(v.ailment,P.ailments) end)
        row(3,3,'hurt','At tank HP · '..v.hurt,function() v.hurt=v.hurt%4+1 end)
        y=y+33
        row(2,1,'nm','Notorious Monster',function() v.nm=not v.nm end,true,v.nm)
        row(2,2,'threat','Attacking owner',function() v.threat=not v.threat v.onHealer=false v.onMe=false end,true,v.threat)
        y=y+34
        for j,key in ipairs({'healer','noTank','sleepers','onHealer','onMe'}) do
            row(5,j,'backup'..j,({'Other healer','Tank down','Two asleep','On healer','On me'})[j],function()
                local value=not v[key]
                if j>=4 then v.threat=false v.onMe=false v.onHealer=false end
                v[key]=value
            end,true,v[key])
        end
        y=y+33
        for j,vital in ipairs({'favored','day','weather'}) do
            row(3,j,'world'..j,({'Favored','Day','Weather'})[j]..' · '..(S.elements[v[vital]] or 'None'),function()
                v[vital]=(v[vital]+1)%9
            end)
        end
        y=y+33
        local i,t,trace=P.preview(x,d.mask,v)
        line(i and ('Preferred row '..i..' · '..S.actions[rows[i].action].label..' → '..t.name) or 'No match · job fallback',Style.GOLD)
        if not x.enabled then line('Advanced is off. This shows what enabling the draft would do.',Style.WARN) end
        if v.block then line('Simulated recast · '..S.actions[v.block].label..' unavailable on every row.',Style.WARN) end
        local preferenceOnly={hold=true,release=true,allow=true,save=true}
        row(3,1,'block',v.block and 'Clear recast' or 'On recast',function()
            if v.block then v.block=nil elseif i then v.block=rows[i].action end
        end,v.block~=nil or (i~=nil and not preferenceOnly[S.actions[rows[i].action].kind]),v.block~=nil)
        row(3,2,'compare','Compare applied',function() d.compare=not d.compare end,d.dirty,d.compare and d.dirty)
        row(3,3,'resetScene','Reset scene',function() d.scene=P.scene(v.index) end)
        y=y+33
        if d.compare and d.dirty then
            local original=S.decode(d.raw)
            if original.enabled then
                local old,to=P.preview(original,d.mask,v)
                line(old and ('Before · Row '..old..' · '..S.actions[original.rows[old].action].label..' → '..to.name)
                    or 'Before · No match, use job behavior.',Style.BOND)
            else line('Before · Advanced off. Quick tactics and job behavior apply.',Style.BOND) end
        end
        line('One sample decision · Self is healer. Timers, range and recasts apply in battle.')
        if rows[d.at] then line('Selected row '..d.at..' · '..(trace[d.at] or ('Lower priority than row '..tostring(i))),Style.BOND) end
        local start=d.traceStart or 1
        if start>#rows then start=1 end
        for n=start,math.min(#rows,start+3) do
            local r=rows[n]
            line(n..'    '..S.actions[r.action].label..'    ·    '..(trace[n] or 'Lower priority'),n==i and Style.BOND or nil)
        end
        if #rows>4 then
            row(2,1,'traceBack','Previous decisions',function() d.traceStart=start-4 end,start>1)
            row(2,2,'traceNext','Next decisions',function() d.traceStart=start+4 end,start+4<=#rows)
            y=y+32
        end
    elseif d.page==4 then
        if d.inspect then
            local saved=S.decode(f['book'..d.inspect])
            if saved then
                line(S.name(tonumber(f['title'..d.inspect]))..' · '..S.roles[saved.role]..' · Reserve '..saved.reserve..'% MP',Style.GOLD)
                local start=d.storedStart or 1
                for i=start,math.min(#saved.rows,start+3) do
                    local r=saved.rows[i]
                    line(i..'  '..S.targets[r.target]..' · '..S.actions[r.action].label..(r.off and ' (off)' or ''),Style.BOND)
                    line(P.row(r))
                end
                if #saved.rows>4 then
                    row(2,1,'savedBack','Previous rules',function() d.storedStart=start-4 end,start>1)
                    row(2,2,'savedNext','Next rules',function() d.storedStart=start+4 end,start+4<=#saved.rows)
                    y=y+32
                end
            else line('This set was erased.') end
        else
            row(1,1,'share','Share or import strategy',function() changePage(9) end)
            y=y+32
            line('Name the next save. Each partner has six slots. Only applied Advanced rules are stored.',Style.GOLD)
            row(2,1,'prefix',S.names[1+math.floor(d.name/16)],function() d.name=(d.name+16)%256 end)
            row(2,2,'suffix',S.suffix[1+d.name%16],function() d.name=math.floor(d.name/16)*16+(d.name+1)%16 end)
            y=y+36
            for i=1,6 do
                local full=f['book'..i]~=nil
                local name=full and S.name(tonumber(f['title'..i])) or 'Empty'
                local save=cmd('s'..i..S.code(d.name,2))
                local ok=can and not d.dirty
                btn('inspect'..i,9,206,i..'  '..name,function() d.inspect=i d.storedStart=1 end,full,false,'Preview this set')
                btn('store'..i,220,118,full and 'Replace' or 'Save',function()
                    if full then confirm('Replace '..name..' with '..S.name(d.name)..'?','Replace',save,0) else send(save,0) end
                end,ok and #rows>0)
                btn('load'..i,344,110,'Load',function() send(cmd('l'..i),0) end,ok and full)
                btn('erase'..i,460,120,'Erase',function() confirm('Erase '..name..'? Active rules stay.','Erase',cmd('e'..i),0) end,ok and full)
                y=y+34
            end
            line('Select a name to preview. Undo restores active rules only.')
        end
    else
        row(1,1,'team','Choose party strategy',function() d.includeSaved=false d.teamFrom=d.page changePage(7) end,not d.dirty)
        y=y+32
        line('Kept partners · Applied tactics from the last refresh',Style.GOLD)
        local closers=0
        for _,other in ipairs(model.kept) do
            local data=other.plan and other.plan.advanced
            local active=data and S.decode(data.live)
            if active and data.kit then
                if active.enabled and active.role==3 then closers=closers+1 end
                local summary=active.enabled and (S.roles[active.role]..' · '..#active.rows..' rows') or 'Quick'
                if tonumber((other.plan.extra or {}).closer)==1 then summary=summary..' · Designated' end
                local chosen=tonumber(data.pick) or 0
                line(other.name..'   ·   '..Style.job_short(other.job)..'   ·   '..summary..(chosen>0 and '   ·   Row '..chosen or ''),Style.BOND)
            end
        end
        if closers>1 then line('Multiple closers requested. Only one partner can coordinate with you.',Style.WARN) end
        row(1,1,'history','Battle history · '..k.name,function() changePage(8) end)
        y=y+32
        local applied=S.decode(f.live)
        if f.linkchange=='1' then line('Chain changed. A spell in progress may miss its burst.',Style.WARN) end
        if f.trace and #f.trace==12 and applied then
            line(k.name..' · Last decisions on applied rules · Newest first',Style.GOLD)
            for pos=1,12,3 do
                local value=S.number(f.trace:sub(pos,pos+2)) or 0
                local n,skip=math.floor(value/136),math.floor(value/8)%17
                if value>0 then
                    local r=applied.rows[n]
                    local label=r and (n..'   '..S.actions[r.action].label..' → '..S.targets[r.target]) or 'Job fallback'
                    local index=n>0 and n or skip
                    row(1,1,'decision'..pos,label..(index>0 and not d.dirty and rows[index] and ' · Inspect row '..index or ''),function()
                        d.at=index selection(d) d.details=true changePage(1)
                    end,index>0 and not d.dirty and rows[index]~=nil)
                    y=y+32
                    if skip>0 then line('    Skipped row '..skip..' · '..(why[value%8] or 'Unavailable')) end
                end
            end
        elseif f.skip and f.skip~='0' then line('Skipped row '..f.skip..' · '..(why[tonumber(f.why2)] or 'Unavailable')) end
        if f.mute2~='1' then
            local a=p.F or p.S
            local recommend
            if a and a.falls>0 then recommend=3
            elseif a and a.skills>=3 and a.chains==0 and canChain then recommend=6
            elseif a and a.bursts>0 and P.known(d.mask,P.action('Magic Burst')) then recommend=7 end
            if recommend then
                row(1,1,'suggest','Preview '..P.styles[recommend]..' · Keep current rules until applied',function()
                    local choice=P.guide(d.mask,recommend)
                    d.style=recommend d.care=1 d.threshold=P.thresholds[recommend]
                    d.reserve=choice.reserve d.role=canChain and choice.role or 1
                    changePage(2)
                end,true)
                y=y+32
            end
            if recommend==6 then line('No chains yet. Try Chain in Guided and rehearse an opener.',Style.GOLD)
            elseif a and a.falls>0 then line('Recent falls · Try Defensive and check the healing threshold.',Style.GOLD)
            elseif a and a.bursts>0 and P.known(d.mask,P.action('Magic Burst')) then line('Your partner has landed bursts. Compare the Burst preset.',Style.GOLD)
            else line('No suggestions yet. Your strategy only changes when you choose.') end
        end
        btn('quiet',9,574,f.mute2=='1' and 'Resume tactics suggestions' or 'Pause tactics suggestions',function() send(cmd(f.mute2=='1' and 'q0' or 'q1'),0) end,not d.dirty)
        y=y+34
    end
    return y,true
end
return A
