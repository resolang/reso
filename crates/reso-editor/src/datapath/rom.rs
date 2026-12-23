//! rom.rs: Memory that is drawn, not stored: for a program that does not
//! change itself. A bit takes 16 pixels and no memory cell (the RAM's, 96).

use super::*;

/// The rows of its pins: address bit 0 (left; the others follow), data bit 0 (right).
pub const ROM_ADDR_PIN: usize = RAM_ADDR_PIN;
pub const ROM_DATA_PIN: usize = 24;
/// Bytes in a row: the last hex digit of the address picks one of them.
const COLUMNS: usize = 16;

/// The pictures of the 16 hex digits that every CHIP-8 machine has in memory:
/// five rows each, in the high four bits.
#[rustfmt::skip]
pub const CHIP_8_DIGITS: [u8; 80] = [
  0xf0, 0x90, 0x90, 0x90, 0xf0,  0x20, 0x60, 0x20, 0x20, 0x70,  0xf0, 0x10, 0xf0, 0x80, 0xf0,  0xf0, 0x10, 0xf0, 0x10, 0xf0,
  0x90, 0x90, 0xf0, 0x10, 0x10,  0xf0, 0x80, 0xf0, 0x10, 0xf0,  0xf0, 0x80, 0xf0, 0x90, 0xf0,  0xf0, 0x10, 0x20, 0x40, 0x40,
  0xf0, 0x90, 0xf0, 0x90, 0xf0,  0xf0, 0x90, 0xf0, 0x10, 0xf0,  0xf0, 0x90, 0xf0, 0x90, 0x90,  0xe0, 0x90, 0xe0, 0x90, 0xe0,
  0xf0, 0x80, 0x80, 0x80, 0xf0,  0xe0, 0x90, 0x90, 0x90, 0xe0,  0xf0, 0x80, 0xf0, 0x80, 0xf0,  0xf0, 0x80, 0xf0, 0x80, 0x80,
];

/// ROM with these bytes, from address 0 up: address on the left, data out on
/// the right, always. Its size is the next power of 2, from 32 to 4096 bytes.
///
/// It is laid out as a hex dump: 16 bytes in a row, so the last hex digit of
/// the address is the column, and the rest is the row. In a byte, bit 0 is on
/// the left. A row's line runs across, a bit's line down, and where the bit is
/// 1 an input and an output join the first to the second.
///
/// Five steps:
/// 1. each address bit's complement,
/// 2. for each row, whether any address bit differs from its number,
/// 3. NOT of that: the row's line,
/// 4. the bits of all 16 bytes in the row,
/// 5. AND with the column's line, which `draw_select` makes.
pub fn rom(bytes: &[u8]) -> RgbaImage {
  assert!(bytes.len() <= 4096, "a ROM of at most 4096 bytes");
  let rows = bytes.len().div_ceil(COLUMNS).next_power_of_two().max(2);
  let bits = rows.ilog2() as usize; // of the address, for the row
  const BYTE: usize = 4 * 8 + 4; // columns
  let mut g = Grid::default();
  let line = |j: usize| 4 + 8 * (bits - 1 - j); // each address bit's column; its complement is 4 to the right
  let not = 8 * bits + 4; // the constant 1 for the rows' NOTs
  let byte_x = |c: usize| not + 7 + BYTE * c; // the column's line; its bits' lines follow
  let bit_x = |c: usize, k: usize| byte_x(c) + 4 + 4 * k;
  let width = bit_x(COLUMNS - 1, 7) + 4;
  let pin = |j: usize| ROM_ADDR_PIN + PITCH * j;
  let head = pin(3 + bits) + 4;
  let top = 57; // the first row
  let end = top + PITCH * rows;
  assert!(head + 4 <= top);

  // The columns' lines, and down each the gates to the data out
  let under = draw_select(&mut g, |c| byte_x(c) - 5);
  for c in 0..COLUMNS {
    let x = byte_x(c);
    g.down(x, under..=ROM_DATA_PIN + PITCH * 7 + 3, 's');
    for k in 0..8 {
      let y = ROM_DATA_PIN + PITCH * k;
      g.art(x + 1, y + 1, &[".=", "+&"]);
      // The bit's line comes up, and turns left on the row under the gate
      g.down(bit_x(c, k), y + 5..=end - 1, 's');
      g.put(bit_x(c, k), y + 4, if k < 7 { 's' } else { '+' });
    }
    for k in 0..8 {
      g.across(x + 1..=bit_x(c, k), ROM_DATA_PIN + PITCH * k + 3, 'l');
    }
  }
  for k in 0..8 {
    g.across(byte_x(0) + 2..=width - 1, ROM_DATA_PIN + PITCH * k, 'o');
  }

  // The rest of the address: each bit and its complement go down
  g.art(1, head - 2, &["+=", "LL"]);
  for j in 0..bits {
    let (x, pin) = (line(j), pin(4 + j));
    g.across(0..=x, pin, 'o');
    g.down(x, pin + 1..=head - 2, 'o');
    g.down(x, head - 1..=end - 1, 's');
    g.art(x + 1, head, &["+..", "^=s"]);
    g.down(x + 4, head + 2..=end - 1, 's');
  }
  g.across(3..=not, head - 1, 'L');
  g.down(not, head..=end - 1, 'L');
  for r in 0..rows {
    let y = top + PITCH * r;
    for j in 0..bits {
      let differs = line(j) + if r >> j & 1 == 1 { 4 } else { 0 };
      g.art(differs + 1, y + 1, &[".=", "+="]);
    }
    g.across(6..=not + 1, y, 'o');
    g.art(not + 1, y + 1, &["+^="]);
    g.across(not + 4..=bit_x(COLUMNS - 1, 7) - 2, y + 1, 'o');
    for c in 0..COLUMNS {
      let byte = bytes.get(COLUMNS * r + c).copied().unwrap_or(0);
      for k in (0..8).filter(|k| byte >> k & 1 == 1) {
        g.art(bit_x(c, k) - 2, y + 2, &["+.", "+="]);
      }
    }
  }
  g.finish(width, end + 1, 8)
}

#[cfg(test)]
mod tests {
  use super::super::tests::{hold, port, read};
  use super::*;
  use crate::components::Bench;

  fn check(bytes: &[u8], bits: usize, step: usize) {
    let img = rom(bytes);
    let mut b = Bench::of(&img);
    let before = b.rc.wire_state.clone();
    b.run(&[], 6);
    assert_eq!(b.rc.wire_state, before, "starts settled");
    let (address, data) = (port(0, ROM_ADDR_PIN, bits), port(img.width() as usize - 1, ROM_DATA_PIN, 8));
    for pin in &address {
      let group = b.rc.wg.wire_to_group[b.wire(*pin)];
      assert!(b.rc.wg.group_to_wires[group].iter().all(|&w| b.rc.im.wire_inc_outputs[w].is_empty()), "the address is an input");
    }
    // Up, and by leaps, so that every address bit changes in both directions
    let size = 1 << bits;
    for a in (0..size).step_by(step).chain((0..size).step_by(step).map(|a| (a * 0x9d + 0x35) % size)) {
      b.run(&hold(&address, a), 5);
      assert_eq!(read(&b, &data), usize::from(bytes.get(a).copied().unwrap_or(0)), "at {a:#x} of {size}");
    }
  }

  #[test]
  fn rom_reads_every_byte() {
    let bytes: Vec<u8> = (0..512u32).map(|a| (a.wrapping_mul(2654435769) >> 24) as u8).collect();
    check(&bytes[..32], 5, 1);
    check(&bytes[..100], 7, 1);
    check(&bytes, 9, 1);
    check(&[0xff; 64], 6, 1);
    check(&CHIP_8_DIGITS, 7, 1);
  }

  #[test]
  fn rom_of_4096_bytes() {
    let bytes: Vec<u8> = (0..4096u32).map(|a| (a.wrapping_mul(2654435769) >> 24) as u8).collect();
    check(&bytes, 12, 61);
  }
}
