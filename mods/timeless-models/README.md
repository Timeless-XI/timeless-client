# Timeless Models

The files of Timeless XI's own monsters, delivered like any required mod so players get them (and their updates)
without a client release. The client (build 55+) looks for a custom model's files beside the exe, beside the
config, in its data folder, then here (`mods/timeless-models/custom_models`).

| File | What |
|---|---|
| `custom_models/barkback_boar.glb` | The Barkback Boar (model 0xF001, 61441): mesh, skin, texture, motions |
| `custom_models/sounds/barkback/*.wav` | His sounds: steps, rustles, creaks, grunts, the threat, attacks, hurt, death, his moves and their readying |

To update: replace the files, raise `version` in mod.toml, rebuild the catalogue (`tools/make_catalogue.py source`).
