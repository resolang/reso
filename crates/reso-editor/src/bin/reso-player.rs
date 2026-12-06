//! reso-player: a simulator-only view of one Reso circuit, for embedding.
//!
//! Web:    `trunk serve --release player.html` (in crates/reso-editor), then
//!         `player.html?src=<png URL>&autoplay=1&speed=8&controls=1`
//! Native: `cargo run -p reso-editor --release --bin reso-player -- <png path or URL>`

use reso_editor::player::{Player, PlayerOptions};

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
  let opts = PlayerOptions::from_args(std::env::args().skip(1));
  reso_editor::run_native("Reso player", [640.0, 480.0], Box::new(move |cc| Ok(Box::new(Player::new(cc, opts)))))
}

#[cfg(target_arch = "wasm32")]
fn main() {
  let opts = PlayerOptions::from_query();
  reso_editor::start_web(Box::new(move |cc| Ok(Box::new(Player::new(cc, opts)))));
}
