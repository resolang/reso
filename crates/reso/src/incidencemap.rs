//! incidencemap.rs: Functionality to identify the useful incidences between regions.
//!  
//! Used when executing the circuit.
//!  
//! Specifically,
//! ```text
//!   inputs  <- wires  
//!   logic   <- inputs 
//!   outputs <- inputs 
//!   outputs <- logic  
//!   wires   <- output
//! ```
//! 
//! This makes use of the dense indices provided by Regionmapper.
//! 
//! E.g. 
//! ```text
//!   Reselboard:   xy_to_region:
//!   ..........    ..........
//!  :    =lll     :    4888
//!  :ooo+^        :11135
//!  :sss+&        :22236
//!  :    =lll     :    7999
//!   ..........    ..........
//! ```
//! 
//! 
//! ```text
//! - wire_regions   = [1,2,8,9]
//! - input_regions  = [3,]
//! - logic_regions  = [5,6,]
//! - output_regions = [4,7,]
//! - reverse_dense  = [0,0,1,0,0,0,1,1,2,3]
//! ```
//! 
//! We will get:
//! ```text
//! - input_inc_wires   = [[0,1],]   // because adj(3,1) and adj(3,2)
//! - logic_inc_inputs  = [[0],[0],] // because adj(5,3) and adj(6,3)
//! - output_inc_inputs = [[], []]   // because no adj(4,x), no adj(7,x)
//! - output_inc_logics = [[0], [1]] // because adj(4,5) and adj(7,6)
//! - wire_inc_outputs  = [[], [], [0], [1]] // because adj(8,4) and adj(9,7)
//! ```
//! 
//! 
//! These incidence maps are based on the dense index of each list of regions.
//! 
//! ```text
//! e.g.                          // region 9 adj region 7
//! - wire_regions[3]     == 9    // wire_index    3 == region_index 9
//! - wire_inc_outputs[3] == [1,] // output_region 1 == region_index 7
//! - output_regions[1]   == 7
//! ```
//! 

use crate::resel::{Resel};
use crate::regionmap::{RegionMap};

/// IncidenceMap holds mapping of incident dense-region indices,
/// based on a RegionMap.
/// 
/// For example, given `input_inc_wires[2] = [1,2]` means
/// `RegionMap.input_nodes[2]` is adjacent to both `RegionMap.wire_nodes[1]` and
/// `RegionMap.wire_nodes[2]`.
/// 
/// This is used when executing a circuit.
#[derive(Debug, Clone)]
pub struct IncidenceMap {
  pub input_inc_wires:    Vec<Vec<usize>>,
  pub logic_inc_inputs:   Vec<Vec<usize>>,
  pub output_inc_inputs:  Vec<Vec<usize>>,
  pub output_inc_logics:  Vec<Vec<usize>>,
  pub wire_inc_outputs:   Vec<Vec<usize>>,
}

/// Returns an IncidenceMap from a RegionMap
fn incidencemap_from_regionmap(
  rm: &RegionMap
) -> IncidenceMap {
  // x_inc_y[dense x index] -> dense indices of the adjacent y regions,
  // e.g. input_inc_wires[dense input index] -> list of dense wire indices
  let incidences = |x_regions: &[usize], is_y: fn(&Resel) -> bool| -> Vec<Vec<usize>> {
    x_regions.iter().map(|&ri| {
      rm.get_adjacent_regions(ri).into_iter()
        .filter(|&adj_ri| is_y(&rm.region_to_resel[adj_ri]))
        .map(|adj_ri| rm.reverse_dense[adj_ri])
        .collect()
    }).collect()
  };

  IncidenceMap{
    input_inc_wires:   incidences(&rm.input_regions,  Resel::is_wire),
    logic_inc_inputs:  incidences(&rm.logic_regions,  Resel::is_input),
    output_inc_inputs: incidences(&rm.output_regions, Resel::is_input),
    output_inc_logics: incidences(&rm.output_regions, Resel::is_logic),
    wire_inc_outputs:  incidences(&rm.wire_regions,   Resel::is_output),
  }
}

impl From<RegionMap> for IncidenceMap {
  fn from(rm: RegionMap) -> IncidenceMap {
    incidencemap_from_regionmap(&rm)
  }
}

impl From<&RegionMap> for IncidenceMap {
  fn from(rm: &RegionMap) -> IncidenceMap {
    incidencemap_from_regionmap(rm)
  }
}

// todo: impl from RB, image, vec str, file?


#[cfg(test)]
mod reselboard_tests {

  use super::*;
  use crate::reselboard::ReselBoard;
  use crate::reselboard::{
    load_image_from_filename,
  };
  use crate::regionmap::{RegionMap};

  #[test]
  fn test_incident_map_on_half_adder() {
    let rb = ReselBoard::from(
      load_image_from_filename(
        "./src/testing/test_half_adder.png"
      ).unwrap()
    );

    let rm = RegionMap::from(&rb);
    let im = IncidenceMap::from(&rm);//incidencemap_from_regionmap(&rm);

    assert_eq!(
      im.input_inc_wires,
      vec![vec![0,1]]
    );
    assert_eq!(
      im.logic_inc_inputs,
      vec![vec![0], vec![0]]
    );
    assert_eq!(
      im.output_inc_inputs,
      vec![vec![], vec![]]
    );
    assert_eq!(
      im.output_inc_logics,
      vec![vec![0], vec![1],]
    );
    assert_eq!(
      im.wire_inc_outputs,
      vec![vec![],vec![],vec![0],vec![1],]
    );
  }
}

// eof