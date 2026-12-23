//! control_unit.rs: The control unit of Ben Eater's 8-bit computer: which
//! control lines are on in each phase of each instruction.

use super::*;

/// The phases of an instruction: the first two fetch it, the others do it.
pub const PHASES: usize = 5;

/// The instructions that do something, with their codes. (Those left out do nothing.)
pub const INSTRUCTIONS: [(&str, usize); 10] = [("LDA", 1), ("ADD", 2), ("SUB", 3), ("STA", 4), ("LDI", 5), ("JMP", 6), ("JC", 7), ("JZ", 8), ("OUT", 14), ("HLT", 15)];

/// The control lines, by Ben Eater's names. First those that stay on for the
/// phase: counter, RAM, instruction, A and sum out; subtract; jump; halt.
const LEVELS: [&str; 8] = ["CO", "RO", "IO", "AO", "EO", "SU", "J", "HLT"];
/// Then those that are a pulse, when the clock's write comes: memory address,
/// instruction, A, B, output, RAM and flags in; and the counter's write, for
/// counting on (his CE) as well as for jumping.
const PULSES: [&str; 8] = ["MI", "II", "AI", "BI", "OI", "RI", "FI", "CW"];

/// When all of these are on: a phase, an instruction, a flag...
/// ...these control lines are.
const TERMS: &[(&[&str], &[&str])] = &[
  // Fetch: the counter to the address, and what is there to the instruction register
  (&["T0"], &["CO", "MI"]),
  (&["T1"], &["RO", "II", "CW"]),
  // The instruction's address to the RAM
  (&["T2", "LDA"], &["IO", "MI"]),
  (&["T2", "ADD"], &["IO", "MI"]),
  (&["T2", "SUB"], &["IO", "MI"]),
  (&["T2", "STA"], &["IO", "MI"]),
  (&["T3", "LDA"], &["RO", "AI"]),
  (&["T3", "ADD"], &["RO", "BI"]),
  (&["T3", "SUB"], &["RO", "BI"]),
  (&["T3", "STA"], &["AO", "RI"]),
  (&["T4", "ADD"], &["EO", "AI", "FI"]),
  (&["T4", "SUB"], &["EO", "AI", "FI"]),
  (&["SUB"], &["SU"]),
  (&["T2", "LDI"], &["IO", "AI"]),
  (&["T2", "JMP"], &["IO", "J", "CW"]),
  (&["T2", "JC", "C"], &["IO", "J", "CW"]),
  (&["T2", "JZ", "Z"], &["IO", "J", "CW"]),
  (&["T2", "OUT"], &["AO", "OI"]),
  (&["HLT"], &["HLT"]),
];

/// The columns (on top) of the inputs: a phase T0 to T4, an instruction, or a flag C or Z.
pub fn control_in_pin(name: &str) -> usize {
  let i = if let Some(t) = name.strip_prefix('T') {
    t.parse().expect("a phase")
  } else if let Some(i) = INSTRUCTIONS.iter().position(|(n, _)| *n == name) {
    PHASES + i
  } else {
    PHASES + INSTRUCTIONS.len() + ["C", "Z"].iter().position(|n| *n == name).unwrap_or_else(|| panic!("no input {name}"))
  };
  3 + PITCH * i
}
const INPUTS: usize = PHASES + INSTRUCTIONS.len() + 2;
/// The column of the rows' input bars, right of all the inputs.
const BAR: usize = 3 + PITCH * INPUTS;

/// The columns (at the bottom) of the control lines.
pub fn control_out_pin(name: &str) -> usize {
  let first = BAR + 8;
  match LEVELS.iter().position(|n| *n == name) {
    Some(i) => first + PITCH * i,
    None => first + 2 + PITCH * (LEVELS.len() + PULSES.iter().position(|n| *n == name).unwrap_or_else(|| panic!("no output {name}"))),
  }
}

/// The row of the write input, on the left.
pub fn control_write_pin() -> usize {
  let rows: usize = TERMS.iter().map(|(ins, _)| 4 * ins.len().div_ceil(2)).sum();
  5 + rows + 2
}

/// Control unit: phases, instructions and flags in at the top (one wire each),
/// write on the left, control lines out at the bottom. Two steps for those
/// that stay on; the pulses come a step after write.
///
/// The inputs run down on the left half. Each row takes the ones it needs to
/// an AND, and its line runs across the right half, where it goes through an
/// output onto each control line it switches on.
pub fn control_unit() -> RgbaImage {
  let mut g = Grid::default();
  let strobe = control_write_pin();
  let height = strobe + 5;
  let first_out = BAR + 8;
  let width = first_out + PITCH * (LEVELS.len() + PULSES.len()) + 2;
  let last = strobe - 3; // the last row of the inputs and the control lines
  let mut rows = vec![];
  let mut y = 5;
  for (ins, outs) in TERMS {
    rows.push((y, ins, outs));
    y += 4 * ins.len().div_ceil(2);
  }
  // The wires that run down: a tap is orange, with a crossing above and below
  let inputs = (0..PHASES).map(|t| format!("T{t}")).chain(INSTRUCTIONS.iter().map(|i| i.0.to_string())).chain(["C".into(), "Z".into()]);
  for name in inputs {
    let x = control_in_pin(&name);
    let taps: Vec<usize> = rows.iter().filter_map(|(y, ins, _)| ins.iter().position(|n| **n == name).map(|i| y + 2 * i)).collect();
    g.put(x, 0, 'o');
    g.put(x, 1, '+');
    for y in 2..=*taps.last().expect("every input is used") {
      let c = if taps.contains(&y) { 'o' } else if taps.contains(&(y + 1)) || taps.contains(&(y - 1)) { '+' } else { 's' };
      g.put(x, y, c);
    }
  }
  let columns: Vec<usize> = (0..LEVELS.len() + PULSES.len()).map(|i| first_out + PITCH * i).collect();
  for &x in &columns {
    g.down(x, 5..=last, 's');
  }
  for (y, ins, outs) in rows {
    for (i, name) in ins.iter().enumerate() {
      g.across(control_in_pin(name)..=BAR - 1, y + 2 * i, 'o');
    }
    g.down(BAR, y..=y + 2 * (ins.len() - 1), '+');
    g.art(BAR + 1, y, &[if ins.len() > 1 { "&=" } else { "=o" }]);
    let column = |name: &str| columns[LEVELS.iter().chain(&PULSES).position(|n| *n == name).expect("a control line")];
    let end = outs.iter().map(|n| column(n)).max().expect("an output") - 2;
    g.across(BAR + 3..=end, y, 'o');
    for name in *outs {
      g.art(column(name) - 2, y + 1, &["+.", "=s"]);
    }
  }
  // Under them, write runs across, and lets the pulses through
  g.art(0, strobe, &["o+"]);
  let last_pulse = *columns.last().expect("columns");
  for (i, &x) in columns.iter().enumerate() {
    if i < LEVELS.len() {
      g.down(x, last + 1..=height - 3, 's');
      g.put(x, height - 2, '+');
      g.put(x, height - 1, 'o');
    } else {
      g.art(x, strobe - 2, &["+&=", "l.s"]);
      g.down(x + 2, strobe..=height - 3, 's');
      g.put(x + 2, height - 2, '+');
      g.put(x + 2, height - 1, 'o');
    }
  }
  g.across(2..=last_pulse, strobe, 'l');
  g.finish(width + 1, height, 6)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::components::Bench;

  /// Every phase of every code with every pair of flags, against Ben Eater's microcode.
  #[test]
  fn follows_the_microcode() {
    let img = control_unit();
    let bottom = img.height() as usize - 1;
    let mut b = Bench::of(&img);
    for code in 0..16 {
      for t in 0..PHASES {
        for flags in 0..4 {
          let (c, z) = (flags & 1 == 1, flags & 2 == 2);
          let name = INSTRUCTIONS.iter().find(|i| i.1 == code).map_or("NOP", |i| i.0);
          let jump = name == "JMP" || name == "JC" && c || name == "JZ" && z;
          let mut want: Vec<&str> = match (t, name) {
            (0, _) => vec!["CO", "MI"],
            (1, _) => vec!["RO", "II", "CW"],
            (2, "LDA" | "ADD" | "SUB" | "STA") => vec!["IO", "MI"],
            (2, "LDI") => vec!["IO", "AI"],
            (2, "OUT") => vec!["AO", "OI"],
            (2, _) if jump => vec!["IO", "J", "CW"],
            (3, "LDA") => vec!["RO", "AI"],
            (3, "ADD" | "SUB") => vec!["RO", "BI"],
            (3, "STA") => vec!["AO", "RI"],
            (4, "ADD" | "SUB") => vec!["EO", "AI", "FI"],
            _ => vec![],
          };
          if name == "SUB" { want.push("SU") }
          if name == "HLT" { want.push("HLT") }
          let mut held: Vec<_> = (0..PHASES).map(|p| ((control_in_pin(&format!("T{p}")), 0), p == t)).collect();
          held.extend(INSTRUCTIONS.iter().map(|i| ((control_in_pin(i.0), 0), i.1 == code)));
          held.extend([((control_in_pin("C"), 0), c), ((control_in_pin("Z"), 0), z)]);
          let write = (0, control_write_pin());
          let on = |b: &Bench| -> Vec<&str> { LEVELS.iter().chain(&PULSES).copied().filter(|n| b.get((control_out_pin(n), bottom))).collect() };
          let sorted = |mut v: Vec<&'static str>| { v.sort_unstable(); v };
          b.run(&[held.clone(), vec![(write, false)]].concat(), 3);
          let levels: Vec<&str> = want.iter().copied().filter(|n| LEVELS.contains(n)).collect();
          assert_eq!(sorted(on(&b)), sorted(levels.clone()), "{name} T{t}, before write");
          b.run(&[held.clone(), vec![(write, true)]].concat(), 1);
          assert_eq!(sorted(on(&b)), sorted(want), "{name} T{t}, at write");
          b.run(&[held, vec![(write, false)]].concat(), 1);
          assert_eq!(sorted(on(&b)), sorted(levels), "{name} T{t}, after write");
        }
      }
    }
  }

  #[test]
  fn control_unit_keeps_the_rules_of_parts() {
    let img = control_unit();
    let mut b = Bench::of(&img);
    let before = b.rc.wire_state.clone();
    b.run(&[], 3);
    assert_eq!(b.rc.wire_state, before, "settled");
    let mut pins = 0;
    let (w, h) = img.dimensions();
    for (x, y, px) in img.enumerate_pixels().filter(|(x, y, _)| *x == 0 || *y == 0 || *x == w - 1 || *y == h - 1) {
      let c = crate::doc::WireColor::of(crate::doc::resel_of(*px));
      assert!(matches!(c, None | Some(crate::doc::WireColor::Orange)), "pin at ({x}, {y})");
      pins += usize::from(c.is_some());
      if c.is_some() && y != h - 1 {
        let group = b.rc.wg.wire_to_group[b.wire((x as usize, y as usize))];
        for &w in &b.rc.wg.group_to_wires[group] {
          assert!(b.rc.im.wire_inc_outputs[w].is_empty(), "the input at ({x}, {y}) is driven from inside");
        }
      }
    }
    assert_eq!(pins, INPUTS + 1 + LEVELS.len() + PULSES.len());
  }
}
