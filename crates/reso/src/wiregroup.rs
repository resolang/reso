//! wiregroup.rs: Group wire regions that are linked by wire crossings.
//!
//! New in v0.1.0. A wire can "cross" a gap through an isolated input region:
//!
//! ```text
//!   O
//!   +
//! O+++O    <- two orange wires: one left-right, one up-down
//!   +
//!   O
//! ```
//!
//! (Same-color wires that touch diagonally are already one region, since wires
//! are 8-connected. A single `+` between four orange wires merges them all.)
//!
//! Rules:
//! - An input region is a *crossing* only if no output or logic (And/Xor)
//!   region is adjacent to it. The check applies to the whole input region.
//! - From each wire pixel orthogonally adjacent to a crossing, walk in a
//!   straight line (left/right/up/down, never turning) through the crossing.
//!   If the walk ends on a wire pixel within `MAX_CROSSING_SPAN` input pixels,
//!   the two wire regions are linked. (The wire is the `MAX_CROSSING_SPAN + 1`th pixel.)
//! - Any wire color links to any wire color, so a crossing can change color.
//! - Linking is transitive. Each set of linked wire regions is a *wire group*.
//!   The regions in a group need not be contiguous.
//! - The board is a torus; walks wrap around the edges.
//!
//! During simulation, every region in a group shares one state: on if any
//! output adjacent to any region in the group is on. Each region keeps its own
//! color when rendered.
//!
//! WireGroups is indexed by *dense wire index* (see `RegionMap.wire_regions`).
//! Every wire is in exactly one group; an unlinked wire is a group of one.

use crate::regionmap::{RegionMap};
use crate::reselboard::{delta_to_neighbor};

/// Maximum number of input pixels a wire crossing may span.
/// A span of exactly `MAX_CROSSING_SPAN` links; one more does not.
pub const MAX_CROSSING_SPAN: usize = 255;

/// WireGroups -- Partition of wire regions into groups linked by crossings.
///
/// - `wire_to_group[wi]` = group index of dense wire index `wi`
/// - `group_to_wires[gi]` = sorted dense wire indices in group `gi`
///
/// Groups are numbered in order of their lowest dense wire index.
#[derive(Debug, Clone, PartialEq)]
pub struct WireGroups {
  pub wire_to_group:  Vec<usize>,
  pub group_to_wires: Vec<Vec<usize>>,
}

/// Minimal union-find over dense wire indices
struct UnionFind { parent: Vec<usize> }

impl UnionFind {
  fn new(n: usize) -> Self { UnionFind { parent: (0..n).collect() } }

  fn find(&mut self, i: usize) -> usize {
    let mut root = i;
    while self.parent[root] != root { root = self.parent[root]; }
    // Path compression
    let mut j = i;
    while self.parent[j] != root {
      let next = self.parent[j];
      self.parent[j] = root;
      j = next;
    }
    root
  }

  fn union(&mut self, a: usize, b: usize) {
    let (ra, rb) = (self.find(a), self.find(b));
    if ra != rb {
      // Keep the lower index as root; not required, but keeps things predictable
      if ra < rb { self.parent[rb] = ra } else { self.parent[ra] = rb }
    }
  }
}

/// For each dense input index, is the input region a crossing?
/// (i.e. no adjacent output or logic region)
pub fn crossing_inputs(rm: &RegionMap) -> Vec<bool> {
  rm.input_regions.iter().map(|ri| {
    !rm.get_adjacent_regions(*ri).iter().any(|adj| {
      let resel = rm.region_to_resel[*adj];
      resel.is_output() || resel.is_logic()
    })
  }).collect()
}

/// Walk in a straight line from wire pixel (x,y) in direction (dx,dy).
/// Returns the region index of the wire found on the far side of a crossing,
/// or None if there is no crossing, the span is too long, or no wire is found.
fn walk_crossing(
  rm: &RegionMap,
  is_crossing: &[bool],
  x: usize, y: usize,
  dx: isize, dy: isize,
  max_span: usize,
) -> Option<usize> {
  let step = |(x, y): (usize, usize)| {
    delta_to_neighbor(x, y, dx, dy, rm.width, rm.height, true).unwrap()
  };

  let mut p = step((x, y));
  let input_ri = rm.xy_to_region[p.0][p.1];
  let input_resel = rm.region_to_resel[input_ri];
  if !input_resel.is_input() || !is_crossing[rm.reverse_dense[input_ri]] {
    return None
  }

  // Count input pixels spanned. A straight run of orthogonally-adjacent input
  // pixels is always within the one input region.
  let mut span = 0;
  while rm.xy_to_region[p.0][p.1] == input_ri {
    span += 1;
    if span > max_span { return None }
    p = step(p);
  }

  let far_ri = rm.xy_to_region[p.0][p.1];
  if rm.region_to_resel[far_ri].is_wire() { Some(far_ri) } else { None }
}

/// Build WireGroups from a RegionMap, with a custom maximum span
pub fn wire_groups_with_max_span(rm: &RegionMap, max_span: usize) -> WireGroups {
  let n_wires = rm.wire_regions.len();
  let is_crossing = crossing_inputs(rm);
  let mut uf = UnionFind::new(n_wires);

  for (wi, ri) in rm.wire_regions.iter().enumerate() {
    for (x, y) in &rm.region_to_xys[*ri] {
      for (dx, dy) in [(1,0), (0,1), (-1,0), (0,-1)] {
        if let Some(far_ri) = walk_crossing(rm, &is_crossing, *x, *y, dx, dy, max_span) {
          uf.union(wi, rm.reverse_dense[far_ri]);
        }
      }
    }
  }

  // Number groups by lowest member, in order
  let mut root_to_group: Vec<Option<usize>> = vec![None; n_wires];
  let mut group_to_wires: Vec<Vec<usize>> = vec![];
  let wire_to_group: Vec<usize> = (0..n_wires).map(|wi| {
    let root = uf.find(wi);
    let gi = *root_to_group[root].get_or_insert_with(|| {
      group_to_wires.push(vec![]);
      group_to_wires.len() - 1
    });
    group_to_wires[gi].push(wi);
    gi
  }).collect();

  WireGroups { wire_to_group, group_to_wires }
}

/// Build WireGroups from a RegionMap, using `MAX_CROSSING_SPAN`
pub fn wire_groups_from_regionmap(rm: &RegionMap) -> WireGroups {
  wire_groups_with_max_span(rm, MAX_CROSSING_SPAN)
}

impl From<&RegionMap> for WireGroups {
  fn from(rm: &RegionMap) -> WireGroups {
    wire_groups_from_regionmap(rm)
  }
}

impl From<RegionMap> for WireGroups {
  fn from(rm: RegionMap) -> WireGroups {
    wire_groups_from_regionmap(&rm)
  }
}

#[cfg(test)]
mod wiregroup_tests {
  use super::*;
  use crate::reselboard::{ReselBoard, ascii_to_reselboard, load_image_from_filename};

  /// Group the *region indices* of each group, for readable assertions
  fn groups_as_regions(rm: &RegionMap, wg: &WireGroups) -> Vec<Vec<usize>> {
    wg.group_to_wires.iter().map(|wires| {
      wires.iter().map(|wi| rm.wire_regions[*wi]).collect()
    }).collect()
  }

  /// Number of groups, and number of wire regions, for an ascii board
  fn count(rows: &[&str]) -> (usize, usize) {
    let rm = RegionMap::from(ascii_to_reselboard(rows));
    let wg = WireGroups::from(&rm);
    (wg.group_to_wires.len(), rm.wire_regions.len())
  }

  #[test]
  fn test_no_crossing() {
    // No inputs: each wire its own group
    assert_eq!(count(&[".....", ".O.O.", ".....", ".S.L.", "....."]), (4, 4));
  }

  /// Plus-shaped crossing, so the vertical and horizontal wires don't touch
  /// diagonally (which would merge them into one region).
  const PLUS_CROSSING: [&str; 7] = [
    ".......",
    "...O...",
    "...+...",
    ".O+++O.",
    "...+...",
    "...O...",
    ".......",
  ];

  #[test]
  fn test_same_color_crossing() {
    // Horizontal and vertical orange wires: 4 regions, 2 groups
    let rm = RegionMap::from(ascii_to_reselboard(&PLUS_CROSSING));
    let wg = WireGroups::from(&rm);
    assert_eq!(rm.wire_regions.len(), 4);
    assert_eq!(wg.group_to_wires.len(), 2);

    // Left and right share a group; top and bottom share another
    let g = |x: usize, y: usize| wg.wire_to_group[rm.reverse_dense[rm.xy_to_region[x][y]]];
    assert_eq!(g(1,3), g(5,3));
    assert_eq!(g(3,1), g(3,5));
    assert_ne!(g(1,3), g(3,1));
  }

  #[test]
  fn test_same_color_diagonal_touch_merges() {
    // With a single `+`, same-color wires touch diagonally around it,
    // so they are already one region (wires are 8-connected).
    let rows = [
      ".......",
      "...O...",
      "...O...",
      ".OO+OO.",
      "...O...",
      "...O...",
      ".......",
    ];
    assert_eq!(count(&rows), (1, 1));
  }

  #[test]
  fn test_cross_color_crossing() {
    let rows = [
      ".......",
      "...O...",
      "...O...",
      ".SS+SS.",
      "...O...",
      "...O...",
      ".......",
    ];
    let rm = RegionMap::from(ascii_to_reselboard(&rows));
    let wg = WireGroups::from(&rm);
    let g = |x: usize, y: usize| wg.wire_to_group[rm.reverse_dense[rm.xy_to_region[x][y]]];
    assert_eq!(rm.wire_regions.len(), 4);
    assert_eq!(wg.group_to_wires.len(), 2);
    assert_eq!(g(1,3), g(5,3));
    assert_eq!(g(3,1), g(3,5));
    assert_ne!(g(1,3), g(3,1));
  }

  #[test]
  fn test_color_change() {
    // Different colors on each side link into one group
    assert_eq!(count(&[".......", ".OO+SS.", "......."]), (1, 2));
    assert_eq!(count(&[".........", ".LL+++SS.", "........."]), (1, 2));
  }

  #[test]
  fn test_wide_block() {
    // From TODOs.md: five orange wires cross a 7x5 block
    // (Padded with empty columns, else the torus joins the left and right wires)
    let rows = [
      ".............",
      "...O.O.O.....",
      "...O.O.O.....",
      "...+++++++...",
      ".OO+++++++OO.",
      "...+++++++...",
      ".OO+++++++OO.",
      "...+++++++...",
      "...O.O.O.....",
      "...O.O.O.....",
      ".............",
    ];
    assert_eq!(count(&rows), (5, 10));
  }

  #[test]
  fn test_output_blocks_crossing() {
    // Output adjacent anywhere in the input region blocks the crossing
    assert_eq!(count(&[".......", ".OO+OO.", "...=..."]), (2, 2));
    assert_eq!(count(&[".........", ".OO+++OO.", ".....=..."]), (2, 2));
    // Without the output, the same boards link
    assert_eq!(count(&[".......", ".OO+OO.", "......."]), (1, 2));
    assert_eq!(count(&[".........", ".OO+++OO.", "........."]), (1, 2));
  }

  #[test]
  fn test_logic_blocks_crossing() {
    assert_eq!(count(&[".......", ".OO+OO.", "...&..."]), (2, 2));
    assert_eq!(count(&[".......", ".OO+OO.", "...^..."]), (2, 2));
  }

  #[test]
  fn test_no_turning() {
    // An L-shaped input region doesn't link left to up
    let rows = [
      "....O..",
      "....O..",
      "OO+++..",
      ".......",
    ];
    assert_eq!(count(&rows), (2, 2));
  }

  #[test]
  fn test_gap_breaks_crossing() {
    // Empty pixel interrupts the span
    assert_eq!(count(&[".........", ".OO+.+OO.", "........."]), (2, 2));
  }

  #[test]
  fn test_crossing_wraps_torus() {
    let rows = [
      ".....",
      "+SS.O",
      ".....",
    ];
    // O at x=4 walks right: wraps to x=0 (+), then x=1 (S): linked
    assert_eq!(count(&rows), (1, 2));
  }

  #[test]
  fn test_chain_links_transitively() {
    // O -> S -> L across two crossings: one group, non-contiguous
    assert_eq!(count(&["..........", "OO+SS+LL..", ".........."]), (1, 3));
  }

  #[test]
  fn test_max_span() {
    // Groups for `.O+...+O.` with n inputs, and a given max span.
    // (Padded so the torus doesn't join the two O's.)
    let groups = |n: usize, max: usize| {
      let row = format!(".O{}O.", "+".repeat(n));
      let blank = ".".repeat(n + 4);
      let rm = RegionMap::from(ascii_to_reselboard(&[&blank, &row, &blank]));
      assert_eq!(rm.wire_regions.len(), 2);
      wire_groups_with_max_span(&rm, max).group_to_wires.len()
    };
    assert_eq!(groups(1, 3), 1);
    assert_eq!(groups(3, 3), 1);
    assert_eq!(groups(4, 3), 2);

    // The real constant: 255 inputs link (wire is the 256th pixel), 256 don't
    assert_eq!(MAX_CROSSING_SPAN, 255);
    assert_eq!(groups(MAX_CROSSING_SPAN, MAX_CROSSING_SPAN), 1);
    assert_eq!(groups(MAX_CROSSING_SPAN + 1, MAX_CROSSING_SPAN), 2);
    let rm = RegionMap::from(ascii_to_reselboard(&[
      &format!(".O{}O.", "+".repeat(MAX_CROSSING_SPAN))
    ]));
    assert_eq!(WireGroups::from(&rm).group_to_wires.len(), 1);
  }

  #[test]
  fn test_half_adder_unchanged() {
    // Half adder's input touches logic, so no crossing
    let rm = RegionMap::from(ReselBoard::from(
      load_image_from_filename("./src/testing/test_half_adder.png").unwrap()
    ));
    let wg = WireGroups::from(&rm);
    assert_eq!(groups_as_regions(&rm, &wg), vec![vec![1], vec![2], vec![8], vec![9]]);
  }

  #[test]
  fn test_crossing_fixture() {
    let rm = RegionMap::from(ReselBoard::from(
      load_image_from_filename("./src/testing/test_crossing.png").unwrap()
    ));
    let wg = WireGroups::from(&rm);
    // Every wire region pairs with exactly one other
    assert_eq!(wg.group_to_wires.len() * 2, rm.wire_regions.len());
    for wires in &wg.group_to_wires { assert_eq!(wires.len(), 2) }
  }
}

// eof
