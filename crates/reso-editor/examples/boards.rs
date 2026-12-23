//! Writes the website's example boards (`reso_editor::boards`), and each built-in
//! component (in `parts/`), as PNGs, by
//! default to `examples/components/` at the repository's root.
//! `cargo run -p reso-editor --example boards [folder]`

fn main() {
  let dir = std::env::args().nth(1).unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/components").into());
  std::fs::create_dir_all(&dir).expect("make the folder");
  for (name, draw) in reso_editor::boards::all() {
    let Ok(img) = std::panic::catch_unwind(draw) else { continue };
    img.save(format!("{dir}/{name}.png")).expect("save a board");
    println!("{name}: {}x{}", img.width(), img.height());
  }
  // The components themselves
  std::fs::create_dir_all(format!("{dir}/parts")).expect("make the folder");
  for c in reso_editor::components::builtins() {
    c.img.save(format!("{dir}/parts/{}.png", c.name.trim_start_matches("comp-"))).expect("save a component");
  }
}
