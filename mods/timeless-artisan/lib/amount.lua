-- Withdraw: a small pop-up asking how many, "[x] / N" where N is how many are stored. Enter or Withdraw takes them out.

local C = require("lib.core")

local P = {}

P.WIN = "artisan_amount"
P.id = nil

local function stored() return P.id and C.stored(P.id) or 0 end

function P.label()
  return ("%s: how many?  (of %s stored)"):format(C.name(P.id), C.commas(stored()))
end

-- Takes the typed number out (clamped to what's stored); returns whether it asked the server. Once per opening:
-- the item is forgotten as soon as it is asked for, so nothing can withdraw it twice.
local function finish()
  P.id, P.typed = nil, nil
  ui.close(P.WIN)
  if ui.is_open("artisan") then ui.open("artisan") end
end

-- Show the effect of the selection without initiating a transfer.
local function preview(text)
  if P.stock ~= stored() then
    ui.update(P.WIN, "preview", { text = "Stock changed. Reopen Withdraw to check the new amount." })
    return
  end
  local n = C.L.parse_amount(text == "" and "1" or text, P.stock)
  local label = "Enter a whole number greater than zero."
  if n then
    label = ("If successful: %s in inventory, %s stored."):format(
      C.commas(C.have(P.id) + n), C.commas(stored() - n))
  end
  ui.update(P.WIN, "preview", { text = label })
  ui.update(P.WIN, "go", { items = { n and "Withdraw " .. n or "Withdraw", "Cancel" } })
end

function P.submit(text)
  local L = C.L
  if not P.id then return false end
  if C.ST.queue.run or stored() <= 0 or P.stock ~= stored() then
    P.typed = nil
    ui.update(P.WIN, "preview", { text = C.ST.queue.run and "Wait for synthesis to finish."
      or "Stock changed. Reopen Withdraw to check the new amount." })
    return false
  end
  local n = L.parse_amount(text, stored())
  if not n then preview(text) return false end
  local id = P.id
  finish()
  C.withdraw(id, n)
  return true
end

function P.setup()
  ui.window(P.WIN, {
    title = "Withdraw",
    modal = true,
    width = 520,
    help = "Choose an amount, then Withdraw. Back cancels.",
    elements = {
      { type = "input", id = "n", label = "", text = "", max = 5, tip = "Blank takes one. Down to adjust, or select to type a number." },
      { type = "buttons", id = "adjust", items = { "+1", "+10", "-1", "-10", "Stack", "Max" },
        tip = "Stack selects up to one stack. Max selects everything stored for this item." },
      { type = "text", id = "preview", text = "" },
      { type = "buttons", id = "go", items = { "Withdraw", "Cancel" } },
    },
  })
  ui.on(P.WIN, function(win, e)
    if not P.id then return end
    P.revision = (P.revision or 0) + 1
    if e.kind == "close" then finish() return end
    -- Typing ends with "change" both on Enter and when a button is clicked (the click ends the typing first), so
    -- the amount is held for a moment: a button pressed right after takes over (Withdraw once, adjust, or Cancel with
    -- nothing taken); Enter alone withdraws it (Zylynor 2026-12-13: 1 typed + Withdraw took 2).
    if e.id == "n" and e.kind == "edit" then
      P.typed = nil
      preview(e.text or "")
    elseif e.id == "n" and e.kind == "change" then
      P.typed = e.text
      local id, opening, revision = P.id, P.opening, P.revision
      timer.after(0.2, function()
        if P.typed and P.id == id and P.opening == opening and P.revision == revision then P.submit(P.typed) end
      end)
    elseif e.id == "adjust" and e.kind == "press" and P.id then
      local v = ui.get(P.WIN, "n")
      local n = C.L.parse_amount(P.typed or v.text, stored()) or 1
      P.typed = nil
      local step = ({ 1, 10, -1, -10 })[e.index]
      local requested = e.index == 6 and stored() or e.index == 5 and C.stack(P.id) or n + step
      local amount = math.max(1, math.min(stored(), requested))
      ui.update(P.WIN, "n", { text = tostring(amount) })
      preview(tostring(amount))
    elseif e.id == "go" and e.kind == "press" then
      local typed = P.typed
      P.typed = nil
      if e.index == 1 then
        local ok, v = pcall(ui.get, P.WIN, "n")
        local text = typed or (ok and v and v.text) or ""
        P.submit(text == "" and "1" or text)
      else
        finish()
      end
    end
  end)
end

function P.open(id, preset)
  P.opening = (P.opening or 0) + 1
  P.id, P.typed = id, nil
  P.stock = stored()
  local amount = preset and math.max(1, math.min(stored(), preset))
  pcall(ui.update, P.WIN, "n", { label = P.label(), text = amount and tostring(amount) or "" })
  -- Reset the cursor on each opening so a previous All is never preselected.
  ui.update(P.WIN, "go", { hidden = true })
  ui.update(P.WIN, "adjust", { hidden = true })
  local stack = math.min(stored(), C.stack(id))
  ui.update(P.WIN, "adjust", { hidden = false, items = { "+1", "+10", "-1", "-10", "Stack (" .. stack .. ")", "Max" } })
  ui.update(P.WIN, "go", { hidden = false, items = { "Withdraw " .. (amount or 1), "Cancel" } })
  preview(tostring(amount or 1))
  ui.open(P.WIN)
end

return P
