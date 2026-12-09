# The Vanity Mirror and shared custom looks

Owner, 2026-12-09:

> I definitely want to be sure everyone on the server sees everyone's customization.
> Mirror in Mog House ... ornate and fun to look at ... give a prompt confirming they want to change looks or cancel.
> Reopen the character creator but remove the ability to change race.

## What it does

- **Vanity Mirror** (item 78). It is a wall furnishing, drawn from `assets/timeless/mirror/mirror.bin`:
  - an oval of silvered glass (its reflection is baked: the warm room, a window's glow, a soft sheen);
  - a gilt frame with a pearl bead, carved acanthus leaves and a starry night-blue enamel band;
  - a sunburst crest with the logo hourglass and a spinning star crystal;
  - C-scrolls and rosettes, a scallop apron with a star crystal;
  - two sconces with flickering candle flames.
- **Getting it.** Every character gets one the first time they enter their own Mog House (timeless-server `modules/timeless_mirror`). The client then hangs it on a free wall slot, using the game's own Mog Safe move and layout packets. After that, where it hangs is the player's choice, through Layout.
- **Change Look.** Talking to the mirror asks "Change your look?". **Change Look** opens Create Character's Style step (style 1–8, size) and Customize step on the player's own character. The camera stands at the mirror and the race stays as it is. **Save Look** closes the window at once (camera back, the mirror untargeted) and sends the look to the server; its answer comes in the chat:
  - a new style or size goes to `char_look` and the room reloads;
  - colours only are told to the zone at once.
- **Everyone's looks.** Each character's look is a short code (`lookcode.rs`). The server keeps it in char vars. Every client asks for the looks of the players in view and draws each on its model (`ActorLook`, two made at a time, the nearest 32). A look made at Create Character on a PC goes up once, when the server has none for that character.
- **`/look` is a developer tool only.** It works only with a `timeless-dev.txt` next to the client's config.json.

## Files

| Path | What it is |
|---|---|
| `source/.../client/timeless/mirror.rs` | The bundle, the client's NPC at the glass, hanging the mirror, the prompt and Change Look's state, the `-lk` protocol, other characters' looks |
| `source/.../client/timeless/lookcode.rs` | A look as base64url letters (version 1) |
| `source/.../client/modern/tlmirror.rs` | The prompt and the Change Look window (Create Character's widgets) |
| `tools/timeless/mirror/apply_mirror.py` | The hooks in `mod.rs`, `event.rs`, `target.rs`, `furniture.rs`, `dat/items.rs`, `dat/furniture.rs`, `tlcreate.rs` (widgets made `pub(super)`), `looks.rs`, `textcmd.rs`. String anchors, safe to run twice: `python3 apply_mirror.py <source/crates/vana-client/src>` |
| `mirror_art.py` | The model and materials (the aquarium's `r3d`). `python3 mirror_art.py <out dir>` renders the previews in `art/` |
| `export_mirror.py` | Builds `mirror.bin` (the aquarium's TLAQ v3 bundle: groups `frame`, `crystal`/`crystalb` spin, `flames`/`flamesb` flicker, `icon32`). The piece is also mirrored through the wall plane, so it faces the room whichever way its slot turns it |

The code here was written against the release tree on the owner's PC (`C:\FFXILocal\TimelessClient-Release`: build 20, the friends list and the retail-face option). That tree is ahead of this branch's `timeless-release`, so the hooks are applied there, not on this branch.

## Protocol

The server side is timeless-server `modules/timeless_mirror/lua/timeless_mirror.lua`.

- **Client to server:** the companions packet (0x0B5 `\x7FCM|-lk ...`):
  - `part <k> <letters>`
  - `set <face> <size> <n>` (own Mog House only)
  - `init <n>`
  - `me`
  - `get <id> ...`
- **Server to client:** SYSTEM_3 lines:
  - `LK1|L|<id>|<version>|<code or ->`
  - `LK1|M|saved|reload|notmog|bad|busy`

## The live reflection (`render/mirror.rs`)

- Each frame the glass is in view (within 30), the room and the actors are drawn again from the camera reflected through the glass's plane, at the scene's own size. The frame's commands so far are submitted first (the actors' bones are made by its compute passes), then this is a submission of its own before the frame's, so the zone's uniforms don't collide.
- The reflected camera's projection is made oblique (Lengyel), so its near plane is the glass: the wall behind the glass never shows.
- The glass is then an oval over the scene, depth-tested. Each pixel takes the reflection at its own screen place, flipped left to right, a little silvered and darker toward the frame.
- The effects (the lamps' and the hearth's flames, sparkles, glows) are drawn into the reflection too, after the frame's effects update and before its effects draw (again a submission of its own). The effects' update pass places the elements in view space, so it runs again with time stopped (`EffectsGpu::reproject`) for the reflected camera, its occlusion test (op 0x53: a flame behind a grate hides, its glow stays) reading the reflection's own depth,, then once more for the frame's camera. The glass goes on after that, before the frame's effects.
- `ZoneRenderer::vp_override` carries the oblique matrix into `render`.
- `TIMELESS_MIRROR_REFLECT=0` turns it off. The baked reflection in the model stays underneath.

## Not yet

- **Website portraits.** The server-drawn portraits on the website don't apply custom looks yet (`tools/timeless/portraits`).
