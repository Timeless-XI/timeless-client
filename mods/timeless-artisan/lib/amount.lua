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
function P.submit(text)
  local L = C.L
  if not P.id then return false end
  local n = L.parse_amount(text, stored())
  if not n then return false end
  local id = P.id
  P.id, P.typed = nil, nil
  C.withdraw(id, n)
  ui.close(P.WIN)
  return true
end

function P.setup()
  ui.window(P.WIN, {
    title = "Withdraw",
    popup = true,
    width = 300,
    elements = {
      { type = "input", id = "n", label = "", text = "", max = 5, tip = "Type a number, then Enter or Withdraw." },
      { type = "buttons", id = "go", items = { "Withdraw", "All", "Cancel" } },
    },
  })
  ui.on(P.WIN, function(win, e)
    if e.kind == "close" then return end
    -- Typing ends with "change" both on Enter and when a button is clicked (the click ends the typing first), so
    -- the amount is held for a moment: a button pressed right after takes over (Withdraw once, All, or Cancel with
    -- nothing taken); Enter alone withdraws it (Zylynor 2026-12-13: 1 typed + Withdraw took 2).
    if e.id == "n" and e.kind == "change" then
      P.typed = e.text
      local id = P.id
      timer.after(0.2, function()
        if P.typed and P.id == id then P.submit(P.typed) end
      end)
    elseif e.id == "go" and e.kind == "press" then
      local typed = P.typed
      P.typed = nil
      if e.index == 1 then
        local ok, v = pcall(ui.get, P.WIN, "n")
        P.submit(typed or (ok and v and v.text) or "")
      elseif e.index == 2 then
        P.submit(tostring(stored()))
      else
        P.id = nil
        ui.close(P.WIN)
      end
    end
  end)
end

function P.open(id)
  P.id, P.typed = id, nil
  pcall(ui.update, P.WIN, "n", { label = P.label(), text = "" })
  ui.open(P.WIN)
end

return P
