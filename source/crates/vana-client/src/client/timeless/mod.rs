//! Timeless XI: the Timeless interface's own features (Config > Settings > Client > Interface = Timeless), kept in
//! their own files so upstream merges stay small.

pub mod angler;
pub mod aquarium;
pub mod book;
pub mod daylight;
pub mod bark;
pub mod leaves;
pub mod mud;
pub mod overgrowth;
pub mod rooting;
pub mod charge;
pub mod ready;
pub mod smoulder;
pub mod wildlife;
pub mod director;
pub mod fishing;
pub mod friends;
pub mod hdicon;
pub mod hdlab;
pub mod seamstudio;
pub mod seamexport;
pub mod hdname;
pub mod hotbar;
pub mod mguide;
pub mod welcome;
pub mod padx;
pub mod icons;
pub mod manifest;
pub mod ring;
pub mod setup;
pub mod studio;
pub mod title;
// TimelessXI: the standalone build's server side (Timeless DAT patches, the allowed game version, the required
// mods at first start), reached as client::timeless::<fn> as before it moved in here.
mod server;
pub use server::*;
pub mod look_files;
pub mod looks;
pub mod livemods;
pub mod lookcode;
pub mod mirror;
pub mod npclook;
pub mod roemarks;
pub mod artisanfeed;
pub mod beast_sounds;
