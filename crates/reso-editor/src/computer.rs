//! computer.rs: Ben Eater's 8-bit breadboard computer (after the SAP-1 of
//! Malvino's "Digital Computer Electronics"), out of the built-in components.
//! `cargo run -p reso-editor --example boards` draws it with each program.
//!
//! One bus of eight wires runs down the middle. Everything that puts a number
//! on it goes through a gate; the control unit opens one gate and writes one or
//! more registers in each phase. An instruction takes five phases of 32 steps.

use image::RgbaImage;

use crate::board::{Board, Pin};
use crate::datapath::*;

/// An instruction (or, with "DB", a byte of data): its name, and its number or address.
pub type Line = (&'static str, u8);

/// The bytes of a program.
pub fn assemble(program: &[Line]) -> Vec<u8> {
  let code = |name: &str| INSTRUCTIONS.iter().find(|i| i.0 == name).map(|i| i.1 as u8);
  program
    .iter()
    .map(|&(name, n)| match name {
      "DB" => n,
      "NOP" => 0,
      _ => {
        assert!(n < 16, "{name} {n}: only 4 bits");
        code(name).unwrap_or_else(|| panic!("no instruction {name}")) << 4 | n
      }
    })
    .collect()
}

/// Fibonacci numbers, from 0, until one is over 255; then again. x (the last
/// number but one) is in A when the loop starts, and y (the last) is at 15.
pub const FIBONACCI: [Line; 16] = [
  ("LDI", 1), // y = 1
  ("STA", 15),
  ("LDI", 0), // x = 0
  ("OUT", 0), // 3: show x
  ("ADD", 15), // x + y
  ("JC", 0), // too big: start over
  ("STA", 14), // is the next y
  ("LDA", 15), // y is the next x
  ("STA", 13),
  ("LDA", 14),
  ("STA", 15),
  ("LDA", 13),
  ("JMP", 3),
  ("DB", 0),
  ("DB", 0),
  ("DB", 0),
];

/// 7 times 6: adds y to the product, and takes 1 from x until that borrows.
pub const MULTIPLY: [Line; 16] = [
  ("LDA", 14), // x - 1
  ("SUB", 12),
  ("JC", 6), // no borrow: go on
  ("LDA", 13), // done: show the product, and stop
  ("OUT", 0),
  ("HLT", 0),
  ("STA", 14), // 6: x = x - 1
  ("LDA", 13), // product = product + y
  ("ADD", 15),
  ("STA", 13),
  ("JMP", 0),
  ("NOP", 0),
  ("DB", 1),
  ("DB", 0), // the product
  ("DB", 7), // x
  ("DB", 6), // y
];

/// Where the display is on the board, for the tests.
pub const DISPLAY: (i32, i32) = (377, 199);
/// The bus: the column of bit 0's wire (the others follow, 4 apart), and its rows.
const BUS: i32 = 322;
const BUS_ROWS: (i32, i32) = (14, 322);

/// Where the RAM is, and A and the program counter (for the tests).
const RAM: (i32, i32) = (57, 107);
const A: (i32, i32) = (377, 23);
const COUNTER: (i32, i32) = (235, 23);

/// Put other bytes in the RAM of a computer that has not run yet.
pub fn load(img: &mut RgbaImage, bytes: &[u8]) {
  crate::doc::paste(img, &ram_holding(bytes), RAM.0 as i64, RAM.1 as i64);
}

/// The computer with a program in its RAM.
pub fn computer(program: &[Line]) -> RgbaImage {
  let mut b = Board::new(616, 466);
  // Left of the bus: the clock, the program counter, memory, the instruction
  let clock = b.place(&stop_clock(32), 21, 15);
  b.label(21, 34, "CLOCK");
  let pc = b.place(&counter(4), COUNTER.0, COUNTER.1);
  b.label(180, 28, "PROGRAM");
  b.label(180, 35, "COUNTER");
  let pc_gate = b.place(&gate(4), 293, 26);
  let mar = b.place(&register(4), 27, 107);
  b.label(9, 93, "ADDRESS");
  let ram = b.place(&ram_holding(&assemble(program)), RAM.0, RAM.1);
  b.label(57, 100, "RAM");
  let ram_gate = b.place(&gate(8), 297, 137);
  let ir = b.place(&instruction_register(), 281, 245);
  b.label(209, 262, "INSTRUCTION");
  // Right of it: A, the adder with B on top, the flags, and the output
  let a = b.place(&register(8), A.0, A.1);
  b.label(377, 64, "A");
  let a_gate = b.place_flipped(&gate(8), 363, 75);
  let add = b.place(&add_sub(8), 431, 75);
  b.label(431, 121, "ADD / SUBTRACT");
  let b_reg = b.place_turned(&register(8), 431, 33);
  b.label(472, 35, "B");
  let sum_gate = b.place_flipped(&gate(8), 363, 129);
  let fl = b.place(&flags(), 507, 78);
  b.label(527, 100, "FLAGS");
  let out = b.place(&large_byte_display(), DISPLAY.0, DISPLAY.1);
  b.label(DISPLAY.0, DISPLAY.1 - 7, "OUTPUT");
  // Under everything: what to do when
  let phases = b.place(&sequencer(PHASES), 141, 287);
  b.label(102, 300, "PHASES");
  let codes = b.place(&decoder(), 165, 289);
  b.label(214, 282, "DECODER");
  let control = b.place(&control_unit(), 161, 335);
  b.label(161, 335 + control_unit().height() as i32 + 3, "CONTROL");

  let pin_in = |name: &str| control.pin(control_in_pin(name), 0);
  let line = |name: &str| control.pin(control_out_pin(name), control_unit().height() as usize - 1);
  let (write, next) = (clock.pin(50, CLOCK_WRITE_PIN), clock.pin(50, CLOCK_NEXT_PIN));

  // The bus
  let (pc_out, ir_out) = (pc_gate.side(5, GATE_PIN, 4), ir.side(14, REGISTER_PIN, 8));
  let on_bus: [Vec<Pin>; 7] = [ram_gate.side(5, GATE_PIN, 8), a_gate.side(5, GATE_PIN, 8), sum_gate.side(5, GATE_PIN, 8), a.side(0, REGISTER_PIN, 8), b_reg.side(0, REGISTER_PIN, 8), ir.side(0, REGISTER_PIN, 8), ram.side(0, RAM_DATA_PIN, 8)];
  let shown = out.side(0, REGISTER_PIN, 8);
  let (to, address) = (pc.side(0, REGISTER_PIN, 4), mar.side(0, REGISTER_PIN, 4));
  for k in 0..8 {
    let mut pins: Vec<Pin> = on_bus.iter().map(|p| p[k]).collect();
    pins.push(shown[k]);
    if k < 4 {
      pins.extend([pc_out[k], ir_out[k], to[k], address[k]]);
    }
    b.trunk(BUS + 4 * k as i32, BUS_ROWS, &pins);
  }
  // Between the parts
  b.bus(&pc.side(36, REGISTER_PIN, 4), &pc_gate.side(0, GATE_PIN, 4));
  b.bus(&mar.side(8, REGISTER_PIN, 4), &ram.side(0, RAM_ADDR_PIN, 4));
  b.bus(&ram.side(225, RAM_DATA_PIN, 8), &ram_gate.side(0, GATE_PIN, 8));
  let (a_out, left, gated) = (a.side(8, REGISTER_PIN, 8), add.side(0, ADD_SUB_PIN, 8), a_gate.side(0, GATE_PIN, 8));
  let (b_out, sum) = (b_reg.side(8, REGISTER_PIN, 8), add.side(41, ADD_SUB_PIN, 8));
  let (sum_in, byte) = (sum_gate.side(0, GATE_PIN, 8), fl.side(0, FLAGS_PIN, 8));
  for k in 0..8 {
    b.wire(&[a_out[k], left[k], gated[k]]);
    b.wire(&[b_out[k], add.pin(add_sub_top_pin(8, k), 0)]);
    b.wire(&[sum[k], sum_in[k], byte[k]]);
  }
  b.wire(&[add.pin(41, ADD_SUB_PIN + 31), fl.pin(0, FLAGS_CARRY_PIN)]);
  // What the control unit sees
  b.wire(&[next, phases.pin(3, 0)]);
  b.wire(&[write, control.pin(0, control_write_pin())]);
  for (t, q) in phases.side(10, REGISTER_PIN, PHASES).into_iter().enumerate() {
    b.wire(&[q, pin_in(&format!("T{t}"))]);
  }
  b.bus(&ir_out[4..], &codes.side(0, RAM_ADDR_PIN, 4));
  for (name, code) in INSTRUCTIONS {
    b.wire(&[codes.pin(decoder_pin(code), 23), pin_in(name)]);
  }
  b.wire(&[fl.pin(16, FLAGS_PIN), pin_in("Z")]);
  b.wire(&[fl.pin(16, FLAGS_PIN + PITCH), pin_in("C")]);
  // And what it does
  for (name, pin) in [
    ("CO", pc_gate.pin(1, 0)),
    ("RO", ram_gate.pin(1, 0)),
    ("IO", ir.pin(INSTRUCTION_ENABLE_PIN, 0)),
    ("AO", a_gate.pin(1, 0)),
    ("EO", sum_gate.pin(1, 0)),
    ("SU", add.pin(0, 2)),
    ("J", pc.pin(1, 0)),
    ("HLT", clock.pin(0, STOP_PIN)),
    ("MI", mar.pin(1, 0)),
    ("II", ir.pin(1, 0)),
    ("AI", a.pin(1, 0)),
    ("BI", b_reg.pin(1, 0)),
    ("OI", out.pin(1, 0)),
    ("RI", ram.pin(0, RAM_WRITE_PIN)),
    ("FI", fl.pin(FLAGS_WRITE_PIN, 0)),
    ("CW", pc.pin(counter_write_pin(4), 0)),
  ] {
    // The display's dot lights when the program has ended
    let dot = (name == "HLT").then(|| out.pin(0, LARGE_DOT_PIN));
    b.wire(&[vec![line(name), pin], dot.into_iter().collect()].concat());
  }
  b.finish()
}

#[cfg(test)]
mod tests {
  use super::*;

  /// The machine in software: what it should do.
  #[derive(Default)]
  struct Model {
    ram: [u8; 16],
    a: u8,
    pc: u8,
    carry: bool,
    zero: bool,
    out: u8,
    halted: bool,
  }

  impl Model {
    fn instruction(&mut self) {
      if self.halted {
        return;
      }
      let i = self.ram[self.pc as usize];
      self.pc = (self.pc + 1) % 16;
      let n = i & 15;
      let m = self.ram[n as usize];
      match i >> 4 {
        1 => self.a = m,
        op @ (2 | 3) => {
          // Subtracting adds the complement and 1, so carry is "no borrow"
          let sum = if op == 2 { self.a as u16 + m as u16 } else { self.a as u16 + (!m) as u16 + 1 };
          self.a = sum as u8;
          self.carry = sum > 255;
          self.zero = self.a == 0;
        }
        4 => self.ram[n as usize] = self.a,
        5 => self.a = n,
        6 => self.pc = n,
        7 if self.carry => self.pc = n,
        8 if self.zero => self.pc = n,
        14 => self.out = self.a,
        15 => self.halted = true,
        _ => {}
      }
    }
  }

  /// Programs of random bytes, which also change themselves as they run, do in
  /// the circuit just what they do in the model, instruction by instruction.
  #[test]
  fn does_what_the_model_does() {
    let mut img = computer(&[]);
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut random = || {
      seed ^= seed << 13;
      seed ^= seed >> 7;
      seed ^= seed << 17;
      (seed >> 32) as u8
    };
    let mut ran = [0; 16];
    for program in 0..24 {
      // Halts end a program early: keep only some
      let ram: [u8; 16] = std::array::from_fn(|_| match random() {
        b if b >> 4 == 15 && random() & 3 != 0 => b & 0x7f,
        b => b,
      });
      load(&mut img, &ram);
      let mut rc = crate::sim::compile(&img);
      let wires = |rc: &reso::ResoCircuit, x: i32, y: i32, bits: i32| -> Vec<usize> {
        (0..bits)
          .map(|k| {
            let region = rc.rm.xy_to_region[x as usize][(y + REGISTER_PIN as i32 + 4 * k) as usize];
            rc.rm.wire_regions.iter().position(|&r| r == region).expect("a wire")
          })
          .collect()
      };
      let (a, pc, out) = (wires(&rc, A.0 + 8, A.1, 8), wires(&rc, COUNTER.0 + 36, COUNTER.1, 4), wires(&rc, DISPLAY.0 + 8, DISPLAY.1, 8));
      let read = |rc: &reso::ResoCircuit, w: &[usize]| -> u8 { w.iter().enumerate().map(|(k, &w)| u8::from(rc.wire_state[w]) << k).sum() };
      let mut model = Model { ram, ..Default::default() };
      for n in 0..40 {
        if !model.halted {
          ran[(model.ram[model.pc as usize] >> 4) as usize] += 1;
        }
        model.instruction();
        (0..32 * PHASES).for_each(|_| rc.iterate());
        let got = (read(&rc, &a), read(&rc, &pc), read(&rc, &out));
        assert_eq!(got, (model.a, model.pc, model.out), "A, counter, output after instruction {n} of program {program}: {ram:02x?}");
      }
    }
    assert!(ran.iter().all(|&n| n > 2), "how often each code ran: {ran:?}");
  }
}
