//! resocircuit.rs: Executable Reso circuits.
//! 
//! Example:
//! ```no_run
//! # use reso::*;
//! let mut rc = ResoCircuit::from(
//!   ReselBoard::from(
//!     load_image_from_filename(
//!       "./src/testing/test_half_adder_01.png"
//!     ).unwrap()
//!   )
//! );
//! rc.iterate();
//! rc.update_pixels();
//! 
//! // do something with rc.get_image().unwrap()
//! ```

use image::{DynamicImage, Rgba, GenericImage};

use crate::resel::{Resel};
use crate::reselboard::ReselBoard;
use crate::regionmap::{RegionMap};
use crate::incidencemap::{IncidenceMap};
use crate::wiregroup::{WireGroups};

#[derive(Debug, Clone)]
pub struct ResoCircuit {
  pub rb: ReselBoard,
  pub rm: RegionMap,
  pub im: IncidenceMap,
  pub wg: WireGroups,

  /// State of each wire, by dense wire index.
  /// All wires in the same wire group always share the same state.
  pub wire_state:   Vec<bool>,

  // Internal state used during .iterate()
  // (pre-allocated!)
  input_state:  Vec<Vec<bool>>,
  logic_state:  Vec<bool>,
  output_state: Vec<bool>,
}

impl From<ReselBoard> for ResoCircuit {
  fn from (rb: ReselBoard) -> ResoCircuit {
    let rm = RegionMap::from(&rb);
    let im = IncidenceMap::from(&rm);
    let wg = WireGroups::from(&rm);

    // Initial state of each wire region: a region with any "on" pixel
    // is on (the region map classes it as on)
    let mut wire_state: Vec<bool> = rm.wire_regions.iter().map(
      |region| {
        rm.region_to_resel[*region]
        .wire_state().unwrap() // should always be bool
      }
    ).collect();

    // Wires linked by crossings share state: if any is on, all are on
    unify_wire_groups(&wg, &mut wire_state);

    /* prepare to allocate state for all the inputs
    input_state = Vec<Vec<bool>> of false
      in same shape as im.input_inc_wires
    
    input_state = [[False for _ in inc_wires]
      for inc_wires in im.input_inc_wires]
    */
    let input_state: Vec<Vec<bool>> = im.input_inc_wires
      .iter().map(
        |inc_wires| { vec![false; inc_wires.len()] }
      ).collect();
    
    let logic_state  = vec![false; rm.logic_regions.len()];
    let output_state = vec![false; rm.output_regions.len()];

    ResoCircuit{
      rb,
      rm,
      im,
      wg,

      wire_state,
      input_state,
      logic_state,
      output_state,
    }
  }
}

/// Set every wire in a group to the OR of the group's wire states
fn unify_wire_groups(wg: &WireGroups, wire_state: &mut [bool]) {
  for wires in &wg.group_to_wires {
    if wires.len() > 1 {
      let state = wires.iter().any(|wi| wire_state[*wi]);
      for wi in wires { wire_state[*wi] = state }
    }
  }
}

impl ResoCircuit{

  /// Convenience function: Reset input_state, logic_state, output_state between iterations
  fn reset_intermediate_state(&mut self) {
    for ii in 0..self.input_state.len() {
      for wi in 0..self.input_state[ii].len() {
        self.input_state[ii][wi] = false
      }
    }
    for li in 0..self.logic_state.len() {
      self.logic_state[li] = false
    }

    for oi in 0..self.output_state.len() {
      self.output_state[oi] = false
    }
  }

  /// Simulate one iteration of the circuit, updating state
  /// Does not update ResoCircuit.rb.image
  pub fn iterate(&mut self) {

    // Collect input state vector from incident wires
    for (ii, inc_wires) in self.im.input_inc_wires.iter().enumerate() {
      // ii = input_index, inc_wires = list of wire_index
      for (inc_wi, wi) in inc_wires.iter().enumerate() {
        self.input_state[ii][inc_wi] = self.wire_state[*wi]
      }
    }

    // Collect logic state from incident inputs
    for (li, inc_inputs) in self.im.logic_inc_inputs.iter().enumerate() {
      // li = logic_index, inc_inputs = list of input_index
      let lri = self.rm.logic_regions[li];

      // For each incident input,
      for ii in inc_inputs.iter() {
        // ii = input_index
        
        if self.rm.region_to_resel[lri] == Resel::AND {
          // AND over the input's incident wires
          self.logic_state[li] = self.logic_state[li] || self.input_state[*ii].iter().all(|&x| x);
        } else if self.rm.region_to_resel[lri] == Resel::XOR {
          // XOR over the input's incident wires
          self.logic_state[li] = self.logic_state[li] || self.input_state[*ii].iter().fold(false, |acc, &x| acc ^ x);
        } else {
          panic!(
            "rc.rm.region_to_resel[lri={}]={:?} is not logic?!?",
            lri, self.rm.region_to_resel[lri]
          );
        }
      }
    }


    // Collect output state from incident inputs
    for (oi, inc_inputs) in self.im.output_inc_inputs.iter().enumerate() {
      for ii in inc_inputs.iter() {
        // OR over the input's incident wires
        self.output_state[oi] = self.output_state[oi] || self.input_state[*ii].iter().any(|&x| x)
      }
    }

    // Collect output state (continued) from incident logics
    for (oi, inc_logics) in self.im.output_inc_logics.iter().enumerate() {
      for li in inc_logics.iter() {
        self.output_state[oi] = self.output_state[oi] || self.logic_state[*li]
      }
    }

    // Collect wire state from incident outputs
    for (wi, inc_outputs) in self.im.wire_inc_outputs.iter().enumerate() {
      self.wire_state[wi] = false;
      for oi in inc_outputs.iter() {
        self.wire_state[wi] = self.wire_state[wi] || self.output_state[*oi]
      }
    }

    // Wires linked by crossings take the OR of their whole wire group
    unify_wire_groups(&self.wg, &mut self.wire_state);

    // Cleanup
    self.reset_intermediate_state()
  }


  // fn to get image
  pub fn get_image(&self) -> Option<&DynamicImage> {
    self.rb.image.as_ref()
  }

  /// Update the pixels stored in the image, if it exists
  pub fn update_pixels(&mut self) {
    if self.rb.image.is_none() {
      // Return early if no image
      return
    }

    // Let's iterate over every wire region and update its pixels
    for (wi, ri) in self.rm.wire_regions.iter().enumerate() {
      // First, get the Resel class we want to update to.
      let update_to_resel = match self.rm.region_to_resel[*ri] {
        Resel::WireOrangeOn | Resel::WireOrangeOff => {
          if self.wire_state[wi] {Resel::WireOrangeOn} else {Resel::WireOrangeOff}
        },
        Resel::WireSapphireOn | Resel::WireSapphireOff => {
          if self.wire_state[wi] {Resel::WireSapphireOn} else {Resel::WireSapphireOff}
        },
        Resel::WireLimeOn | Resel::WireLimeOff => {
          if self.wire_state[wi] {Resel::WireLimeOn} else {Resel::WireLimeOff}
        },
        _ => {
          panic!("Oh no, ResoCircuit.update_pixels() found a wire_region pointing to something not a wire. This shouldn't be possible.");
        }
      };
      let update_to_pixel = <Rgba<u8>>::from(update_to_resel);

      // Now, let's update all the pixels in the region
      for (x,y) in &self.rm.region_to_xys[*ri] {
        self.rb.image.as_mut().unwrap().put_pixel(*x as u32, *y as u32, update_to_pixel);
      }
    }
  }
}

#[cfg(test)]
mod crossing_count_tests {
  use super::*;
  use crate::reselboard::ascii_to_reselboard;

  /// An input counts each wire region touching it, even if a crossing links
  /// them. One region touching it twice counts once.
  #[test]
  fn test_xor_counts_linked_wires_separately() {
    for (top, expected) in [(".OOO.", true), (".O+O.", false)] {
      let mut rc = ResoCircuit::from(ascii_to_reselboard(&[
        ".....",
        top,
        ".O.O.",
        ".O+O.",
        "..^..",
        "..=..",
        "..s..",
        ".....",
      ]));
      let wi = rc.rm.reverse_dense[rc.rm.xy_to_region[2][6]];
      rc.iterate();
      assert_eq!(rc.wire_state[wi], expected, "{top}");
    }
  }
}

#[cfg(test)]
mod resocircuit_tests {
  use crate::reselboard::{load_image_from_filename, load_image_from_filename_string};

use super::*;

  #[test]
  fn test_iterate_halfadder() {
    let mut rc = ResoCircuit::from(
      ReselBoard::from(
        load_image_from_filename(
          "./src/testing/test_half_adder_01.png"
        ).unwrap()
      )
    );

    // Check wire state
    for (ri, state) in [
      (0, true), (1, true), (2, true), (3, true)
    ] {
      assert_eq!(rc.wire_state[ri], state)
    }

    rc.iterate();
    rc.update_pixels();
    // Check wire state
    for (ri, state) in [
      (0, true), (1, false), (2, false), (3, true)
    ] {
      assert_eq!(rc.wire_state[ri], state)
    }
    // Check image
    assert_eq!(
      rc.get_image().unwrap().clone(),
      load_image_from_filename(
        "./src/testing/test_half_adder_02.png"
      ).unwrap()
    );

    rc.iterate();
    rc.update_pixels();
    for (ri, state) in [
      (0, true), (1, false), (2, true), (3, false)
    ] {
      assert_eq!(rc.wire_state[ri], state)
    }
    // Check image
    
    assert_eq!(
      rc.get_image().unwrap().clone(),
      load_image_from_filename(
        "./src/testing/test_half_adder_03.png"
      ).unwrap()
    ); 
  }

  #[test]
  fn test_iterate_crossing() {
    // test_crossing_sim_0.png:
    //   ......L...
    //   ......L...
    //   .O+=oo+ss.   O drives oo through a gate; oo crosses to ss
    //   ......l...   L/l cross over the same input, independent of oo/ss
    //   ......l...
    let mut rc = ResoCircuit::from(
      ReselBoard::from(
        load_image_from_filename("./src/testing/test_crossing_sim_0.png").unwrap()
      )
    );
    let wire_at = |rc: &ResoCircuit, x: usize, y: usize| {
      rc.wire_state[rc.rm.reverse_dense[rc.rm.xy_to_region[x][y]]]
    };
    assert_eq!(rc.rm.wire_regions.len(), 5);
    assert_eq!(rc.wg.group_to_wires.len(), 3);

    // Mixed group (L on, l off) starts all on
    assert!(wire_at(&rc, 6, 1));
    assert!(wire_at(&rc, 6, 4));

    // Step 1: O's signal passes the gate into oo, and across the crossing to ss
    rc.iterate();
    rc.update_pixels();
    for (x, y, state) in [(1,3,false), (4,3,true), (7,3,true), (6,1,false), (6,4,false)] {
      assert_eq!(wire_at(&rc, x, y), state, "wire at ({},{})", x, y);
    }
    assert_eq!(
      *rc.get_image().unwrap(),
      load_image_from_filename("./src/testing/test_crossing_sim_1.png").unwrap()
    );

    // Step 2: nothing drives anything, all off
    rc.iterate();
    rc.update_pixels();
    assert!(rc.wire_state.iter().all(|s| !s));
    assert_eq!(
      *rc.get_image().unwrap(),
      load_image_from_filename("./src/testing/test_crossing_sim_2.png").unwrap()
    );
  }

  #[test]
  fn test_crossing_drives_far_side() {
    // A gate output on the left feeds a wire that crosses to the right,
    // where it drives another gate. Both sides keep their own color.
    // Ascii board has no image, so check state only.
    use crate::reselboard::ascii_to_reselboard;
    let mut rc = ResoCircuit::from(ascii_to_reselboard(&[
      "..............",
      ".O+=oo+ss+=ll.",
      "..............",
    ]));
    let wire_at = |rc: &ResoCircuit, x: usize| {
      rc.wire_state[rc.rm.reverse_dense[rc.rm.xy_to_region[x][1]]]
    };
    let states = |rc: &ResoCircuit| [1, 4, 7, 11].map(|x| wire_at(rc, x));
    assert_eq!(states(&rc), [true, false, false, false]);
    rc.iterate();
    assert_eq!(states(&rc), [false, true, true, false]);
    rc.iterate();
    assert_eq!(states(&rc), [false, false, false, true]);
    rc.iterate();
    assert_eq!(states(&rc), [false, false, false, false]);
  }

  #[test]
  fn test_seven_segment_counts_in_hex() {
    // examples/seven_segment (made by gen_seven_segment.py): a clock pulses
    // every 8 steps, from step 7; a 4-bit counter and a decoder drive a
    // seven-segment display, which follows each pulse 4 steps later.
    let mut rc = ResoCircuit::from(
      ReselBoard::from(
        load_image_from_filename("../../examples/seven_segment/seven_segment.png").unwrap()
      )
    );
    // A pixel inside each segment, a to g
    let probes = [(207, 144), (233, 152), (233, 186), (207, 212), (199, 186), (199, 152), (207, 178)];
    let digits = ["abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg", "acdefg", "abc",
                  "abcdefg", "abcdfg", "abcefg", "cdefg", "adef", "bcdeg", "adefg", "aefg"];
    for t in 0..(11 + 8 * 17) {
      if t > 0 { rc.iterate() }
      let shown: String = probes.iter().zip("abcdefg".chars())
        .filter(|((x, y), _)| rc.wire_state[rc.rm.reverse_dense[rc.rm.xy_to_region[*x][*y]]])
        .map(|(_, s)| s)
        .collect();
      let count = if t < 11 { 0 } else { ((t - 11) / 8 + 1) % 16 };
      assert_eq!(shown, digits[count], "t={}", t);
    }
  }

  #[test]
  fn test_basic_examples() {
    // examples/basics (made by gen_basics.py). The oscillator's two wires swap
    // every step. The gates share two clocks, A = 0 1 0 1 and B = 0 0 1 1, and
    // light their lamps one step later; the lamps start as after (1, 1).
    let load = |name: &str| ResoCircuit::from(ReselBoard::from(
      load_image_from_filename(&format!("../../examples/basics/{name}.png")).unwrap()
    ));
    let wire_at = |rc: &ResoCircuit, (x, y): (usize, usize)| {
      rc.wire_state[rc.rm.reverse_dense[rc.rm.xy_to_region[x][y]]]
    };

    let mut rc = load("oscillator");
    for t in 0..8 {
      if t > 0 { rc.iterate() }
      assert_eq!((wire_at(&rc, (1, 1)), wire_at(&rc, (10, 1))), (t % 2 == 0, t % 2 == 1), "t={}", t);
    }

    let (a, b, lamp, carry) = ((12, 3), (16, 10), (35, 6), (35, 16));
    // Each example, with the lamps to check: where, and what they should show
    type Lamps = Vec<((usize, usize), fn(bool, bool) -> bool)>;
    let gates: [(&str, Lamps); 4] = [
      ("or_gate", vec![(lamp, |a, b| a || b)]),
      ("and_gate", vec![(lamp, |a, b| a && b)]),
      ("xor_gate", vec![(lamp, |a, b| a ^ b)]),
      ("half_adder", vec![(lamp, |a, b| a ^ b), (carry, |a, b| a && b)]),
    ];
    for (name, lamps) in gates {
      let mut rc = load(name);
      for t in 0..8usize {
        if t > 0 { rc.iterate() }
        assert_eq!((wire_at(&rc, a), wire_at(&rc, b)), (t % 2 == 1, t % 4 >= 2), "{name} clocks, t={t}");
        let (pa, pb) = ((t + 3) % 2 == 1, (t + 3) % 4 >= 2);   // A and B one step before
        for (xy, f) in &lamps {
          assert_eq!(wire_at(&rc, *xy), f(pa, pb), "{name} lamp at {xy:?}, t={t}");
        }
      }
    }

    // The latch: S pulses at t = 0 mod 8 and R at 4; NOT R (R XOR a wire that
    // holds itself on) follows R a step later, and Q = S or (Q and NOT R).
    let mut rc = load("latch");
    for t in 0..16usize {
      if t > 0 { rc.iterate() }
      let got = [(26, 7), (2, 7), (4, 16), (15, 11), (30, 14)].map(|xy| wire_at(&rc, xy));
      let want = [t % 8 == 0, t % 8 == 4, true, (t + 7) % 8 != 4, (1..=5).contains(&(t % 8))];
      assert_eq!(got, want, "latch (S, R, ONE, NOT R, Q), t={t}");
    }

    // The full adder: A, B and Cin count 0..7; sum and carry follow 2 steps later.
    let mut rc = load("full_adder");
    for t in 0..16usize {
      if t > 0 { rc.iterate() }
      let ones = |t: usize| [t % 2 == 1, t % 4 >= 2, t % 8 >= 4].iter().filter(|&&x| x).count();
      let got = [(12, 3), (16, 10), (1, 20), (53, 6), (53, 16)].map(|xy| wire_at(&rc, xy));
      let n = ones(t + 6);   // the count two steps before
      assert_eq!(got, [t % 2 == 1, t % 4 >= 2, t % 8 >= 4, n % 2 == 1, n >= 2], "full adder (A, B, Cin, sum, carry), t={t}");
    }
  }

  /// Life's next generation on a torus, in rows
  fn life(g: &[Vec<bool>]) -> Vec<Vec<bool>> {
    let (h, w) = (g.len(), g[0].len());
    (0..h).map(|y| (0..w).map(|x| {
      let block = (0..9).filter(|i| g[(y + h - 1 + i / 3) % h][(x + w - 1 + i % 3) % w]).count();
      block == 3 || (block == 4 && g[y][x])
    }).collect()).collect()
  }

  /// The dense wire index of each cell's lamp, for a field of life tiles
  fn life_lamps(rc: &ResoCircuit) -> Vec<Vec<usize>> {
    (0..rc.rm.height / 40).map(|y| (0..rc.rm.width / 40).map(|x| {
      rc.rm.reverse_dense[rc.rm.xy_to_region[x * 40 + 20][y * 40 + 20]]
    }).collect()).collect()
  }

  #[test]
  fn test_life_tile_all_neighborhoods() {
    // examples/life/life_tile.png (made by gen_life.py), tiled 3x3: with every
    // pattern of 9 cells, each cell sees every neighborhood.
    let tile = load_image_from_filename("../../examples/life/life_tile.png").unwrap().to_rgba8();
    let field = image::RgbaImage::from_fn(120, 120, |x, y| *tile.get_pixel(x % 40, y % 40));
    let mut rc = ResoCircuit::from(ReselBoard::from(DynamicImage::ImageRgba8(field)));
    let lamps = life_lamps(&rc);
    let start = rc.wire_state.clone();
    for pattern in 0..512 {
      let mut cells: Vec<Vec<bool>> = (0..3).map(|y| (0..3).map(|x| pattern >> (y * 3 + x) & 1 == 1).collect()).collect();
      rc.wire_state = start.clone();
      for (y, x) in (0..9).map(|i| (i / 3, i % 3)) { rc.wire_state[lamps[y][x]] = cells[y][x] }
      unify_wire_groups(&rc.wg, &mut rc.wire_state);
      for t in 1..=12 {   // two generations of 6 steps
        rc.iterate();
        if t % 6 == 0 { cells = life(&cells) }
        let shown: Vec<Vec<bool>> = lamps.iter().map(|row| row.iter().map(|wi| rc.wire_state[*wi]).collect()).collect();
        assert_eq!(shown, cells, "pattern {pattern}, t={t}");
      }
    }
  }

  #[test]
  fn test_life_glider() {
    // examples/life/life_glider_7x13.png: one glider on a 7x13 torus. It is back
    // where it began after 4 * 7 * 13 generations, having crossed every edge.
    let mut rc = ResoCircuit::from(ReselBoard::from(
      load_image_from_filename("../../examples/life/life_glider_7x13.png").unwrap()
    ));
    let lamps = life_lamps(&rc);
    assert_eq!((lamps[0].len(), lamps.len()), (7, 13));
    let show = |rc: &ResoCircuit| -> Vec<Vec<bool>> {
      lamps.iter().map(|row| row.iter().map(|wi| rc.wire_state[*wi]).collect()).collect()
    };
    let first = show(&rc);
    assert_eq!(first.iter().flatten().filter(|c| **c).count(), 5);
    let mut cells = first.clone();
    for generation in 1..=(4 * 7 * 13) {
      for _ in 0..6 { rc.iterate() }
      cells = life(&cells);
      assert_eq!(show(&rc), cells, "generation {generation}");
    }
    assert_eq!(cells, first);
  }

  #[test]
  fn test_demo_all_features() {
    // demo_all_features.png: a 3-phase ring (orange -> sapphire -> lime)
    // drives a half adder; the lime ring and both adder outputs pass through
    // one wide crossing (lime over lime, and AND changes lime -> sapphire).
    let mut rc = ResoCircuit::from(
      ReselBoard::from(
        load_image_from_filename("./src/testing/demo_all_features.png").unwrap()
      )
    );
    let wire_at = |rc: &ResoCircuit, x: usize, y: usize| {
      rc.wire_state[rc.rm.reverse_dense[rc.rm.xy_to_region[x][y]]]
    };
    // (ring O, ring S, ring L left, ring L right, XOR above, XOR below, AND above, AND below)
    let probes = [(1,1), (21,1), (1,14), (21,14), (8,7), (8,16), (10,7), (10,16)];
    let states = |rc: &ResoCircuit| probes.map(|(x, y)| wire_at(rc, x, y));

    // 3 groups of linked wires: lime ring, XOR out, AND out
    assert_eq!(rc.wg.group_to_wires.iter().filter(|g| g.len() == 2).count(), 3);

    let expected = [
      // O     S      L      L      XOR    XOR    AND    AND
      [true,  true,  false, false, false, false, false, false], // t=0
      [false, true,  true,  true,  false, false, true,  true ], // t=1
      [true,  false, true,  true,  true,  true,  false, false], // t=2
      [true,  true,  false, false, true,  true,  false, false], // t=3
      [false, true,  true,  true,  false, false, true,  true ], // t=4 (period 3)
    ];
    for (tt, want) in expected.iter().enumerate() {
      if tt > 0 { rc.iterate() }
      assert_eq!(states(&rc), *want, "t={}", tt);
    }
  }

  #[test]
  fn test_reso_logo() {
    let mut rc = ResoCircuit::from(
      ReselBoard::from(
        load_image_from_filename(
          "../../reso_logo.png"
        ).unwrap()
      )
    );

    for tt in 1..9 {
      rc.iterate();
      rc.update_pixels();
      assert_eq!(
        *rc.get_image().unwrap(),
        load_image_from_filename_string(
          format!("./src/testing/reso_logo_{}.png", tt)
        ).unwrap()
      );

    }
  }
}

// eof