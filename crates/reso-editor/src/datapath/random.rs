//! random.rs: Numbers that look random.

use super::*;

/// The row of bit 0's pin.
pub const RANDOM_PIN: usize = GATE_PIN;
/// Steps until the numbers repeat.
pub const RANDOM_PERIOD: usize = (1 << 17) - 1;

/// Random numbers: a new byte on the right at every step, with no inputs.
/// Take one with a register when it is needed.
///
/// A shift register of 17 wires that moves on at every step, down the right
/// column and up the left; what goes in is the 14th XOR the 17th (a linear
/// feedback shift register: x^17 + x^14 + 1, the longest there is for 17). The
/// first 8 wires are the output, so a byte taken 17 or more steps after
/// another shares no bits with it.
pub fn random() -> RgbaImage {
  let mut g = Grid::default();
  let (up, down, y) = (2, 6, RANDOM_PIN);
  // The first 8 wires, top to bottom, and the ninth, across to the left
  for k in 0..8 {
    let y = y + PITCH * k;
    g.across(down..=down + 2, y, if k == 0 { 'O' } else { 'o' });
    g.art(down, y + 1, &["+", "=", "o"]);
  }
  let low = y + PITCH * 7 + 3;
  g.across(up..=down - 1, low, 'o');
  // The other 8, bottom to top
  for m in 0..8 {
    let y = low - PITCH * m;
    g.art(up, y - 3, &["o", "=", "+"]);
    if m < 7 {
      g.put(up, y - 4, 'o');
    }
  }
  // The 14th goes up beside them, and with the 17th into the first
  g.put(up + 1, y + 11, 'o');
  g.down(up + 2, y..=y + 10, 'o');
  g.art(up + 1, y - 2, &["^^=O", "^..O", "+..."]);
  g.finish(down + 3, low + 2, 0)
}

#[cfg(test)]
mod tests {
  use super::super::tests::{port, read};
  use super::*;
  use crate::components::Bench;

  #[test]
  fn random_takes_every_state_before_it_repeats() {
    let mut b = Bench::of(&random());
    let q: Vec<usize> = port(8, RANDOM_PIN, 8).into_iter().map(|p| b.wire(p)).collect();
    // Bit 0 is the sequence; the others are bit 0, 1 to 7 steps late
    let mut s = vec![];
    for t in 0..2 * RANDOM_PERIOD {
      if t % 1000 == 0 {
        let byte = read(&b, &port(8, RANDOM_PIN, 8));
        assert!(t < 8 || (0..8).all(|k| (byte >> k & 1 == 1) == s[t - 1 - k]), "byte at {t}");
      }
      b.rc.iterate();
      s.push(b.rc.wire_state[q[0]]);
    }
    assert!((17..s.len()).all(|t| s[t] == (s[t - 14] ^ s[t - 17])), "the recurrence");
    // 2^17 - 1 is prime, so a sequence of that recurrence that is not all off has that period
    assert!(s[..RANDOM_PERIOD] == s[RANDOM_PERIOD..] && s.contains(&true));
    // As a machine would take them: every 256 steps, each byte about as often
    let mut count = [0usize; 256];
    for i in 0..RANDOM_PERIOD {
      let t = i * 256 % RANDOM_PERIOD;
      count[(0..8).map(|k| usize::from(s[t + 7 - k]) << k).sum::<usize>()] += 1;
    }
    assert!(count.iter().all(|&n| n == 511 || n == 512), "{count:?}");
  }
}
