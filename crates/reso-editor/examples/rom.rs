//! Draws a file as a ROM (`reso_editor::datapath::rom`), such as a CHIP-8 program:
//! `cargo run -p reso-editor --example rom -- program.ch8 rom.png [address]`
//! puts its first byte at the address (hex; CHIP-8 programs go at 200), or at 0.

fn main() {
  let args: Vec<String> = std::env::args().skip(1).collect();
  let [file, out, rest @ ..] = args.as_slice() else {
    eprintln!("usage: rom <file> <out.png> [address in hex]");
    std::process::exit(2);
  };
  let start = rest.first().map_or(0, |a| usize::from_str_radix(a, 16).expect("an address in hex"));
  let program = std::fs::read(file).expect("read the file");
  assert!(start + program.len() <= 4096, "{} bytes at {start:#x} do not fit in 4096", program.len());
  let bytes = [vec![0; start], program].concat();
  let img = reso_editor::datapath::rom(&bytes);
  img.save(out).expect("save the picture");
  println!("{out}: {} bytes, {}x{}", bytes.len(), img.width(), img.height());
}
