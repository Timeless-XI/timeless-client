# HD Rare / Ex marks (Timeless View)

Owner, 2026-12-10: the item window's Rare and Ex marks as retail draws them, upscaled like the status icons.

- Source: the lobby UI's sprite library `menu    windowps`, sprites 294 (Rare) and 295 (Ex): 16 x 16 cells of the
  `menu    itemgenr` texture (293 Aug and 296 Tmp beside them), from the owner's DATs (LOBBY_US 39541 with its
  companions; ROM/119/50, 119/51, 0/14, 280/15, 324/95).
- Upscale: `../status_hd` (Real-ESRGAN RealESRGAN_x4plus_anime_6B through `hdstatus.hd`, then `hdstatus.faithful`),
  with the 16 x 16 source first doubled (nearest) and the 4x result halved by area: a 64 x 64 picture. At 16 px the
  model alone garbled the lettering; the doubled source keeps "Rare" and "Ex" readable and the pixel steps gone.
- Output: `crates/vana-client/assets/timeless/marks_hd/rare.png`, `ex.png`, drawn by `client/modern/items.rs`.
