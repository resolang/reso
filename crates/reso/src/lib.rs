//! Reso: compile pixel-art images into logic circuits, and simulate them.
//!
//! The compilation pipeline is one module per stage, each building on the
//! one before it: [`resel`] → [`reselboard`] → [`regionmap`] →
//! [`incidencemap`] / [`wiregroup`] → [`resocircuit`]. [`animate`] records a
//! simulation as a GIF. See `ARCHITECTURE.md` for details.
//!
//! ```no_run
//! use reso::{ReselBoard, ResoCircuit, load_image_from_filename};
//!
//! let mut rc = ResoCircuit::from(ReselBoard::from(
//!   load_image_from_filename("reso_logo.png").unwrap()
//! ));
//! rc.iterate();
//! rc.update_pixels();
//! rc.get_image().unwrap().save("out.png").unwrap();
//! ```

pub mod resel;
pub mod reselboard;
#[allow(unused_parens)]
pub mod regionmap;
pub mod incidencemap;
pub mod wiregroup;
#[allow(unused_parens)]
pub mod resocircuit;
pub mod animate;

pub use resel::Resel;
pub use reselboard::{ReselBoard, load_image_from_filename};
pub use regionmap::RegionMap;
pub use incidencemap::IncidenceMap;
pub use wiregroup::WireGroups;
pub use resocircuit::ResoCircuit;
pub use animate::{GifOptions, GifRecorder, simulate_to_gif};
