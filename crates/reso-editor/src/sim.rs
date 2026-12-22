//! sim.rs: Compiling and running the document with the Reso engine.
//!
//! The document image stays the source of truth. After each step, wire state
//! is written back into the image's wire pixels (`write_state`), so editing,
//! saving, and recompiling all see the current state. Pixels whose class no
//! longer matches the compiled circuit (edited while live-compile is off) are
//! left alone.

/// Run speed, steps per second: the slider's range, and the wider range a
/// typed value (or a saved setting, or the player's `speed` parameter) may take.
pub const SPEED_SLIDER: std::ops::RangeInclusive<f32> = 0.5..=240.0;
pub const SPEED_TYPED: std::ops::RangeInclusive<f32> = 0.01..=1200.0;

/// Steps per second, unless set
pub const SPEED_DEFAULT: f32 = 8.0;

/// A speed brought into the typed range (the default, if it is not a number).
pub fn clamp_speed(v: f32) -> f32 {
  if v.is_nan() {
    return SPEED_DEFAULT;
  }
  v.clamp(*SPEED_TYPED.start(), *SPEED_TYPED.end())
}

/// The longest a frame of a run spends on steps. Steps due that don't fit are
/// dropped: a big board runs slower than its set speed, but the app keeps
/// drawing and answering.
pub const FRAME_BUDGET: std::time::Duration = std::time::Duration::from_millis(10);

/// Step up to `n` times: until `stop` says so after a step, or, with a
/// `limit`, until that much time has passed (but always one step). Returns
/// the number of steps taken.
pub fn iterate(rc: &mut ResoCircuit, n: u64, limit: Option<std::time::Duration>, mut stop: impl FnMut(&ResoCircuit) -> bool) -> u64 {
  let start = web_time::Instant::now();
  for done in 1..=n {
    rc.iterate();
    if stop(rc) || limit.is_some_and(|l| start.elapsed() >= l) {
      return done;
    }
  }
  n
}

use image::{DynamicImage, RgbaImage};
use reso::{Resel, ReselBoard, ResoCircuit};

use crate::doc::{self, WireColor};
use crate::i18n::tr;
use crate::tr;

/// Compile an image into a circuit. The circuit doesn't keep its own image copy.
pub fn compile(img: &RgbaImage) -> ResoCircuit {
  let mut rc = ResoCircuit::from(ReselBoard::from(DynamicImage::ImageRgba8(img.clone())));
  rc.rb.dump_image_to_save_memory();
  rc
}

/// Write each wire region's state into its pixels, where the pixel is still a
/// wire of the region's color. Returns whether any pixel changed.
pub fn write_state(rc: &ResoCircuit, img: &mut RgbaImage) -> bool {
  let (w, h) = (img.width() as usize, img.height() as usize);
  let mut changed = false;
  for (wi, ri) in rc.rm.wire_regions.iter().enumerate() {
    let Some(color) = WireColor::of(rc.rm.region_to_resel[*ri]) else { continue };
    let px = doc::px_of(color.resel(rc.wire_state[wi]));
    for &(x, y) in &rc.rm.region_to_xys[*ri] {
      if x >= w || y >= h {
        continue;
      }
      let cur = img.get_pixel_mut(x as u32, y as u32);
      if WireColor::of(doc::resel_of(*cur)) == Some(color) && *cur != px {
        *cur = px;
        changed = true;
      }
    }
  }
  changed
}

/// Summary of a compiled circuit, for the status bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
  pub wires: usize,
  pub groups: usize,
  pub inputs: usize,
  pub logic: usize,
  pub outputs: usize,
  pub wires_on: usize,
}

pub fn stats(rc: &ResoCircuit) -> Stats {
  Stats {
    wires: rc.rm.wire_regions.len(),
    groups: rc.wg.group_to_wires.len(),
    inputs: rc.rm.input_regions.len(),
    logic: rc.rm.logic_regions.len(),
    outputs: rc.rm.output_regions.len(),
    wires_on: rc.wire_state.iter().filter(|s| **s).count(),
  }
}

/// A selected region, or (for wires) a whole wire group.
#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
  /// The class of the clicked region
  pub resel: Resel,
  /// Region index of the clicked region
  pub region: usize,
  /// For wires: (group index, number of wire regions in the group)
  pub group: Option<(usize, usize)>,
  /// For wires: whether the group is on
  pub on: Option<bool>,
  /// Every pixel in the selection (the whole group, for wires)
  pub xys: Vec<(usize, usize)>,
  /// Number of regions adjacent to the clicked region
  pub adjacent: usize,
  /// For inputs: true if this input is a wire crossing (touches no logic or output)
  pub crossing: bool,
}

impl Selection {
  pub fn describe(&self) -> String {
    let class = match self.resel {
      Resel::AND => tr("sel-and"),
      Resel::XOR => tr("sel-xor"),
      Resel::Input if self.crossing => tr("sel-crossing"),
      Resel::Input => tr("sel-input"),
      Resel::Output => tr("sel-output"),
      r => tr!("sel-wire", color = WireColor::of(r).map(|c| c.name()).unwrap_or_else(|| "?".into())),
    };
    let (region, pixels) = (self.region, self.xys.len());
    match (self.group, self.on) {
      (Some((group, regions)), Some(on)) => {
        let on = if on { "on" } else { "off" };
        tr!("sel-wire-region", class = class, region = region, pixels = pixels, group = group, regions = regions, on = on)
      }
      _ => tr!("sel-region", class = class, region = region, pixels = pixels),
    }
  }
}

/// What a click selects: (true, group) for a wire group, (false, region) for any other region
pub type SelId = (bool, usize);

/// What a click at (x, y) would select, cheaply (to outline it under the
/// pointer). None for Empty (and decoration).
pub fn selectable_id(rc: &ResoCircuit, x: usize, y: usize) -> Option<SelId> {
  if x >= rc.rm.width || y >= rc.rm.height {
    return None;
  }
  let region = rc.rm.xy_to_region[x][y];
  let resel = rc.rm.region_to_resel[region];
  if region == 0 || resel == Resel::Empty {
    None
  } else if resel.is_wire() {
    Some((true, rc.wg.wire_to_group[rc.rm.reverse_dense[region]]))
  } else {
    Some((false, region))
  }
}

/// The region at (x, y) as the simulation sees it (wires 8-connected, on and
/// off of one color together; nodes 4-connected; wrapping). None for Empty
/// and decoration pixels, which form no region.
pub fn region_at(rc: &ResoCircuit, x: usize, y: usize) -> Option<usize> {
  if x >= rc.rm.width || y >= rc.rm.height {
    return None;
  }
  let region = rc.rm.xy_to_region[x][y];
  (region != 0 && rc.rm.region_to_resel[region] != Resel::Empty).then_some(region)
}

/// The pixels of a wire group or region, by `selectable_id`
pub fn selectable_xys(rc: &ResoCircuit, (group, i): SelId) -> Vec<(usize, usize)> {
  if group {
    rc.wg.group_to_wires[i].iter().flat_map(|w| rc.rm.region_to_xys[rc.rm.wire_regions[*w]].iter().copied()).collect()
  } else {
    rc.rm.region_to_xys[i].clone()
  }
}

/// Select the region at (x, y), or the whole wire group if it's a wire.
/// Returns None for Empty (and decoration) pixels.
pub fn select_at(rc: &ResoCircuit, x: usize, y: usize) -> Option<Selection> {
  if x >= rc.rm.width || y >= rc.rm.height {
    return None;
  }
  let region = rc.rm.xy_to_region[x][y];
  let resel = rc.rm.region_to_resel[region];
  if region == 0 || resel == Resel::Empty {
    return None;
  }
  let adjacent = rc.rm.get_adjacent_regions(region).into_iter().filter(|r| *r != 0).count();
  if resel.is_wire() {
    let wi = rc.rm.reverse_dense[region];
    let g = rc.wg.wire_to_group[wi];
    let wires = &rc.wg.group_to_wires[g];
    let xys = wires.iter().flat_map(|w| rc.rm.region_to_xys[rc.rm.wire_regions[*w]].iter().copied()).collect();
    Some(Selection {
      resel,
      region,
      group: Some((g, wires.len())),
      on: Some(rc.wire_state[wi]),
      xys,
      adjacent,
      crossing: false,
    })
  } else {
    let crossing = resel == Resel::Input
      && reso::wiregroup::crossing_inputs(&rc.rm)[rc.rm.reverse_dense[region]];
    Some(Selection {
      resel,
      region,
      group: None,
      on: None,
      xys: rc.rm.region_to_xys[region].clone(),
      adjacent,
      crossing,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn img(rows: &[&str]) -> RgbaImage {
    let mut img = doc::blank(rows[0].len() as u32, rows.len() as u32);
    for (y, row) in rows.iter().enumerate() {
      for (x, c) in row.chars().enumerate() {
        img.put_pixel(x as u32, y as u32, doc::px_of(Resel::from(c.to_string().as_str())));
      }
    }
    img
  }

  #[test]
  fn selectable_ids_and_pixels() {
    // Two orange wires joined through a crossing are one group
    let rc = compile(&img(&[".......", ".O+O=..", "......."]));
    let id = selectable_id(&rc, 1, 1).unwrap();
    assert!(id.0);
    assert_eq!(selectable_id(&rc, 3, 1), Some(id));
    assert_eq!(selectable_xys(&rc, id).len(), 2);
    let out = selectable_id(&rc, 4, 1).unwrap();
    assert_eq!((out.0, selectable_xys(&rc, out)), (false, vec![(4, 1)]));
    assert_eq!(selectable_id(&rc, 0, 0), None);
  }

  #[test]
  fn step_and_write_state_keeps_decoration() {
    // Wire -> input -> output -> wire, on a padded board
    let mut im = img(&[".......", ".O+=o..", "......."]);
    let deco = image::Rgba([9, 9, 9, 255]);
    im.put_pixel(6, 2, deco);
    let mut rc = compile(&im);
    rc.iterate();
    assert!(write_state(&rc, &mut im));
    // The driven wire turned on; the undriven one turned off
    assert_eq!(doc::resel_of(*im.get_pixel(4, 1)), Resel::WireOrangeOn);
    assert_eq!(doc::resel_of(*im.get_pixel(1, 1)), Resel::WireOrangeOff);
    assert_eq!(*im.get_pixel(6, 2), deco);
  }

  #[test]
  fn write_state_skips_pixels_edited_since_compile() {
    let mut im = img(&["......", ".O+=o.", "......"]);
    let mut rc = compile(&im);
    rc.iterate();
    // Edit: the driven wire becomes an XOR before the state is written
    im.put_pixel(4, 1, doc::px_of(Resel::XOR));
    write_state(&rc, &mut im);
    assert_eq!(doc::resel_of(*im.get_pixel(4, 1)), Resel::XOR);
  }

  #[test]
  fn write_state_survives_a_smaller_image() {
    let im = img(&["......", ".O+=o.", "......"]);
    let rc = compile(&im);
    let mut small = doc::blank(2, 2);
    write_state(&rc, &mut small);
  }

  #[test]
  fn select_wire_group_spans_crossing() {
    let im = img(&[
      ".......",
      "...O...",
      "...+...",
      ".S+++O.",
      "...+...",
      "...O...",
      ".......",
    ]);
    let rc = compile(&im);
    let sel = select_at(&rc, 1, 3).unwrap();
    assert!(sel.resel.is_wire());
    assert_eq!(sel.group.unwrap().1, 2);
    let mut xys = sel.xys.clone();
    xys.sort();
    assert_eq!(xys, vec![(1, 3), (5, 3)]);

    let cross = select_at(&rc, 3, 3).unwrap();
    assert_eq!(cross.resel, Resel::Input);
    assert!(cross.crossing);
    assert_eq!(cross.xys.len(), 5);
    assert!(cross.describe().contains("crossing"));

    assert!(select_at(&rc, 0, 0).is_none());
    assert!(select_at(&rc, 99, 0).is_none());
  }

  #[test]
  fn steps_stop_at_the_limit() {
    let mut rc = compile(&img(&["......", ".O+=o.", "......"]));
    let zero = Some(std::time::Duration::ZERO);
    assert_eq!(iterate(&mut rc, 50, zero, |_| false), 1, "always one, however slow");
    assert_eq!(iterate(&mut rc, 0, zero, |_| false), 0);
    assert_eq!(iterate(&mut rc, 50, None, |_| false), 50);
    assert_eq!(iterate(&mut rc, 50, Some(std::time::Duration::from_secs(60)), |_| false), 50);
    let mut left = 3;
    assert_eq!(iterate(&mut rc, 50, None, |_| { left -= 1; left == 0 }), 3);
  }

  #[test]
  fn stats_counts_classes() {
    let rc = compile(&img(&["......", ".O+=o.", ".&^...", "......"]));
    let s = stats(&rc);
    assert_eq!((s.wires, s.inputs, s.outputs, s.logic), (2, 1, 1, 2));
  }
}
