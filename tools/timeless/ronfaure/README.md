# East and West Ronfaure HD

This optional client build targets West Ronfaure (100) and East Ronfaure (101).
It refines tree geometry, bark, terrain, grass, flowers, mushrooms, falling leaves,
insects, shorelines and cloud shadows. The renderer keeps Build 58's seamless
borders, local lights and full sunlight outside the two zones.

The HD renderer lives on `timeless-release`. The older `source/` on `main`
cannot use these changes directly. The patch contains only the ten changed
source files relative to [Build 58](https://github.com/Timeless-XI/timeless-client/commit/0da7452243513dc5d524542c384c98cb27171416).
It leaves the existing client, catalogue, mods and release version untouched.

## Build on Windows

From the repository root, with Python 3.9+, Git, Rust and the Windows client
build prerequisites installed, use a new sibling directory.

```powershell
python tools/timeless/ronfaure/prepare.py ../ronfaure-build
cd ../ronfaure-build/source
cargo build --locked --release -p vana-client
```

The script creates a detached Git worktree, applies the patch there and verifies
the staged source tree against the tested build. If the pinned commit is missing
it fetches that commit from origin. The compiled client is in
`target/release/vana-client.exe` with Cargo's default target directory.
Use a local test installation. This procedure does not publish a release.

## Verify the rendering changes

From the prepared source directory, run the tests with the local game configuration.

```powershell
cargo test --locked --release -p vana-client -- render::cover:: render::ronfaure_tree:: render::mud:: render::waterfx:: render::drift:: client::timeless::wildlife:: client::timeless::daylight:: zone_shader_is_valid
```

For visual checks, enable Ground Cover and Solid Grass. Compare nearby and distant
vegetation, cross a border and check clear-sky lighting in a neighboring zone.
