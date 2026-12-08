//! animate.rs: Record a simulation as an animated GIF.
//!
//! Example:
//! ```no_run
//! # use reso::*;
//! let mut rc = ResoCircuit::from(ReselBoard::from(
//!   load_image_from_filename("./src/testing/demo_all_features.png").unwrap()
//! ));
//! let file = std::fs::File::create("demo.gif").unwrap();
//! simulate_to_gif(&mut rc, 12, file, GifOptions { delay_ms: 200, scale: 8 }).unwrap();
//! ```
//!
//! Frame 0 is the circuit's image before simulating, then one frame per
//! iteration. The GIF loops forever. Reso images use at most a few colors,
//! so GIF frames keep exact pixel colors (no dithering or quantization).

use std::io::Write;

use image::{
  Delay, Frame, ImageError, ImageResult, RgbaImage,
  codecs::gif::{GifEncoder, Repeat},
  error::{ParameterError, ParameterErrorKind},
  imageops::{self, FilterType},
};

use crate::resocircuit::{ResoCircuit};

/// Options for GIF output
#[derive(Debug, Clone, Copy)]
pub struct GifOptions {
  /// Time per frame, in milliseconds. (GIF stores this in 10ms units.)
  pub delay_ms: u32,
  /// Integer upscale factor (nearest neighbor), so pixel art stays crisp
  pub scale: u32,
}

impl Default for GifOptions {
  fn default() -> Self {
    GifOptions { delay_ms: 100, scale: 1 }
  }
}

/// Incrementally writes frames of a ResoCircuit to a GIF.
/// Frames are encoded as they are pushed, so long simulations
/// don't hold every frame in memory.
pub struct GifRecorder<W: Write> {
  encoder: GifEncoder<W>,
  options: GifOptions,
}

impl<W: Write> GifRecorder<W> {
  pub fn new(writer: W, options: GifOptions) -> ImageResult<Self> {
    if options.scale == 0 {
      return Err(parameter_error("GIF scale must be at least 1"))
    }
    let mut encoder = GifEncoder::new(writer);
    encoder.set_repeat(Repeat::Infinite)?;
    Ok(GifRecorder { encoder, options })
  }

  /// Encode the circuit's current image as the next frame.
  /// Call `rc.update_pixels()` first so the image reflects the wire state.
  pub fn push(&mut self, rc: &ResoCircuit) -> ImageResult<()> {
    let image = rc.get_image()
      .ok_or_else(|| parameter_error("ResoCircuit has no image to record"))?;
    let frame = Frame::from_parts(
      scale_image(image.to_rgba8(), self.options.scale),
      0, 0,
      Delay::from_numer_denom_ms(self.options.delay_ms, 1),
    );
    self.encoder.encode_frame(frame)
  }
}

/// Simulate `numiter` iterations, writing `numiter + 1` frames (including
/// the starting image) as a looping GIF to `writer`.
/// (The CLI uses `GifRecorder` directly, to also write PNG frames.)
#[allow(dead_code)]
pub fn simulate_to_gif<W: Write>(
  rc: &mut ResoCircuit,
  numiter: usize,
  writer: W,
  options: GifOptions,
) -> ImageResult<()> {
  let mut recorder = GifRecorder::new(writer, options)?;
  recorder.push(rc)?;
  for _ in 0..numiter {
    rc.iterate();
    rc.update_pixels();
    recorder.push(rc)?;
  }
  Ok(())
}

/// Nearest-neighbor integer upscale
fn scale_image(image: RgbaImage, scale: u32) -> RgbaImage {
  if scale == 1 { return image }
  let (w, h) = image.dimensions();
  imageops::resize(&image, w * scale, h * scale, FilterType::Nearest)
}

fn parameter_error(message: &str) -> ImageError {
  ImageError::Parameter(ParameterError::from_kind(
    ParameterErrorKind::Generic(message.to_string())
  ))
}

#[cfg(test)]
mod animate_tests {
  use super::*;
  use image::{AnimationDecoder, codecs::gif::GifDecoder};
  use crate::reselboard::{ReselBoard, ascii_to_reselboard, load_image_from_filename};

  const DEMO: &str = "./src/testing/demo_all_features.png";

  fn demo_circuit() -> ResoCircuit {
    ResoCircuit::from(ReselBoard::from(load_image_from_filename(DEMO).unwrap()))
  }

  fn decode(bytes: &[u8]) -> Vec<Frame> {
    GifDecoder::new(std::io::Cursor::new(bytes)).unwrap().into_frames().collect_frames().unwrap()
  }

  #[test]
  fn test_gif_frames_match_simulation() {
    let numiter = 6;
    let mut bytes: Vec<u8> = vec![];
    simulate_to_gif(&mut demo_circuit(), numiter, &mut bytes, GifOptions::default()).unwrap();
    let frames = decode(&bytes);
    assert_eq!(frames.len(), numiter + 1);

    // Each frame is pixel-exact with the circuit image at that step
    let mut rc = demo_circuit();
    for (tt, frame) in frames.iter().enumerate() {
      if tt > 0 { rc.iterate(); rc.update_pixels(); }
      assert_eq!(*frame.buffer(), rc.get_image().unwrap().to_rgba8(), "frame {}", tt);
      assert_eq!(frame.delay().numer_denom_ms(), (100, 1));
    }
  }

  #[test]
  fn test_gif_scale_and_delay() {
    let mut bytes: Vec<u8> = vec![];
    let options = GifOptions { delay_ms: 250, scale: 4 };
    simulate_to_gif(&mut demo_circuit(), 2, &mut bytes, options).unwrap();
    let frames = decode(&bytes);

    let mut rc = demo_circuit();
    let small = rc.get_image().unwrap().to_rgba8();
    let (w, h) = small.dimensions();
    assert_eq!(frames.len(), 3);
    assert_eq!(frames[0].buffer().dimensions(), (w * 4, h * 4));
    assert_eq!(frames[0].delay().numer_denom_ms(), (250, 1));

    // Every 4x4 block is one source pixel
    rc.iterate(); rc.update_pixels();
    let small_1 = rc.get_image().unwrap().to_rgba8();
    for (x, y, pixel) in frames[1].buffer().enumerate_pixels() {
      assert_eq!(pixel, small_1.get_pixel(x / 4, y / 4));
    }
  }

  #[test]
  fn test_gif_zero_iterations() {
    // Just the starting image
    let mut bytes: Vec<u8> = vec![];
    simulate_to_gif(&mut demo_circuit(), 0, &mut bytes, GifOptions::default()).unwrap();
    assert_eq!(decode(&bytes).len(), 1);
  }

  #[test]
  fn test_gif_errors() {
    // No image to record
    let mut rc = ResoCircuit::from(ascii_to_reselboard(&[".O+=o."]));
    assert!(simulate_to_gif(&mut rc, 1, vec![], GifOptions::default()).is_err());
    // Zero scale
    let options = GifOptions { delay_ms: 100, scale: 0 };
    assert!(simulate_to_gif(&mut demo_circuit(), 1, vec![], options).is_err());
  }
}

// eof
