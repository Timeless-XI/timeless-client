# HD status icons (Timeless View)

Owner, 2026-12-09: the status icons "sharp and complete without the pixelation", true to retail: no new shapes or
colours. The client embeds the result (`crates/vana-client/assets/timeless/status_hd/`, used by
`client/timeless/hdicon.rs` `status_hd`); icons not in it fall back to `upscale_crisp`.

How the set was made (from the owner's installed DATs, the large status icon file 87 = ROM/119/57):

1. Each icon as `dat::statusinfo::icon` decodes it (32 x 32 RGBA), dumped to `/tmp/st/<id>.raw` (u32 w, u32 h, RGBA).
2. `runall.py <model.pth> <outdir>`: Real-ESRGAN **RealESRGAN_x4plus_anime_6B** (github.com/xinntao/Real-ESRGAN,
   release v0.2.2.4) at 4x, run without torch: `esrgan.py` reads the .pth zip, builds the RRDBNet as ONNX and runs it in
   onnxruntime. The colour is run with the transparent pixels filled from the nearest covered one; the cover (alpha) is
   run on its own as grey.
3. `final.py`: `hdstatus.faithful`: back-projection of the residual's broad part (Gaussian sigma 1 at 32 x 32, 3 rounds),
   so the 128 x 128 icon averaged back to 32 x 32 gives the original's colours and tones (mean error ~0.3%) without its
   pixel steps. Writes pages and `status.tsv` (id, FNV-1a 64 of the source RGBA).
4. `pack.py`: one 128 x 128 PNG per distinct source picture (598 ids share 192 pictures) into `status_hd.bin`, indexed by
   the source's hash in `status_hd.tsv` (hex hash, offset, length).

Needs: numpy, scipy, opencv, pillow, onnx, onnxruntime.

Hand edits after the run (owner's requests):

- Paralysis (id 4, hash be228ed1de7e6375), 2026-12-09: the scattered green dots round the skull's bottom removed
  (the small separate pieces at the left, and the right ones cut at the skull's outline); the skull itself untouched.
  The edited picture is `edits/be228ed1de7e6375_paralysis.png`; `pack.py` does not apply it, so put it back when the set
  is rebuilt.
