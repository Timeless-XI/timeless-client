# Hair layer contacts

The renderer uses head-local coordinates from the rest pose. A shadow can follow a particular lock across a UV split without carrying a painted highlight to a second instance of the same texture. Red measures contact on the receiving surface. Green measures the adjacent ridge. Neither stores a hair colour. The light direction and screen footprint set the response at draw time.

The 62 mapped styles use the compressed HLC1 archive in `crates/vana-client/src/render/layers.bin`. Hume F 8 has its own analytic profiles in `hf8_fringe` and `hf8_depth`. Hume M 5 has no scalp hair and uses a chin tuft in `finish_goatee`. No changes to the retail files or the player's saved colours are required.

## Working on one style

Use a Python environment with NumPy and Pillow. Run these commands from this directory, with the location of the studio measurements substituted for `BUFFERS`.

```
python -B rebuild.py BUFFERS 42
python -B rebuild.py BUFFERS 42 --output layers-trial.bin
```

The first command verifies the archive in memory. The second writes a new file with only Elvaan F 2 rebuilt. The original file is never replaced. Verify the decoded fields when comparing results from different compression library versions. Keep the prior build and its captures until both base colours, a custom dye and a high-contrast two-tone have been reviewed. Inspect both sides, especially mirrored locks, then check the daylight, lamp and moonlight rigs. Changes to the script, guides, archive and shader should travel together.

## Guides

The tens digit selects the race and gender group. The ones digit selects the one-based style. Each semicolon-separated path starts with the view index and flags, the strength in percent and the soft radius in model units. The remaining pairs are control points in percent of the square bounding the hair in that view. The letter m mirrors the path in head space. The letter v shifts the ridge forward along the depth axis. The letter n suppresses the ridge. A comment names the intended detail.

The eight views start at the front and turn by 45 degrees. The fourth is a rear quarter, the fifth is straight back. Coordinates are measured on the unmodified reference captures. Keep those measurements when adjusting placement.

## Source measurements

The authoring captures stay in local QA storage. The client needs only the embedded compressed archive. The recording format is one directory per batch, then style number, then pass 00, 01 or 02. Each pass holds 672 by 672 PNGs named studio_002.0.png through studio_005.5.png at half-second intervals. The session used the studio portrait light, a turn of −149 degrees and a zoom of 1.05.

Pass 00 is a reference portrait. For pass 01 the measurement build writes the interpolated three-component rest coordinate on masked groom pixels. For pass 02 it writes UV and strand coverage. Both use an unorm target, output zero on other actor pixels and leave the same background in place. Exclude cutouts, body geometry, iris and untagged skin. Camera and pose must match across the passes. No measurement paths or probe switches are needed in a player build.

## File format

HLC1 is four ASCII magic bytes followed by 64 little-endian records of five unsigned 32-bit values each. The first two values are absolute start and exclusive end offsets. The remaining values hold the low byte and high byte of the quantized bounds for each coordinate. An unused analytic entry is all zero. Decompress each mapped range with zlib to exactly 80 × 80 × 80 × 2 bytes. X is contiguous after the two interleaved channels. The cache loads only requested styles, with one texture per style regardless of actor count or dye.
