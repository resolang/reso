//! app.rs: The Reso editor UI (egui/eframe).

use base64::Engine as _;
use eframe::egui::{self, Color32, Key, Margin, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, Vec2};
use image::{Rgba, RgbaImage};
use reso::{Resel, ResoCircuit};

use crate::components::{self, Component, WireMap};
use crate::doc::{self, Px, WireColor, EMPTY};
use crate::gesture;
use crate::history::History;
use crate::recent;
use crate::i18n::tr;
use crate::tr;
use crate::io::{self, Inbox};
use crate::layer::{Held, Kind, Layer};
use crate::outline::{self, Outline};
use crate::sim::{self, Selection, Stats};
use crate::theme::{self, Backdrop, Edge, Icon};

const KEY_DOC: &str = "reso-editor/doc";
const KEY_NAME: &str = "reso-editor/name";
const KEY_SETTINGS: &str = "reso-editor/settings";
/// "1" when the autosaved board has changes not saved to a file
const KEY_UNSAVED: &str = "reso-editor/unsaved";
/// The last few boards left behind (File > Recent), see `recent.rs`
const KEY_RECENT: &str = "reso-editor/recent";
/// The user's own components, see `components.rs`
const KEY_COMPONENTS: &str = "reso-editor/components";

/// Example circuits bundled with the editor: (name, PNG bytes)
pub const EXAMPLES: &[(&str, &[u8])] = &[
  ("demo_all_features", include_bytes!("../../reso/src/testing/demo_all_features.png")),
  ("reso_logo", include_bytes!("../../../reso_logo.png")),
  ("half_adder", include_bytes!("../../reso/src/testing/test_half_adder.png")),
  ("crossing", include_bytes!("../../reso/src/testing/test_crossing.png")),
  ("seven_segment", include_bytes!("../../../examples/seven_segment/seven_segment.png")),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
  Cursor,
  Select,
  Pencil,
  Eraser,
  Eyedropper,
  Line,
  Fill,
  /// Rectangle or ellipse (`shape_ellipse`)
  Shape,
}

impl Tool {
  /// In the order of the tool grid, two per row
  const ALL: [Tool; 8] = [Tool::Cursor, Tool::Select, Tool::Pencil, Tool::Eraser, Tool::Line, Tool::Shape, Tool::Fill, Tool::Eyedropper];

  fn label(self) -> String {
    tr(match self {
      Tool::Cursor => "tool-cursor",
      Tool::Select => "tool-select",
      Tool::Pencil => "tool-pencil",
      Tool::Eraser => "tool-eraser",
      Tool::Eyedropper => "tool-eyedropper",
      Tool::Line => "tool-line",
      Tool::Fill => "tool-fill",
      Tool::Shape => "tool-shape",
    })
  }

  fn icon(self) -> Icon {
    match self {
      Tool::Cursor => Icon::Cursor,
      Tool::Select => Icon::Select,
      Tool::Pencil => Icon::Pencil,
      Tool::Eraser => Icon::Eraser,
      Tool::Eyedropper => Icon::Eyedropper,
      Tool::Line => Icon::Line,
      Tool::Fill => Icon::Fill,
      Tool::Shape => Icon::Rect,
    }
  }

  /// Its keyboard shortcut (shown on its button)
  fn key(self) -> Key {
    match self {
      Tool::Cursor => Key::V,
      Tool::Select => Key::M,
      Tool::Pencil => Key::B,
      Tool::Eraser => Key::E,
      Tool::Eyedropper => Key::I,
      Tool::Line => Key::L,
      Tool::Fill => Key::F,
      Tool::Shape => Key::R,
    }
  }

  /// Its name and shortcut, for tooltips
  fn tooltip(self) -> String {
    tr!("tool-tooltip", tool = self.label(), key = key_name(self.key()))
  }

  /// Pencil, Eraser and Line draw with a brush size
  fn has_brush(self) -> bool {
    matches!(self, Tool::Pencil | Tool::Eraser | Tool::Line)
  }

  /// Pencil and Eraser draw as the pointer moves
  fn is_freehand(self) -> bool {
    matches!(self, Tool::Pencil | Tool::Eraser)
  }

  /// Shapes draw outlined or filled
  fn has_fill(self) -> bool {
    self.is_shape()
  }

  /// Shape: dragged out from a corner (or the center, with Cmd)
  fn is_shape(self) -> bool {
    self == Tool::Shape
  }

  /// What the tool does, shown under the tools and on hover; empty for none
  fn help(self) -> String {
    match self {
      Tool::Cursor => tr("tool-cursor-help"),
      Tool::Select => tr("tool-select-help"),
      Tool::Pencil => tr("tool-pencil-help"),
      Tool::Eraser => tr("tool-eraser-help"),
      Tool::Eyedropper => tr("tool-eyedropper-help"),
      Tool::Line => tr("tool-line-help"),
      Tool::Fill => tr("tool-fill-help"),
      Tool::Shape => tr("tool-shape-help"),
    }
  }
}

/// A drag in progress on the canvas
struct Drag {
  secondary: bool,
  start: (i64, i64),
  last: (i64, i64),
  /// Image before the drag, for undo (drawing tools only)
  before: Option<RgbaImage>,
  /// The stroke changed a pixel (so it needs an undo step)
  drew: bool,
}

/// A Cursor drag that moves the selection (or the paste just placed)
struct MoveDrag {
  before: RgbaImage,
  /// The selection before it, to put back
  held: Held,
  /// The layer where the drag started
  from: Layer,
  start: (i64, i64),
  offset: (i64, i64),
}

struct GifDialog {
  steps: usize,
  delay_ms: u32,
  scale: u32,
}

pub struct EditorApp {
  img: RgbaImage,
  name: String,
  history: History,
  /// Bumped on any pixel change (including simulation), to refresh the texture
  img_gen: u64,
  /// Bumped on user edits, which may change the circuit's topology
  edit_gen: u64,

  tool: Tool,
  primary: Px,
  secondary: Px,
  /// The "other" (off-palette, decoration) color in the palette
  custom: Px,
  /// Off-palette colors drawn with or picked up lately, newest first (at most RECENT_COLORS)
  recent_colors: Vec<Px>,
  /// Earlier status messages, newest last (at most MESSAGE_LOG)
  message_log: Vec<String>,
  /// Shape draws filled shapes
  rect_filled: bool,
  /// Shape draws ellipses (else rectangles)
  shape_ellipse: bool,
  /// What the Eraser's right button erases to (black, the Empty pixel, by default)
  eraser_bg: Px,
  /// Fill a whole region (as the simulation sees it), not touching pixels;
  /// Shift flips it for one click
  fill_region: bool,
  /// Pencil, Eraser and Line width in pixels, 1..=doc::MAX_BRUSH
  brush: u32,
  /// Pencil, Eraser and Line draw round (else square)
  brush_round: bool,

  // View
  zoom: f32,
  pan: Vec2,
  fit_pending: bool,
  show_grid: bool,
  show_wrap: bool,
  /// Side panel collapsed to a thin column of icon and swatch buttons
  side_collapsed: bool,
  /// Touch screens: two-finger tap undoes, three-finger tap redoes
  finger_taps: bool,
  taps: gesture::Taps,
  texture: Option<TextureHandle>,
  tex_gen: u64,
  /// The selected region's outline, made when first drawn
  sel_outline: Option<Outline>,
  /// The outline of what a Cursor click would select, keyed by compile and
  /// region (or wire group), so it is made again only when either changes
  hover_outline: Option<HoverOutline>,
  /// Symbols on node pixels (+ & ^ =) when zoomed in
  show_glyphs: bool,
  /// The ASCII characters on the palette keys easy to read, not faint
  bold_ascii: bool,
  /// Which segments of the status bar show (View > Status bar)
  status: StatusParts,
  hover: Option<(i64, i64)>,
  /// Where the board was drawn last frame (screen coordinates)
  last_img_rect: Rect,
  /// The canvas area last frame (keyboard and button zoom keep its center still)
  last_canvas: Rect,
  /// Show the minimap when the board is bigger than the window
  show_minimap: bool,

  // Canvas interaction
  drag: Option<Drag>,
  move_drag: Option<MoveDrag>,
  /// Whether the board fits in a share link, and the `edit_gen` this is of
  share_fits: Option<(u64, bool)>,
  /// The selection or paste, once moved, turned or placed: it floats over
  /// the board until a click off it or any other edit sets it down
  layer: Option<Layer>,
  /// The current Cursor drag pans the view (it didn't start on the selection)
  cursor_pan: bool,
  sel_rect: Option<((i64, i64), (i64, i64))>,
  clipboard: Option<RgbaImage>,
  /// The clipboard is a region: only its pixels, not the `CLEAR` ones around them
  clipboard_shape: bool,
  /// What a paste places while `pasting`: the clipboard, or a component
  paste_img: Option<RgbaImage>,
  /// `paste_img` is a region, as `clipboard_shape`
  paste_shape: bool,
  paste_texture: Option<TextureHandle>,
  /// The pixel the paste was last shown over: it stays there while the
  /// pointer is off the board (on the turn bar, say)
  paste_at: Option<(i64, i64)>,
  /// The paste is a component (its name): turning it turns the components
  /// picked next, and placing it on a board too small offers a bigger one
  paste_from_component: Option<String>,
  /// Gray checks, repeated under the board where its pixels are see-through
  checks: Option<TextureHandle>,
  pasting: bool,
  /// How many steps "Run" takes at once
  run_n: u32,
  /// Arrow-key nudges of the paste preview, from where the pointer puts it
  paste_nudge: (i64, i64),
  region_anchor: Option<(usize, usize)>,
  /// After moving a region selection: the pixels moved, which stay the
  /// selection even if they now touch (and merge with) other regions
  moved_xys: Option<Vec<(usize, usize)>>,
  region_sel: Option<Selection>,
  /// A selection of any pixels (from Edit > Invert selection): drawn as an
  /// outline; Delete clears it, Shift+arrows move it, Invert turns it back
  sel_mask: Option<Vec<(usize, usize)>>,

  // Circuit and simulation
  rc: Option<ResoCircuit>,
  /// Counts compiles, so caches of the compiled regions know when to go
  compile_gen: u64,
  compiled_edit_gen: u64,
  stats: Stats,
  live: bool,
  running: bool,
  run_start: Option<RgbaImage>,
  /// The board had no unsaved changes when the run started (and no file was saved since)
  run_start_clean: bool,
  steps: u64,
  speed: f32,
  step_acc: f64,
  last_time: Option<f64>,

  // Dialogs and messages
  new_dialog: Option<(u32, u32)>,
  resize_dialog: Option<(u32, u32)>,
  /// Board > Tile: (columns, rows)
  tile_dialog: Option<(u32, u32)>,
  /// Light, dark, or follow the system
  theme_pref: egui::ThemePreference,
  /// The family of colors: Aqua, Chrome or OLED
  look: theme::Look,
  /// Recent (time, steps) samples while running, for the measured rate
  rate_samples: std::collections::VecDeque<(f64, u64)>,
  /// Earlier states of this run, for stepping back: (steps, image, edit_gen)
  run_back: std::collections::VecDeque<(u64, RgbaImage, u64)>,
  /// Wire groups to watch, by a pixel in each: the run pauses when one changes
  watches: Vec<(usize, usize)>,
  gif_dialog: Option<GifDialog>,
  show_help: bool,
  url_dialog: Option<String>,
  /// A dropped image waiting for "Open dropped image?": (file name, image)
  drop_dialog: Option<(String, RgbaImage)>,
  /// A component dropped on a board too small for it, waiting for "Expand
  /// the board?": (name, pixels, where it was dropped)
  expand_dialog: Option<(String, RgbaImage, (i64, i64))>,
  inbox: Inbox,
  /// Files dropped on the window, read but not yet decoded
  drop_inbox: Inbox,
  message: String,
  /// Boards left behind, for File > Recent
  recent: recent::Recent,
  /// Small pictures of the boards in File > Examples and Recent, by key
  /// ("example:<i>", or "recent:<hash of the PNG>"); None if it would not decode
  thumbs: std::collections::HashMap<String, Option<TextureHandle>>,

  // Components (the panel on the right)
  show_components: bool,
  builtin_components: Vec<Component>,
  /// The user's own components, kept with the settings
  custom_components: Vec<Component>,
  /// Custom components changed since last written to storage
  components_dirty: bool,
  /// Bumped when the custom components change, so their pictures are made again
  components_gen: u64,
  component_search: String,
  /// What the wire colors of placed components become
  component_wires: WireMap,
  /// How placed components are turned (the last one picked was turned so)
  component_orient: components::Orient,
  /// Component files being imported, waiting to be read
  component_inbox: Inbox,
  component_dialog: Option<ComponentDialog>,
  /// No saved setting says whether the components panel shows: decide by the window's width
  components_auto: bool,
  /// The message as last shown, and when it changed (its light fades from then)
  message_seen: String,
  message_at: f64,
  saved_gen: u64,
  /// The last autosave did not fit in the browser's storage
  autosave_failed: bool,
  /// `edit_gen` when the board was last opened or saved to a file: unsaved changes when it differs
  file_gen: u64,
  /// The window title last set, to set it only when it changes
  title: String,
  themed: bool,
}

impl EditorApp {
  pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
    let mut app = Self::with_storage(cc.storage);
    // Open a circuit given as `?src=<url>` (web) or a path/URL argument (native)
    #[cfg(target_arch = "wasm32")]
    let src = io::query_param("src");
    #[cfg(not(target_arch = "wasm32"))]
    let src = std::env::args().nth(1);
    if let Some(src) = src.filter(|s| !s.is_empty()) {
      app.open_url(&src, &cc.egui_ctx);
    }
    // A shared board in the link: `#png=...`, optionally with `&name=...`
    if let Some(value) = io::page_param("png") {
      let name = io::page_param("name").filter(|n| !n.is_empty()).unwrap_or_else(|| tr("file-shared"));
      app.inbox.lock().unwrap().push((name, io::decode_share(&value)));
      io::clear_fragment();
    }
    app
  }

  /// Put a link with the whole board in it on the clipboard (web only; small boards only).
  fn copy_share_link(&mut self, ctx: &egui::Context) {
    let Some(page) = io::page_url() else {
      self.message = tr("msg-share-web-only");
      return;
    };
    self.message = match doc::encode_png(&self.img).map(|png| io::share_fragment(&png, &self.name)) {
      Ok(Some(frag)) => {
        ctx.copy_text(format!("{page}#{frag}"));
        tr("msg-share-copied")
      }
      Ok(None) => tr("msg-share-too-big"),
      Err(e) => tr!("msg-share-failed", error = e),
    };
  }

  fn open_url(&mut self, url: &str, ctx: &egui::Context) {
    self.message = tr!("msg-opening", name = io::name_from_url(url));
    io::fetch_url(url, self.inbox.clone(), ctx.clone());
  }

  /// Whether the board is small enough for a share link (as of the last edit).
  fn fits_share_link(&mut self) -> bool {
    match self.share_fits {
      Some((gen, fits)) if gen == self.edit_gen => fits,
      _ => {
        let fits = self.img.as_raw().len() <= io::SHARE_MAX_RAW && doc::encode_png(&self.img).is_ok_and(|png| io::share_fragment(&png, "").is_some());
        self.share_fits = Some((self.edit_gen, fits));
        fits
      }
    }
  }

  /// Move the selection (or the whole board) by one step, wrapping. Recompiles.
  fn nudge(&mut self, dx: i64, dy: i64) {
    let held = self.held();
    if self.lift() {
      self.change_layer(held, None, |l| l.at = (l.at.0 + dx, l.at.1 + dy));
      return;
    }
    self.transform(|img| doc::shift(img, dx, dy));
    let to = doc::moved_pixels(&self.img, &self.watches, dx, dy);
    self.set_watches(to);
  }

  /// Change the watches as part of the last undo step.
  fn set_watches(&mut self, to: Vec<(usize, usize)>) {
    if to != self.watches {
      self.history.note_watches(std::mem::replace(&mut self.watches, to));
    }
  }

  /// Flip or turn what is in hand: the paste being placed, else the selection,
  /// else the whole board.
  fn turn_in_hand(&mut self, turn: doc::Turn) {
    if self.pasting {
      if let Some(img) = &self.paste_img {
        self.paste_img = Some(doc::turn_image(img, turn));
        self.paste_texture = None;
        // A component keeps the turn for the next one picked
        if self.paste_from_component.is_some() {
          self.component_orient = self.component_orient.then(turn);
        }
      }
      return;
    }
    self.turn(turn);
  }

  /// The floating layer, if it still floats: nothing else edited since, and
  /// it is still what is selected
  fn layer_live(&self) -> Option<&Layer> {
    self.layer.as_ref().filter(|l| {
      l.gen == self.edit_gen
        && match (l.kind, self.sel_rect) {
          (Kind::Rect, rect) => rect == Some(l.rect()),
          (Kind::Pixels, None) => self.region_anchor.is_none() && self.sel_mask.as_ref().is_some_and(|m| l.is_at(m)),
          (Kind::Region(_), None) => self.region_anchor.is_some() && self.moved_xys.as_ref().is_some_and(|m| l.is_at(m)),
          _ => false,
        }
    })
  }

  /// The selection as it is now, with its layer (brought up to date if the
  /// circuit ran since it was drawn) if it floats
  fn held(&mut self) -> Held {
    if self.layer_live().is_none() {
      self.layer = None;
    }
    if let Some(l) = self.layer.as_mut().filter(|l| l.img_gen != self.img_gen) {
      l.sync(&self.img);
      l.img_gen = self.img_gen;
    }
    Held {
      sel_rect: self.sel_rect,
      sel_mask: self.sel_mask.clone(),
      region_anchor: self.region_anchor,
      moved_xys: self.moved_xys.clone(),
      layer: self.layer.clone(),
    }
  }

  /// Put a selection back, with the board as it was then. Compile after it.
  fn set_held(&mut self, held: Held) {
    self.sel_rect = held.sel_rect;
    self.sel_mask = held.sel_mask;
    self.region_anchor = held.region_anchor;
    self.moved_xys = held.moved_xys;
    self.sel_outline = None;
    self.layer = held.layer;
    self.stamp_layer();
  }

  /// The layer is on the board as it is now
  fn stamp_layer(&mut self) {
    if let Some(l) = self.layer.as_mut() {
      (l.gen, l.img_gen) = (self.edit_gen, self.img_gen);
    }
  }

  /// Make the selection float, if it does not yet (call `held` first). False
  /// if nothing is selected.
  fn lift(&mut self) -> bool {
    if self.layer.is_some() {
      return true;
    }
    let mut l = if let Some(rect) = self.sel_rect {
      Layer::lift_rect(&self.img, rect)
    } else if let (Some(sel), Some(anchor)) = (&self.region_sel, self.region_anchor) {
      let clicked = sel.xys.iter().position(|&p| p == anchor).unwrap_or(0);
      Layer::lift_pixels(&self.img, &sel.xys, Kind::Region(clicked))
    } else if let Some(m) = self.sel_mask.as_ref().filter(|m| !m.is_empty()) {
      Layer::lift_pixels(&self.img, m, Kind::Pixels)
    } else {
      return false;
    };
    l.find_under(&self.watches);
    self.layer = Some(l);
    self.stamp_layer();
    self.select_layer();
    true
  }

  /// Select what floats, where it is.
  fn select_layer(&mut self) {
    let Some(l) = &self.layer else { return };
    match l.kind {
      Kind::Rect => self.sel_rect = Some(l.rect()),
      Kind::Pixels => self.sel_mask = Some(l.xys()),
      Kind::Region(clicked) => {
        let xys = l.xys();
        self.region_anchor = xys.get(clicked).copied();
        if let Some(sel) = self.region_sel.as_mut() {
          sel.xys = xys.clone();
        }
        self.moved_xys = Some(xys);
      }
    }
    self.sel_outline = None;
  }

  /// Draw the layer again, after it moved or turned.
  fn redraw_layer(&mut self) {
    let Some(l) = self.layer.as_mut() else { return };
    l.at = doc::wrap_point(&l.base, l.at);
    self.img = l.draw();
    self.after_edit();
    self.stamp_layer();
    self.select_layer();
  }

  /// Move or turn the layer, as one undo step. `held` is the selection before
  /// it was lifted.
  fn change_layer(&mut self, held: Held, turn: Option<doc::Turn>, f: impl FnOnce(&mut Layer)) {
    let Some(l) = self.layer.as_mut() else { return };
    let was = l.clone();
    f(l);
    let before = self.img.clone();
    self.redraw_layer();
    self.layer_step(before, held, &was, turn);
  }

  /// The layer went from where `was` is: record the undo step, take its
  /// watches along, and recompile.
  fn layer_step(&mut self, before: RgbaImage, held: Held, was: &Layer, turn: Option<doc::Turn>) {
    let Some(l) = self.layer.as_mut() else { return };
    // (A paste's undo step is its placing, unless that changed nothing)
    if l.steps || !l.undoable {
      self.history.push(before);
      self.history.note_held(held);
      l.undoable = true;
    }
    let watches = l.carry_watches(was, turn, &self.watches);
    self.set_watches(watches);
    self.compile();
  }

  /// Start floating `img`, just put on `base` at `at` (already drawn, with an
  /// undo step if `undoable`). `shape`: its `CLEAR` pixels are not part of it.
  fn float_placed(&mut self, base: RgbaImage, img: RgbaImage, at: (i64, i64), shape: bool, undoable: bool) {
    self.region_sel = None;
    self.region_anchor = None;
    self.moved_xys = None;
    self.sel_mask = None;
    self.tool = Tool::Cursor;
    let mut l = Layer::placed(base, img, at, shape);
    (l.undoable, l.under) = (undoable, self.watches.clone());
    self.layer = Some(l);
    self.stamp_layer();
    self.select_layer();
  }

  /// Recolor the selected wires. If they float, they go on floating.
  fn recolor_selected(&mut self, xys: &[(usize, usize)], color: WireColor) {
    let held = self.held();
    if self.edit(|img| doc::recolor_wires(img, xys, color)) && self.layer.is_some() {
      self.history.note_held(held);
      if let Some(l) = self.layer.as_mut() {
        l.read(&self.img);
      }
      self.stamp_layer();
    }
  }

  /// Flip or turn the selection (or the whole board) about its center. Recompiles.
  fn turn(&mut self, turn: doc::Turn) {
    let (w, h) = (self.img.width() as i64, self.img.height() as i64);
    // All of the board selected: turn the board, which may change its shape
    let whole = self.sel_rect.is_some_and(|(a, b)| {
      let (x0, y0, x1, y1) = doc::rect_bounds(a, b);
      x1 - x0 + 1 >= w && y1 - y0 + 1 >= h
    });
    let held = self.held();
    if !whole && self.lift() {
      if self.layer.clone().is_some_and(|mut l| l.turn(turn)) {
        self.change_layer(held, Some(turn), |l| {
          l.turn(turn);
        });
      } else {
        self.message = tr("msg-turn-too-big");
        self.set_held(held);
        self.compile();
      }
      return;
    }
    self.transform(|img| doc::turn_image(img, turn));
    let turned = |&(x, y): &(usize, usize)| {
      let (x, y) = turn.point((x as i64, y as i64), w, h);
      (x.max(0) as usize, y.max(0) as usize)
    };
    self.set_watches(self.watches.iter().map(turned).collect());
    if self.sel_rect.is_some() {
      let (w, h) = self.img.dimensions();
      self.sel_rect = Some(((0, 0), (w as i64 - 1, h as i64 - 1)));
    }
    if (self.img.width() as i64, self.img.height() as i64) != (w, h) {
      self.fit_pending = true;
    }
  }

  fn with_storage(storage: Option<&dyn eframe::Storage>) -> Self {
    let mut app = EditorApp {
      img: doc::blank(1, 1),
      name: String::new(),
      history: History::default(),
      img_gen: 1,
      edit_gen: 1,
      tool: Tool::Pencil,
      primary: doc::px_of(Resel::WireOrangeOff),
      secondary: EMPTY,
      custom: Rgba([0x8a, 0x6f, 0xb0, 0xff]),
      recent_colors: Vec::new(),
      message_log: Vec::new(),
      rect_filled: false,
      fill_region: false,
      shape_ellipse: false,
      eraser_bg: EMPTY,
      brush: 1,
      brush_round: false,
      zoom: 8.0,
      pan: Vec2::ZERO,
      fit_pending: true,
      show_grid: true,
      show_wrap: false,
      side_collapsed: false,
      finger_taps: true,
      taps: gesture::Taps::default(),
      texture: None,
      tex_gen: 0,
      sel_outline: None,
      hover_outline: None,
      show_glyphs: true,
      bold_ascii: false,
      status: StatusParts::default(),
      hover: None,
      last_img_rect: Rect::NOTHING,
      last_canvas: Rect::NOTHING,
      show_minimap: true,
      drag: None,
      move_drag: None,
      layer: None,
      share_fits: None,
      cursor_pan: false,
      sel_rect: None,
      clipboard: None,
      clipboard_shape: false,
      paste_img: None,
      paste_shape: false,
      paste_texture: None,
      paste_at: None,
      paste_from_component: None,
      checks: None,
      pasting: false,
      paste_nudge: (0, 0),
      run_n: 10,
      region_anchor: None,
      moved_xys: None,
      region_sel: None,
      sel_mask: None,
      rc: None,
      compile_gen: 0,
      compiled_edit_gen: 0,
      stats: Stats::default(),
      live: true,
      running: false,
      run_start: None,
      run_start_clean: false,
      steps: 0,
      speed: 8.0,
      step_acc: 0.0,
      last_time: None,
      new_dialog: None,
      url_dialog: None,
      resize_dialog: None,
      tile_dialog: None,
      theme_pref: egui::ThemePreference::System,
      look: theme::Look::Aqua,
      rate_samples: Default::default(),
      run_back: Default::default(),
      watches: Vec::new(),
      gif_dialog: None,
      show_help: false,
      drop_dialog: None,
      expand_dialog: None,
      inbox: Inbox::default(),
      drop_inbox: Inbox::default(),
      message: String::new(),
      message_seen: String::new(),
      message_at: f64::NEG_INFINITY,
      recent: recent::Recent::default(),
      thumbs: Default::default(),
      show_components: true,
      builtin_components: components::builtins(),
      custom_components: Vec::new(),
      components_dirty: false,
      components_gen: 0,
      component_search: String::new(),
      component_wires: WireMap::default(),
      component_orient: components::Orient::default(),
      component_inbox: Inbox::default(),
      component_dialog: None,
      components_auto: true,
      saved_gen: 0,
      autosave_failed: false,
      file_gen: 0,
      title: String::new(),
      themed: false,
    };

    if let Some(r) = storage.and_then(|s| s.get_string(KEY_RECENT)) {
      app.recent = recent::Recent::from_storage(&r);
    }
    if let Some(c) = storage.and_then(|s| s.get_string(KEY_COMPONENTS)) {
      app.custom_components = components::from_storage(&c);
    }
    // Apart from the board, which may be missing or unreadable
    if let Some(settings) = storage.and_then(|s| s.get_string(KEY_SETTINGS)) {
      app.load_settings(&settings);
    }
    let restored = storage.and_then(|s| {
      let b64 = s.get_string(KEY_DOC)?;
      let bytes = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
      let img = doc::decode_png(&bytes).ok()?;
      app.name = s.get_string(KEY_NAME).unwrap_or_default();
      Some((img, s.get_string(KEY_UNSAVED).is_some_and(|v| v == "1")))
    });
    match restored {
      Some((img, unsaved)) => {
        app.set_image(img);
        app.message = tr!("msg-restored", name = app.display_name());
        if unsaved {
          app.file_gen = 0;
        }
      }
      None => app.load_example(0),
    }
    // Nothing to undo at startup
    app.history.clear();
    app.saved_gen = app.img_gen;
    app
  }

  fn display_name(&self) -> String {
    if self.name.is_empty() { tr("file-untitled") } else { self.name.clone() }
  }

  /// The name with a * after it while there are unsaved changes (status bar, window title)
  fn shown_name(&self) -> String {
    format!("{}{}", self.display_name(), if self.unsaved() { "*" } else { "" })
  }

  /// Name the window (the browser tab on the web) after the board.
  fn update_title(&mut self, ctx: &egui::Context) {
    let title = format!("{} – Reso editor", self.shown_name());
    if title == self.title {
      return;
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(d) = web_sys::window().and_then(|w| w.document()) {
      d.set_title(&title);
    }
    #[cfg(not(target_arch = "wasm32"))]
    ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
    let _ = ctx;
    self.title = title;
  }

  fn load_settings(&mut self, s: &str) {
    for kv in s.split(';') {
      match kv.split_once('=') {
        Some(("live", v)) => self.live = v == "1",
        Some(("speed", v)) => self.speed = sim::clamp_speed(v.parse().unwrap_or(self.speed)),
        Some(("grid", v)) => self.show_grid = v == "1",
        Some(("wrap", v)) => self.show_wrap = v == "1",
        Some(("side", v)) => self.side_collapsed = v == "thin",
        Some(("parts", v)) => {
          self.show_components = v == "1";
          self.components_auto = false;
        }
        Some(("taps", v)) => self.finger_taps = v == "1",
        Some(("theme", v)) => self.theme_pref = theme::parse_preference(v),
        Some(("look", v)) => self.look = theme::Look::parse(v),
        Some(("colors", v)) => {
          self.recent_colors = v.split(',').filter_map(parse_hex_rgba).take(RECENT_COLORS).collect();
        }
        Some(("brush", v)) => self.brush = v.parse().unwrap_or(self.brush).clamp(1, doc::MAX_BRUSH),
        Some(("round", v)) => self.brush_round = v == "1",
        Some(("glyphs", v)) => self.show_glyphs = v == "1",
        Some(("ascii", v)) => self.bold_ascii = v == "1",
        Some(("minimap", v)) => self.show_minimap = v == "1",
        Some(("status", v)) => self.status = StatusParts::from_letters(v),
        _ => {}
      }
    }
  }

  fn settings_string(&self) -> String {
    format!(
      "live={};speed={};grid={};wrap={};theme={};look={};brush={};round={};side={};parts={};taps={};glyphs={};ascii={};minimap={};status={};colors={}",
      self.live as u8,
      self.speed,
      self.show_grid as u8,
      self.show_wrap as u8,
      theme::preference_name(self.theme_pref),
      self.look.name(),
      self.brush,
      self.brush_round as u8,
      if self.side_collapsed { "thin" } else { "full" },
      self.show_components as u8,
      self.finger_taps as u8,
      self.show_glyphs as u8,
      self.bold_ascii as u8,
      self.show_minimap as u8,
      self.status.letters(),
      self.recent_colors.iter().map(|p| format!("{:02x}{:02x}{:02x}{:02x}", p[0], p[1], p[2], p[3])).collect::<Vec<_>>().join(",")
    )
  }

  // ---------------------------------------------------------------- document

  /// Changes since the board was last opened or saved to a file
  fn unsaved(&self) -> bool {
    self.edit_gen != self.file_gen
  }

  /// Replace the whole document, clearing undo, and stop the run.
  fn set_image(&mut self, img: RgbaImage) {
    self.history.clear();
    self.load_image(img);
  }

  /// Open another board (new, open, example) as one undoable step: undo
  /// brings back the board before it, with its name.
  fn replace_doc(&mut self, name: String, img: RgbaImage) {
    self.remember_board();
    let before = std::mem::replace(&mut self.img, doc::blank(1, 1));
    self.history.push_doc(before, std::mem::replace(&mut self.name, name), std::mem::take(&mut self.watches));
    self.load_image(img);
  }

  /// The picture of a board for a menu, made once from `image` and kept
  fn thumb(&mut self, ctx: &egui::Context, key: String, image: impl FnOnce() -> Option<RgbaImage>) -> Option<egui::load::SizedTexture> {
    let tex = self.thumbs.entry(key.clone()).or_insert_with(|| {
      // Centered in a see-through square, so every picture is as wide and the names line up
      let square = image().map(|img| doc::square(&doc::thumbnail(&img, THUMB_TEXELS)));
      square.map(|img| ctx.load_texture(key, color_image(&img), TextureOptions::NEAREST))
    });
    tex.as_ref().map(|t| egui::load::SizedTexture::new(t.id(), Vec2::splat(THUMB_SIZE)))
  }

  /// Keep the board being left in File > Recent, unless it is all Empty.
  fn remember_board(&mut self) {
    if self.img.pixels().all(|p| *p == EMPTY) {
      return;
    }
    if let Ok(bytes) = doc::encode_png(&self.img) {
      let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
      self.recent.push(&self.display_name(), b64, recent::now());
    }
  }

  /// Open board `i` of File > Recent (undoable, like opening a file).
  fn open_recent(&mut self, i: usize) {
    let Some(entry) = self.recent.take(i) else { return };
    let img = base64::engine::general_purpose::STANDARD.decode(&entry.png_b64).ok().and_then(|b| doc::decode_png(&b).ok());
    match img {
      Some(img) => {
        self.replace_doc(entry.name.clone(), img);
        self.message = tr!("msg-opened", name = entry.name.as_str());
      }
      None => self.message = tr!("msg-open-failed", name = entry.name.as_str(), error = "PNG"),
    }
  }

  /// Show a new image: stop the run, clear selections and watches, recompile.
  fn load_image(&mut self, img: RgbaImage) {
    self.img = img;
    self.stop_run();
    self.layer = None;
    self.sel_rect = None;
    self.pasting = false;
    self.region_anchor = None;
    self.moved_xys = None;
    self.sel_mask = None;
    self.watches.clear();
    self.fit_pending = true;
    self.edit_gen += 1;
    self.img_gen += 1;
    self.file_gen = self.edit_gen;
    self.compile();
  }

  fn load_example(&mut self, i: usize) {
    let (name, bytes) = EXAMPLES[i];
    match doc::decode_png(bytes) {
      Ok(img) => {
        self.replace_doc(name.to_string(), img);
        self.message = tr!("msg-opened-example", name = name);
      }
      Err(e) => self.message = tr!("msg-example-failed", name = name, error = e),
    }
  }

  fn open_bytes(&mut self, name: String, bytes: &[u8]) {
    match doc::decode_png(bytes) {
      Ok(img) => self.open_image(name, img),
      Err(e) => self.message = tr!("msg-open-failed", name = name.as_str(), error = e),
    }
  }

  fn open_image(&mut self, name: String, img: RgbaImage) {
    self.replace_doc(without_png(&name).to_string(), img);
    self.message = tr!("msg-opened", name = name.as_str());
  }

  /// Board > Swap wire colors: every wire of one color becomes the other, on
  /// the whole board, keeping its state.
  fn swap_wire_colors(&mut self, a: WireColor, b: WireColor) {
    if self.edit(|img| doc::swap_wire_colors(img, a, b)) {
      self.compile();
      self.message = tr!("msg-swapped-wires", a = a.name(), b = b.name());
    } else {
      self.message = tr!("msg-no-wires-to-swap", a = a.name(), b = b.name());
    }
  }

  /// Apply a user edit. Records undo if the edit changed anything.
  fn edit(&mut self, f: impl FnOnce(&mut RgbaImage) -> bool) -> bool {
    let before = self.img.clone();
    let changed = f(&mut self.img);
    if changed {
      self.history.push(before);
      self.after_edit();
    }
    changed
  }

  /// Replace the image with a transformed copy (shift, resize). Always recompiles.
  fn transform(&mut self, f: impl FnOnce(&RgbaImage) -> RgbaImage) {
    let next = f(&self.img);
    let before = std::mem::replace(&mut self.img, next);
    self.history.push(before);
    self.after_edit();
    self.compile();
  }

  fn after_edit(&mut self) {
    self.img_gen += 1;
    self.edit_gen += 1;
  }

  fn undo(&mut self) {
    let switched = self.history.undo_switches_board();
    let restores = self.history.undo_restores_held();
    let mut held = self.held();
    if self.history.undo(&mut self.img, &mut self.name, &mut self.watches, &mut held) {
      self.after_history(switched, restores.then_some(held));
    }
  }

  fn redo(&mut self) {
    let switched = self.history.redo_switches_board();
    let restores = self.history.redo_restores_held();
    let mut held = self.held();
    if self.history.redo(&mut self.img, &mut self.name, &mut self.watches, &mut held) {
      self.after_history(switched, restores.then_some(held));
    }
  }

  /// After an undo or redo; `switched` if it went to another board, `held` if
  /// it gave a selection back.
  fn after_history(&mut self, switched: bool, held: Option<Held>) {
    self.after_edit();
    if switched {
      // The run, and what was selected, were the other board's
      self.stop_run();
      self.sel_rect = None;
      self.sel_mask = None;
      self.region_anchor = None;
      self.moved_xys = None;
      self.layer = None;
      self.fit_pending = true;
      self.compile();
      return;
    }
    if let Some(held) = held {
      let resized = self.size_changed();
      self.set_held(held);
      self.fit_pending |= resized;
      self.compile();
      return;
    }
    self.forget_moved();
    if self.size_changed() { self.compile() }
  }

  /// The image went back in time: a region selection that had been moved no
  /// longer fits it.
  fn forget_moved(&mut self) {
    if self.moved_xys.take().is_some() {
      self.region_anchor = None;
      self.refresh_region_selection();
    }
  }

  fn size_changed(&self) -> bool {
    self.rc.as_ref().is_some_and(|rc| (rc.rm.width as u32, rc.rm.height as u32) != self.img.dimensions())
  }

  // ---------------------------------------------------------------- circuit

  fn compile(&mut self) {
    let rc = sim::compile(&self.img);
    self.stats = sim::stats(&rc);
    self.rc = Some(rc);
    self.compile_gen += 1;
    self.compiled_edit_gen = self.edit_gen;
    self.refresh_region_selection();
  }

  fn stale(&self) -> bool {
    self.compiled_edit_gen != self.edit_gen
  }

  fn refresh_region_selection(&mut self) {
    // The board may have shrunk since the region was moved
    let (w, h) = (self.img.width() as usize, self.img.height() as usize);
    if self.moved_xys.as_ref().is_some_and(|m| m.iter().any(|&(x, y)| x >= w || y >= h)) {
      self.moved_xys = None;
    }
    self.region_sel = match (&self.rc, self.region_anchor) {
      (Some(rc), Some((x, y))) => sim::select_at(rc, x, y),
      _ => None,
    };
    if let (Some(sel), Some(xys)) = (self.region_sel.as_mut(), &self.moved_xys) {
      sel.xys = xys.clone();
    }
    self.sel_outline = None;
  }

  fn begin_run_if_needed(&mut self) {
    if self.run_start.is_none() {
      self.run_start = Some(self.img.clone());
      self.run_start_clean = !self.unsaved();
      self.steps = 0;
    }
    if self.rc.is_none() {
      self.compile();
    }
  }

  /// Take `n` steps, or fewer if a watched wire changes.
  fn step(&mut self, n: u64) {
    self.step_within(n, None);
  }

  /// `step`, but only as many as fit in `limit` (at least one).
  fn step_within(&mut self, n: u64, limit: Option<std::time::Duration>) {
    self.begin_run_if_needed();
    self.remember_for_back();
    let Some(rc) = self.rc.as_mut() else { return };
    // Watched wire groups (by one wire in each), and their states now
    let watched: Vec<usize> = self
      .watches
      .iter()
      .filter(|&&(x, y)| x < rc.rm.width && y < rc.rm.height)
      .map(|&(x, y)| rc.rm.xy_to_region[x][y])
      .filter(|&r| rc.rm.region_to_resel[r].is_wire())
      .map(|r| rc.rm.reverse_dense[r])
      .collect();
    let before: Vec<bool> = watched.iter().map(|&wi| rc.wire_state[wi]).collect();
    let mut tripped = None;
    let done = sim::iterate(rc, n, limit, |rc| {
      tripped = watched.iter().zip(&before).find(|&(&wi, &was)| rc.wire_state[wi] != was).map(|(&wi, _)| rc.wire_state[wi]);
      tripped.is_some()
    });
    self.steps += done;
    if let Some(on) = tripped {
      self.running = false;
      self.message = tr!("msg-watch-tripped", steps = self.steps, on = if on { "on" } else { "off" });
    }
    let Some(rc) = self.rc.as_mut() else { return };
    if sim::write_state(rc, &mut self.img) {
      self.img_gen += 1;
    }
    self.stats = sim::stats(rc);
    if let Some(sel) = self.region_sel.as_mut() {
      if let (Some(_), Some((x, y))) = (sel.on, self.region_anchor) {
        let wi = rc.rm.reverse_dense[rc.rm.xy_to_region[x][y]];
        sel.on = Some(rc.wire_state[wi]);
      }
    }
  }

  /// Bytes of run states kept for stepping back
  const BACK_BUDGET: usize = 64 << 20;

  /// Keep the current state, to step back to. Forgets states from before an edit.
  fn remember_for_back(&mut self) {
    if self.run_back.back().is_some_and(|b| b.2 != self.edit_gen) {
      self.run_back.clear();
    }
    let size = self.img.as_raw().len().max(1);
    if size > Self::BACK_BUDGET / 8 {
      return; // too big to keep many: no stepping back
    }
    while !self.run_back.is_empty() && (self.run_back.len() + 1) * size > Self::BACK_BUDGET {
      self.run_back.pop_front();
    }
    self.run_back.push_back((self.steps, self.img.clone(), self.edit_gen));
  }

  /// (Not while edits wait for a compile: going back recompiles from the image.)
  /// Why Back is unavailable, if it is.
  fn back_unavailable(&self) -> Option<String> {
    if self.can_step_back() {
      None
    } else if self.img.as_raw().len() > Self::BACK_BUDGET / 8 {
      Some(tr("run-back-too-big"))
    } else if self.stale() {
      Some(tr("run-back-stale"))
    } else {
      Some(tr("run-back-none"))
    }
  }

  fn can_step_back(&self) -> bool {
    !self.stale() && self.run_back.back().is_some_and(|b| b.2 == self.edit_gen)
  }

  /// Go back to the state before the last step (or the last frame's steps, when running fast).
  fn step_back(&mut self) {
    self.running = false;
    if !self.can_step_back() {
      self.run_back.clear();
      return;
    }
    let (steps, img, _) = self.run_back.pop_back().unwrap();
    self.img = img;
    self.img_gen += 1;
    self.steps = steps;
    // Wire state lives in the pixels, so compiling the image restores the circuit
    self.compile();
    self.message = tr!("msg-back-to", steps = steps);
  }

  /// The wire group (index) under a pixel, in the compiled circuit
  fn group_at(&self, (x, y): (usize, usize)) -> Option<usize> {
    self.rc.as_ref().and_then(|rc| sim::select_at(rc, x, y)).and_then(|s| s.group).map(|g| g.0)
  }

  fn is_watched(&self, anchor: (usize, usize)) -> bool {
    let g = self.group_at(anchor);
    g.is_some() && self.watches.iter().any(|&w| self.group_at(w) == g)
  }

  fn toggle_watch(&mut self, anchor: (usize, usize)) {
    let g = self.group_at(anchor);
    let before = self.watches.len();
    let keep: Vec<_> = self.watches.iter().copied().filter(|&w| self.group_at(w) != g).collect();
    self.watches = keep;
    if self.watches.len() == before {
      self.watches.push(anchor);
    }
  }

  fn toggle_run(&mut self) {
    if self.running {
      self.running = false;
    } else {
      self.begin_run_if_needed();
      self.running = true;
      self.last_time = None;
      self.step_acc = 0.0;
      self.rate_samples.clear();
    }
  }

  fn stop_run(&mut self) {
    self.running = false;
    self.run_back.clear();
    self.run_start = None;
    self.steps = 0;
  }

  /// Return to the image as it was when the run started, and recompile.
  fn reset(&mut self) {
    self.running = false;
    self.run_back.clear();
    if let Some(start) = self.run_start.take() {
      let before = std::mem::replace(&mut self.img, start);
      if before != self.img {
        self.history.push(before);
      }
      self.after_edit();
      self.forget_moved();
      if self.run_start_clean {
        self.file_gen = self.edit_gen; // back to what the file has
      }
    }
    self.steps = 0;
    self.compile();
    self.message = tr("msg-reset");
  }

  fn run_frame(&mut self, now: f64) {
    if !self.running {
      return;
    }
    // Hold still while part of the board is being moved: each move starts
    // from the board as it was picked up
    if self.move_drag.is_some() {
      self.last_time = None;
      return;
    }
    let dt = self.last_time.map(|t| (now - t).clamp(0.0, 0.25)).unwrap_or(0.0);
    self.last_time = Some(now);
    self.step_acc += dt * self.speed as f64;
    let n = self.step_acc.floor();
    self.step_acc -= n;
    if n >= 1.0 {
      self.step_within(n as u64, Some(sim::FRAME_BUDGET));
    }
    // Measured rate: steps over (about) the last second
    self.rate_samples.push_back((now, self.steps));
    while self.rate_samples.len() > 2 && now - self.rate_samples[1].0 > 1.0 {
      self.rate_samples.pop_front();
    }
  }

  /// Steps per second actually achieved while running (None until measured)
  fn measured_rate(&self) -> Option<f64> {
    let (&(t0, s0), &(t1, s1)) = (self.rate_samples.front()?, self.rate_samples.back()?);
    (self.running && t1 - t0 >= 0.25).then(|| s1.saturating_sub(s0) as f64 / (t1 - t0))
  }

  // ---------------------------------------------------------------- clipboard

  /// A rectangle or a region can be copied (not a pixel selection).
  fn can_copy(&self) -> bool {
    self.sel_rect.is_some() || self.region_sel.is_some()
  }

  fn copy(&mut self) {
    let layer = self.held().layer;
    let copied = if let Some(l) = layer.filter(|l| l.kind == Kind::Rect) {
      // What floats, not the board under it
      self.clipboard_shape = l.is_shape();
      (*l.img).clone()
    } else if let Some((a, b)) = self.sel_rect {
      self.clipboard_shape = false;
      doc::copy_rect(&self.img, a, b)
    } else if let Some(sel) = &self.region_sel {
      self.clipboard_shape = true;
      doc::copy_pixels(&self.img, &sel.xys)
    } else {
      return;
    };
    self.message = tr!("msg-copied", w = copied.width(), h = copied.height());
    self.clipboard = Some(copied);
  }

  /// (What can't be copied isn't deleted either.)
  fn cut(&mut self) {
    if self.can_copy() {
      self.copy();
      self.delete_selection();
    }
  }

  /// Select the whole board, in place of any other selection.
  fn select_all(&mut self) {
    let (w, h) = self.img.dimensions();
    self.tool = Tool::Select;
    self.layer = None;
    self.region_anchor = None;
    self.moved_xys = None;
    self.sel_mask = None;
    self.sel_rect = Some(((0, 0), (w as i64 - 1, h as i64 - 1)));
    self.refresh_region_selection();
  }

  /// Clear the selection. What floats is taken away, and the board under it
  /// is as it was.
  fn delete_selection(&mut self) {
    let held = self.held();
    if let Some(l) = self.layer.take() {
      let before = std::mem::replace(&mut self.img, (*l.base).clone());
      self.history.push(before);
      self.history.note_held(held);
      self.after_edit();
      self.deselect();
      return;
    }
    if let Some((a, b)) = self.sel_rect {
      self.edit(|img| doc::clear_rect(img, a, b));
    } else if let Some(m) = self.sel_mask.clone() {
      self.edit(|img| doc::clear_pixels(img, &m));
    } else if let Some(sel) = self.region_sel.take() {
      self.edit(|img| doc::clear_pixels(img, &sel.xys));
      // The region is gone, and its selection with it
      self.region_anchor = None;
      self.moved_xys = None;
      self.refresh_region_selection();
    }
  }

  fn start_paste(&mut self) {
    if let Some(clip) = self.clipboard.clone() {
      self.float(clip);
      self.paste_shape = self.clipboard_shape;
      self.message = tr("msg-paste");
    }
  }

  /// Pick up `img` to place: it follows the pointer until a click places it.
  fn float(&mut self, img: RgbaImage) {
    self.paste_img = Some(img);
    self.paste_shape = false;
    self.paste_texture = None;
    self.paste_at = None;
    self.paste_from_component = None;
    self.pasting = true;
    self.paste_nudge = (0, 0);
    self.tool = Tool::Select;
  }

  // ---------------------------------------------------------------- components

  /// A component's name as the panel shows it
  fn component_name(c: &Component) -> String {
    if c.builtin { tr(&c.name) } else { c.name.clone() }
  }

  /// Pick up component `i` (built-in first, then custom) to place, with the wire colors chosen.
  fn pick_component(&mut self, i: usize) {
    let all: Vec<&Component> = self.builtin_components.iter().chain(&self.custom_components).collect();
    let Some(c) = all.get(i) else { return };
    let (name, img) = (Self::component_name(c), self.component_orient.apply(&self.component_wires.apply(&c.img)));
    self.float(img);
    self.message = tr!("msg-component-place", name = name.as_str());
    self.paste_from_component = Some(name);
  }

  /// The board size that fits `img` with a pixel to spare on each side, if
  /// the board is too small now. (Exactly as wide as the board, a component
  /// would touch itself across the edge, its left pins on its right ones.)
  fn expand_for(&self, img: &RgbaImage) -> Option<(u32, u32)> {
    let (w, h) = self.img.dimensions();
    let (cw, ch) = img.dimensions();
    let need = |c: u32, b: u32| if c >= b { (c + 2).min(doc::MAX_SIDE) } else { b };
    let to = (need(cw, w), need(ch, h));
    (to != (w, h)).then_some(to)
  }

  /// Keep `new` among the custom components, unless storage would be too full.
  fn add_components(&mut self, new: Vec<Component>) -> bool {
    let mut all = self.custom_components.clone();
    all.extend(new);
    if components::to_storage(&all).len() > components::MAX_STORED {
      self.message = tr("msg-components-full");
      return false;
    }
    self.custom_components = all;
    self.components_dirty = true;
    self.components_gen += 1;
    self.show_components = true;
    true
  }

  fn import_components(&mut self, name: &str, bytes: &[u8]) {
    match components::import(name, bytes) {
      Ok((found, skipped)) if found.is_empty() && skipped.is_empty() => self.message = tr!("msg-components-none", name = name),
      Ok((found, skipped)) => {
        let n = found.len();
        if n > 0 && !self.add_components(found) {
          return; // no room: it has said so
        }
        let bad = skipped.join(", ");
        self.message = match (n, skipped.is_empty()) {
          (_, true) => tr!("msg-components-imported", count = n, name = name),
          (0, _) => tr!("msg-components-all-unreadable", name = name, files = bad),
          _ => format!("{}. {}", tr!("msg-components-imported", count = n, name = name), tr!("msg-components-skipped", files = bad)),
        };
      }
      Err(e) => self.message = tr!("msg-components-not-imported", name = name, error = e),
    }
  }

  fn export_components(&mut self) {
    self.message = match components::export_zip(&self.custom_components).and_then(|b| io::save_bytes("reso-components.zip", &b, "zip", "application/zip")) {
      Ok(where_) => tr!("msg-components-exported", count = self.custom_components.len(), place = where_),
      Err(e) => tr!("msg-components-not-exported", error = e),
    };
  }

  /// The components panel (right): search, wire colors, then the components.
  fn components_panel(&mut self, ui: &mut egui::Ui) {
    let w = ui.available_width();
    ui.add(egui::TextEdit::singleline(&mut self.component_search).hint_text(tr("comp-search")).desired_width(w));
    ui.add_space(2.0);
    self.component_wire_colors(ui);
    ui.add_space(4.0);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.component_list(ui));
  }

  /// What placed components' wires become: a chip for each, and the swaps (as in Board > Swap wire colors).
  fn component_wire_colors(&mut self, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
      ui.label(tr("comp-wires"));
      for c in WireColor::ALL {
        let to = self.component_wires.get(c);
        color_chip(ui, doc::px_of(to.resel(true)), 16.0).on_hover_text(tr!("comp-wire-becomes", from = c.name(), to = to.name()));
      }
      ui.menu_button(tr("comp-swap"), |ui| {
        use WireColor::{Lime, Orange, Sapphire};
        for (a, b) in [(Orange, Sapphire), (Orange, Lime), (Sapphire, Lime)] {
          if ui.button(tr!("board-swap-pair", a = a.name(), b = b.name())).clicked() {
            self.component_wires.swap(a, b);
            self.pasting = false;
          }
        }
      })
      .response
      .on_hover_text(tr("comp-swap-hint"));
    });
    // Back to the components as they come, once swapped or turned
    if !(self.component_wires.is_identity() && self.component_orient.is_identity()) {
      let w = ui.available_width();
      if ui.add(egui::Button::new(tr("comp-reset")).small().min_size(Vec2::new(w, 0.0))).on_hover_text(tr("comp-reset-hint")).clicked() {
        self.component_wires = WireMap::default();
        self.component_orient = components::Orient::default();
        self.pasting = false;
      }
    }
  }

  fn component_list(&mut self, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let (map, orient) = (self.component_wires, self.component_orient);
    let search = self.component_search.clone();
    let builtin_n = self.builtin_components.len();
    let keys: Vec<String> = (0..builtin_n)
      .map(|i| format!("comp:b:{i}:{map:?}:{orient:?}"))
      .chain((0..self.custom_components.len()).map(|i| format!("comp:c:{}:{i}:{map:?}:{orient:?}", self.components_gen)))
      .collect();
    // Forget the pictures of components gone, or in other colors
    self.thumbs.retain(|k, _| !k.starts_with("comp:") || keys.contains(k));
    let mut pick = None;
    let mut drop_at = None;
    let mut menu: Option<(usize, bool)> = None;
    let w = ui.available_width();
    let shown = |c: &Component| components::matches(&Self::component_name(c), &search);
    for (custom, heading) in [(false, "comp-builtin"), (true, "comp-custom")] {
      let list: Vec<(usize, Component)> = if custom {
        self.custom_components.iter().cloned().enumerate().map(|(i, c)| (builtin_n + i, c)).collect()
      } else {
        self.builtin_components.iter().cloned().enumerate().collect()
      };
      let matching: Vec<_> = list.into_iter().filter(|(_, c)| shown(c)).collect();
      theme::heading_compact(ui, &tr(heading));
      if custom && self.custom_components.is_empty() {
        ui.small(tr("comp-custom-none"));
      } else if matching.is_empty() {
        ui.small(tr("comp-no-match"));
      }
      for (i, c) in matching {
        let thumb = self.thumb(&ctx, keys[i].clone(), || Some(orient.apply(&map.apply(&c.img))));
        let name = Self::component_name(&c);
        let (w0, h0) = if orient.cw % 2 == 1 { (c.img.height(), c.img.width()) } else { c.img.dimensions() };
        let size = tr!("comp-size", w = w0, h = h0);
        let resp = component_row(ui, thumb, &name, &size, w);
        let hint = if c.builtin { tr(&format!("{}-hint", c.name)) } else { name.clone() };
        let resp = resp.on_hover_text(format!("{hint}\n{}", tr("comp-place-hint")));
        if resp.clicked() || resp.drag_started() {
          pick = Some(i);
        }
        if resp.dragged() {
          ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        // Dropped on the board: place it there
        if resp.drag_stopped() {
          drop_at = ctx.input(|inp| inp.pointer.interact_pos()).filter(|p| self.last_canvas.contains(*p));
        }
        if custom {
          resp.context_menu(|ui| {
            if ui.button(tr("comp-rename")).clicked() {
              menu = Some((i - builtin_n, false));
            }
            if ui.button(tr("comp-delete")).clicked() {
              menu = Some((i - builtin_n, true));
            }
          });
        }
      }
      ui.add_space(6.0);
    }
    if let Some(i) = pick {
      self.pick_component(i);
    }
    if let Some(pos) = drop_at {
      let v = (pos - self.last_img_rect.min) / self.zoom;
      self.place_paste((v.x.floor() as i64, v.y.floor() as i64));
    }
    match menu {
      Some((i, false)) => self.component_dialog = Some(ComponentDialog { name: self.custom_components[i].name.clone(), target: ComponentTarget::Rename(i) }),
      Some((i, true)) => self.delete_component(i),
      None => {}
    }
  }

  /// Delete custom component `i`.
  fn delete_component(&mut self, i: usize) {
    let c = self.custom_components.remove(i);
    self.components_dirty = true;
    self.components_gen += 1;
    self.message = tr!("msg-component-deleted", name = c.name);
    // A rename under way is of another component, or of none now
    if let Some(ComponentDialog { target: ComponentTarget::Rename(r), .. }) = &mut self.component_dialog {
      if *r == i {
        self.component_dialog = None;
      } else if *r > i {
        *r -= 1;
      }
    }
  }

  /// Under the components: keep the selection as one, import, export.
  fn component_actions(&mut self, ui: &mut egui::Ui) {
    let gap = ui.spacing().item_spacing.x;
    let w = ui.available_width();
    if ui
      .add_enabled(self.sel_rect.is_some(), egui::Button::new(tr("comp-add")).min_size(Vec2::new(w, 0.0)))
      .on_hover_text(tr("comp-add-hint"))
      .on_disabled_hover_text(tr("comp-add-hint"))
      .clicked()
    {
      if let Some((a, b)) = self.sel_rect {
        let n = self.custom_components.len() + 1;
        self.component_dialog = Some(ComponentDialog { name: tr!("comp-default-name", n = n), target: ComponentTarget::New(doc::copy_rect(&self.img, a, b)) });
      }
    }
    ui.horizontal(|ui| {
      let half = Vec2::new((w - gap) / 2.0, 0.0);
      if ui.add(egui::Button::new(tr("comp-import")).min_size(half)).on_hover_text(tr("comp-import-hint")).clicked() {
        io::open_file(self.component_inbox.clone(), ui.ctx().clone(), tr("file-filter-components"), &["zip", "png"]);
      }
      if ui
        .add_enabled(!self.custom_components.is_empty(), egui::Button::new(tr("comp-export")).min_size(half))
        .on_hover_text(tr("comp-export-hint"))
        .on_disabled_hover_text(tr("comp-export-hint"))
        .clicked()
      {
        self.export_components();
      }
    });
  }

  /// Name a new component, or rename one.
  fn component_dialog(&mut self, ctx: &egui::Context) {
    let Some(mut d) = self.component_dialog.take() else { return };
    let mut open = true;
    let mut ok = false;
    let title = if matches!(d.target, ComponentTarget::New(_)) { tr("dialog-component-new") } else { tr("dialog-component-rename") };
    egui::Window::new(title).open(&mut open).collapsible(false).show(ctx, |ui| {
      let resp = ui.add(egui::TextEdit::singleline(&mut d.name).hint_text(tr("dialog-component-name")));
      if !resp.has_focus() && !resp.lost_focus() && ctx.memory(|m| m.focused().is_none()) {
        resp.request_focus();
      }
      let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
      let named = !components::clean_name(&d.name).is_empty();
      ok = (ui.add_enabled(named, egui::Button::new(tr("dialog-component-ok"))).clicked() || enter) && named;
    });
    if !ok {
      if open {
        self.component_dialog = Some(d);
      }
      return;
    }
    let name = components::clean_name(&d.name);
    match d.target {
      ComponentTarget::New(img) => {
        if self.add_components(vec![Component { name: name.clone(), img, builtin: false }]) {
          self.message = tr!("msg-component-added", name = name);
        }
      }
      ComponentTarget::Rename(i) => {
        if let Some(c) = self.custom_components.get_mut(i) {
          c.name = name;
          self.components_dirty = true;
          self.components_gen += 1;
        }
      }
    }
  }

  /// Component files opened with Import, or dropped on the window.
  fn handle_component_files(&mut self) {
    let opened: Vec<_> = std::mem::take(&mut *self.component_inbox.lock().unwrap());
    for (name, result) in opened {
      match result {
        Ok(bytes) => self.import_components(&name, &bytes),
        Err(e) => self.message = tr!("msg-components-not-imported", name = name.as_str(), error = e),
      }
    }
  }

  // ---------------------------------------------------------------- files

  fn save_png(&mut self) {
    let name = format!("{}.png", self.display_name());
    self.message = match doc::encode_png(&self.img).and_then(|b| io::save_bytes(&name, &b, "png", "image/png")) {
      Ok(where_) => {
        self.file_gen = self.edit_gen;
        self.run_start_clean = false; // the file has this step of the run
        tr!("msg-saved", place = where_)
      }
      Err(e) => tr!("msg-not-saved", error = e),
    };
  }

  fn export_gif(&mut self, steps: usize, delay_ms: u32, scale: u32) {
    let mut rc = ResoCircuit::from(reso::ReselBoard::from(image::DynamicImage::ImageRgba8(self.img.clone())));
    let mut bytes = Vec::new();
    let opts = reso::GifOptions { delay_ms, scale };
    let name = format!("{}.gif", self.display_name());
    self.message = match reso::simulate_to_gif(&mut rc, steps, &mut bytes, opts) {
      Ok(()) => match io::save_bytes(&name, &bytes, "gif", "image/gif") {
        Ok(where_) => tr!("msg-gif-saved", frames = steps + 1, place = where_),
        Err(e) => tr!("msg-gif-not-saved", error = e),
      },
      Err(e) => tr!("msg-gif-failed", error = e.to_string()),
    };
  }

  // ---------------------------------------------------------------- input

  /// Two-finger tap: undo; three-finger tap: redo (touch screens, if enabled).
  fn handle_finger_taps(&mut self, ctx: &egui::Context) {
    let tap = ctx.input(|i| self.taps.update(&i.events, i.time));
    if !(self.finger_taps && theme::touch(ctx)) {
      return;
    }
    match tap {
      Some(2) => self.undo(),
      Some(3) => self.redo(),
      _ => {}
    }
  }

  /// Escape: first stop what is under way (a paste, a drag, a move), then,
  /// pressed again, clear the selection.
  fn escape(&mut self) {
    if self.pasting {
      self.pasting = false;
      return;
    }
    if self.drag.is_some() {
      self.cancel_drag();
      return;
    }
    if let Some(m) = self.move_drag.take() {
      // Put back what was being moved, still selected
      self.img = m.before;
      self.after_edit();
      self.set_held(m.held);
      self.compile();
      return;
    }
    self.deselect();
  }

  fn deselect(&mut self) {
    self.sel_rect = None;
    self.region_anchor = None;
    self.moved_xys = None;
    self.sel_mask = None;
    self.layer = None;
    self.refresh_region_selection();
  }

  /// Edit > Invert selection: select every pixel not selected now (rectangle,
  /// region or pixels), as a pixel selection; with nothing selected, all.
  fn invert_selection(&mut self) {
    let (w, h) = self.img.dimensions();
    let selected: Box<dyn Fn(usize, usize) -> bool> = if let Some(m) = &self.sel_mask {
      let set: std::collections::HashSet<(usize, usize)> = m.iter().copied().collect();
      Box::new(move |x, y| set.contains(&(x, y)))
    } else if let Some(sel) = &self.region_sel {
      let set: std::collections::HashSet<(usize, usize)> = sel.xys.iter().copied().collect();
      Box::new(move |x, y| set.contains(&(x, y)))
    } else if let Some((a, b)) = self.sel_rect {
      let img = &self.img;
      let inside: Vec<bool> = (0..h as usize).flat_map(|y| (0..w as usize).map(move |x| (x, y))).map(|(x, y)| doc::in_rect(img, a, b, (x as i64, y as i64))).collect();
      Box::new(move |x, y| inside[y * w as usize + x])
    } else {
      return self.select_all();
    };
    if (w as usize) * (h as usize) > MAX_MASK_PIXELS {
      self.message = tr("msg-invert-too-big");
      return;
    }
    let inverted: Vec<(usize, usize)> = (0..h as usize).flat_map(|y| (0..w as usize).map(move |x| (x, y))).filter(|&(x, y)| !selected(x, y)).collect();
    drop(selected);
    self.layer = None;
    self.sel_rect = None;
    self.region_anchor = None;
    self.moved_xys = None;
    self.refresh_region_selection();
    self.message = tr!("msg-inverted", pixels = inverted.len());
    self.sel_mask = (!inverted.is_empty()).then_some(inverted);
    self.sel_outline = None;
  }

  /// A pixel selection gives way to any other selection, and to a board of
  /// another size.
  fn drop_stale_mask(&mut self) {
    let (w, h) = (self.img.width() as usize, self.img.height() as usize);
    let replaced = self.sel_rect.is_some() || self.region_anchor.is_some();
    let outside = self.sel_mask.as_ref().is_some_and(|m| m.iter().any(|&(x, y)| x >= w || y >= h));
    if self.sel_mask.is_some() && (replaced || outside) {
      self.sel_mask = None;
      self.sel_outline = None;
    }
  }

  /// Where a paste goes with the pointer over pixel `p`: centered on it, then
  /// moved by the arrow-key nudges.
  fn paste_origin(&self, p: (i64, i64)) -> (i64, i64) {
    let Some(clip) = &self.paste_img else { return p };
    let (w, h) = (clip.width() as i64, clip.height() as i64);
    (p.0 - (w - 1) / 2 + self.paste_nudge.0, p.1 - (h - 1) / 2 + self.paste_nudge.1)
  }

  /// Place the paste with the pointer over pixel `p`, and select it.
  fn place_paste(&mut self, p: (i64, i64)) {
    if let Some(clip) = self.paste_img.clone() {
      let o = self.paste_origin(p);
      // A component too big for the board: ask first (Cancel keeps it in hand)
      if let Some(name) = self.paste_from_component.clone().filter(|_| self.expand_for(&clip).is_some()) {
        self.expand_dialog = Some((name, clip, o));
        self.pasting = false;
        return;
      }
      // The board is a torus: what falls off one edge comes back on the other
      let (w, h) = (self.img.width() as i64, self.img.height() as i64);
      let o = if self.show_wrap { o } else { (o.0.rem_euclid(w), o.1.rem_euclid(h)) };
      let (cw, ch) = (clip.width() as i64, clip.height() as i64);
      let held = self.held();
      let base = self.img.clone();
      let shape = self.paste_shape;
      let placed = Layer::placed(base.clone(), clip.clone(), o, shape).draw();
      let changed = placed != base && self.edit(|img| {
        *img = placed;
        true
      });
      if changed {
        self.history.note_held(held);
      }
      // It floats, selected whole (hanging off the edge where it wraps), for the Cursor to move
      let off = o.0 < 0 || o.1 < 0 || o.0 + cw > w || o.1 + ch > h;
      self.message = if off && !self.show_wrap { tr("msg-paste-wrapped") } else { tr("msg-placed") };
      self.float_placed(base, clip, o, shape, changed);
    }
    self.pasting = false;
  }

  /// Place the paste where it shows, or (never shown: touch screens) in the
  /// middle of the view.
  fn place_paste_here(&mut self) {
    let p = self.hover.or(self.paste_at).unwrap_or_else(|| {
      let v = (self.last_canvas.center() - self.last_img_rect.min) / self.zoom;
      (v.x.floor() as i64, v.y.floor() as i64)
    });
    self.place_paste(p);
  }

  /// Drop a drag in progress, and the pencil's marks from it.
  fn cancel_drag(&mut self) {
    if let Some(before) = self.drag.take().filter(|d| d.drew).and_then(|d| d.before) {
      self.img = before;
      self.after_edit();
    }
  }

  fn handle_shortcuts(&mut self, ctx: &egui::Context) {
    if ctx.egui_wants_keyboard_input() {
      return;
    }
    let mut copy = false;
    let mut cut = false;
    let mut paste = false;
    ctx.input(|i| {
      for e in &i.events {
        match e {
          egui::Event::Copy => copy = true,
          egui::Event::Cut => cut = true,
          egui::Event::Paste(_) => paste = true,
          _ => {}
        }
      }
    });
    // In the middle of a stroke or a move, only keys that leave the board, the
    // tool and the selection alone work (and Esc, which cancels it)
    let busy = (self.drag.is_some() || self.move_drag.is_some()) && ctx.input(|i| i.pointer.any_down());
    // File dialogs open after `input_mut`: it holds egui's lock, and they
    // need it (or keep it for as long as they are open)
    let (mut save, mut open) = (false, false);
    let cmd = egui::Modifiers::COMMAND;
    let shift_cmd = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
    ctx.input_mut(|i| {
      if !busy {
        if i.consume_key(shift_cmd, Key::Z) {
          self.redo();
        }
        if i.consume_key(cmd, Key::Z) {
          self.undo();
        }
        if i.consume_key(cmd, Key::Y) {
          self.redo();
        }
        save = i.consume_key(cmd, Key::S);
        open = i.consume_key(cmd, Key::O);
        if i.consume_key(cmd, Key::V) {
          paste = true;
        }
        if i.consume_key(cmd, Key::A) {
          self.select_all();
        }
      }
      if i.consume_key(cmd, Key::Equals) || i.consume_key(cmd, Key::Plus) {
        self.zoom_step(true);
      }
      if i.consume_key(cmd, Key::Minus) {
        self.zoom_step(false);
      }
      if i.consume_key(cmd, Key::Num0) {
        self.fit_pending = true;
      }
      if i.consume_key(egui::Modifiers::NONE, Key::Space) {
        self.toggle_run();
      }
      if i.consume_key(egui::Modifiers::NONE, Key::Escape) {
        self.escape();
      }
      if !busy {
        self.board_keys(i);
      }
      if i.consume_key(egui::Modifiers::NONE, Key::X) {
        std::mem::swap(&mut self.primary, &mut self.secondary);
      }
      if i.consume_key(egui::Modifiers::NONE, Key::OpenBracket) {
        self.brush = (self.brush - 1).max(1);
        self.message = tr!("msg-brush-size", size = self.brush);
      }
      if i.consume_key(egui::Modifiers::NONE, Key::CloseBracket) {
        self.brush = (self.brush + 1).min(doc::MAX_BRUSH);
        self.message = tr!("msg-brush-size", size = self.brush);
      }
      let num_keys = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9, Key::Num0];
      // Shift with a number key sets the secondary color; ` is Empty
      let keys = num_keys.iter().zip(reso::resel::PALETTE_RESEL).chain([(&Key::Backtick, Resel::Empty)]);
      for (k, resel) in keys {
        // Shift first: a key without modifiers also matches with Shift held.
        // With Shift, keyboards send the shifted symbol (! for 1), so match
        // the physical key too
        let shifted = i.events.iter().any(|e| {
          matches!(e, egui::Event::Key { key, physical_key, pressed: true, modifiers, .. }
            if modifiers.shift && !modifiers.command && !modifiers.alt && (key == k || physical_key.as_ref() == Some(k)))
        });
        if shifted {
          i.consume_key(egui::Modifiers::SHIFT, *k);
          self.secondary = doc::px_of(resel);
        }
        if i.consume_key(egui::Modifiers::NONE, *k) {
          self.primary = doc::px_of(resel);
        }
      }
    });
    if save {
      self.save_png();
    }
    if open {
      io::open_png(self.inbox.clone(), ctx.clone());
    }
    if copy {
      self.copy();
    }
    if cut && !busy {
      self.cut();
    }
    if paste && !busy {
      self.start_paste();
    }
  }

  /// Keys that change the board, the tool or the selection (not during a stroke or a move).
  fn board_keys(&mut self, i: &mut egui::InputState) {
    if i.consume_key(egui::Modifiers::NONE, Key::Comma) {
      self.step_back();
    }
    if i.consume_key(egui::Modifiers::NONE, Key::Period) {
      self.running = false;
      self.step(1);
    }
    if i.consume_key(egui::Modifiers::NONE, Key::Delete) || i.consume_key(egui::Modifiers::NONE, Key::Backspace) {
      self.delete_selection();
    }
    for (key, dx, dy) in [(Key::ArrowLeft, -1, 0), (Key::ArrowRight, 1, 0), (Key::ArrowUp, 0, -1), (Key::ArrowDown, 0, 1)] {
      if i.consume_key(egui::Modifiers::SHIFT, key) {
        self.nudge(dx, dy);
      }
      // While pasting, the arrows move the preview before it is placed
      if self.pasting && i.consume_key(egui::Modifiers::NONE, key) {
        self.paste_nudge = (self.paste_nudge.0 + dx, self.paste_nudge.1 + dy);
      }
    }
    if self.pasting && i.consume_key(egui::Modifiers::NONE, Key::Enter) {
      self.place_paste_here();
    }
    // Flip and rotate what is in hand, before the tool keys take R and F
    for (key, one_way, other_way) in [(Key::R, doc::Turn::Cw, doc::Turn::Ccw), (Key::F, doc::Turn::FlipH, doc::Turn::FlipV)] {
      // While pasting, the keys work without Shift too
      let alt = take_key(i, key, true, true) || (self.pasting && take_key(i, key, false, true));
      let plain = !alt && (take_key(i, key, true, false) || (self.pasting && take_key(i, key, false, false)));
      if alt || plain {
        self.turn_in_hand(if alt { other_way } else { one_way });
      }
    }
    for tool in Tool::ALL {
      if i.consume_key(egui::Modifiers::NONE, tool.key()) {
        // The Shape key again switches the shape
        if tool == Tool::Shape && self.tool == Tool::Shape {
          self.shape_ellipse = !self.shape_ellipse;
        }
        self.tool = tool;
        self.pasting = false;
      }
    }
  }

  /// Dropped files are read into `drop_inbox`, then wait for the "Open dropped image?" dialog.
  fn handle_dropped_files(&mut self, ctx: &egui::Context) {
    let dropped = ctx.input(|i| i.raw.dropped_files.clone());
    for f in dropped {
      let name = f.path().file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
      #[cfg(not(target_arch = "wasm32"))]
      match f.bytes() {
        Ok(bytes) => self.drop_inbox.lock().unwrap().push((name, Ok(bytes))),
        Err(e) => self.message = tr!("msg-read-failed", name = name.as_str(), error = e.to_string()),
      }
      #[cfg(target_arch = "wasm32")]
      {
        let inbox = self.drop_inbox.clone();
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
          match f.bytes_async().await {
            Ok(bytes) => inbox.lock().unwrap().push((name, Ok(bytes))),
            Err(e) => inbox.lock().unwrap().push((name, Err(e))),
          }
          ctx.request_repaint();
        });
      }
    }
    let dropped: Vec<_> = std::mem::take(&mut *self.drop_inbox.lock().unwrap());
    for (name, result) in dropped {
      // A .zip is components to import
      if name.to_lowercase().ends_with(".zip") {
        self.component_inbox.lock().unwrap().push((name, result));
        continue;
      }
      match result.and_then(|bytes| doc::decode_png(&bytes)) {
        Ok(img) => self.drop_dialog = Some((name, img)),
        Err(e) => self.message = tr!("msg-open-failed", name = name.as_str(), error = e),
      }
    }
    let opened: Vec<_> = std::mem::take(&mut *self.inbox.lock().unwrap());
    for (name, result) in opened {
      match result {
        Ok(bytes) => self.open_bytes(name, &bytes),
        Err(e) => self.message = tr!("msg-open-failed", name = name.as_str(), error = e),
      }
    }
  }

  // ---------------------------------------------------------------- panels

  fn menu_bar(&mut self, ui: &mut egui::Ui) {
    // Menus open at once, without egui's fade-in: it uses the style's
    // animation time, so set that to zero while the menus are shown
    let ctx = ui.ctx().clone();
    let animation_time = ctx.global_style().animation_time;
    ctx.global_style_mut(|s| s.animation_time = 0.0);
    self.menu_bar_inner(ui);
    ctx.global_style_mut(|s| s.animation_time = animation_time);
  }

  fn menu_bar_inner(&mut self, ui: &mut egui::Ui) {
    egui::MenuBar::new().ui(ui, |ui| {
      let (rect, _) = ui.allocate_exact_size(Vec2::new(54.0, 22.0), Sense::hover());
      let font = egui::FontId::new(19.0, egui::FontFamily::Name(theme::HEAVY.into()));
      theme::engraved(ui.painter(), rect.left_center(), egui::Align2::LEFT_CENTER, "Reso", font, theme::c().TEXT_WEAK);
      ui.menu_button(tr("menu-file"), |ui| {
        if ui.button(tr("file-new")).clicked() {
          self.new_dialog = Some(self.img.dimensions());
        }
        let ctx = ui.ctx().clone();
        let sc = |k: &str| shortcut(&ctx, k);
        if ui.add(egui::Button::new(tr("file-open-png")).shortcut_text(sc("O"))).clicked() {
          io::open_png(self.inbox.clone(), ui.ctx().clone());
        }
        if ui.button(tr("file-open-url")).clicked() {
          self.url_dialog = Some(String::new());
        }
        if ui.add(egui::Button::new(tr("file-save-png")).shortcut_text(sc("S"))).clicked() {
          self.save_png();
        }
        let web = io::page_url().is_some();
        let fits = web && self.fits_share_link();
        if ui
          .add_enabled(web && fits, egui::Button::new(tr("file-share-link")))
          .on_hover_text(tr("file-share-link-hint"))
          .on_disabled_hover_text(tr(if web { "msg-share-too-big" } else { "file-share-link-web-only" }))
          .clicked()
        {
          self.copy_share_link(ui.ctx());
        }
        if ui.button(tr("file-export-gif")).clicked() {
          self.gif_dialog = Some(GifDialog { steps: 16, delay_ms: 100, scale: 8 });
        }
        ui.separator();
        ui.menu_button(tr("file-recent"), |ui| {
          if self.recent.entries.is_empty() {
            ui.add_enabled(false, egui::Button::new(tr("file-recent-none")));
          }
          let now = recent::now();
          let mut open = None;
          let entries = self.recent.entries.clone();
          // Forget the pictures of boards no longer in the list
          let keys: Vec<String> = entries.iter().map(|e| recent_thumb_key(&e.png_b64)).collect();
          self.thumbs.retain(|k, _| !k.starts_with("recent:") || keys.contains(k));
          for (i, (e, key)) in entries.iter().zip(keys).enumerate() {
            let thumb = self.thumb(ui.ctx(), key, || {
              base64::engine::general_purpose::STANDARD.decode(&e.png_b64).ok().and_then(|b| doc::decode_png(&b).ok())
            });
            let text = tr!("file-recent-entry", name = e.name.as_str(), ago = recent::ago(e.time, now));
            if thumb_button(ui, thumb, text).clicked() {
              open = Some(i);
            }
          }
          if let Some(i) = open {
            self.open_recent(i);
          }
        });
        ui.menu_button(tr("file-examples"), |ui| {
          for (i, (name, bytes)) in EXAMPLES.iter().enumerate() {
            let thumb = self.thumb(ui.ctx(), format!("example:{i}"), || doc::decode_png(bytes).ok());
            if thumb_button(ui, thumb, (*name).to_string()).clicked() {
              self.load_example(i);
            }
          }
        });
      });
      ui.menu_button(tr("menu-edit"), |ui| {
        let ctx = ui.ctx().clone();
        let sc = |k: &str| shortcut(&ctx, k);
        if ui.add_enabled(self.history.can_undo(), egui::Button::new(tr("edit-undo")).shortcut_text(sc("Z"))).clicked() {
          self.undo();
        }
        if ui.add_enabled(self.history.can_redo(), egui::Button::new(tr("edit-redo")).shortcut_text(redo_shortcut(&ctx))).clicked() {
          self.redo();
        }
        ui.separator();
        let can_copy = self.can_copy();
        // Copy and cut take a rectangle or a region; a pixel selection can be deleted
        let can_delete = can_copy || self.sel_mask.is_some();
        if ui.add_enabled(can_copy, egui::Button::new(tr("edit-copy")).shortcut_text(sc("C"))).clicked() {
          self.copy();
        }
        if ui.add_enabled(can_copy, egui::Button::new(tr("edit-cut")).shortcut_text(sc("X"))).clicked() {
          self.cut();
        }
        if ui.add_enabled(self.clipboard.is_some(), egui::Button::new(tr("edit-paste")).shortcut_text(sc("V"))).clicked() {
          self.start_paste();
        }
        if ui.add_enabled(can_delete, egui::Button::new(tr("edit-delete")).shortcut_text("Del")).clicked() {
          self.delete_selection();
        }
        if ui.add(egui::Button::new(tr("edit-select-all")).shortcut_text(sc("A"))).clicked() {
          self.select_all();
        }
        if ui.button(tr("edit-invert-selection")).on_hover_text(tr("edit-invert-selection-hint")).clicked() {
          self.invert_selection();
        }
      });
      ui.menu_button(tr("menu-board"), |ui| {
        if ui.button(tr("board-resize")).clicked() {
          self.resize_dialog = Some(self.img.dimensions());
        }
        if ui.button(tr("board-tile")).on_hover_text(tr("board-tile-hint")).clicked() {
          self.tile_dialog = Some((2, 2));
        }
        ui.separator();
        for (turn, id) in [
          (doc::Turn::FlipH, "board-flip-horizontal"),
          (doc::Turn::FlipV, "board-flip-vertical"),
          (doc::Turn::Cw, "board-rotate-cw"),
          (doc::Turn::Ccw, "board-rotate-ccw"),
        ] {
          if ui.button(tr(id)).on_hover_text(tr("board-turn-hint")).clicked() {
            self.turn_in_hand(turn);
          }
        }
        ui.separator();
        ui.menu_button(tr("board-swap-wires"), |ui| {
          use WireColor::{Lime, Orange, Sapphire};
          for (a, b) in [(Orange, Sapphire), (Orange, Lime), (Sapphire, Lime)] {
            let label = tr!("board-swap-pair", a = a.name(), b = b.name());
            if ui.button(label).on_hover_text(tr("board-swap-wires-hint")).clicked() {
              self.swap_wire_colors(a, b);
            }
          }
        });
      });
      ui.menu_button(tr("menu-view"), |ui| {
        let ctx = ui.ctx().clone();
        let sc = |k: &str| shortcut(&ctx, k);
        if ui.add(egui::Button::new(tr("view-zoom-in")).shortcut_text(sc("="))).clicked() {
          self.zoom_step(true);
        }
        if ui.add(egui::Button::new(tr("view-zoom-out")).shortcut_text(sc("-"))).clicked() {
          self.zoom_step(false);
        }
        if ui.add(egui::Button::new(tr("view-fit")).shortcut_text(sc("0"))).clicked() {
          self.fit_pending = true;
        }
        if ui.button(tr("view-actual-pixels")).clicked() {
          self.zoom_to(1.0, self.last_canvas.center());
        }
        ui.separator();
        ui.checkbox(&mut self.show_minimap, tr("view-minimap")).on_hover_text(tr("view-minimap-hint"));
        ui.checkbox(&mut self.show_grid, tr("view-grid"));
        ui.checkbox(&mut self.show_wrap, tr("view-wrap"));
        ui.checkbox(&mut self.show_glyphs, tr("view-glyphs")).on_hover_text(tr("view-glyphs-hint"));
        ui.checkbox(&mut self.bold_ascii, tr("view-bold-ascii")).on_hover_text(tr("view-bold-ascii-hint"));
        ui.checkbox(&mut self.side_collapsed, tr("view-thin-panel"));
        if theme::touch(ui.ctx()) {
          ui.checkbox(&mut self.finger_taps, tr("view-finger-taps"));
        }
        ui.separator();
        ui.menu_button(tr("view-theme"), |ui| {
          let before = self.theme_pref;
          ui.radio_value(&mut self.theme_pref, egui::ThemePreference::System, tr("view-theme-system"));
          ui.radio_value(&mut self.theme_pref, egui::ThemePreference::Light, tr("view-theme-light"));
          ui.radio_value(&mut self.theme_pref, egui::ThemePreference::Dark, tr("view-theme-dark"));
          if self.theme_pref != before {
            ui.ctx().set_theme(self.theme_pref);
          }
          ui.separator();
          let before = self.look;
          for (look, id) in [(theme::Look::Aqua, "view-look-aqua"), (theme::Look::Chrome, "view-look-chrome"), (theme::Look::Oled, "view-look-oled")] {
            ui.radio_value(&mut self.look, look, tr(id)).on_hover_text(tr(&format!("{id}-hint")));
          }
          if self.look != before {
            theme::set_look(ui.ctx(), self.look);
          }
        });
        ui.menu_button(tr("view-status-bar"), |ui| {
          let st = &mut self.status;
          ui.checkbox(&mut st.board, tr("view-status-board"));
          ui.checkbox(&mut st.stats, tr("view-status-stats"));
          ui.checkbox(&mut st.watches, tr("view-status-watches"));
          ui.checkbox(&mut st.pixel, tr("view-status-pixel"));
          ui.checkbox(&mut st.zoom, tr("view-status-zoom"));
          ui.checkbox(&mut st.steps, tr("view-status-steps"));
          ui.checkbox(&mut st.message, tr("view-status-message"));
        });
      });
      if ui.button(tr("menu-help")).clicked() {
        self.show_help = !self.show_help;
      }
    });
  }

  fn run_bar(&mut self, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
      let (play, icon) = if self.running { (tr("run-pause"), Icon::Pause) } else { (tr("run-play"), Icon::Play) };
      let other = if self.running { tr("run-play") } else { tr("run-pause") };
      let (back, step, reset) = (tr("run-back"), tr("run-step"), tr("run-reset"));
      let key = |icon, text, alt, enabled| theme::TransportKey { icon, text, alt, enabled, latched: false };
      let keys = [
        // Play stays pressed in while running
        theme::TransportKey { latched: self.running, ..key(icon, &play, &other, true) },
        key(Icon::Back, &back, "", self.can_step_back()),
        key(Icon::Step, &step, "", true),
        key(Icon::Reset, &reset, "", self.run_start.is_some()),
      ];
      let [play_r, back_r, step_r, reset_r]: [egui::Response; 4] = theme::transport(ui, &keys).try_into().unwrap();
      if play_r.on_hover_text("Space").clicked() {
        self.toggle_run();
      }
      let back_r = match self.back_unavailable() {
        Some(why) => back_r.on_disabled_hover_text(format!("{}\n{why}", tr("run-back-hint"))),
        None => back_r.on_hover_text(tr("run-back-hint")),
      };
      if back_r.clicked() {
        self.step_back();
      }
      if step_r.on_hover_text(".").clicked() {
        self.running = false;
        self.step(1);
      }
      if reset_r.on_hover_text(tr("run-reset-hint")).clicked() {
        self.reset();
      }
      // Run a number of steps at once, then pause (hidden for now: SHOW_RUN_N)
      if SHOW_RUN_N {
        theme::lcd(ui, |ui| {
          let suffix = format!(" {}", tr("unit-steps"));
          ui.add(egui::DragValue::new(&mut self.run_n).range(1..=RUN_N_MAX).speed(0.5).suffix(suffix).min_size(Vec2::new(84.0, 22.0)))
            .on_hover_text(tr("run-n-hint"))
        });
        if theme::button(ui, Icon::Step, &tr("run-n"), false, true).on_hover_text(tr("run-n-hint")).clicked() {
          self.running = false;
          self.step(self.run_n as u64);
        }
      }
      ui.separator();
      // The field's tooltip also gives the measured rate, which can fall
      // short of the set speed on big boards
      let measured = match self.measured_rate() {
        Some(r) if r >= 10.0 => tr!("run-measured", rate = format!("{r:.0}")),
        Some(r) => tr!("run-measured", rate = format!("{r:.1}")),
        None => tr("run-measured-paused"),
      };
      let speed_hint = format!("{}\n{measured}", tr("run-speed-hint"));
      theme::lcd(ui, |ui| {
        let suffix = format!(" {}", tr("unit-steps-per-s"));
        // As wide as the widest value it can show, so it never changes size
        let font = ui.style().override_font_id.clone().unwrap_or_else(|| egui::TextStyle::Button.resolve(ui.style()));
        let widest = ui.painter().layout_no_wrap(format!("8888.88{suffix}"), font, Color32::WHITE).size().x;
        let w = widest + 2.0 * ui.spacing().button_padding.x + 2.0;
        ui.add(egui::DragValue::new(&mut self.speed).range(sim::SPEED_TYPED).speed(0.2).max_decimals(2).suffix(suffix).min_size(Vec2::new(w, 22.0)))
          .on_hover_text(speed_hint)
          .context_menu(|ui| {
            for preset in SPEED_PRESETS {
              if ui.button(tr!("run-rate-preset", rate = preset)).clicked() {
                self.speed = preset as f32;
              }
            }
          });
      });
      ui.separator();
      // Live compile: a toggle (accent while on); beside it, compile once
      if theme::button(ui, Icon::None, &tr("run-live"), self.live, true)
        .on_hover_text(tr("run-live-hint"))
        .clicked()
      {
        self.live = !self.live;
      }
      let w = theme::row_h(ui) + 6.0;
      if theme::icon_button(ui, Icon::CompileOnce, &tr("run-compile"), w, false, self.stale())
        .on_hover_text(format!("{}\n{}", tr("run-compile"), tr("run-compile-hint")))
        .on_disabled_hover_text(format!("{}\n{}", tr("run-compile"), tr("run-compile-hint")))
        .clicked()
      {
        self.compile();
      }
    });
  }

  /// The turn bar: rotate and flip buttons for what is in hand. Over a paste
  /// it sits at the top of the canvas (the paste follows the pointer, so it
  /// could not stay above it), with Place and Cancel; over a rectangle or
  /// pixel selection, just above it. Not while dragging, nor for the whole board.
  fn turn_bar(&mut self, ctx: &egui::Context, canvas: Rect) {
    if self.drag.is_some() || self.move_drag.is_some() {
      return;
    }
    let (w, h) = (self.img.width() as i64, self.img.height() as i64);
    let px = |x: i64, y: i64| self.last_img_rect.min + Vec2::new(x as f32, y as f32) * self.zoom;
    let bounds = |xys: &[(usize, usize)]| {
      let (x0, y0) = xys.iter().fold((usize::MAX, usize::MAX), |(a, b), &(x, y)| (a.min(x), b.min(y)));
      let x1 = xys.iter().map(|p| p.0).max()?;
      Some((x0 as i64, y0 as i64, x1 as i64))
    };
    let at = if self.pasting {
      Some(Pos2::new(canvas.center().x, canvas.top() + 12.0))
    } else if !matches!(self.tool, Tool::Cursor | Tool::Select) {
      None
    } else if let Some((a, b)) = self.sel_rect {
      let (x0, y0, x1, y1) = doc::rect_bounds(a, b);
      let whole = x1 - x0 + 1 >= w && y1 - y0 + 1 >= h;
      (!whole).then(|| Pos2::new((px(x0, 0).x + px(x1 + 1, 0).x) / 2.0, px(0, y0).y))
    } else if let Some(m) = &self.sel_mask {
      bounds(m).map(|(x0, y0, x1)| Pos2::new((px(x0, 0).x + px(x1 + 1, 0).x) / 2.0, px(0, y0).y))
    } else {
      None
    };
    let Some(at) = at else { return };
    let pasting = self.pasting;
    let bar_h = if theme::touch(ctx) { 36.0 } else { 26.0 } + 10.0;
    // Above the selection, but on the canvas
    let top = if pasting { at.y } else { (at.y - bar_h - 8.0).max(canvas.top() + 8.0) };
    let mut turn = None;
    let (mut place, mut cancel) = (false, false);
    egui::Area::new(egui::Id::unique("turn-bar"))
      .fixed_pos(Pos2::new(at.x, top))
      .pivot(egui::Align2::CENTER_TOP)
      .constrain_to(canvas.shrink(4.0))
      .show(ctx, |ui| {
        egui::Frame::popup(ui.style()).inner_margin(Margin::same(4)).show(ui, |ui| {
          ui.horizontal(|ui| {
            let w = theme::row_h(ui) + 6.0;
            for (t, icon, id, key) in [
              (doc::Turn::Ccw, Icon::RotateCcw, "rotate-ccw-hint", "Shift+Alt+R"),
              (doc::Turn::Cw, Icon::RotateCw, "rotate-cw-hint", "Shift+R"),
              (doc::Turn::FlipH, Icon::FlipH, "flip-horizontal-hint", "Shift+F"),
              (doc::Turn::FlipV, Icon::FlipV, "flip-vertical-hint", "Shift+Alt+F"),
            ] {
              if theme::icon_button(ui, icon, &tr(id), w, false, true).on_hover_text(format!("{}  ({key})", tr(id))).clicked() {
                turn = Some(t);
              }
            }
            if pasting {
              ui.separator();
              place = ui.button(tr("turn-bar-place")).on_hover_text(tr("turn-bar-place-hint")).clicked();
              cancel = ui.button(tr("turn-bar-cancel")).on_hover_text(tr("turn-bar-cancel-hint")).clicked();
            }
          });
        });
      });
    if let Some(t) = turn {
      self.turn_in_hand(t);
    }
    if place {
      self.place_paste_here();
    }
    if cancel {
      self.pasting = false;
    }
  }

  /// Undo and redo, pinned to the bottom of the side panel.
  fn history_buttons(&mut self, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
    if self.side_collapsed {
      ui.horizontal(|ui| {
        if theme::icon_button(ui, Icon::Undo, &tr("edit-undo"), w, false, self.history.can_undo())
          .on_hover_text(tr!("edit-undo-hint", key = shortcut(&ctx, "Z")))
          .clicked()
        {
          self.undo();
        }
        if theme::icon_button(ui, Icon::Redo, &tr("edit-redo"), w, false, self.history.can_redo())
          .on_hover_text(tr!("edit-redo-hint", key = redo_shortcut(&ctx)))
          .clicked()
        {
          self.redo();
        }
      });
      return;
    }
    ui.horizontal(|ui| {
      if theme::button_wide(ui, Icon::Undo, &tr("edit-undo"), None, w, false, self.history.can_undo())
        .on_hover_text(tr!("edit-undo-hint", key = shortcut(&ctx, "Z")))
        .clicked()
      {
        self.undo();
      }
      if theme::button_wide(ui, Icon::Redo, &tr("edit-redo"), None, w, false, self.history.can_redo())
        .on_hover_text(tr!("edit-redo-hint", key = redo_shortcut(&ctx)))
        .clicked()
      {
        self.redo();
      }
    });
  }

  fn side_panel(&mut self, ui: &mut egui::Ui) {
    if self.side_collapsed {
      return self.side_panel_thin(ui);
    }
    theme::well(ui, |ui| {
      let col_w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
      egui::Grid::new("tools").num_columns(2).spacing([ui.spacing().item_spacing.x, 6.0]).show(ui, |ui| {
        for (i, tool) in Tool::ALL.into_iter().enumerate() {
          let (label, key) = (self.tool_label(tool), key_name(tool.key()));
          let r = theme::tool_button(ui, self.tool_icon(tool), &label, &label, Some(key), col_w, self.tool == tool)
            .on_hover_text(format!("{}  ({key})", tool.help()));
          if r.clicked() {
            self.pick_tool(ui, tool);
          }
          if i % 2 == 1 {
            ui.end_row();
          }
        }
      });
      // The tool's description and options, set into the panel. Each keeps the
      // same height for every tool (the longest description's), so the panel
      // below never moves.
      ui.add_space(3.0);
      theme::inset(ui, Margin::symmetric(8, 6), |ui| self.tool_options(ui));
    });
    ui.add_space(4.0);
    self.side_panel_colors(ui);
  }

  /// The current tool's description and options (full side panel).
  fn tool_options(&mut self, ui: &mut egui::Ui) {
    let w = ui.available_width();
    ui.set_width(w);
    let font = egui::TextStyle::Small.resolve(ui.style());
    let help_h = Tool::ALL
      .iter()
      .map(|t| ui.painter().layout(t.help(), font.clone(), Color32::WHITE, w).size().y)
      .fold(0.0, f32::max);
    fixed_height(ui, help_h, |ui| {
      ui.small(self.tool.help());
    });
    // A row of buttons, with room for the (slightly taller) brush slider
    let row = theme::row_h(ui) + 6.0;
    let half = (w - ui.spacing().item_spacing.x) / 2.0;
    fixed_height(ui, row, |ui| {
      if self.tool.has_fill() {
        ui.horizontal(|ui| {
          self.shape_choice(ui);
          ui.add_space(6.0);
          ui.checkbox(&mut self.rect_filled, tr("rect-filled"));
        });
      } else if self.tool == Tool::Fill {
        self.fill_mode(ui, half, false);
      } else if self.tool.has_brush() {
        ui.horizontal(|ui| {
          self.brush_shape_button(ui);
          // Up to SLIDER_BRUSH on the slider; type in up to MAX_BRUSH. Leave room for the number
          // (and the Eraser's background color)
          let bg = if self.tool == Tool::Eraser { BRUSH_SHAPE_W + ui.spacing().item_spacing.x } else { 0.0 };
          ui.spacing_mut().slider_width = (ui.available_width() - 64.0 - bg).max(40.0);
          ui.add(egui::Slider::new(&mut self.brush, 1..=doc::SLIDER_BRUSH).clamping(egui::SliderClamping::Never).suffix(format!(" {}", tr("unit-px"))))
            .on_hover_text(format!("{}\n{}", tr("brush"), tr("brush-hint")));
          self.brush = self.brush.clamp(1, doc::MAX_BRUSH);
          if self.tool == Tool::Eraser {
            self.eraser_bg_button(ui);
          }
        });
      }
    });
  }

  /// The primary and secondary colors, overlapping; clicking either, or the arrow, swaps them.
  fn color_pair(&mut self, ui: &mut egui::Ui, size: f32) {
    let (primary, secondary) = (tr!("color-primary-swap", color = px_name(self.primary)), tr!("color-secondary-swap", color = px_name(self.secondary)));
    let swap_hint = tr("color-swap-hint");
    let r = theme::color_pair(ui, self.primary.0, self.secondary.0, size, [&primary, &secondary, &swap_hint]);
    let clicked = r.primary.on_hover_text(primary.as_str()).clicked() | r.secondary.on_hover_text(secondary.as_str()).clicked() | r.swap.on_hover_text(swap_hint.as_str()).clicked();
    if clicked {
      std::mem::swap(&mut self.primary, &mut self.secondary);
    }
  }

  /// The side panel below the tools (full side panel).
  fn side_panel_colors(&mut self, ui: &mut egui::Ui) {
    theme::well(ui, |ui| {
      self.color_pair(ui, 20.0);
      self.palette(ui);
    });
    ui.add_space(4.0);
    theme::well(ui, |ui| self.selection_info(ui));
  }

  /// What is selected: a region (with watch and recolor), a rectangle, or nothing.
  fn selection_info(&mut self, ui: &mut egui::Ui) {
    if let Some(sel) = self.region_sel.clone() {
      ui.label(sel.describe());
      ui.small(tr!("sel-adjacent", count = sel.adjacent));
      if let (Some(_), Some(anchor)) = (sel.group, self.region_anchor) {
        let watched = self.is_watched(anchor);
        if ui
          .checkbox(&mut watched.clone(), tr("sel-watch"))
          .on_hover_text(tr("sel-watch-hint"))
          .clicked()
        {
          self.toggle_watch(anchor);
        }
      }
      if sel.group.is_some() {
        ui.horizontal(|ui| {
          ui.label(tr("sel-recolor"));
          for color in WireColor::ALL {
            let px = doc::px_of(color.resel(true));
            let resp = color_chip(ui, px, 18.0).on_hover_text(color.name());
            if resp.clicked() {
              let xys = sel.xys.clone();
              self.recolor_selected(&xys, color);
              if !self.live {
                self.compile();
              }
            }
          }
        });
      }
      if self.stale() {
        ui.colored_label(theme::c().WARN, tr("sel-stale"));
      }
    } else if let Some((a, b)) = self.sel_rect {
      let (x0, y0, x1, y1) = doc::rect_bounds(a, b);
      let (x, y) = doc::wrap_point(&self.img, (x0, y0));
      ui.label(tr!("sel-rect", w = x1 - x0 + 1, h = y1 - y0 + 1, x = x, y = y));
    } else {
      ui.small(tr("sel-none"));
    }
  }

  /// The collapsed side panel: tool icons and palette swatches, two per row.
  fn side_panel_thin(&mut self, ui: &mut egui::Ui) {
    let w = ui.available_width();
    let gap = ui.spacing().item_spacing.x;
    let half = (w - gap) / 2.0;
    ui.spacing_mut().item_spacing.y = 6.0;
    egui::Grid::new("tools-thin").num_columns(2).min_col_width(0.0).spacing([gap, 6.0]).show(ui, |ui| {
      for (i, tool) in Tool::ALL.into_iter().enumerate() {
        let r = theme::tool_button(ui, self.tool_icon(tool), "", &self.tool_label(tool), None, half, self.tool == tool)
          .on_hover_text(format!("{}\n{}", tool.tooltip(), tool.help()).trim_end());
        if r.clicked() {
          self.pick_tool(ui, tool);
        }
        if i % 2 == 1 {
          ui.end_row();
        }
      }
    });
    // The tool's options, a little apart from the tools, in a slot that keeps
    // its height for every tool, so the palette doesn't jump
    ui.add_space(THIN_OPTION_GAP);
    let row = theme::row_h(ui);
    theme::inset(ui, Margin::same(4), |ui| {
      ui.set_width(ui.available_width());
      fixed_height(ui, row, |ui| self.tool_options_thin(ui))
    });
    ui.add_space(THIN_OPTION_GAP);
    // Primary in front, secondary behind, centered
    let size = 20.0;
    ui.horizontal(|ui| {
      ui.add_space(((w - size * 1.55) / 2.0).max(0.0));
      self.color_pair(ui, size);
    });
    ui.separator();
    self.adopt_custom();
    egui::Grid::new("palette-thin").num_columns(2).min_col_width(0.0).spacing([gap, 6.0]).show(ui, |ui| {
      for color in WireColor::ALL {
        for on in [false, true] {
          let resel = color.resel(on);
          self.pick(ui, doc::px_of(resel), "", palette_key(resel), half);
        }
        ui.end_row();
      }
      for row in [[Resel::AND, Resel::XOR], [Resel::Input, Resel::Output]] {
        for resel in row {
          self.pick(ui, doc::px_of(resel), "", palette_key(resel), half);
        }
        ui.end_row();
      }
      self.pick(ui, EMPTY, "", None, half);
      self.pick_other(ui, half);
      ui.end_row();
    });
  }

  /// The current tool's options in the thin side panel: brush size, or filled shapes.
  fn tool_options_thin(&mut self, ui: &mut egui::Ui) {
    let w = ui.available_width();
    if self.tool.has_brush() {
      ui.horizontal(|ui| {
        let gap = ui.spacing().item_spacing.x;
        // (The Eraser's background color is only in the wide panel: there is no
        // room, and the thin panel is mostly for touch, without a right button.)
        ui.add_sized([w - BRUSH_SHAPE_W - gap, theme::row_h(ui)], egui::DragValue::new(&mut self.brush).range(1..=doc::MAX_BRUSH).suffix(format!(" {}", tr("unit-px"))))
          .on_hover_text(tr("brush-hint"));
        self.brush_shape_button(ui);
      });
    } else if self.tool.has_fill() {
      ui.horizontal(|ui| {
        let (icon, id) = if self.shape_ellipse { (Icon::Circle, "tool-circle") } else { (Icon::Rect, "tool-rect") };
        if theme::icon_toggle(ui, icon, &tr(id), BRUSH_SHAPE_W).on_hover_text(format!("{}\n{}", tr(id), tr("shape-hint"))).clicked() {
          self.shape_ellipse = !self.shape_ellipse;
        }
        ui.checkbox(&mut self.rect_filled, "").on_hover_text(tr("rect-filled"));
      });
    } else if self.tool == Tool::Fill {
      ui.vertical(|ui| self.fill_mode(ui, w, true));
    }
  }

  /// Fill's two modes, side by side, or `stacked` (the thin panel)
  fn fill_mode(&mut self, ui: &mut egui::Ui, width: f32, stacked: bool) {
    let mut row = |ui: &mut egui::Ui| {
      for (region, id) in [(false, "fill-pixels"), (true, "fill-region")] {
        if theme::button_wide(ui, Icon::None, &tr(id), None, width, self.fill_region == region, true)
          .on_hover_text(tr(&format!("{id}-hint")))
          .clicked()
        {
          self.fill_region = region;
        }
      }
    };
    if stacked {
      row(ui);
    } else {
      ui.horizontal(|ui| row(ui));
    }
  }

  /// Whether a Fill click now fills a region: the mode, flipped while Shift is held
  fn fills_region(&self, ui: &egui::Ui) -> bool {
    self.fill_region != ui.input(|i| i.modifiers.shift)
  }

  /// The brush, as set for Pencil, Eraser and Line
  fn brush(&self) -> doc::Brush {
    doc::Brush { size: self.brush, round: self.brush_round }
  }

  /// The brush's shape (square or round), as a bare icon; click to switch.
  fn brush_shape_button(&mut self, ui: &mut egui::Ui) {
    let (icon, id) = if self.brush_round { (Icon::BrushRound, "brush-round") } else { (Icon::BrushSquare, "brush-square") };
    if theme::icon_toggle(ui, icon, &tr(id), BRUSH_SHAPE_W).on_hover_text(tr("brush-shape-hint")).clicked() {
      self.brush_round = !self.brush_round;
    }
  }

  /// A tool's icon; Shape's shows the shape it draws
  fn tool_icon(&self, tool: Tool) -> Icon {
    match tool {
      Tool::Shape if self.shape_ellipse => Icon::Circle,
      t => t.icon(),
    }
  }

  /// A tool's name; Shape is named for the shape it draws
  fn tool_label(&self, tool: Tool) -> String {
    match tool {
      Tool::Shape if self.shape_ellipse => tr("tool-circle"),
      Tool::Shape => tr("tool-rect"),
      t => t.label(),
    }
  }

  /// Shape's two shapes, as icon buttons
  fn shape_choice(&mut self, ui: &mut egui::Ui) {
    for (ellipse, icon, id) in [(false, Icon::Rect, "tool-rect"), (true, Icon::Circle, "tool-circle")] {
      if theme::icon_button(ui, icon, &tr(id), 28.0, self.shape_ellipse == ellipse, true)
        .on_hover_text(format!("{}\n{}", tr(id), tr("shape-hint")))
        .clicked()
      {
        self.shape_ellipse = ellipse;
      }
    }
  }

  /// The color the Eraser's right button erases to: a swatch that opens a
  /// menu with black, transparent, and a color picker.
  fn eraser_bg_button(&mut self, ui: &mut egui::Ui) {
    let r = color_chip(ui, self.eraser_bg, BRUSH_SHAPE_W).on_hover_text(format!("{}: {}", tr("eraser-background"), px_name(self.eraser_bg)));
    egui::Popup::menu(&r).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
      ui.label(tr("eraser-background"));
      ui.horizontal(|ui| {
        for (px, id) in [(EMPTY, "eraser-black"), (doc::CLEAR, "eraser-transparent")] {
          if ui.selectable_label(self.eraser_bg == px, tr(id)).clicked() {
            self.eraser_bg = px;
          }
        }
      });
      let mut c = color32(self.eraser_bg);
      if egui::color_picker::color_picker_color32(ui, &mut c, egui::color_picker::Alpha::OnlyBlend) {
        self.eraser_bg = Rgba(c.to_srgba_unmultiplied());
      }
    });
  }

  /// The color a stroke draws with: the primary or secondary color, or for
  /// the Eraser, transparent or its background color.
  fn draw_color(&self, secondary: bool) -> Px {
    match (self.tool, secondary) {
      (Tool::Eraser, false) => doc::CLEAR,
      (Tool::Eraser, true) => self.eraser_bg,
      (_, true) => self.secondary,
      (_, false) => self.primary,
    }
  }

  /// A click on a tool button. Shift+click on Shape switches the shape.
  fn pick_tool(&mut self, ui: &egui::Ui, tool: Tool) {
    if tool == Tool::Shape && ui.input(|i| i.modifiers.shift) {
      self.shape_ellipse = !self.shape_ellipse;
    }
    self.tool = tool;
    self.pasting = false;
  }

  /// An off-palette primary (e.g. from the eyedropper) becomes "other".
  fn adopt_custom(&mut self) {
    if doc::resel_of(self.primary) == Resel::Empty && self.primary != EMPTY {
      self.custom = self.primary;
    }
  }

  /// The "other" palette button: any color off the palette (decoration). Click to pick it and edit it.
  fn pick_other(&mut self, ui: &mut egui::Ui, width: f32) {
    let custom = self.custom;
    let r = self.pick_with(ui, custom, &tr("palette-other"), None, width, true);
    egui::Popup::menu(&r).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
      let mut c = color32(self.custom);
      if egui::color_picker::color_picker_color32(ui, &mut c, egui::color_picker::Alpha::OnlyBlend) {
        self.custom = Rgba(c.to_srgba_unmultiplied());
        self.primary = self.custom;
      }
    });
  }

  /// Palette buttons, grouped: wires by color (off, on), then nodes, then other colors.
  fn palette(&mut self, ui: &mut egui::Ui) {
    self.adopt_custom();
    let gap = ui.spacing().item_spacing.x;
    let full = ui.available_width();
    let half = (full - gap) / 2.0;
    let label_w = 58.0;
    let wire_w = (full - label_w - 2.0 * gap) / 2.0;
    let key_of = palette_key;
    ui.add_space(2.0);
    egui::Grid::new("palette-wires").num_columns(3).spacing([gap, 5.0]).show(ui, |ui| {
      for color in WireColor::ALL {
        theme::cell_label(ui, capitalize(&color.name()).as_str(), label_w);
        for on in [false, true] {
          let resel = color.resel(on);
          self.pick(ui, doc::px_of(resel), &tr(if on { "palette-on" } else { "palette-off" }), key_of(resel), wire_w);
        }
        ui.end_row();
      }
    });
    ui.add_space(6.0);
    egui::Grid::new("palette-nodes").num_columns(2).spacing([gap, 5.0]).show(ui, |ui| {
      for row in [[(Resel::AND, "palette-and"), (Resel::XOR, "palette-xor")], [(Resel::Input, "palette-input"), (Resel::Output, "palette-output")]] {
        for (resel, text) in row {
          self.pick(ui, doc::px_of(resel), &tr(text), key_of(resel), half);
        }
        ui.end_row();
      }
      self.pick(ui, EMPTY, &tr("palette-empty"), key_of(Resel::Empty), half);
      self.pick_other(ui, half);
      ui.end_row();
    });
    self.recent_color_row(ui);
  }

  /// Off-palette colors used lately, as small swatches under the palette:
  /// click for the primary color, right-click for the secondary.
  fn recent_color_row(&mut self, ui: &mut egui::Ui) {
    if self.recent_colors.is_empty() {
      return;
    }
    ui.add_space(5.0);
    ui.horizontal(|ui| {
      ui.spacing_mut().item_spacing.x = 6.0;
      theme::cell_label(ui, &tr("palette-recent"), 58.0);
      for px in self.recent_colors.clone() {
        let r = theme::mini_swatch(ui, px.0, &px_name(px), 18.0, self.primary == px)
          .on_hover_text(format!("{}\n{}", px_name(px), tr("palette-hint")));
        if r.clicked() {
          self.primary = px;
        }
        if r.secondary_clicked() {
          self.secondary = px;
        }
      }
    });
  }

  /// Keep an off-palette color (decoration) among the recent colors, first.
  /// Palette colors, Empty and fully see-through pixels are not kept.
  fn remember_color(&mut self, px: Px) {
    if doc::resel_of(px) != Resel::Empty || px == EMPTY || px[3] == 0 {
      return;
    }
    self.recent_colors.retain(|&c| c != px);
    self.recent_colors.insert(0, px);
    self.recent_colors.truncate(RECENT_COLORS);
  }

  /// One palette button: left click sets the primary color, right click the secondary.
  /// A palette button. In the thin side panel, only its swatch shows.
  fn pick(&mut self, ui: &mut egui::Ui, px: Px, text: &str, hint: Option<String>, width: f32) -> egui::Response {
    self.pick_with(ui, px, text, hint, width, false)
  }

  /// A palette button; `split` for the color of your choice (a split circle)
  fn pick_with(&mut self, ui: &mut egui::Ui, px: Px, text: &str, hint: Option<String>, width: f32, split: bool) -> egui::Response {
    let selected = self.primary == px;
    let key = hint.as_deref().map(|k| format!("  ({k})")).unwrap_or_default();
    let name = if split { format!("{text} – {}", px_name(px)) } else { px_name(px) };
    let lit = doc::resel_of(px).wire_state() == Some(true);
    // Its character in ASCII boards, for palette colors only
    let resel = doc::resel_of(px);
    let ascii = if doc::px_of(resel) == px { theme::Ascii { text: doc::ascii_of(resel), bold: self.bold_ascii } } else { theme::Ascii::NONE };
    let r = if split {
      theme::split_swatch_button(ui, px.0, &px_name(px), width, selected, if self.side_collapsed { 6.0 } else { f32::INFINITY })
    } else if self.side_collapsed {
      theme::swatch_only(ui, color32(px), &px_name(px), width, selected, lit, ascii)
    } else {
      theme::swatch_button(ui, color32(px), text, hint.as_deref(), width, selected, lit, ascii)
    }
    .on_hover_text(format!("{name}{key}\n{}", tr("palette-hint")));
    if r.clicked() {
      self.primary = px;
    }
    if r.secondary_clicked() {
      self.secondary = px;
    }
    r
  }

  /// The symbol of each node pixel in view (+ input, & AND, ^ XOR, = output),
  /// dark on bright colors and light on dark ones. At most one per pixel on
  /// screen, so the cost depends on the window, not the board.
  fn paint_glyphs(&self, painter: &egui::Painter, vis: Rect, to_px: &impl Fn(Pos2) -> (i64, i64), px_rect: &impl Fn(i64, i64) -> Rect) {
    if !vis.is_positive() {
      return;
    }
    let font = egui::FontId::new((self.zoom * 0.62).min(28.0), egui::FontFamily::Name(theme::BOLD.into()));
    let galleys = [(Resel::Input, "+"), (Resel::AND, "&"), (Resel::XOR, "^"), (Resel::Output, "=")].map(|(resel, text)| {
      let [r, g, b, _] = doc::px_of(resel).0;
      let luma = 0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32;
      let color = if luma > 110.0 { Color32::from_black_alpha(150) } else { Color32::from_white_alpha(130) };
      (resel, painter.layout_no_wrap(text.to_owned(), font.clone(), color))
    });
    let (x0, y0) = to_px(vis.min);
    let (x1, y1) = to_px(vis.max);
    let (w, h) = (self.img.width() as i64, self.img.height() as i64);
    for y in y0.max(0)..=y1.min(h - 1) {
      for x in x0.max(0)..=x1.min(w - 1) {
        let resel = doc::resel_of(*self.img.get_pixel(x as u32, y as u32));
        if let Some((_, g)) = galleys.iter().find(|(r, _)| *r == resel) {
          painter.galley(px_rect(x, y).center() - g.size() / 2.0, g.clone(), Color32::WHITE);
        }
      }
    }
  }

  /// The status bar, in segments: the board, its counts, the watches, the
  /// pixel under the mouse, and the last message. A new message lights an
  /// amber light beside it, which fades out.
  fn status_bar(&mut self, ui: &mut egui::Ui) {
    let now = ui.input(|i| i.time);
    if self.message != self.message_seen {
      let old = std::mem::replace(&mut self.message_seen, self.message.clone());
      if !old.is_empty() {
        self.message_log.push(old);
        let n = self.message_log.len();
        self.message_log.drain(..n.saturating_sub(MESSAGE_LOG));
      }
      self.message_at = now;
    }
    ui.horizontal(|ui| {
      ui.spacing_mut().item_spacing.x = 6.0;
      let s = self.stats;
      let parts = self.status;
      if parts.zoom {
        self.zoom_segment(ui);
      }
      if parts.steps {
        // The step count of the run, kept one width as it grows
        theme::segment(ui, false, |ui| {
          ui.set_min_width(64.0);
          ui.label(tr!("run-step-count", steps = self.steps));
        });
      }
      if parts.board {
        theme::segment(ui, false, |ui| {
          ui.label(tr!("status-file", name = self.shown_name(), w = self.img.width(), h = self.img.height()));
          if self.stale() {
            ui.colored_label(theme::c().WARN, tr("status-not-compiled"));
          }
          if self.autosave_failed {
            ui.colored_label(theme::c().WARN, tr("status-not-autosaved")).on_hover_text(tr("status-not-autosaved-hint"));
          }
        });
      }
      if parts.stats {
        theme::segment(ui, false, |ui| {
          ui.spacing_mut().item_spacing.x = 4.0;
          theme::badge(ui, &tr!("status-wires", count = s.wires), None);
          theme::badge(ui, &tr!("status-on", count = s.wires_on), Some(s.wires_on > 0));
          theme::badge(ui, &tr!("status-groups", count = s.groups), None);
          theme::badge(ui, &tr!("status-inputs", count = s.inputs), None);
          theme::badge(ui, &tr!("status-logic", count = s.logic), None);
          theme::badge(ui, &tr!("status-outputs", count = s.outputs), None);
        });
      }
      if parts.watches && !self.watches.is_empty() {
        theme::segment(ui, false, |ui| {
          ui.label(tr!("status-watching", count = self.watches.len()));
          if ui.small_button(tr("status-clear")).on_hover_text(tr("status-clear-hint")).clicked() {
            self.watches.clear();
          }
        });
      }
      if let Some((x, y)) = self.hover.filter(|_| parts.pixel) {
        if let Some(px) = self.img.get_pixel_checked(x as u32, y as u32) {
          let text = tr!("status-hover", x = x, y = y, pixel = px_name(*px));
          theme::segment(ui, false, |ui| ui.label(text));
        }
      }
      if !parts.message {
        return;
      }
      theme::segment(ui, true, |ui| {
        let fade = 1.5;
        let level = if self.message.is_empty() { 0.0 } else { (1.0 - (now - self.message_at) / fade).clamp(0.0, 1.0) as f32 };
        if level > 0.0 {
          ui.ctx().request_repaint();
        }
        theme::led(ui, theme::LED_AMBER, level);
        // Click for the messages before it
        let r = ui.add(egui::Label::new(&self.message).sense(Sense::click()));
        if self.message_log.is_empty() {
          return;
        }
        let r = r.on_hover_text(tr("status-history-hint"));
        egui::Popup::menu(&r).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
          ui.label(egui::RichText::new(tr("status-history")).strong());
          for m in self.message_log.iter().rev() {
            ui.label(m);
          }
        });
      });
    });
  }

  fn dialogs(&mut self, ctx: &egui::Context) {
    self.component_dialog(ctx);
    if let Some((mut w, mut h)) = self.new_dialog {
      let mut open = true;
      let mut create = false;
      egui::Window::new(tr("dialog-new")).open(&mut open).collapsible(false).show(ctx, |ui| {
        size_fields(ui, &mut w, &mut h);
        create = ui.button(tr("dialog-create")).clicked();
      });
      self.new_dialog = if create || !open { None } else { Some((w, h)) };
      if create {
        self.replace_doc(String::new(), doc::blank(w, h));
        self.message = tr!("msg-new-board", w = w, h = h);
      }
    }
    if let Some((mut w, mut h)) = self.resize_dialog {
      let mut open = true;
      let mut apply = false;
      egui::Window::new(tr("dialog-resize")).open(&mut open).collapsible(false).show(ctx, |ui| {
        size_fields(ui, &mut w, &mut h);
        ui.small(tr("dialog-resize-note"));
        apply = ui.button(tr("dialog-resize-apply")).clicked();
      });
      self.resize_dialog = if apply || !open { None } else { Some((w, h)) };
      if apply {
        self.transform(|img| doc::resize(img, w, h));
        self.fit_pending = true;
      }
    }
    if let Some((mut nx, mut ny)) = self.tile_dialog {
      let mut open = true;
      let mut apply = false;
      let (w, h) = self.img.dimensions();
      egui::Window::new(tr("dialog-tile")).open(&mut open).collapsible(false).show(ctx, |ui| {
        egui::Grid::new("tile-fields").num_columns(2).show(ui, |ui| {
          ui.label(tr("dialog-tile-columns"));
          stepper(ui, &mut nx, (doc::MAX_SIDE / w).max(1));
          ui.end_row();
          ui.label(tr("dialog-tile-rows"));
          stepper(ui, &mut ny, (doc::MAX_SIDE / h).max(1));
          ui.end_row();
        });
        ui.small(tr!("dialog-tile-note", w = w * nx, h = h * ny, nx = nx, ny = ny));
        apply = ui.button(tr("dialog-tile-apply")).clicked();
      });
      self.tile_dialog = if apply || !open { None } else { Some((nx, ny)) };
      if apply {
        self.sel_rect = None;
        self.transform(|img| doc::tile(img, nx, ny));
        self.fit_pending = true;
        self.message = tr!("msg-tiled", nx = nx, ny = ny);
      }
    }
    if let Some(mut d) = self.gif_dialog.take() {
      let mut open = true;
      let mut export = false;
      let max_scale = (doc::MAX_SIDE / self.img.width().max(self.img.height())).max(1);
      egui::Window::new(tr("dialog-gif")).open(&mut open).collapsible(false).show(ctx, |ui| {
        ui.add(egui::Slider::new(&mut d.steps, 1..=512).text(tr("dialog-gif-steps")));
        ui.add(egui::Slider::new(&mut d.delay_ms, 10..=2000).text(tr("dialog-gif-delay")));
        ui.add(egui::Slider::new(&mut d.scale, 1..=max_scale.min(64)).text(tr("dialog-gif-scale")));
        ui.small(tr("dialog-gif-note"));
        export = ui.button(tr("dialog-gif-export")).clicked();
      });
      if export {
        self.export_gif(d.steps, d.delay_ms, d.scale);
      } else if open {
        self.gif_dialog = Some(d);
      }
    }
    if let Some(mut url) = self.url_dialog.take() {
      let mut open = true;
      let mut go = false;
      egui::Window::new(tr("dialog-url")).open(&mut open).collapsible(false).default_width(420.0).show(ctx, |ui| {
        let r = ui.add(
          egui::TextEdit::singleline(&mut url).hint_text("https://example.com/circuit.png").desired_width(400.0),
        );
        r.request_focus();
        go = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        ui.small(tr("dialog-url-note"));
        go |= ui.add_enabled(!url.trim().is_empty(), egui::Button::new(tr("dialog-url-open"))).clicked();
      });
      if go && !url.trim().is_empty() {
        self.open_url(url.trim(), ctx);
      } else if open {
        self.url_dialog = Some(url);
      }
    }
    if let Some((name, img, o)) = self.expand_dialog.take() {
      let (w, h) = self.img.dimensions();
      let to = self.expand_for(&img).unwrap_or((w, h));
      let mut open = true;
      let (mut expand, mut cancel) = (false, false);
      egui::Window::new(tr("dialog-expand"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
          ui.label(tr!("dialog-expand-note", name = name.as_str(), cw = img.width(), ch = img.height(), w = w, h = h));
          ui.horizontal(|ui| {
            expand = ui.button(tr!("dialog-expand-ok", w = to.0, h = to.1)).clicked();
            cancel = ui.button(tr("dialog-expand-cancel")).clicked();
          });
        });
      if expand {
        // The board grows right and down, and the component goes where it
        // was dropped, moved in only as far as it must to fit. One undo
        // takes back both
        let fit = |o: i64, c: u32, old: u32, new: u32| if new > old { o.clamp(0, (new - c) as i64) } else { o.rem_euclid(new as i64) };
        let at = (fit(o.0, img.width(), w, to.0), fit(o.1, img.height(), h, to.1));
        let base = doc::resize(&self.img, to.0, to.1);
        let mut big = base.clone();
        doc::paste_wrapped(&mut big, &img, at.0, at.1);
        let held = self.held();
        self.transform(|_| big);
        self.history.note_held(held);
        self.fit_pending = true;
        self.paste_img = None;
        self.paste_from_component = None;
        self.message = tr!("msg-board-expanded", w = to.0, h = to.1);
        self.float_placed(base, img, at, false, true);
      } else if open && !cancel {
        self.expand_dialog = Some((name, img, o));
      } else {
        // Still in hand, to drop somewhere else or put back
        self.pasting = true;
      }
    }
    if let Some((name, img)) = self.drop_dialog.take() {
      let mut open = true;
      let (mut confirm, mut cancel) = (false, false);
      egui::Window::new(tr("dialog-drop"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
          ui.label(tr!("dialog-drop-note", name = name.as_str(), w = img.width(), h = img.height()));
          ui.horizontal(|ui| {
            confirm = ui.button(tr("dialog-drop-open")).clicked();
            cancel = ui.button(tr("dialog-drop-cancel")).clicked();
          });
        });
      if confirm {
        self.open_image(name, img);
      } else if open && !cancel {
        self.drop_dialog = Some((name, img));
      }
    }
    if self.show_help {
      let mut open = self.show_help;
      let max_h = (ctx.content_rect().height() - 120.0).max(200.0);
      egui::Window::new(tr("help-title")).open(&mut open).default_width(520.0).default_height(max_h.min(640.0)).default_pos([260.0, 70.0]).show(ctx, |ui| {
        egui::ScrollArea::vertical().max_height(max_h).auto_shrink([false, false]).show(ui, help_ui);
      });
      self.show_help = open;
    }
  }

  // ---------------------------------------------------------------- canvas

  fn canvas(&mut self, ui: &mut egui::Ui) {
    let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
    let area = resp.rect;
    self.last_canvas = area;
    let (w, h) = (self.img.width() as f32, self.img.height() as f32);

    if self.fit_pending {
      self.zoom = ((area.width() - 32.0) / w).min((area.height() - 32.0) / h).clamp(MIN_ZOOM, 64.0);
      if self.zoom >= 1.0 {
        self.zoom = self.zoom.floor();
      }
      self.pan = Vec2::ZERO;
      self.fit_pending = false;
    }

    // Zoom (pinch / ctrl+scroll) about the cursor, and scroll to pan
    if resp.hovered() {
      let (zoom_delta, scroll) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta()));
      if zoom_delta != 1.0 {
        if let Some(p) = resp.hover_pos() {
          self.zoom_to(self.zoom * zoom_delta, p);
        }
      }
      self.pan += scroll;
    }
    // The Cursor pans when a drag starts off the selection
    if self.tool == Tool::Cursor && resp.drag_started_by(egui::PointerButton::Primary) && !self.pasting {
      let (r, z) = (self.last_img_rect, self.zoom);
      let origin = ui.input(|i| i.pointer.press_origin()).map(|p| (p - r.min) / z);
      self.cursor_pan = !origin.is_some_and(|v| self.on_selection((v.x.floor() as i64, v.y.floor() as i64)));
    }
    if !resp.dragged() {
      self.cursor_pan = false;
    }
    let pan_drag = resp.dragged_by(egui::PointerButton::Middle) || (self.cursor_pan && resp.dragged());
    if pan_drag {
      self.pan += resp.drag_delta();
    }

    let size = Vec2::new(w, h) * self.zoom;
    // However it was moved or zoomed, some of the board stays in view
    let reach = (area.size() + size) / 2.0 - size.min(Vec2::splat(KEEP_IN_VIEW)).min(area.size());
    self.pan = self.pan.clamp(-reach, reach);
    let img_rect = Rect::from_center_size(area.center() + self.pan, size);
    self.last_img_rect = img_rect;
    let zoom = self.zoom;
    let to_px = move |p: Pos2| -> (i64, i64) {
      let v = (p - img_rect.min) / zoom;
      (v.x.floor() as i64, v.y.floor() as i64)
    };
    let px_rect = move |x: i64, y: i64| -> Rect {
      Rect::from_min_size(img_rect.min + Vec2::new(x as f32, y as f32) * zoom, Vec2::splat(zoom))
    };

    let hover_raw = resp.hover_pos().map(to_px);
    self.hover = match hover_raw {
      Some(p) if self.show_wrap => Some(doc::wrap_point(&self.img, p)),
      p => p.filter(|&(x, y)| x >= 0 && y >= 0 && x < w as i64 && y < h as i64),
    };

    if resp.hovered() && self.tool == Tool::Cursor && !self.pasting {
      let icon = if self.move_drag.is_some() || pan_drag {
        egui::CursorIcon::Grabbing
      } else if self.hover.is_some_and(|p| self.on_selection(p)) {
        egui::CursorIcon::Grab
      } else {
        egui::CursorIcon::Default
      };
      ui.ctx().set_cursor_icon(icon);
    }
    if !pan_drag {
      self.canvas_input(ui, &resp, to_px);
    }

    // Textures
    if self.texture.is_none() || self.tex_gen != self.img_gen {
      let image = color_image(&self.img);
      match &mut self.texture {
        Some(t) => t.set(image, TextureOptions::NEAREST),
        None => self.texture = Some(ui.ctx().load_texture("board", image, TextureOptions::NEAREST)),
      }
      self.tex_gen = self.img_gen;
    }
    if self.sel_outline.is_none() {
      if let Some(xys) = self.region_sel.as_ref().map(|s| &s.xys).or(self.sel_mask.as_ref()) {
        self.sel_outline = Some(Outline::new(self.img.width(), self.img.height(), xys));
      }
    }
    // What a Cursor click would select, or a Fill click fill by region,
    // outlined when zoomed in
    let region_fill = self.tool == Tool::Fill && self.fills_region(ui);
    let hover_key = match (&self.rc, self.hover) {
      (Some(rc), Some((x, y)))
        if self.tool == Tool::Cursor && !self.pasting && self.move_drag.is_none() && !pan_drag && self.zoom >= outline::MIN_EDGE_ZOOM =>
      {
        let selected = self.region_sel.as_ref().map(|s| s.group.map_or((false, s.region), |g| (true, g.0)));
        sim::selectable_id(rc, x as usize, y as usize).filter(|id| Some(*id) != selected).map(|id| (self.compile_gen, id))
      }
      (Some(rc), Some((x, y))) if region_fill && !self.stale() && !pan_drag && self.zoom >= outline::MIN_EDGE_ZOOM => {
        sim::region_at(rc, x as usize, y as usize).map(|r| (self.compile_gen, (false, r)))
      }
      _ => None,
    };
    match (hover_key, &self.rc) {
      (Some(key), Some(rc)) if self.hover_outline.as_ref().is_none_or(|h| h.key != key) => {
        let outline = Outline::new(self.img.width(), self.img.height(), &sim::selectable_xys(rc, key.1));
        self.hover_outline = Some(HoverOutline { key, outline });
      }
      (Some(_), _) => {}
      (None, _) => self.hover_outline = None,
    }

    // Draw
    painter.add(theme::vgradient(area, 0.0, theme::c().CANVAS));
    theme::mat(&painter, area, img_rect.min, self.zoom);
    theme::vignette(&painter, area, 90);
    // The board as a screen set into the desk. Not with wrap-around shown:
    // the copies sit right against the board
    let bezel = bezel_width(self.zoom);
    if !self.show_wrap && bezel >= 1.0 {
      theme::bezel(&painter, img_rect, bezel);
    }
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let tex = self.texture.as_ref().unwrap().id();
    if self.show_wrap {
      for dy in -1..=1 {
        for dx in -1..=1 {
          if dx != 0 || dy != 0 {
            let r = img_rect.translate(Vec2::new(dx as f32 * size.x, dy as f32 * size.y));
            painter.image(tex, r, uv, Color32::from_white_alpha(90));
          }
        }
      }
    }
    self.paint_board(ui, &painter, img_rect, img_rect);
    // A file dragged over the window will open here
    if ui.input(|i| !i.raw.hovered_files.is_empty()) {
      theme::drop_glow(&painter, img_rect.expand(if self.show_wrap { 0.0 } else { bezel }));
    }
    // With wrap-around shown, the selection shows on the copies too
    let tiles: Vec<Vec2> = if self.show_wrap {
      (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| Vec2::new(dx as f32 * size.x, dy as f32 * size.y))).collect()
    } else {
      vec![Vec2::ZERO]
    };
    if self.show_glyphs && self.zoom >= GLYPH_ZOOM {
      self.paint_glyphs(&painter, img_rect.intersect(area), &to_px, &px_rect);
    }
    if self.show_grid && self.zoom >= GRID_ZOOM {
      let stroke = Stroke::new(1.0, Color32::from_white_alpha(18));
      let vis = img_rect.intersect(area);
      let (x0, y0) = to_px(vis.min);
      let (x1, y1) = to_px(vis.max);
      for x in x0.max(0)..=(x1 + 1).min(w as i64) {
        let sx = img_rect.min.x + x as f32 * self.zoom;
        painter.line_segment([Pos2::new(sx, vis.min.y), Pos2::new(sx, vis.max.y)], stroke);
      }
      for y in y0.max(0)..=(y1 + 1).min(h as i64) {
        let sy = img_rect.min.y + y as f32 * self.zoom;
        painter.line_segment([Pos2::new(vis.min.x, sy), Pos2::new(vis.max.x, sy)], stroke);
      }
    }
    if self.show_wrap {
      painter.rect_stroke(img_rect, 0.0, Stroke::new(1.0, Color32::from_gray(120)), egui::StrokeKind::Outside);
    }
    if let Some(HoverOutline { outline: o, .. }) = &mut self.hover_outline {
      o.paint(&painter, img_rect, self.zoom, &tiles, area, outline::HOVERED);
    }
    // Marching ants on the selection
    let ants = (self.sel_outline.is_some() || self.sel_rect.is_some()).then(|| ants_phase(ui));
    // They march only while some are drawn: not drawn as an image (zoomed
    // out, or too many edges) or out of view
    let mut ants_drawn = false;
    if let Some(o) = &mut self.sel_outline {
      ants_drawn |= o.paint(&painter, img_rect, self.zoom, &tiles, area, outline::Style { ants, ..outline::SELECTED });
    }

    // Previews
    if let Some(d) = &self.drag {
      let color = self.draw_color(d.secondary);
      let c = Color32::from_rgba_unmultiplied(color[0], color[1], color[2], 200);
      match self.tool {
        Tool::Line => {
          for (x, y) in doc::brush_line_points(d.start, d.last, self.brush()) {
            painter.rect_filled(px_rect(x, y), 0.0, c);
          }
        }
        Tool::Shape if !self.shape_ellipse => {
          let (a, b) = shape_corners(ui, d);
          let (x0, y0, x1, y1) = doc::rect_bounds(a, b);
          if self.rect_filled {
            painter.rect_filled(px_rect(x0, y0).union(px_rect(x1, y1)), 0.0, c);
          } else {
            let r = px_rect(x0, y0).union(px_rect(x1, y1));
            painter.rect_stroke(r.shrink(self.zoom / 2.0), 0.0, Stroke::new(self.zoom, c), egui::StrokeKind::Middle);
          }
        }
        Tool::Shape => {
          let (a, b) = shape_corners(ui, d);
          for (x, y) in doc::ellipse_points(a, b, self.rect_filled) {
            painter.rect_filled(px_rect(x, y), 0.0, c);
          }
        }
        _ => {}
      }
    }
    if let Some((a, b)) = self.sel_rect {
      let (x0, y0, x1, y1) = doc::rect_bounds(a, b);
      let r = px_rect(x0, y0).union(px_rect(x1, y1));
      for &off in &tiles {
        let r = r.translate(off);
        painter.rect_stroke(r, 0.0, Stroke::new(1.5, Color32::BLACK), egui::StrokeKind::Outside);
        painter.rect_stroke(r.expand(1.5), 0.0, Stroke::new(1.0, Color32::BLACK), egui::StrokeKind::Outside);
        // White dashes on the black line, marching clockwise
        let l = r.expand(0.75);
        let path = [l.left_top(), l.right_top(), l.right_bottom(), l.left_bottom(), l.left_top()];
        let phase = ants.unwrap_or(0.0);
        ants_drawn |= ants.is_some() && r.expand(3.0).intersects(area);
        painter.extend(egui::Shape::dashed_line_with_offset(&path, Stroke::new(1.5, Color32::WHITE), &[4.0], &[4.0], outline::ANTS_PERIOD - phase));
      }
    }
    if ants_drawn && !theme::reduced_motion() {
      ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(1.0 / ANTS_STEPS_PER_SECOND));
    }
    if self.pasting {
      // (Over the canvas even while a component is dragged here from the panel)
      let pointer = ui.input(|i| i.pointer.hover_pos()).filter(|&p| resp.contains_pointer() && area.contains(p));
      if let Some(p) = pointer {
        self.paste_at = Some(to_px(p));
      }
      if let (Some(clip), Some((x, y))) = (&self.paste_img, self.paste_at) {
        if self.paste_texture.is_none() {
          self.paste_texture = Some(ui.ctx().load_texture("paste", color_image(clip), TextureOptions::NEAREST));
        }
        let (x, y) = self.paste_origin((x, y));
        let r = Rect::from_min_size(px_rect(x, y).min, Vec2::new(clip.width() as f32, clip.height() as f32) * self.zoom);
        // Floating over the board: a soft shadow below it, and the board
        // under it painted again, so the shadow falls only around it
        let shadow = egui::Shadow { offset: [4, 6], blur: 14, spread: 0, color: Color32::from_black_alpha(150) };
        painter.add(shadow.as_shape(r, 0.0));
        self.paint_board(ui, &painter, img_rect, r.intersect(img_rect));
        painter.image(self.paste_texture.as_ref().unwrap().id(), r, uv, Color32::from_white_alpha(200));
        painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::WHITE), egui::StrokeKind::Outside);
      }
    }
    // Watched wire groups: a ring on the pixel each was picked by
    for &(x, y) in &self.watches {
      let c = px_rect(x as i64, y as i64).center();
      let r = (self.zoom * 0.32).max(3.0);
      painter.circle_stroke(c, r + 1.0, Stroke::new(1.0, Color32::BLACK));
      painter.circle_stroke(c, r, Stroke::new(1.5, Color32::from_rgb(0xff, 0xd8, 0x4a)));
    }
    if let Some((x, y)) = hover_raw.filter(|_| self.hover.is_some()) {
      // In the color it will draw (opaque), over a dark line so it shows on
      // any color; the Eraser and the picker in white
      let ink = match self.tool {
        Tool::Eraser | Tool::Eyedropper => Color32::WHITE,
        _ => brush_ink(self.primary),
      };
      let halo = Stroke::new(3.0, Color32::from_black_alpha(170));
      let line = Stroke::new(1.0, ink);
      if self.tool.has_brush() {
        // The brush's footprint
        let ((x0, y0), n) = doc::brush_square((x, y), self.brush);
        let r = px_rect(x0, y0).union(px_rect(x0 + n - 1, y0 + n - 1));
        if self.brush_round && n > 2 && self.zoom > 2.0 {
          // Zoomed in, the pixels it really covers
          let origin = px_rect(x, y).min;
          let corner = |(cx, cy): (i64, i64)| origin + Vec2::new(cx as f32, cy as f32) * self.zoom;
          let edges = doc::outline_edges(&self.brush().footprint());
          for stroke in [halo, line] {
            for [a, b] in &edges {
              painter.line_segment([corner(*a), corner(*b)], stroke);
            }
          }
        } else if self.brush_round && n > 2 {
          for stroke in [halo, line] {
            painter.circle_stroke(r.center(), r.width() / 2.0 - 0.5, stroke);
          }
        } else {
          for stroke in [halo, line] {
            painter.rect_stroke(r.shrink(0.5), 0.0, stroke, egui::StrokeKind::Middle);
          }
        }
      } else if self.tool.is_shape() || matches!(self.tool, Tool::Fill | Tool::Eyedropper) {
        for stroke in [halo, line] {
          painter.rect_stroke(px_rect(x, y).shrink(0.5), 0.0, stroke, egui::StrokeKind::Middle);
        }
      }
    }
    self.minimap(ui, area, img_rect);
  }

  /// Paint the part of the board drawn at `img_rect` that falls in `part`:
  /// zoomed in, see-through pixels show gray checks, so they don't look
  /// like Empty (black).
  fn paint_board(&mut self, ui: &egui::Ui, painter: &egui::Painter, img_rect: Rect, part: Rect) {
    if !part.is_positive() {
      return;
    }
    let (w, h) = (self.img.width() as f32, self.img.height() as f32);
    let t = |p: Pos2| ((p - img_rect.min) / img_rect.size()).to_pos2();
    let uv = Rect::from_min_max(t(part.min), t(part.max));
    if self.zoom >= CHECKS_ZOOM {
      let checks = self.checks.get_or_insert_with(|| {
        let (a, b) = (Color32::from_gray(0x34), Color32::from_gray(0x44));
        let image = egui::ColorImage::new([2, 2], vec![a, b, b, a]);
        ui.ctx().load_texture("checks", image, TextureOptions::NEAREST_REPEAT)
      });
      // One whole 2x2 texture per board pixel: four checks to a pixel
      let reps = Rect::from_min_max(Pos2::new(uv.min.x * w, uv.min.y * h), Pos2::new(uv.max.x * w, uv.max.y * h));
      painter.image(checks.id(), part, reps, Color32::WHITE);
    }
    painter.image(self.texture.as_ref().unwrap().id(), part, uv, Color32::WHITE);
  }

  /// The level and buttons to change it, in the status bar: - 8× +; clicking
  /// the level goes from fit to 1× to 8× and back to fit.
  fn zoom_segment(&mut self, ui: &mut egui::Ui) {
    theme::segment(ui, false, |ui| {
      ui.spacing_mut().item_spacing.x = 2.0;
      let ctx = ui.ctx().clone();
      if ui.small_button("–").on_hover_text(tr!("status-zoom-out", key = shortcut(&ctx, "-"))).clicked() {
        self.zoom_step(false);
      }
      let level = tr!("status-zoom", zoom = zoom_label(self.zoom));
      let font = egui::TextStyle::Button.resolve(ui.style());
      let w = ui.painter().layout_no_wrap("0.25×".into(), font, Color32::WHITE).size().x + 8.0;
      let b = egui::Button::new(level).frame(false).min_size(Vec2::new(w, 0.0));
      if ui.add(b).on_hover_text(tr("status-zoom-hint")).clicked() {
        self.zoom_cycle();
      }
      if ui.small_button("+").on_hover_text(tr!("status-zoom-in", key = shortcut(&ctx, "="))).clicked() {
        self.zoom_step(true);
      }
    });
  }

  /// Set the zoom, keeping the board point under screen point `about` still.
  fn zoom_to(&mut self, zoom: f32, about: Pos2) {
    let zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
    if self.last_canvas.is_positive() {
      let center = self.last_canvas.center() + self.pan;
      self.pan += (about - center) * (1.0 - zoom / self.zoom);
    }
    self.zoom = zoom;
  }

  /// To the next zoom level up or down (the canvas center stays still).
  fn zoom_step(&mut self, up: bool) {
    let z = self.zoom;
    let next = if up {
      ZOOM_LEVELS.iter().copied().find(|&l| l > z * 1.01).unwrap_or(MAX_ZOOM)
    } else {
      ZOOM_LEVELS.iter().rev().copied().find(|&l| l < z / 1.01).unwrap_or(MIN_ZOOM)
    };
    self.zoom_to(next, self.last_canvas.center());
  }

  /// Fit, then 1×, then 8×, then fit again.
  fn zoom_cycle(&mut self) {
    let center = self.last_canvas.center();
    if self.zoom == 1.0 {
      self.zoom_to(8.0, center);
    } else if self.zoom == 8.0 {
      self.fit_pending = true;
    } else {
      self.zoom_to(1.0, center);
    }
  }

  /// When the board is bigger than the canvas: a small copy of it in the
  /// corner, with the part in view outlined; click or drag on it to move there.
  fn minimap(&mut self, ui: &mut egui::Ui, area: Rect, img_rect: Rect) {
    if !self.show_minimap || self.show_wrap || area.contains_rect(img_rect) {
      return;
    }
    let Some(tex) = self.texture.as_ref().map(|t| t.id()) else { return };
    let (w, h) = (self.img.width() as f32, self.img.height() as f32);
    let scale = (MINIMAP_SIZE / w).min(MINIMAP_SIZE / h);
    let size = Vec2::new(w, h) * scale;
    let rect = Rect::from_min_size(area.right_bottom() - size - Vec2::splat(12.0), size);
    let resp = ui.interact(rect, ui.make_persistent_id("minimap"), Sense::click_and_drag()).on_hover_text(tr("minimap-hint"));
    if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.is_pointer_button_down_on() || resp.clicked()) {
      // Put that board point at the canvas center
      let board = (p - rect.min) / scale;
      let board = Vec2::new(board.x.clamp(0.0, w), board.y.clamp(0.0, h));
      self.pan = (Vec2::new(w, h) / 2.0 - board) * self.zoom;
    }
    let painter = ui.painter_at(area);
    theme::bezel(&painter, rect, 4.0);
    painter.image(tex, rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    // The part in view
    let seen = area.intersect(img_rect);
    let to_map = |p: Pos2| rect.min + (p - img_rect.min) / self.zoom * scale;
    let view = Rect::from_min_max(to_map(seen.min), to_map(seen.max));
    painter.rect_filled(rect, 0.0, Color32::from_black_alpha(60));
    painter.image(tex, view, Rect::from_min_max(((view.min - rect.min) / size).to_pos2(), ((view.max - rect.min) / size).to_pos2()), Color32::WHITE);
    painter.rect_stroke(view, 0.0, Stroke::new(1.5, theme::c().ACCENT_BORDER), egui::StrokeKind::Outside);
  }

  fn canvas_input(&mut self, ui: &egui::Ui, resp: &egui::Response, to_px: impl Fn(Pos2) -> (i64, i64)) {
    // Two or more fingers are a gesture (pinch, tap), not drawing: the browser
    // makes the first finger a mouse, which would have started a stroke
    if self.taps.multi() {
      self.cancel_drag();
      return;
    }
    let pointer = ui.input(|i| i.pointer.clone());
    let Some(pos) = pointer.interact_pos() else { return };
    let p = to_px(pos);
    let secondary_down = pointer.secondary_down();
    let pressed = resp.drag_started_by(egui::PointerButton::Primary)
      || resp.drag_started_by(egui::PointerButton::Secondary)
      || (resp.clicked() || resp.secondary_clicked()) && self.drag.is_none();

    // Paste mode: click to place, right-click to cancel
    if self.pasting {
      if resp.secondary_clicked() {
        self.pasting = false;
      } else if resp.clicked() {
        self.place_paste(p);
      }
      return;
    }

    // Alt+click (Option on a Mac) picks the color under the pointer with any
    // tool, as the eyedropper would, without switching to it
    if ui.input(|i| i.modifiers.alt) && (resp.clicked() || resp.secondary_clicked() || resp.drag_started()) {
      let q = if self.show_wrap { doc::wrap_point(&self.img, p) } else { p };
      if let Some(px) = (q.0 >= 0 && q.1 >= 0).then(|| self.img.get_pixel_checked(q.0 as u32, q.1 as u32).copied()).flatten() {
        if resp.secondary_clicked() || pointer.secondary_down() { self.secondary = px } else { self.primary = px }
        self.remember_color(px);
        self.message = tr!("msg-picked", color = px_name(px));
      }
      return;
    }
    if ui.input(|i| i.modifiers.alt) && self.drag.is_none() {
      return;
    }

    let secondary = resp.secondary_clicked() || resp.drag_started_by(egui::PointerButton::Secondary) || secondary_down;
    let color = self.draw_color(secondary);
    // With wrap-around shown, the copies around the board work like the board
    let wrap = self.show_wrap;
    let q = if wrap { doc::wrap_point(&self.img, p) } else { p };
    let brush = self.brush();

    match self.tool {
      Tool::Pencil | Tool::Eraser | Tool::Line | Tool::Shape | Tool::Select => {
        if pressed && self.drag.is_none() {
          // egui starts a drag after the pointer moves a little: begin where it was pressed
          let start = pointer.press_origin().map(&to_px).unwrap_or(p);
          let before = self.tool.is_freehand().then(|| self.img.clone());
          self.drag = Some(Drag { secondary, start, last: start, before, drew: false });
          if self.tool != Tool::Select {
            self.remember_color(color);
          }
          if self.tool.is_freehand() && doc::draw_line(&mut self.img, start, start, color, brush, wrap) {
            self.after_edit();
            if let Some(d) = self.drag.as_mut() {
              d.drew = true;
            }
          }
          if self.tool == Tool::Select {
            self.layer = None;
            self.region_anchor = None;
            self.moved_xys = None;
            self.refresh_region_selection();
          }
        }
        let drag_color = self.drag.as_ref().map(|d| self.draw_color(d.secondary));
        if let (Some(d), Some(color)) = (self.drag.as_mut(), drag_color) {
          if p != d.last {
            if self.tool.is_freehand() && doc::draw_line(&mut self.img, d.last, p, color, brush, wrap) {
              self.img_gen += 1;
              self.edit_gen += 1;
              d.drew = true;
            }
            d.last = p;
          }
          if self.tool == Tool::Select {
            let (a, b) = (d.start, d.last);
            self.sel_rect = self.make_sel(a, b);
          }
        }
        let released = resp.drag_stopped() || resp.clicked() || resp.secondary_clicked() || !pointer.any_down();
        if released {
          if let Some(d) = self.drag.take() {
            let color = self.draw_color(d.secondary);
            match self.tool {
              Tool::Pencil | Tool::Eraser => {
                if let Some(before) = d.before.filter(|_| d.drew) {
                  self.history.push(before);
                }
              }
              Tool::Line => {
                self.edit(|img| doc::draw_line(img, d.start, d.last, color, brush, wrap));
              }
              Tool::Shape => {
                let filled = self.rect_filled;
                let (a, b) = shape_corners(ui, &d);
                let draw = if self.shape_ellipse { doc::draw_ellipse } else { doc::draw_rect };
                self.edit(|img| draw(img, a, b, color, filled, wrap));
              }
              Tool::Select
                if d.start == d.last && resp.clicked() => {
                  self.sel_rect = None;
                }
              _ => {}
            }
          }
        }
      }
      Tool::Fill => {
        if resp.clicked() || resp.secondary_clicked() {
          self.remember_color(color);
          let region = if self.fills_region(ui) && q.0 >= 0 && q.1 >= 0 {
            // The region as the simulation sees it, after any edits not yet compiled
            if self.stale() || self.rc.is_none() {
              self.compile();
            }
            self.rc.as_ref().and_then(|rc| sim::region_at(rc, q.0 as usize, q.1 as usize).map(|r| sim::selectable_xys(rc, (false, r))))
          } else {
            None
          };
          match region {
            Some(xys) => {
              self.edit(|img| doc::recolor_region(img, &xys, color));
              self.message = tr!("msg-filled-region", pixels = xys.len());
            }
            // Empty and decoration pixels form no region: fill pixels
            None => {
              self.edit(|img| doc::flood_fill(img, q.0, q.1, color));
            }
          }
        }
      }
      Tool::Eyedropper => {
        if resp.clicked() || resp.secondary_clicked() {
          if let Some(px) = self.img.get_pixel_checked(q.0.max(0) as u32, q.1.max(0) as u32).copied() {
            if q.0 >= 0 && q.1 >= 0 {
              if resp.secondary_clicked() { self.secondary = px } else { self.primary = px }
              self.remember_color(px);
            }
          }
        }
      }
      Tool::Cursor => self.cursor_input(resp, &pointer, p, q, to_px),
    }
  }

  /// Whether pixel `p` is in the current selection (rectangle or region).
  /// With wrap-around shown, the copies around the board count too.
  fn on_selection(&self, p: (i64, i64)) -> bool {
    let (w, h) = (self.img.width() as i64, self.img.height() as i64);
    if !self.show_wrap && (p.0 < 0 || p.1 < 0 || p.0 >= w || p.1 >= h) {
      return false;
    }
    let (x, y) = doc::wrap_point(&self.img, p);
    if let Some((a, b)) = self.sel_rect {
      return doc::in_rect(&self.img, a, b, (x, y));
    }
    self.region_sel.as_ref().is_some_and(|sel| sel.xys.contains(&(x as usize, y as usize)))
  }

  /// A selection rectangle from two corners: clipped to the board, or with
  /// wrap-around shown, free to hang off it (at most the board's size).
  fn make_sel(&self, a: (i64, i64), b: (i64, i64)) -> Option<((i64, i64), (i64, i64))> {
    if !self.show_wrap {
      return doc::clip_rect(&self.img, a, b);
    }
    let (x0, y0, x1, y1) = doc::rect_bounds(a, b);
    let (w, h) = (self.img.width() as i64, self.img.height() as i64);
    // Keep the corner that was pressed where it is, and cap the size
    let (x0, x1) = if a.0 <= b.0 { (x0, x1.min(x0 + w - 1)) } else { (x0.max(x1 - w + 1), x1) };
    let (y0, y1) = if a.1 <= b.1 { (y0, y1.min(y0 + h - 1)) } else { (y0.max(y1 - h + 1), y1) };
    Some(((x0, y0), (x1, y1)))
  }

  /// Cursor: click selects a region; a drag that starts on the selection moves it.
  /// (Drags that start elsewhere pan the view; `canvas` handles those.)
  /// `p` is the pixel under the pointer, `q` the same moved onto the board (if wrap-around is shown).
  fn cursor_input(&mut self, resp: &egui::Response, pointer: &egui::PointerState, p: (i64, i64), q: (i64, i64), to_px: impl Fn(Pos2) -> (i64, i64)) {
    if resp.clicked() && self.move_drag.is_none() {
      // A click on what floats leaves it floating; off it, sets it down
      if self.layer_live().is_some() && self.on_selection(q) {
        return;
      }
      self.layer = None;
      if self.rc.is_none() || self.stale() {
        self.compile();
      }
      self.sel_rect = None;
      self.region_anchor = (q.0 >= 0 && q.1 >= 0).then_some((q.0 as usize, q.1 as usize));
      self.moved_xys = None;
      self.refresh_region_selection();
      if self.region_sel.is_none() {
        self.region_anchor = None;
        self.moved_xys = None;
      }
      return;
    }
    if resp.drag_started_by(egui::PointerButton::Primary) && self.move_drag.is_none() && !self.cursor_pan {
      let start = pointer.press_origin().map(&to_px).unwrap_or(p);
      let held = self.held();
      if self.lift() {
        if let Some(from) = self.layer.clone() {
          self.move_drag = Some(MoveDrag { before: self.img.clone(), held, from, start, offset: (0, 0) });
        }
      }
    }
    if let Some(mut m) = self.move_drag.take() {
      let offset = (p.0 - m.start.0, p.1 - m.start.1);
      if offset != m.offset {
        m.offset = offset;
        if let Some(l) = self.layer.as_mut() {
          l.at = (m.from.at.0 + offset.0, m.from.at.1 + offset.1);
        }
        self.redraw_layer();
      }
      self.move_drag = Some(m);
    }
    if resp.drag_stopped() || !pointer.any_down() {
      if let Some(m) = self.move_drag.take() {
        if m.offset != (0, 0) {
          let (w, h) = (self.img.width() as i64, self.img.height() as i64);
          self.message = tr!("msg-moved", x = m.offset.0.rem_euclid(w), y = m.offset.1.rem_euclid(h));
          // Moving always recompiles, so the selection follows what moved
          self.layer_step(m.before, m.held, &m.from, None);
        } else {
          self.set_held(m.held);
        }
      }
    }
  }
}

impl eframe::App for EditorApp {
  fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    self.show(ui);
  }

  fn save(&mut self, storage: &mut dyn eframe::Storage) {
    if self.saved_gen != self.img_gen {
      if let Ok(bytes) = doc::encode_png(&self.img) {
        let kept = store(storage, KEY_DOC, base64::engine::general_purpose::STANDARD.encode(bytes));
        // The name goes with the board: not kept, storage still has the one before
        if kept {
          storage.set_string(KEY_NAME, self.name.clone());
        } else if !self.autosave_failed {
          self.message = tr("msg-autosave-failed");
        }
        self.autosave_failed = !kept;
        self.saved_gen = self.img_gen;
      }
    }
    if !self.autosave_failed {
      storage.set_string(KEY_UNSAVED, if self.unsaved() { "1" } else { "0" }.into());
    }
    storage.set_string(KEY_SETTINGS, self.settings_string());
    if self.recent.dirty {
      storage.set_string(KEY_RECENT, self.recent.to_storage());
      self.recent.dirty = false;
    }
    if self.components_dirty {
      if !store(storage, KEY_COMPONENTS, components::to_storage(&self.custom_components)) {
        self.message = tr("msg-components-not-stored");
      }
      self.components_dirty = false;
    }
  }

  fn auto_save_interval(&self) -> std::time::Duration {
    std::time::Duration::from_secs(5)
  }

  #[cfg(target_arch = "wasm32")]
  fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
    Some(&mut *self)
  }
}

/// Store a value, and check that it was kept: browsers refuse what does not
/// fit, which eframe only logs.
fn store(storage: &mut dyn eframe::Storage, key: &str, value: String) -> bool {
  storage.set_string(key, value.clone());
  storage.get_string(key).as_ref() == Some(&value)
}

/// The segments of the status bar, each shown or not.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct StatusParts {
  board: bool,
  stats: bool,
  watches: bool,
  pixel: bool,
  message: bool,
  zoom: bool,
  steps: bool,
}

impl Default for StatusParts {
  /// All but the wire stats
  fn default() -> Self {
    StatusParts { board: true, stats: false, watches: true, pixel: true, message: true, zoom: true, steps: true }
  }
}

impl StatusParts {
  /// One letter per part shown, for the settings: b s w p m; and Z or T when
  /// the zoom or the step count is hidden (they came later, so settings
  /// without them show them)
  fn letters(&self) -> String {
    [(self.board, 'b'), (self.stats, 's'), (self.watches, 'w'), (self.pixel, 'p'), (self.message, 'm'), (!self.zoom, 'Z'), (!self.steps, 'T')]
      .iter()
      .filter(|(on, _)| *on)
      .map(|(_, c)| *c)
      .collect()
  }

  fn from_letters(s: &str) -> Self {
    StatusParts {
      board: s.contains('b'),
      stats: s.contains('s'),
      watches: s.contains('w'),
      pixel: s.contains('p'),
      message: s.contains('m'),
      zoom: !s.contains('Z'),
      steps: !s.contains('T'),
    }
  }

  fn any(&self) -> bool {
    self.board || self.stats || self.watches || self.pixel || self.message || self.zoom || self.steps
  }
}

impl EditorApp {
  /// One frame of the whole UI. (Separate from `eframe::App::ui`, so tests can drive it.)
  fn show(&mut self, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    if !self.themed {
      theme::install(&ctx, self.theme_pref, self.look);
      // Cmd+= / Cmd+- / Cmd+0 zoom the board, not the whole interface
      ctx.options_mut(|o| o.zoom_with_keyboard = false);
      self.themed = true;
      // Narrow windows (phones) start without the components panel, unless the settings say
      if self.components_auto && ctx.content_rect().width() < NARROW_WINDOW {
        self.show_components = false;
      }
    }
    theme::sync(&ctx);
    self.handle_dropped_files(&ctx);
    self.handle_component_files();
    self.handle_shortcuts(&ctx);
    self.handle_finger_taps(&ctx);
    self.drop_stale_mask();

    egui::Panel::top("menu").frame(theme::bare_frame(8, 5)).show(ui, |ui| {
      let bg = Backdrop::begin(ui);
      self.menu_bar(ui);
      ui.add_space(3.0);
      self.run_bar(ui);
      bg.finish(ui.min_rect().expand2(Vec2::new(8.0, 5.0)), theme::c().BAR, Some(Edge::Bottom));
    });
    if self.status.any() {
      egui::Panel::bottom("status").frame(theme::bare_frame(8, 4)).show(ui, |ui| {
        let bg = Backdrop::begin(ui);
        self.status_bar(ui);
        bg.finish(ui.min_rect().expand2(Vec2::new(8.0, 4.0)), theme::c().STATUS, Some(Edge::Top));
      });
    }
    let (side_w, side_mx) = if self.side_collapsed { (SIDE_THIN, 7) } else { (232.0, 6) };
    egui::Panel::left("side").resizable(false).exact_size(side_w).frame(theme::bare_frame(side_mx, 6)).show(ui, |ui| {
      let bg = Backdrop::begin(ui);
      let full = ui.max_rect().expand2(Vec2::new(side_mx as f32, 6.0));
      egui::Panel::bottom("side-history")
        .frame(egui::Frame::NONE.inner_margin(Margin { top: 5, ..Default::default() }))
        .show_separator_line(false)
        .show(ui, |ui| self.history_buttons(ui));
      egui::ScrollArea::vertical().show(ui, |ui| self.side_panel(ui));
      bg.finish(full, theme::c().PANEL, Some(Edge::Right));
    });
    if self.show_components {
      egui::Panel::right("components").resizable(false).exact_size(COMPONENTS_W).frame(theme::bare_frame(6, 6)).show(ui, |ui| {
        let bg = Backdrop::begin(ui);
        let full = ui.max_rect().expand2(Vec2::new(6.0, 6.0));
        egui::Panel::bottom("components-actions")
          .frame(egui::Frame::NONE.inner_margin(Margin { top: 5, ..Default::default() }))
          .show_separator_line(false)
          .show(ui, |ui| self.component_actions(ui));
        self.components_panel(ui);
        bg.finish(full, theme::c().PANEL, Some(Edge::Left));
      });
    }
    let canvas = egui::CentralPanel::default()
      .frame(egui::Frame::NONE)
      .show(ui, |ui| {
        self.canvas(ui);
        // The side panels' shadows on the canvas
        let r = ui.max_rect();
        theme::edge_shadow(ui.painter(), Rect::from_min_max(r.left_top() - Vec2::new(1.0, 0.0), r.left_bottom()));
        if self.show_components {
          theme::edge_shadow_left(ui.painter(), Rect::from_min_max(r.right_top(), r.right_bottom() + Vec2::new(1.0, 0.0)));
        }
      })
      .response
      .rect;
    // A tab on the side panel's edge, over the canvas's top left, that collapses or expands the panel
    egui::Area::new(egui::Id::unique("side-tab")).fixed_pos(canvas.left_top() + Vec2::new(0.0, 10.0)).show(&ctx, |ui| {
      let (icon, label, hint) = if self.side_collapsed {
        (Icon::Expand, "panel-expand", "panel-expand-hint")
      } else {
        (Icon::Collapse, "panel-collapse", "panel-collapse-hint")
      };
      if theme::side_tab(ui, icon, &tr(label)).on_hover_text(tr(hint)).clicked() {
        self.side_collapsed = !self.side_collapsed;
      }
    });
    self.turn_bar(&ctx, canvas);
    // And one on the right, over the canvas's top right, that shows or hides the components
    let tab_w = theme::edge_tab_size(&ctx).x;
    egui::Area::new(egui::Id::unique("components-tab")).fixed_pos(canvas.right_top() + Vec2::new(-tab_w, 10.0)).show(&ctx, |ui| {
      let (icon, label, hint) = if self.show_components {
        (Icon::Expand, "comp-hide", "comp-hide-hint")
      } else {
        (Icon::Collapse, "comp-show", "comp-show-hint")
      };
      if theme::edge_tab(ui, icon, &tr(label), true).on_hover_text(tr(hint)).clicked() {
        self.show_components = !self.show_components;
      }
    });
    self.dialogs(&ctx);

    // Live compile: after edits, recompile before simulating further
    if self.live && self.stale() {
      self.compile();
    }
    self.run_frame(ctx.input(|i| i.time));
    if self.running {
      ctx.request_repaint();
    }
    self.update_title(&ctx);
  }
}

// -------------------------------------------------------------------- helpers

/// How many off-palette colors the palette keeps (recent colors)
const RECENT_COLORS: usize = 6;
/// How many earlier status messages a click on the message shows
const MESSAGE_LOG: usize = 10;

/// A file's name without its .png, in either case
fn without_png(name: &str) -> &str {
  let at = name.len().saturating_sub(4);
  if name.get(at..).is_some_and(|e| e.eq_ignore_ascii_case(".png")) { &name[..at] } else { name }
}

/// A color as 8 hex digits, rrggbbaa (as the settings keep recent colors)
fn parse_hex_rgba(s: &str) -> Option<Px> {
  if s.len() != 8 || !s.is_ascii() {
    return None;
  }
  let byte = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
  Some(Rgba([byte(0)?, byte(2)?, byte(4)?, byte(6)?]))
}

/// The color of the brush outline for drawing with `px`: the color itself,
/// opaque, but white when that is too dark to see over the outline's dark
/// line (Empty, black, dark decoration) or see-through
fn brush_ink(px: Px) -> Color32 {
  if px[3] < 0x80 || px[0].max(px[1]).max(px[2]) < 0x60 {
    Color32::WHITE
  } else {
    Color32::from_rgb(px[0], px[1], px[2])
  }
}

/// From this zoom up, see-through board pixels show gray checks
const CHECKS_ZOOM: f32 = 4.0;

/// How often the marching ants take a step
const ANTS_STEPS_PER_SECOND: f64 = 12.0;

/// How far the marching ants have marched, in points: a step every 1/12 s,
/// round and round one dash and gap. Standing still when the system asks
/// for reduced motion. (The canvas asks for the next step's frame only
/// when some ants are drawn.)
fn ants_phase(ui: &egui::Ui) -> f32 {
  if theme::reduced_motion() {
    return 0.0;
  }
  let steps = (ui.input(|i| i.time) * ANTS_STEPS_PER_SECOND).floor();
  (steps % outline::ANTS_PERIOD as f64) as f32
}

/// A key or gesture in the help window: plain key names stay as they are,
/// words are messages.
enum Keys {
  Plain(&'static str),
  Words(&'static str),
}
use Keys::{Plain, Words};

/// Keyboard and mouse bindings, by section: (heading, rows of keys and action).
/// Headings and actions are message ids. "Cmd" means Cmd on macOS, Ctrl elsewhere.
const HELP_KEYS: &[(&str, &[(Keys, &str)])] = &[
  ("heading-tools", &[
    (Plain("V"), "help-cursor"),
    (Plain("M"), "help-select"),
    (Plain("B"), "help-pencil"),
    (Plain("E"), "help-eraser"),
    (Plain("L"), "help-line"),
    (Plain("R"), "help-shape"),
    (Plain("F"), "help-fill"),
    (Plain("I"), "help-pick"),

    (Words("help-key-shift-drag"), "help-shift-drag"),
    (Words("help-key-cmd-drag"), "help-cmd-drag"),
    (Words("help-key-shift-click"), "help-shift-click-fill"),
  ]),
  ("heading-colors", &[
    (Plain("1 … 0"), "help-palette"),
    (Plain("`"), "help-empty"),
    (Plain("Shift+1 … 0"), "help-palette-secondary"),
    (Words("help-key-alt-click"), "help-alt-click"),
    (Plain("X"), "help-swap"),
    (Words("help-key-right-click"), "help-secondary"),
    (Plain("[ ]"), "help-brush"),
  ]),
  ("help-run", &[
    (Plain("Space"), "help-play"),
    (Plain("."), "help-step"),
    (Plain(","), "help-step-back"),
  ]),
  ("menu-edit", &[
    (Plain("Cmd+Z"), "help-undo"),
    (Plain("Cmd+Shift+Z, Cmd+Y"), "help-redo"),
    (Words("help-key-finger-tap"), "help-finger-tap"),
    (Plain("Cmd+C / X / V"), "help-copy"),
    (Plain("Delete"), "help-delete"),
    (Plain("Cmd+A"), "help-select-all"),
    (Plain("Esc"), "help-esc"),
    (Plain("Shift+Arrows"), "help-nudge"),
    (Plain("Arrows, Enter"), "help-paste-nudge"),
    (Plain("Shift+R"), "help-rotate"),
    (Plain("Shift+Alt+R"), "help-rotate-back"),
    (Plain("Shift+F"), "help-flip"),
    (Plain("Shift+Alt+F"), "help-flip-vertical"),
  ]),
  ("menu-file", &[
    (Plain("Cmd+O"), "help-open"),
    (Plain("Cmd+S"), "help-save"),
    (Words("help-key-drop"), "help-drop"),
  ]),
  ("menu-view", &[
    (Plain("Cmd+= / - / 0"), "help-zoom-keys"),
    (Plain("Shift+Scroll"), "help-pan-sideways"),
    (Words("help-key-scroll"), "help-pan"),
    (Words("help-key-pinch"), "help-zoom"),
    (Words("help-key-middle-drag"), "help-middle-drag"),
  ]),
];

fn help_ui(ui: &mut egui::Ui) {
  let cmd = shortcut(ui.ctx(), "");
  let cmd = cmd.trim_end_matches('+');
  ui.label(tr("help-intro"));
  ui.add_space(4.0);
  // One grid for every section, so the action column lines up throughout
  egui::Grid::new("help-keys").num_columns(2).spacing([14.0, 5.0]).show(ui, |ui| {
    for (section, rows) in HELP_KEYS {
      theme::heading_compact(ui, &tr(section));
      ui.end_row();
      for (keys, action) in *rows {
        let keys = match keys {
          Plain(k) => k.replace("Cmd", cmd),
          Words(id) => tr!(id, cmd = cmd),
        };
        theme::keycap(ui, &keys);
        ui.label(tr(action));
        ui.end_row();
      }
    }
  });
  ui.add_space(8.0);
  ui.small(tr("help-notes"));
}

/// Lay out a block that takes exactly `height` (or more, if its contents need it).
fn fixed_height(ui: &mut egui::Ui, height: f32, add_contents: impl FnOnce(&mut egui::Ui)) {
  ui.vertical(|ui| {
    ui.set_min_size(Vec2::new(ui.available_width(), height));
    add_contents(ui);
  });
}

/// Space between the tools and their options in the collapsed side panel.
const THIN_OPTION_GAP: f32 = 4.0;

/// Width of the brush shape icon beside the brush size.
const BRUSH_SHAPE_W: f32 = 16.0;

/// Width of the collapsed side panel.
const SIDE_THIN: f32 = 88.0;
/// The outline of what a Cursor click would select, with what it was made for:
/// (compile count, region or wire group)
struct HoverOutline {
  key: (u64, sim::SelId),
  outline: Outline,
}

/// Node symbols show when a board pixel is at least this many points wide
const GLYPH_ZOOM: f32 = 14.0;

/// The number key that picks a palette color, if any.
fn palette_key(resel: Resel) -> Option<String> {
  if resel == Resel::Empty {
    return Some("`".into());
  }
  let i = reso::resel::PALETTE_RESEL.iter().position(|&r| r == resel)?;
  (i < 10).then(|| ((i + 1) % 10).to_string())
}

/// The zoom limits, screen pixels per board pixel
const MIN_ZOOM: f32 = 0.25;
const MAX_ZOOM: f32 = 128.0;

/// How much of the board stays in view when panning, each way, in screen
/// pixels (all of it, if it is smaller)
const KEEP_IN_VIEW: f32 = 64.0;

/// Where the zoom buttons and keys stop
const ZOOM_LEVELS: [f32; 16] = [0.25, 0.5, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0, 96.0, 128.0];

/// The minimap's longer side, in screen pixels
const MINIMAP_SIZE: f32 = 140.0;

/// The zoom as the status bar shows it: 8, 1.5, 0.25
fn zoom_label(zoom: f32) -> String {
  let s = format!("{zoom:.2}");
  s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Take a key press with exactly these Shift and Alt (and no Cmd or Ctrl)
/// from the input. Matches the physical key too: with Alt (Option on a Mac),
/// browsers send the typed symbol (R becomes ®).
fn take_key(i: &mut egui::InputState, k: Key, shift: bool, alt: bool) -> bool {
  let at = i.events.iter().position(|e| {
    matches!(e, egui::Event::Key { key, physical_key, pressed: true, modifiers, .. }
      if (*key == k || *physical_key == Some(k)) && modifiers.shift == shift && modifiers.alt == alt && !modifiers.command && !modifiers.ctrl && !modifiers.mac_cmd)
  });
  at.map(|at| i.events.remove(at)).is_some()
}

/// Width of the components panel
const COMPONENTS_W: f32 = 196.0;
/// Windows narrower than this start with the components panel hidden
const NARROW_WINDOW: f32 = 900.0;

/// Naming a component (the dialog from the components panel)
struct ComponentDialog {
  name: String,
  target: ComponentTarget,
}

enum ComponentTarget {
  /// Keep these pixels as a new component
  New(RgbaImage),
  /// Rename custom component `i`
  Rename(usize),
}

/// A component in the panel: its picture, its name and its size. Click to
/// pick it up; drag it onto the board.
fn component_row(ui: &mut egui::Ui, thumb: Option<egui::load::SizedTexture>, name: &str, size: &str, width: f32) -> egui::Response {
  let h = THUMB_SIZE + 4.0;
  let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click_and_drag());
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
  if ui.is_rect_visible(rect) {
    let p = ui.painter();
    if resp.hovered() || resp.dragged() {
      p.rect_filled(rect, 4.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let img = Rect::from_min_size(rect.left_top() + Vec2::new(2.0, 2.0), Vec2::splat(THUMB_SIZE));
    // On a dark tile, like the board, so the white boxes show in light mode too
    p.rect_filled(img, 3.0, Color32::from_gray(24));
    if let Some(t) = thumb {
      p.image(t.id, img, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    }
    let x = img.right() + 8.0;
    let text = ui.visuals().text_color();
    let name_font = egui::TextStyle::Body.resolve(ui.style());
    let small = egui::TextStyle::Small.resolve(ui.style());
    let galley = p.layout(name.to_string(), name_font, text, (rect.right() - x - 2.0).max(10.0));
    let small_h = ui.fonts_mut(|f| f.row_height(&small));
    let top = rect.center().y - (galley.size().y + small_h + 1.0) / 2.0;
    p.galley(Pos2::new(x, top), galley.clone(), text);
    p.text(Pos2::new(x, top + galley.size().y + 1.0), egui::Align2::LEFT_TOP, size, small, theme::c().TEXT_WEAK);
  }
  resp
}

/// Menu pictures of boards fit in a square this many points wide
const THUMB_SIZE: f32 = 40.0;
/// ... made from at most this many board pixels across (big boards are sampled)
const THUMB_TEXELS: u32 = 96;

/// A menu entry with a board's picture before its text
fn thumb_button(ui: &mut egui::Ui, thumb: Option<egui::load::SizedTexture>, text: String) -> egui::Response {
  match thumb {
    Some(t) => ui.add(egui::Button::image_and_text(egui::Image::from_texture(t).fit_to_exact_size(t.size), text)),
    None => ui.button(text),
  }
}

/// The key of a Recent board's picture
fn recent_thumb_key(png_b64: &str) -> String {
  use std::hash::{Hash, Hasher};
  let mut h = std::collections::hash_map::DefaultHasher::new();
  png_b64.hash(&mut h);
  format!("recent:{:x}", h.finish())
}

/// Invert selection gives up on boards with more pixels than this
const MAX_MASK_PIXELS: usize = 2048 * 2048;

/// Whether the run bar shows the "run N steps" field and button (hidden for now)
const SHOW_RUN_N: bool = false;

/// The most steps "Run" takes at once
const RUN_N_MAX: u32 = 100_000;

/// Speeds offered on a right click on the speed field, steps per second
const SPEED_PRESETS: [u32; 4] = [1, 8, 60, 240];

/// Width of the bezel around the board on the canvas, in screen pixels, at
/// zooms where the pixel grid shows.
const BEZEL: f32 = 10.0;

/// The smallest zoom that shows the pixel grid.
const GRID_ZOOM: f32 = 8.0;

/// The bezel's width at `zoom`: the full width while the grid shows; zoomed
/// out further, it shrinks with the board, so it does not look heavier.
fn bezel_width(zoom: f32) -> f32 {
  BEZEL * (zoom / GRID_ZOOM).min(1.0)
}

fn key_name(key: Key) -> &'static str {
  key.symbol_or_name()
}

/// "Cmd+K" on macOS, "Ctrl+K" elsewhere (bundled fonts have no ⌘ glyph)
/// The corners of the Rect or Circle being dragged: Shift makes it square
/// (a circle), Cmd (Ctrl) draws it from the center, as in Affinity.
fn shape_corners(ui: &egui::Ui, d: &Drag) -> ((i64, i64), (i64, i64)) {
  let m = ui.input(|i| i.modifiers);
  doc::shape_corners(d.start, d.last, m.shift, m.command)
}

/// Redo's shortcut as each system shows it: Cmd+Shift+Z on a Mac, Ctrl+Y
/// elsewhere (both work everywhere).
fn redo_shortcut(ctx: &egui::Context) -> String {
  shortcut(ctx, if ctx.os() == egui::os::OperatingSystem::Mac { "Shift+Z" } else { "Y" })
}

fn shortcut(ctx: &egui::Context, key: &str) -> String {
  let cmd = if ctx.os() == egui::os::OperatingSystem::Mac { "Cmd" } else { "Ctrl" };
  format!("{cmd}+{key}")
}

fn color_image(img: &RgbaImage) -> egui::ColorImage {
  egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}

fn color32(px: Px) -> Color32 {
  Color32::from_rgba_unmultiplied(px[0], px[1], px[2], px[3])
}

fn capitalize(s: &str) -> String {
  let mut c = s.chars();
  c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn color_chip(ui: &mut egui::Ui, px: Px, size: f32) -> egui::Response {
  let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
  ui.painter().rect_filled(rect, 2.0, Color32::from_rgba_unmultiplied(px[0], px[1], px[2], px[3]));
  ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0, Color32::from_gray(140)), egui::StrokeKind::Inside);
  resp
}

fn resel_name(r: Resel) -> String {
  if let Some(color) = WireColor::of(r) {
    return tr!(if r.wire_state() == Some(true) { "pixel-wire-on" } else { "pixel-wire-off" }, color = color.name());
  }
  tr(match r {
    Resel::AND => "pixel-and",
    Resel::XOR => "pixel-xor",
    Resel::Input => "pixel-input",
    Resel::Output => "pixel-output",
    _ => "pixel-empty",
  })
}

fn px_name(px: Px) -> String {
  let hex = format!("#{:02x}{:02x}{:02x}", px[0], px[1], px[2]);
  match doc::resel_of(px) {
    Resel::Empty if px == doc::CLEAR => tr("pixel-transparent"),
    Resel::Empty if px != EMPTY => tr!("pixel-decoration", hex = hex),
    r => tr!("pixel-named", hex = hex, kind = resel_name(r)),
  }
}

fn size_fields(ui: &mut egui::Ui, w: &mut u32, h: &mut u32) {
  egui::Grid::new("size-fields").num_columns(2).show(ui, |ui| {
    ui.label(tr("dialog-width"));
    stepper(ui, w, doc::MAX_SIDE);
    ui.end_row();
    ui.label(tr("dialog-height"));
    stepper(ui, h, doc::MAX_SIDE);
    ui.end_row();
  });
}

/// A number in 1..=max with − and + buttons, since touch screens don't
/// always bring up a keyboard for the field. Holding a button repeats.
fn stepper(ui: &mut egui::Ui, v: &mut u32, max: u32) {
  ui.horizontal(|ui| {
    let side = theme::row_h(ui);
    let minus = step_button(ui, "-", &tr("dialog-decrease"), side);
    ui.add_sized([56.0, side], egui::DragValue::new(v).range(1..=max));
    let plus = step_button(ui, "+", &tr("dialog-increase"), side);
    *v = (*v as i64 + plus as i64 - minus as i64).clamp(1, max as i64) as u32;
  });
}

/// True when clicked, and every frame while held after a short delay.
fn step_button(ui: &mut egui::Ui, text: &str, label: &str, side: f32) -> bool {
  let r = ui.add_sized([side, side], egui::Button::new(text)).on_hover_text(label);
  let (delay, every) = (0.4, 0.06);
  let mut repeat = false;
  if r.is_pointer_button_down_on() {
    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(every));
    // Fire once each time the hold crosses another `every` past `delay`
    repeat = ui.input(|i| {
      i.pointer.press_start_time().is_some_and(|t| {
        let ticks = |held: f64| ((held - delay) / every).floor();
        let held = i.time - t;
        held > delay && ticks(held) > ticks(held - i.unstable_dt as f64)
      })
    });
  }
  r.clicked() || repeat
}

#[cfg(test)]
mod tests {
  use super::*;
  use egui::{Event, Modifiers, PointerButton, RawInput};

  struct Harness {
    ctx: egui::Context,
    app: EditorApp,
    time: f64,
  }

  impl Harness {
    fn new() -> Self {
      let mut h = Harness { ctx: egui::Context::default(), app: EditorApp::with_storage(None), time: 0.0 };
      h.frame(vec![]);
      h.frame(vec![]);
      h
    }

    fn frame(&mut self, events: Vec<Event>) {
      self.frame_with(RawInput { events, ..Default::default() });
    }

    /// How many shapes a frame with no input paints
    fn shape_count(&mut self) -> usize {
      self.frame_with(RawInput::default())
    }

    /// One frame with this input (screen and time filled in); how many
    /// shapes it painted
    fn frame_with(&mut self, mut input: RawInput) -> usize {
      self.time += 1.0 / 60.0;
      input.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0)));
      input.time = Some(self.time);
      let app = &mut self.app;
      let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
      out.textures_delta.clear();
      out.shapes.len()
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
      self.frame(vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }]);
      self.frame(vec![Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers }]);
    }

    /// Screen position of the center of pixel (x, y)
    fn at(&self, x: u32, y: u32) -> Pos2 {
      let r = self.app.last_img_rect;
      r.min + (Vec2::new(x as f32, y as f32) + Vec2::splat(0.5)) * self.app.zoom
    }

    fn click(&mut self, x: u32, y: u32) {
      let pos = self.at(x, y);
      self.frame(vec![Event::PointerMoved(pos)]);
      self.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
      self.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    }

    fn drag(&mut self, from: (u32, u32), to: (u32, u32)) {
      self.drag_with(PointerButton::Primary, from, to);
    }

    fn drag_with(&mut self, button: PointerButton, from: (u32, u32), to: (u32, u32)) {
      let (a, b) = (self.at(from.0, from.1), self.at(to.0, to.1));
      self.frame(vec![Event::PointerMoved(a)]);
      self.frame(vec![Event::PointerButton { pos: a, button, pressed: true, modifiers: Modifiers::NONE }]);
      for i in 1..=8 {
        self.frame(vec![Event::PointerMoved(a + (b - a) * (i as f32 / 8.0))]);
      }
      self.frame(vec![Event::PointerButton { pos: b, button, pressed: false, modifiers: Modifiers::NONE }]);
    }

    /// Hold down (or let go of) modifier keys
    fn hold(&mut self, mods: Modifiers) {
      self.frame(vec![Event::ModifiersChanged(mods)]);
    }

    fn px(&self, x: u32, y: u32) -> Px {
      *self.app.img.get_pixel(x, y)
    }
  }

  #[test]
  fn undo_redo_buttons_in_side_panel() {
    use egui_kittest::kittest::Queryable as _;
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    h.run_steps(2);
    let before = h.state().img.clone();
    let and = doc::px_of(Resel::AND);
    assert!(h.state_mut().edit(|img| doc::put(img, 2, 2, and)));
    h.run_steps(2);
    h.get_by_label("Undo").click();
    h.run_steps(2);
    assert_eq!(h.state().img, before);
    h.get_by_label("Redo").click();
    h.run_steps(2);
    assert_eq!(*h.state().img.get_pixel(2, 2), and);
  }

  #[test]
  fn a_new_message_lights_the_status_light() {
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    h.run_steps(2);
    let before = h.state().message_at;
    h.state_mut().message = "something happened".into();
    h.run_steps(1);
    assert_eq!(h.state().message_seen, "something happened");
    assert!(h.state().message_at > before);
    // The same message again does not light it again
    let at = h.state().message_at;
    h.run_steps(2);
    assert_eq!(h.state().message_at, at);
  }

  #[test]
  fn the_bezel_shrinks_with_the_board_once_the_grid_is_gone() {
    assert_eq!(bezel_width(GRID_ZOOM), BEZEL);
    assert_eq!(bezel_width(32.0), BEZEL);
    assert_eq!(bezel_width(GRID_ZOOM / 2.0), BEZEL / 2.0);
    assert!(bezel_width(0.5) < 1.0);
  }

  #[test]
  fn a_board_left_behind_is_in_recent() {
    let mut app = EditorApp::with_storage(None);
    assert!(app.recent.entries.is_empty(), "the startup example is not a board left behind");
    let first = app.img.clone();
    app.load_example(1);
    assert_eq!(app.recent.entries.len(), 1);
    assert_eq!(app.recent.entries[0].name, EXAMPLES[0].0);
    // Opening it brings the board back, and leaves the other one in Recent
    app.open_recent(0);
    assert_eq!(app.img, first);
    assert_eq!(app.recent.entries.len(), 1);
    assert_eq!(app.recent.entries[0].name, EXAMPLES[1].0);
    // An empty board is not worth keeping
    app.replace_doc("blank".into(), doc::blank(4, 4));
    app.load_example(0);
    assert_eq!(app.recent.entries[0].name, EXAMPLES[0].0);
  }

  #[test]
  fn run_takes_n_steps_and_back_says_why_not() {
    use egui_kittest::kittest::Queryable as _;
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    h.run_steps(2);
    assert_eq!(h.state().back_unavailable(), Some(tr("run-back-none")));
    h.state_mut().run_n = 7;
    if SHOW_RUN_N {
      h.get_by_label("Run").click();
    } else {
      let n = h.state().run_n as u64;
      h.state_mut().step(n);
    }
    h.run_steps(2);
    assert_eq!(h.state().steps, 7);
    assert!(!h.state().running);
    assert_eq!(h.state().back_unavailable(), None);
  }

  #[test]
  fn zoom_keys_buttons_and_shift_wheel() {
    let mut h = Harness::new();
    h.key(Key::Num0, Modifiers::COMMAND);
    let fit = h.app.zoom;
    h.key(Key::Equals, Modifiers::COMMAND);
    let up = h.app.zoom;
    assert!(up > fit && ZOOM_LEVELS.contains(&up));
    h.key(Key::Minus, Modifiers::COMMAND);
    assert!(h.app.zoom < up);
    // The canvas center stays put while zooming by key
    let center = h.app.last_canvas.center();
    let before = (center - h.app.last_img_rect.min) / h.app.zoom;
    h.key(Key::Equals, Modifiers::COMMAND);
    let after = (center - h.app.last_img_rect.min) / h.app.zoom;
    assert!((before - after).length() < 0.01, "{before:?} {after:?}");
    h.key(Key::Num0, Modifiers::COMMAND);
    assert_eq!(h.app.zoom, fit);
    // The level in the status bar cycles 1x, 8x, fit
    h.app.zoom_cycle();
    assert_eq!(h.app.zoom, 1.0);
    h.app.zoom_cycle();
    assert_eq!(h.app.zoom, 8.0);
    h.app.zoom_cycle();
    h.frame(vec![]);
    assert_eq!(h.app.zoom, fit);
    assert_eq!((zoom_label(8.0), zoom_label(0.25), zoom_label(1.5)), ("8".into(), "0.25".into(), "1.5".into()));
    // Shift+wheel pans sideways
    let pos = h.at(1, 1);
    h.frame(vec![Event::PointerMoved(pos)]);
    let pan = h.app.pan;
    let wheel = Event::MouseWheel {
      unit: egui::MouseWheelUnit::Point,
      delta: Vec2::new(0.0, -40.0),
      phase: egui::TouchPhase::Move,
      source: egui::MouseWheelSource::Unknown,
      modifiers: Modifiers::SHIFT,
    };
    h.frame(vec![Event::ModifiersChanged(Modifiers::SHIFT), wheel]);
    for _ in 0..30 {
      h.frame(vec![]);
    }
    let moved = h.app.pan - pan;
    assert!(moved.x.abs() > 1.0 && moved.y.abs() < 0.01, "{moved:?}");
  }

  #[test]
  fn the_minimap_shows_and_moves_the_view() {
    let mut h = Harness::new();
    h.frame(vec![]);
    let at_minimap = |h: &Harness| h.app.last_canvas.right_bottom() - Vec2::splat(20.0);
    // The board fits: no minimap, a click there draws as usual
    h.app.zoom = 64.0;
    h.frame(vec![]);
    h.frame(vec![]);
    let pan = h.app.pan;
    let pos = at_minimap(&h);
    h.frame(vec![Event::PointerMoved(pos)]);
    h.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    h.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    assert_ne!(h.app.pan, pan, "a click on the minimap moves the view");
    // Its bottom-right corner is near the board's bottom-right corner
    let (w, hh) = h.app.img.dimensions();
    let board_at_center = Vec2::new(w as f32, hh as f32) / 2.0 - h.app.pan / h.app.zoom;
    assert!(board_at_center.x > w as f32 * 0.7 && board_at_center.y > hh as f32 * 0.7, "{board_at_center:?}");
  }

  /// A board from ASCII rows (`doc::ascii_of`), with `#` a decoration pixel
  fn ascii_board(rows: &[&str]) -> RgbaImage {
    let deco = image::Rgba([200, 30, 120, 255]);
    let mut img = RgbaImage::new(rows[0].len() as u32, rows.len() as u32);
    for (y, row) in rows.iter().enumerate() {
      for (x, c) in row.chars().enumerate() {
        let px = if c == '#' { deco } else { doc::px_of(Resel::from(c.to_string().as_str())) };
        img.put_pixel(x as u32, y as u32, px);
      }
    }
    img
  }

  #[test]
  fn fill_by_region_reaches_diagonals_and_keeps_states() {
    let board = ascii_board(&[
      "........",
      ".oO.....",
      "...o#...",
      "....O...",
      ".++.....",
      "........",
    ]);
    let mut h = Harness::new();
    h.app.replace_doc("t".into(), board.clone());
    h.app.zoom = 16.0;
    h.frame(vec![]);
    h.frame(vec![]);
    h.key(Key::F, Modifiers::NONE);
    h.app.primary = doc::px_of(Resel::WireLimeOff);
    // By pixels, only the touching off pixels change
    h.click(1, 1);
    assert_eq!(doc::resel_of(h.px(1, 1)), Resel::WireLimeOff);
    assert_eq!(doc::resel_of(h.px(3, 2)), Resel::WireOrangeOff, "pixel fill stops at the diagonal");
    h.app.undo();
    // By region: the whole diagonal wire, each pixel keeping on or off
    h.app.fill_region = true;
    h.frame(vec![]);
    h.click(1, 1);
    let got: Vec<Resel> = [(1, 1), (2, 1), (3, 2), (4, 3)].iter().map(|&(x, y)| doc::resel_of(h.px(x, y))).collect();
    assert_eq!(got, [Resel::WireLimeOff, Resel::WireLimeOn, Resel::WireLimeOff, Resel::WireLimeOn]);
    assert_eq!(h.px(4, 2), board.get_pixel(4, 2).to_owned(), "decoration stays");
    assert_eq!(h.app.message, tr!("msg-filled-region", pixels = 4));
    // One undo brings it all back
    h.app.undo();
    assert_eq!(h.app.img, board);
    // In Pixels mode, Shift+click fills by region
    h.app.fill_region = false;
    h.app.primary = doc::px_of(Resel::WireSapphireOn);
    h.frame(vec![Event::ModifiersChanged(Modifiers::SHIFT)]);
    let pos = h.at(1, 1);
    h.frame(vec![Event::PointerMoved(pos)]);
    h.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::SHIFT }]);
    h.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::SHIFT }]);
    h.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
    assert_eq!(doc::resel_of(h.px(4, 3)), Resel::WireSapphireOn, "the far end of the diagonal");
    assert_eq!(doc::resel_of(h.px(3, 2)), Resel::WireSapphireOff);
    // A wire color on a node region paints it exactly
    h.app.fill_region = true;
    h.click(1, 4);
    assert_eq!((h.px(1, 4), h.px(2, 4)), (doc::px_of(Resel::WireSapphireOn), doc::px_of(Resel::WireSapphireOn)));
    // Empty has no region: it fills by pixels
    h.app.primary = doc::px_of(Resel::AND);
    h.click(7, 5);
    assert_eq!(doc::resel_of(h.px(0, 0)), Resel::AND);
  }

  #[test]
  fn invert_selection() {
    let mut h = Harness::new();
    let (w, hh) = h.app.img.dimensions();
    let all = (w * hh) as usize;
    // Nothing selected: inverting selects all
    h.app.invert_selection();
    assert_eq!(h.app.sel_rect, Some(((0, 0), (w as i64 - 1, hh as i64 - 1))));
    // A 3x2 rectangle: everything else
    h.app.sel_rect = Some(((1, 1), (3, 2)));
    h.app.invert_selection();
    assert!(h.app.sel_rect.is_none());
    let mask = h.app.sel_mask.clone().expect("a pixel selection");
    assert_eq!(mask.len(), all - 6);
    assert!(!mask.contains(&(2, 2)) && mask.contains(&(0, 0)));
    assert_eq!(h.app.message, tr!("msg-inverted", pixels = all - 6));
    h.frame(vec![]);
    assert!(h.app.sel_outline.is_some(), "drawn as an outline");
    // Inverting again gives the rectangle's pixels
    h.app.invert_selection();
    assert_eq!(h.app.sel_mask.as_ref().map(|m| m.len()), Some(6));
    h.app.invert_selection();
    // Delete clears all but the rectangle, as one undo step
    let before = h.app.img.clone();
    h.key(Key::Delete, Modifiers::NONE);
    for (x, y, px) in h.app.img.enumerate_pixels() {
      let inside = (1..=3).contains(&x) && (1..=2).contains(&y);
      assert_eq!(*px, if inside { *before.get_pixel(x, y) } else { doc::CLEAR }, "({x}, {y})");
    }
    h.app.undo();
    assert_eq!(h.app.img, before);
    // Shift+arrow moves the selected pixels (wrapping), and the selection with them
    h.app.sel_rect = Some(((1, 1), (1, 1)));
    h.frame(vec![]);
    h.app.invert_selection();
    h.app.invert_selection();
    assert_eq!(h.app.sel_mask, Some(vec![(1, 1)]));
    let px = *h.app.img.get_pixel(1, 1);
    h.key(Key::ArrowRight, Modifiers::SHIFT);
    assert_eq!(h.app.sel_mask, Some(vec![(2, 1)]));
    assert_eq!(*h.app.img.get_pixel(2, 1), px);
    // Another selection replaces it; Esc clears it
    h.app.sel_rect = Some(((0, 0), (1, 1)));
    h.frame(vec![]);
    assert!(h.app.sel_mask.is_none());
    h.app.invert_selection();
    h.key(Key::Escape, Modifiers::NONE);
    assert!(h.app.sel_mask.is_none());
  }

  #[test]
  fn a_typed_speed_may_go_past_the_slider() {
    let mut app = EditorApp::with_storage(None);
    for (saved, loaded) in [("0.01", 0.01), ("1000", 1000.0), ("5000", 1200.0), ("0.001", 0.01)] {
      app.load_settings(&format!("speed={saved}"));
      assert_eq!(app.speed, loaded);
    }
    assert_eq!(*sim::SPEED_SLIDER.end(), 240.0);
  }

  #[test]
  fn the_arrow_between_the_current_colors_swaps_them() {
    use egui_kittest::kittest::Queryable as _;
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    h.run_steps(2);
    let (primary, secondary) = (h.state().primary, h.state().secondary);
    assert_ne!(primary, secondary);
    h.get_by_label("Swap (X)").click();
    h.run_steps(2);
    assert_eq!((h.state().primary, h.state().secondary), (secondary, primary));
    // So does clicking the secondary swatch, behind the primary
    let label = tr!("color-secondary-swap", color = px_name(primary));
    h.get_by_label(&label).click();
    h.run_steps(2);
    assert_eq!((h.state().primary, h.state().secondary), (primary, secondary));
  }

  #[test]
  fn side_panel_collapses_to_icons() {
    use egui_kittest::kittest::Queryable as _;
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    h.run_steps(2);
    h.get_by_label("Thin side panel").click();
    h.run_steps(2);
    assert!(h.state().side_collapsed);
    // Tools and colors still work, by icon and swatch
    h.get_by_label("Fill").click();
    h.run_steps(2);
    assert_eq!(h.state().tool, Tool::Fill);
    let xor = doc::px_of(Resel::XOR);
    h.get_by_label(&px_name(xor)).click();
    h.run_steps(2);
    assert_eq!(h.state().primary, xor);
    // The setting persists
    let mut app = EditorApp::with_storage(None);
    app.load_settings(&h.state().settings_string());
    assert!(app.side_collapsed);
    h.get_by_label("Full side panel").click();
    h.run_steps(2);
    assert!(!h.state().side_collapsed);
  }

  #[test]
  fn size_dialog_steps_with_buttons() {
    use egui_kittest::kittest::Queryable as _;
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    h.run_steps(2);
    let (w, hh) = h.state().img.dimensions();
    h.state_mut().resize_dialog = Some((w, hh));
    h.state_mut().status.zoom = false; // its + and - are not the dialog's
    h.run_steps(2);
    // Width row first, then height
    h.get_all_by_label("+").next().unwrap().click();
    h.run_steps(2);
    h.get_all_by_label("+").next().unwrap().click();
    h.run_steps(2);
    h.get_all_by_label("-").nth(1).unwrap().click();
    h.run_steps(2);
    assert_eq!(h.state().resize_dialog, Some((w + 2, hh - 1)));
    h.get_by_label("Resize").click();
    h.run_steps(2);
    assert_eq!(h.state().img.dimensions(), (w + 2, hh - 1));
  }

  /// Fingers on the canvas, as eframe's web runner reports them: every touch
  /// start presses the mouse button too, and the first finger is the mouse.
  fn finger_tap(h: &mut Harness, at: &[Pos2]) {
    let primary = at[0];
    let press = Event::PointerButton { pos: primary, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE };
    let release = Event::PointerButton { pos: primary, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE };
    let touch = |i: usize, phase| Event::Touch {
      device_id: egui::TouchDeviceId(0),
      id: egui::TouchId(i as u64),
      phase,
      pos: at[i],
      force: None,
    };
    h.frame(vec![Event::PointerMoved(primary)]);
    for i in 0..at.len() {
      h.frame(vec![press.clone(), touch(i, egui::TouchPhase::Start)]);
    }
    for i in 0..at.len() {
      h.frame(vec![release.clone(), Event::PointerGone, touch(i, egui::TouchPhase::End)]);
    }
    h.frame(vec![]);
  }

  #[test]
  fn finger_taps_undo_and_redo_without_drawing() {
    let mut h = Harness::new();
    h.app.tool = Tool::Pencil;
    h.app.primary = doc::px_of(Resel::AND);
    let (blank, other) = (h.px(2, 2), h.px(6, 6));
    h.click(2, 2);
    assert_eq!(h.px(2, 2), doc::px_of(Resel::AND));
    let fingers = [h.at(6, 6), h.at(9, 6)];
    finger_tap(&mut h, &fingers);
    assert_eq!(h.px(2, 2), blank, "two fingers undo");
    assert_eq!(h.px(6, 6), other, "and don't draw");
    assert!(h.app.history.can_redo());
    let three = [h.at(6, 6), h.at(9, 6), h.at(12, 6)];
    finger_tap(&mut h, &three);
    assert_eq!(h.px(2, 2), doc::px_of(Resel::AND), "three fingers redo");
    assert_eq!(h.px(6, 6), other);
    // Off: nothing happens (and still no drawing)
    h.app.finger_taps = false;
    finger_tap(&mut h, &fingers);
    assert_eq!(h.px(2, 2), doc::px_of(Resel::AND));
    assert_eq!(h.px(6, 6), other);
  }

  #[test]
  fn starts_with_demo_compiled_and_fitted() {
    let h = Harness::new();
    assert_eq!(h.app.name, "demo_all_features");
    assert!(h.app.rc.is_some());
    assert!(h.app.stats.wires > 0);
    assert!(h.app.zoom >= 8.0);
    assert!(h.app.last_img_rect.is_positive());
  }

  #[test]
  fn play_runs_and_reset_returns_to_run_start() {
    let mut h = Harness::new();
    let start = h.app.img.clone();
    h.key(Key::Space, Modifiers::NONE);
    assert!(h.app.running);
    for _ in 0..60 {
      h.frame(vec![]);
    }
    assert!(h.app.steps >= 4, "steps = {}", h.app.steps);
    assert_ne!(h.app.img, start, "the demo circuit should change as it runs");
    h.key(Key::Space, Modifiers::NONE);
    assert!(!h.app.running);
    let steps = h.app.steps;
    h.key(Key::Period, Modifiers::NONE);
    assert_eq!(h.app.steps, steps + 1);
    h.app.reset();
    assert_eq!(h.app.img, start);
    assert!(h.app.run_start.is_none());
  }

  #[test]
  fn pencil_draws_and_undo_restores() {
    let mut h = Harness::new();
    let before = h.app.img.clone();
    h.key(Key::B, Modifiers::NONE);
    h.key(Key::Num9, Modifiers::NONE); // input
    h.drag((3, 2), (6, 2));
    for x in 3..=6 {
      assert_eq!(h.px(x, 2), doc::px_of(Resel::Input), "pixel ({x}, 2)");
    }
    assert!(!h.app.stale(), "live compile should have recompiled");
    h.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(h.app.img, before);
    h.key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(h.px(4, 2), doc::px_of(Resel::Input));
  }

  #[test]
  fn line_rect_fill_tools() {
    let mut h = Harness::new();
    h.app.set_image(doc::blank(16, 12));
    h.frame(vec![]);
    h.frame(vec![]);
    h.app.primary = doc::px_of(Resel::Output);
    h.key(Key::L, Modifiers::NONE);
    h.drag((0, 0), (5, 5));
    assert_eq!(h.px(0, 0), doc::px_of(Resel::Output));
    assert_eq!(h.px(3, 3), doc::px_of(Resel::Output));
    h.key(Key::R, Modifiers::NONE);
    h.app.primary = doc::px_of(Resel::Input);
    h.drag((8, 2), (12, 6));
    assert_eq!(h.px(8, 2), doc::px_of(Resel::Input));
    assert_eq!(h.px(10, 4), EMPTY);
    h.key(Key::F, Modifiers::NONE);
    h.app.primary = doc::px_of(Resel::XOR);
    h.click(10, 4);
    assert_eq!(h.px(10, 4), doc::px_of(Resel::XOR));
    assert_eq!(h.px(0, 11), EMPTY);
  }

  #[test]
  fn recent_colors_keep_off_palette_colors_used() {
    let mut h = Harness::new();
    h.app.set_image(doc::blank(16, 12));
    h.frame(vec![]);
    h.frame(vec![]);
    let deco = Rgba([10, 20, 30, 255]);
    // Drawing with a palette color keeps nothing
    h.click(1, 1);
    assert!(h.app.recent_colors.is_empty());
    h.app.primary = deco;
    h.click(2, 2);
    assert_eq!(h.app.recent_colors, vec![deco]);
    // Picked up with the eyedropper, a new one goes first; no repeats, at most RECENT_COLORS
    let other = Rgba([200, 100, 0, 128]);
    h.app.img.put_pixel(5, 5, other);
    h.key(Key::I, Modifiers::NONE);
    h.click(5, 5);
    assert_eq!((h.app.primary, h.app.recent_colors.clone()), (other, vec![other, deco]));
    h.click(2, 2);
    assert_eq!(h.app.recent_colors, vec![deco, other]);
    for i in 0..10 {
      h.app.remember_color(Rgba([i, 1, 2, 255]));
    }
    assert_eq!(h.app.recent_colors.len(), RECENT_COLORS);
    // Kept in the settings
    let mut again = EditorApp::with_storage(None);
    again.load_settings(&h.app.settings_string());
    assert_eq!(again.recent_colors, h.app.recent_colors);
    assert_eq!(parse_hex_rgba("0a141eff"), Some(deco));
    assert_eq!(parse_hex_rgba("nope"), None);
  }

  #[test]
  fn brush_outline_is_white_for_dark_colors() {
    assert_eq!(brush_ink(EMPTY), Color32::WHITE, "Empty would vanish on its dark line");
    assert_eq!(brush_ink(doc::CLEAR), Color32::WHITE);
    assert_eq!(brush_ink(Rgba([0x20, 0x10, 0x30, 0xff])), Color32::WHITE);
    // Wires, even off, keep their color
    let off = doc::px_of(Resel::WireOrangeOff);
    assert_eq!(brush_ink(off), Color32::from_rgb(off[0], off[1], off[2]));
  }

  #[test]
  fn alt_click_pick_keeps_the_color_among_recent_colors() {
    let mut h = Harness::new();
    h.app.set_image(doc::blank(16, 12));
    h.frame(vec![]);
    h.frame(vec![]);
    let deco = Rgba([10, 200, 30, 255]);
    h.app.img.put_pixel(4, 4, deco);
    h.hold(Modifiers::ALT);
    h.click(4, 4);
    h.hold(Modifiers::NONE);
    assert_eq!(h.app.tool, Tool::Pencil, "picked without switching tools");
    assert_eq!(h.app.primary, deco);
    assert_eq!(h.app.recent_colors, vec![deco]);
  }

  #[test]
  fn earlier_messages_are_kept() {
    let mut h = Harness::new();
    for i in 0..(MESSAGE_LOG + 3) {
      h.app.message = format!("message {i}");
      h.frame(vec![]);
    }
    let log = &h.app.message_log;
    assert_eq!(log.len(), MESSAGE_LOG);
    assert_eq!(log.last().map(String::as_str), Some(format!("message {}", MESSAGE_LOG + 1).as_str()), "the one before the current");
  }

  #[test]
  fn a_file_dragged_over_the_window_lights_the_board() {
    let mut h = Harness::new();
    let plain = h.shape_count();
    assert_eq!(h.shape_count(), plain, "frames without input paint the same");
    let input = RawInput { hovered_files: vec![egui::HoveredFile::default()], ..Default::default() };
    // The glow: four soft rings and the frame
    assert_eq!(h.frame_with(input), plain + 5);
    assert_eq!(h.shape_count(), plain, "gone once the file has left");
  }

  #[test]
  fn eraser_erases_to_clear_and_right_button_to_background() {
    let mut h = Harness::new();
    let out = doc::px_of(Resel::Output);
    h.app.set_image(RgbaImage::from_pixel(16, 12, out));
    h.frame(vec![]);
    h.frame(vec![]);
    h.key(Key::E, Modifiers::NONE);
    assert_eq!(h.app.tool, Tool::Eraser);
    h.drag((1, 1), (5, 1));
    assert_eq!((h.px(1, 1), h.px(5, 1), h.px(1, 2)), (doc::CLEAR, doc::CLEAR, out));
    h.drag_with(PointerButton::Secondary, (1, 4), (5, 4));
    assert_eq!((h.px(1, 4), h.px(5, 4)), (EMPTY, EMPTY));
    // The background color can be any color, and the primary is untouched
    h.app.eraser_bg = Rgba([1, 2, 3, 255]);
    h.drag_with(PointerButton::Secondary, (1, 6), (2, 6));
    assert_eq!(h.px(2, 6), Rgba([1, 2, 3, 255]));
    assert_eq!(h.app.primary, doc::px_of(Resel::WireOrangeOff));
    // One stroke is one undo
    h.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(h.px(2, 6), out);
  }

  #[test]
  fn board_menu_swaps_wire_colors() {
    let mut h = Harness::new();
    let (o, s) = (doc::px_of(Resel::WireOrangeOn), doc::px_of(Resel::WireSapphireOff));
    let mut img = doc::blank(4, 1);
    img.put_pixel(0, 0, o);
    img.put_pixel(1, 0, s);
    h.app.set_image(img);
    h.app.swap_wire_colors(WireColor::Orange, WireColor::Sapphire);
    assert_eq!((h.px(0, 0), h.px(1, 0)), (doc::px_of(Resel::WireSapphireOn), doc::px_of(Resel::WireOrangeOff)));
    h.key(Key::Z, Modifiers::COMMAND);
    assert_eq!((h.px(0, 0), h.px(1, 0)), (o, s));
    h.app.swap_wire_colors(WireColor::Lime, WireColor::Sapphire);
    assert_eq!(h.px(0, 0), o);
  }

  #[test]
  fn circle_tool_with_shift_and_cmd() {
    let mut h = Harness::new();
    h.app.set_image(doc::blank(16, 12));
    h.frame(vec![]);
    h.frame(vec![]);
    let out = doc::px_of(Resel::Output);
    h.app.primary = out;
    // R picks Shape (a rectangle); R again switches it to an ellipse
    h.key(Key::R, Modifiers::NONE);
    assert_eq!((h.app.tool, h.app.shape_ellipse), (Tool::Shape, false));
    h.key(Key::R, Modifiers::NONE);
    assert_eq!((h.app.tool, h.app.shape_ellipse), (Tool::Shape, true));
    // A 5x5 circle from its corner
    h.drag((0, 0), (4, 4));
    assert_eq!(h.px(2, 0), out);
    assert_eq!(h.px(0, 0), EMPTY);
    assert_eq!(h.px(2, 2), EMPTY);
    // Shift: as wide as tall; Cmd: from the center
    h.app.set_image(doc::blank(16, 12));
    h.hold(Modifiers::SHIFT | Modifiers::COMMAND);
    h.drag((8, 6), (11, 7));
    h.hold(Modifiers::NONE);
    let img = h.app.img.clone();
    let lit: Vec<_> = img.enumerate_pixels().filter(|p| *p.2 == out).map(|p| (p.0, p.1)).collect();
    let (xs, ys): (Vec<_>, Vec<_>) = lit.iter().copied().unzip();
    assert_eq!((xs.iter().min(), xs.iter().max()), (Some(&5), Some(&11)));
    assert_eq!((ys.iter().min(), ys.iter().max()), (Some(&3), Some(&9)));
    // Rect: Shift makes a square
    h.key(Key::R, Modifiers::NONE);
    assert!(!h.app.shape_ellipse);
    h.app.set_image(doc::blank(16, 12));
    h.hold(Modifiers::SHIFT);
    h.drag((1, 1), (4, 2));
    h.hold(Modifiers::NONE);
    assert_eq!(h.px(4, 4), out);
    assert_eq!(h.px(1, 4), out);
  }

  #[test]
  fn keys_flip_and_rotate_what_is_in_hand() {
    let mut h = Harness::new();
    let (inp, out) = (doc::px_of(Resel::Input), doc::px_of(Resel::Output));
    let mut img = doc::blank(6, 4);
    img.put_pixel(0, 0, inp);
    img.put_pixel(1, 0, out);
    h.app.set_image(img);
    h.frame(vec![]);
    // Nothing selected: the board. Shift+F flips it, Shift+Alt+F top to bottom
    h.key(Key::F, Modifiers::SHIFT);
    assert_eq!((h.px(5, 0), h.px(4, 0)), (inp, out));
    h.key(Key::F, Modifiers::SHIFT | Modifiers::ALT);
    assert_eq!((h.px(5, 3), h.px(4, 3)), (inp, out));
    assert_eq!(h.app.tool, Tool::Pencil, "no tool picked");
    // Shift+R turns it clockwise (taller), Shift+Alt+R back
    h.key(Key::R, Modifiers::SHIFT);
    assert_eq!(h.app.img.dimensions(), (4, 6));
    assert_eq!((h.px(0, 5), h.px(0, 4)), (inp, out));
    h.key(Key::R, Modifiers::SHIFT | Modifiers::ALT);
    assert_eq!(h.app.img.dimensions(), (6, 4));
    // Option on a Mac: browsers send the symbol, so the physical key counts
    h.frame(vec![Event::Key { key: Key::Quote, physical_key: Some(Key::R), pressed: true, repeat: false, modifiers: Modifiers::SHIFT | Modifiers::ALT }]);
    assert_eq!(h.app.img.dimensions(), (4, 6));
    h.key(Key::R, Modifiers::SHIFT);
    assert_eq!((h.app.img.dimensions(), h.px(5, 3)), ((6, 4), inp));
    // A rectangle: only it turns, about its center (this one wraps, off the bottom onto the top)
    h.app.sel_rect = Some(((3, 3), (5, 3)));
    h.key(Key::R, Modifiers::SHIFT);
    assert_eq!(h.app.sel_rect, Some(((4, 2), (4, 4))));
    assert_eq!((h.px(4, 0), h.px(4, 3), h.px(5, 3)), (inp, out, doc::CLEAR));
    // Pixels (Invert selection): they turn about their middle
    h.app.sel_rect = None;
    h.app.sel_mask = Some(vec![(4, 0), (4, 1)]);
    h.key(Key::R, Modifiers::SHIFT);
    assert_eq!(h.app.sel_mask.as_ref().map(|m| m.len()), Some(2));
    assert!(h.app.img.pixels().any(|p| *p == inp));
    h.app.sel_mask = None;
    // Undo goes back a turn at a time
    let before = h.app.img.clone();
    h.key(Key::R, Modifiers::SHIFT);
    h.app.undo();
    assert_eq!(h.app.img, before);

    // A paste: R and F work without Shift, and turn only the paste
    h.app.set_image(doc::blank(12, 12));
    h.app.float(RgbaImage::from_fn(3, 1, |x, _| if x == 0 { inp } else { out }));
    h.frame(vec![]);
    h.key(Key::R, Modifiers::NONE);
    assert!(h.app.pasting);
    assert_eq!(h.app.tool, Tool::Select, "R did not pick the Shape tool");
    assert_eq!(h.app.paste_img.as_ref().unwrap().dimensions(), (1, 3));
    assert_eq!(*h.app.paste_img.as_ref().unwrap().get_pixel(0, 0), inp);
    h.key(Key::F, Modifiers::ALT);
    assert_eq!(*h.app.paste_img.as_ref().unwrap().get_pixel(0, 2), inp, "flipped top to bottom");
    assert!(h.app.img.pixels().all(|p| *p == EMPTY), "the board is untouched");
    h.click(6, 6);
    assert_eq!((h.px(6, 5), h.px(6, 7)), (out, inp));
    // Not pasting, bare R and F are tools again
    h.key(Key::R, Modifiers::NONE);
    assert_eq!(h.app.tool, Tool::Shape);
  }

  #[test]
  fn placed_components_keep_their_turn() {
    let mut h = Harness::new();
    h.frame(vec![]);
    let not = components::from_ascii(components::BUILTINS[0].rows);
    h.app.pick_component(0);
    h.key(Key::R, Modifiers::NONE);
    assert_eq!(h.app.paste_img.as_ref().unwrap().dimensions(), (5, 7));
    h.app.pasting = false;
    // The next one comes turned too
    h.app.pick_component(0);
    assert_eq!(h.app.paste_img.as_ref(), Some(&doc::turn_image(&not, doc::Turn::Cw)));
    // A plain paste turned does not turn components
    h.app.clipboard = Some(doc::blank(2, 1));
    h.app.start_paste();
    h.key(Key::R, Modifiers::NONE);
    h.app.pick_component(0);
    assert_eq!(h.app.paste_img.as_ref().unwrap().dimensions(), (5, 7));
  }

  #[test]
  fn pastes_wrap_around_the_edges() {
    let mut h = Harness::new();
    h.app.set_image(doc::blank(10, 8));
    h.app.show_wrap = false;
    h.frame(vec![]);
    let (inp, out) = (doc::px_of(Resel::Input), doc::px_of(Resel::Output));
    // 3x3, centered on the corner pixel: it lands on all four corners
    h.app.float(RgbaImage::from_fn(3, 3, |x, y| if (x, y) == (0, 0) { inp } else if (x, y) == (2, 2) { out } else { EMPTY }));
    h.app.place_paste((0, 0));
    assert_eq!((h.px(9, 7), h.px(1, 1)), (inp, out));
    assert_eq!(h.app.message, "Placed across the edge: it wraps around to the other side (View > Show wrap-around shows it)");
    // Selected whole, hanging off the right and bottom edges
    assert_eq!(h.app.sel_rect, Some(((9, 7), (11, 9))));
    h.key(Key::Delete, Modifiers::NONE);
    assert_eq!((h.px(9, 7), h.px(1, 1), h.px(0, 0)), (EMPTY, EMPTY, EMPTY), "taken away: the board is as it was");
    h.app.undo();
    assert!(h.px(9, 7) == inp && h.app.layer_live().is_some(), "undo: back, still floating");
  }

  #[test]
  fn a_component_too_big_offers_a_bigger_board_when_dropped() {
    use egui_kittest::kittest::Queryable as _;
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    h.state_mut().set_image(doc::blank(8, 8));
    h.run_steps(2);
    // The half adder (7x5) fits an 8x8 board with room to spare: placed, no question
    h.get_by_label("Half adder").click();
    h.run_steps(2);
    h.state_mut().place_paste((4, 4));
    h.run_steps(2);
    assert!(h.state().expand_dialog.is_none() && !h.state().pasting);
    h.state_mut().undo();
    // The full adder (11x7) does not: picked up as usual, and asked about when dropped
    h.get_by_label("Full adder").click();
    h.run_steps(2);
    assert!(h.state().pasting && h.state().expand_dialog.is_none());
    h.state_mut().place_paste((3, 3));
    h.run_steps(2);
    // Cancel: still in hand, the board as it was
    h.get_by_label("Cancel").click();
    h.run_steps(2);
    assert!(h.state().expand_dialog.is_none() && h.state().pasting);
    assert_eq!(h.state().img.dimensions(), (8, 8));
    // Expand: the board grows and the component lands, moved in to fit
    h.state_mut().place_paste((3, 3));
    h.run_steps(2);
    h.get_by_label("Expand to 13×8").click();
    h.run_steps(2);
    let app = h.state();
    assert_eq!(app.img.dimensions(), (13, 8));
    assert!(!app.pasting && app.paste_img.is_none());
    let full = components::builtins().into_iter().find(|c| c.name == "comp-full-adder").unwrap().img;
    let at = app.sel_rect.unwrap().0;
    assert_eq!(app.sel_rect, Some((at, (at.0 + 10, at.1 + 6))));
    assert!(at.0 >= 0 && at.0 + 11 <= 13, "fits across: {at:?}");
    for (x, y) in [(0, 0), (10, 6), (0, 1)] {
      let (bx, by) = ((at.0 + x).rem_euclid(13) as u32, (at.1 + y).rem_euclid(8) as u32);
      assert_eq!(app.img.get_pixel(bx, by), full.get_pixel(x as u32, y as u32), "({x}, {y})");
    }
    // One undo takes back both
    h.state_mut().undo();
    assert_eq!(h.state().img, doc::blank(8, 8));
  }

  #[test]
  fn turn_bar_turns_and_places() {
    use egui_kittest::kittest::Queryable as _;
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    let out = doc::px_of(Resel::Output);
    let mut img = doc::blank(16, 16);
    img.put_pixel(4, 4, out);
    h.state_mut().set_image(img);
    h.run_steps(2);
    assert!(h.query_by_label("Rotate clockwise").is_none(), "nothing in hand");
    // Over a rectangle
    h.state_mut().tool = Tool::Select;
    h.state_mut().sel_rect = Some(((4, 4), (6, 4)));
    h.run_steps(2);
    h.get_by_label("Rotate clockwise").click();
    h.run_steps(2);
    assert_eq!(h.state().sel_rect, Some(((5, 3), (5, 5))));
    assert_eq!(*h.state().img.get_pixel(5, 3), out);
    // The whole board selected: no bar (the keys still work)
    h.state_mut().sel_rect = Some(((0, 0), (15, 15)));
    h.run_steps(2);
    assert!(h.query_by_label("Rotate clockwise").is_none());
    // A paste: turn it, then Place puts it in the middle of the view (never shown: a touch screen)
    h.state_mut().sel_rect = None;
    h.state_mut().set_image(doc::blank(16, 16));
    h.state_mut().float(RgbaImage::from_fn(3, 1, |x, _| if x == 0 { out } else { EMPTY }));
    h.run_steps(2);
    h.get_by_label("Flip left to right").click();
    h.run_steps(2);
    assert_eq!(*h.state().paste_img.as_ref().unwrap().get_pixel(2, 0), out);
    h.get_by_label("Place").click();
    h.run_steps(2);
    assert!(!h.state().pasting);
    assert_eq!(h.state().img.pixels().filter(|p| **p == out).count(), 1);
    assert!(h.query_by_label("Place").is_none());
  }

  #[test]
  fn select_copy_paste() {
    let mut h = Harness::new();
    h.key(Key::M, Modifiers::NONE);
    h.drag((1, 1), (3, 1));
    assert_eq!(h.app.sel_rect, Some(((1, 1), (3, 1))));
    h.app.copy();
    assert_eq!(h.app.clipboard.as_ref().unwrap().dimensions(), (3, 1));
    h.app.start_paste();
    // Centered on the pointer: a 3-wide paste clicked at x = 11 covers 10 to 12
    h.click(11, 16);
    assert_eq!(h.px(10, 16), h.px(1, 1));
    assert_eq!(h.px(12, 16), h.px(3, 1));
    assert!(!h.app.pasting);
  }

  #[test]
  fn arrows_move_a_paste_and_enter_places_it() {
    let mut h = Harness::new();
    h.key(Key::M, Modifiers::NONE);
    h.drag((1, 1), (3, 1));
    h.app.copy();
    h.app.start_paste();
    let pos = h.at(11, 16);
    h.frame(vec![Event::PointerMoved(pos)]);
    h.key(Key::ArrowDown, Modifiers::NONE);
    h.key(Key::ArrowRight, Modifiers::NONE);
    h.key(Key::Enter, Modifiers::NONE);
    assert!(!h.app.pasting);
    assert_eq!(h.px(11, 17), h.px(1, 1));
    assert_eq!(h.px(13, 17), h.px(3, 1));
  }

  #[test]
  fn escape_cancels_first_then_deselects() {
    let mut h = Harness::new();
    h.key(Key::M, Modifiers::NONE);
    h.drag((1, 1), (3, 1));
    h.app.copy();
    h.app.start_paste();
    h.key(Key::Escape, Modifiers::NONE);
    assert!(!h.app.pasting);
    assert!(h.app.sel_rect.is_some(), "the first Esc only cancels the paste");
    h.key(Key::Escape, Modifiers::NONE);
    assert!(h.app.sel_rect.is_none());
  }

  #[test]
  fn number_keys_alt_click_and_brush_size() {
    let mut h = Harness::new();
    h.key(Key::Backtick, Modifiers::NONE);
    assert_eq!(h.app.primary, EMPTY);
    h.key(Key::Num8, Modifiers::SHIFT);
    assert_eq!(h.app.secondary, doc::px_of(Resel::XOR));
    // As a keyboard sends it: the shifted symbol, with the physical key
    let shifted = |pressed| Event::Key { key: Key::Exclamationmark, physical_key: Some(Key::Num1), pressed, repeat: false, modifiers: Modifiers::SHIFT };
    h.frame(vec![shifted(true)]);
    h.frame(vec![shifted(false)]);
    assert_eq!(h.app.secondary, doc::px_of(Resel::WireOrangeOff));
    // Alt+click picks without switching tools, and draws nothing
    h.key(Key::B, Modifiers::NONE);
    let before = h.app.img.clone();
    let pos = h.at(1, 1);
    h.frame(vec![Event::ModifiersChanged(Modifiers::ALT), Event::PointerMoved(pos)]);
    h.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::ALT }]);
    h.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::ALT }]);
    h.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
    assert_eq!(h.app.primary, h.px(1, 1));
    assert_eq!(h.app.tool, Tool::Pencil);
    assert_eq!(h.app.img, before);
    // [ and ] say the new size
    h.key(Key::CloseBracket, Modifiers::NONE);
    assert_eq!(h.app.message, tr!("msg-brush-size", size = h.app.brush));
  }

  #[test]
  fn region_select_wire_group_and_recolor() {
    let mut h = Harness::new();
    h.key(Key::V, Modifiers::NONE);
    h.click(1, 1); // the orange ring wire
    let sel = h.app.region_sel.clone().expect("a wire should be selected");
    assert!(sel.group.is_some());
    assert!(sel.xys.contains(&(1, 1)));
    let xys = sel.xys.clone();
    h.app.edit(|img| doc::recolor_wires(img, &xys, WireColor::Lime));
    h.frame(vec![]);
    assert_eq!(WireColor::of(doc::resel_of(h.px(1, 1))), Some(WireColor::Lime));
    assert!(h.app.region_sel.is_some(), "selection survives the recompile");
    h.key(Key::Escape, Modifiers::NONE);
    assert!(h.app.region_sel.is_none());
  }

  #[test]
  fn move_tool_drags_selection_with_wrap() {
    let mut h = Harness::new();
    let (w, _) = h.app.img.dimensions();
    let block = h.px(1, 1);
    h.key(Key::M, Modifiers::NONE);
    h.drag((1, 1), (2, 2));
    h.key(Key::V, Modifiers::NONE);
    h.drag((1, 1), (w + 1, 1)); // a full lap around the torus lands where it started
    assert_eq!(h.px(1, 1), block);
    h.drag((1, 1), (4, 1)); // three to the right
    assert_eq!(h.px(4, 1), block);
    assert_eq!(h.app.sel_rect, Some(((4, 1), (5, 2))));
    assert_eq!(h.px(1, 1), doc::CLEAR, "the old spot is cleared to transparent");
    h.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(h.px(1, 1), block);
  }

  #[test]
  fn a_placed_paste_floats_until_clicked_off() {
    let mut h = Harness::new();
    let (inp, out) = (doc::px_of(Resel::Input), doc::px_of(Resel::Output));
    let mut board = doc::blank(12, 10);
    board.put_pixel(6, 6, out);
    h.app.set_image(board.clone());
    h.frame(vec![]);
    let clip = RgbaImage::from_pixel(2, 2, inp);
    h.app.float(clip.clone());
    h.click(4, 4); // about the pointer: (4, 4) to (5, 5)
    assert!(!h.app.pasting);
    assert_eq!(h.app.tool, Tool::Cursor, "the Cursor, to move it");
    assert_eq!(h.app.sel_rect, Some(((4, 4), (5, 5))));
    // Dragged over the output pixel and off again: the output is still there
    h.drag((4, 4), (6, 6));
    assert_eq!((h.px(6, 6), h.px(4, 4)), (inp, EMPTY));
    h.drag((6, 6), (8, 3));
    assert_eq!(h.app.sel_rect, Some(((8, 3), (9, 4))));
    assert_eq!((h.px(6, 6), h.px(8, 3), h.px(9, 4)), (out, inp, inp));
    // A click on it keeps it floating; Shift+R turns just it
    h.click(8, 3);
    h.key(Key::R, Modifiers::SHIFT);
    assert!(h.app.layer_live().is_some());
    h.drag((8, 3), (5, 6));
    assert_eq!(h.px(6, 6), inp);
    // One undo takes back the placing, moves and all
    h.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(h.app.img, board);
    h.key(Key::Z, Modifiers::SHIFT | Modifiers::COMMAND);
    // A click off it sets it down: dragging it now moves it as any selection, leaving a hole
    h.app.float(clip);
    h.click(3, 3);
    h.click(9, 9);
    assert!(h.app.layer.is_none() && h.app.sel_rect.is_none());
    h.app.sel_rect = Some(((3, 3), (4, 4)));
    h.drag((3, 3), (6, 6));
    assert_eq!(h.px(6, 6), inp);
    h.drag((6, 6), (8, 8));
    assert_eq!(h.px(6, 6), inp, "a rectangle floats once moved, too: this is what was there");
    // Set down there, it covers for good
    h.drag((8, 8), (6, 6));
    h.click(1, 1);
    h.app.sel_rect = Some(((6, 6), (7, 7)));
    h.drag((6, 6), (9, 2));
    assert_eq!(h.px(6, 6), doc::CLEAR);
  }

  #[test]
  fn cursor_pans_off_the_selection_and_nudges_the_board() {
    let mut h = Harness::new();
    let start = h.app.img.clone();
    let pan = h.app.pan;
    h.key(Key::V, Modifiers::NONE);
    h.drag((5, 5), (7, 4));
    assert_eq!(h.app.img, start, "dragging with nothing selected only pans");
    assert_ne!(h.app.pan, pan);
    h.key(Key::ArrowLeft, Modifiers::SHIFT);
    assert_eq!(h.app.img, doc::shift(&start, -1, 0));
    assert!(!h.app.stale());
  }

  #[test]
  fn cursor_moves_a_selected_region() {
    let mut h = Harness::new();
    h.key(Key::V, Modifiers::NONE);
    h.click(1, 1); // the orange ring wire group
    let sel = h.app.region_sel.clone().expect("selected");
    let before = h.app.img.clone();
    h.drag((1, 1), (1, 2));
    // The region's pixels moved from where they were at first, whatever they passed over
    let moved_by = |dx, dy| {
      let mut out = before.clone();
      doc::clear_pixels(&mut out, &sel.xys);
      for (&(x, y), &(nx, ny)) in sel.xys.iter().zip(&doc::moved_pixels(&before, &sel.xys, dx, dy)) {
        out.put_pixel(nx as u32, ny as u32, *before.get_pixel(x as u32, y as u32));
      }
      out
    };
    let moved = moved_by(0, 1);
    assert!(h.app.img == moved);
    assert!(h.app.region_sel.as_ref().is_some_and(|s| s.xys.contains(&(1, 2))), "the selection follows");
    assert!(!h.app.stale());
    h.key(Key::ArrowRight, Modifiers::SHIFT);
    assert!(h.app.img == moved_by(1, 1), "nudge moves the same pixels again");
    let n = h.app.region_sel.as_ref().map(|s| s.xys.len());
    assert_eq!(n, Some(sel.xys.len()), "the selection stays what was moved, even if it merged");
    h.key(Key::Z, Modifiers::COMMAND);
    h.key(Key::Z, Modifiers::COMMAND);
    assert!(h.app.img == before);
  }

  #[test]
  fn with_wrap_shown_selections_reach_past_the_border() {
    let mut h = Harness::new();
    let (w, _) = h.app.img.dimensions();
    h.app.show_wrap = true;
    // Room on the right for the copy clicked below
    h.app.show_components = false;
    h.frame(vec![]);
    // Select from the copy left of the board into the board: columns w-1 and 0
    h.key(Key::M, Modifiers::NONE);
    let (a, b) = (h.at(0, 3) - Vec2::new(h.app.zoom, 0.0), h.at(0, 4));
    h.frame(vec![Event::PointerMoved(a)]);
    h.frame(vec![Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    for i in 1..=4 {
      h.frame(vec![Event::PointerMoved(a + (b - a) * (i as f32 / 4.0))]);
    }
    h.frame(vec![Event::PointerButton { pos: b, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    assert_eq!(h.app.sel_rect, Some(((-1, 3), (0, 4))));
    h.app.copy(); // (Cmd+C arrives as a Copy event from the platform)
    let clip = h.app.clipboard.clone().unwrap();
    assert_eq!(clip.dimensions(), (2, 2));
    assert_eq!(*clip.get_pixel(0, 0), h.px(w - 1, 3));
    assert_eq!(*clip.get_pixel(1, 1), h.px(0, 4));
    // Deleting clears both sides of the border
    h.key(Key::Delete, Modifiers::NONE);
    assert_eq!(h.px(w - 1, 3), doc::CLEAR);
    assert_eq!(h.px(0, 4), doc::CLEAR);
    // and the Cursor clicks through the copies onto the board
    h.key(Key::V, Modifiers::NONE);
    let at = h.at(1, 1) + Vec2::new(w as f32 * h.app.zoom, 0.0);
    h.frame(vec![Event::PointerMoved(at)]);
    h.frame(vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    h.frame(vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    assert!(h.app.region_sel.as_ref().is_some_and(|s| s.xys.contains(&(1, 1))));
  }

  #[test]
  fn step_back_returns_to_earlier_states() {
    let mut h = Harness::new();
    let start = h.app.img.clone();
    h.key(Key::Period, Modifiers::NONE);
    let one = h.app.img.clone();
    h.key(Key::Period, Modifiers::NONE);
    h.key(Key::Period, Modifiers::NONE);
    assert_eq!(h.app.steps, 3);
    h.key(Key::Comma, Modifiers::NONE);
    h.key(Key::Comma, Modifiers::NONE);
    assert_eq!(h.app.steps, 1);
    assert!(h.app.img == one);
    // and running forward again from there matches the first time
    h.key(Key::Comma, Modifiers::NONE);
    assert!(h.app.img == start);
    h.key(Key::Period, Modifiers::NONE);
    assert!(h.app.img == one);
    // an edit forgets the earlier states
    h.app.edit(|img| doc::put(img, 0, 0, px_of_test()));
    assert!(!h.app.can_step_back());
  }

  fn px_of_test() -> Px {
    Rgba([9, 9, 9, 255])
  }

  #[test]
  fn a_watched_wire_pauses_the_run() {
    let mut h = Harness::new();
    // The demo's 3-phase ring: each ring wire changes within a few steps
    h.key(Key::V, Modifiers::NONE);
    h.click(1, 1);
    let anchor = h.app.region_anchor.unwrap();
    h.app.toggle_watch(anchor);
    assert!(h.app.is_watched(anchor));
    let was = h.app.region_sel.as_ref().unwrap().on;
    h.app.running = true;
    h.app.step(100);
    assert!(!h.app.running, "paused");
    assert!(h.app.steps < 100);
    assert_ne!(h.app.region_sel.as_ref().unwrap().on, was);
    assert!(h.app.message.contains("watched wire"), "{}", h.app.message);
    h.app.toggle_watch(anchor);
    assert!(h.app.watches.is_empty());
  }

  #[test]
  fn opens_from_url_or_path() {
    let mut h = Harness::new();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../reso/src/testing/test_crossing.png");
    h.app.open_url(path, &h.ctx.clone());
    h.frame(vec![]);
    assert_eq!(h.app.name, "test_crossing");
    h.app.open_url("/no/such/file.png", &h.ctx.clone());
    h.frame(vec![]);
    assert!(h.app.message.starts_with("Could not open"), "{}", h.app.message);
  }

  /// A file dropped from memory, for tests
  #[derive(Debug)]
  struct MemFile(std::path::PathBuf, Vec<u8>);

  impl egui::DroppedFile for MemFile {
    fn path(&self) -> &std::path::Path {
      &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
      Ok(self.1.clone())
    }
  }

  /// eframe storage in memory
  #[derive(Default)]
  struct MemStorage(std::collections::HashMap<String, String>);

  impl eframe::Storage for MemStorage {
    fn get_string(&self, key: &str) -> Option<String> {
      self.0.get(key).cloned()
    }
    fn set_string(&mut self, key: &str, value: String) {
      self.0.insert(key.to_string(), value);
    }
    fn remove_string(&mut self, key: &str) {
      self.0.remove(key);
    }
    fn flush(&mut self) {}
  }

  /// Click at a screen position in a kittest harness.
  fn kittest_click(h: &mut egui_kittest::Harness<'_, EditorApp>, pos: Pos2) {
    for e in [
      Event::PointerMoved(pos),
      Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE },
      Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE },
    ] {
      h.input_mut().events.push(e);
      h.run_steps(1);
    }
  }

  #[test]
  fn components_panel_places_a_component() {
    use egui_kittest::kittest::Queryable as _;
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    h.state_mut().set_image(doc::blank(32, 32));
    h.run_steps(2);
    assert!(h.state().show_components, "shown in wide windows");
    // The search narrows the list
    h.state_mut().component_search = "ADDER".into();
    h.run_steps(2);
    assert!(h.query_by_label("Full adder").is_some());
    assert!(h.query_by_label("NOT").is_none());
    h.state_mut().component_search.clear();
    h.run_steps(2);
    // Pick NOT with orange and lime swapped: its pins come out lime
    h.state_mut().component_wires.swap(WireColor::Orange, WireColor::Lime);
    h.get_by_label("NOT").click();
    h.run_steps(2);
    let not = components::from_ascii(components::BUILTINS[0].rows);
    let lime_not = h.state().component_wires.apply(&not);
    assert!(h.state().pasting);
    assert_eq!(h.state().paste_img.as_ref(), Some(&lime_not));
    assert_eq!(h.state().clipboard, None, "the clipboard is left alone");
    // A click on the board places it, centered on the pixel
    let (r, z) = (h.state().last_img_rect, h.state().zoom);
    kittest_click(&mut h, r.min + Vec2::new(10.5, 10.5) * z);
    let st = h.state();
    assert!(!st.pasting);
    let (x0, y0) = (10 - 3, 10 - 2);
    assert_eq!(*st.img.get_pixel(x0, y0 + 1), doc::px_of(Resel::WireLimeOff), "the input pin");
    assert_eq!(*st.img.get_pixel(x0 + 2, y0 + 1), doc::px_of(Resel::Input));
    assert_eq!(*st.img.get_pixel(x0, y0), Rgba([255, 255, 255, 255]), "the box");
    assert_eq!(st.sel_rect, Some(((x0 as i64, y0 as i64), (x0 as i64 + 6, y0 as i64 + 4))), "and selects it");
  }

  #[test]
  fn components_panel_hides_and_remembers() {
    use egui_kittest::kittest::Queryable as _;
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    h.run_steps(2);
    let canvas = h.state().last_canvas.width();
    h.get_by_label("Hide components").click();
    h.run_steps(2);
    assert!(!h.state().show_components);
    assert!(h.query_by_label("NOT").is_none());
    assert!(h.state().last_canvas.width() > canvas + 150.0, "the canvas takes its room");
    let mut app = EditorApp::with_storage(None);
    app.load_settings(&h.state().settings_string());
    assert!(!app.show_components && !app.components_auto);
    h.get_by_label("Show components").click();
    h.run_steps(2);
    assert!(h.state().show_components);
    // Phones start without it
    let mut narrow = egui_kittest::Harness::builder()
      .with_size(Vec2::new(600.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    narrow.run_steps(2);
    assert!(!narrow.state().show_components);
  }

  #[test]
  fn a_selection_becomes_a_component_that_is_kept_and_exported() {
    use egui_kittest::kittest::Queryable as _;
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    let mut img = doc::blank(16, 16);
    img.put_pixel(2, 1, doc::px_of(Resel::XOR));
    img.put_pixel(1, 2, Rgba([9, 8, 7, 255]));
    h.state_mut().set_image(img.clone());
    h.state_mut().sel_rect = Some(((1, 1), (3, 2)));
    h.run_steps(2);
    h.get_by_label("Add selection…").click();
    h.run_steps(2);
    assert_eq!(h.state().component_dialog.as_ref().map(|d| d.name.as_str()), Some("Component 1"));
    h.state_mut().component_dialog.as_mut().unwrap().name = "  My\tpart ".into();
    h.run_steps(1);
    h.get_by_label("OK").click();
    h.run_steps(2);
    let st = h.state();
    assert!(st.component_dialog.is_none());
    assert_eq!(st.custom_components.len(), 1);
    assert_eq!(st.custom_components[0].name, "My part");
    assert_eq!(st.custom_components[0].img, doc::copy_rect(&img, (1, 1), (3, 2)));
    assert!(h.query_by_label("My part").is_some(), "listed under Yours");
    // Kept with the settings
    let mut storage = MemStorage::default();
    eframe::App::save(h.state_mut(), &mut storage);
    let again = EditorApp::with_storage(Some(&storage));
    assert_eq!(again.custom_components, h.state().custom_components);
    // Exported as a zip, which imports again (here dropped on the window)
    let zip = components::export_zip(&h.state().custom_components).unwrap();
    let mut h2 = Harness::new();
    h2.frame_with(RawInput { dropped_files: vec![std::sync::Arc::new(MemFile("parts.zip".into(), zip))], ..Default::default() });
    h2.frame(vec![]);
    assert!(h2.app.drop_dialog.is_none(), "a zip does not open as a board");
    assert_eq!(h2.app.custom_components.len(), 1, "{}", h2.app.message);
    assert_eq!(h2.app.custom_components[0].img, h.state().custom_components[0].img);
    assert_eq!(h2.app.message, "Imported 1 component from parts.zip");
  }

  #[test]
  fn dropped_png_asks_before_opening() {
    let mut h = Harness::new();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../reso/src/testing/test_crossing.png");
    let bytes = std::fs::read(path).unwrap();
    let drop = |h: &mut Harness, name: &str, bytes: Vec<u8>| {
      h.frame_with(RawInput {
        dropped_files: vec![std::sync::Arc::new(MemFile(name.into(), bytes))],
        ..Default::default()
      });
    };
    let before = h.app.img.clone();

    // Cancel keeps the board
    drop(&mut h, "test_crossing.png", bytes.clone());
    h.frame(vec![]);
    assert!(h.app.drop_dialog.is_some());
    assert_eq!(h.app.img, before, "nothing opens before confirming");
    h.app.drop_dialog = None; // what Cancel and the close button do
    h.frame(vec![]);
    assert_eq!(h.app.img, before);

    // Open replaces it
    drop(&mut h, "test_crossing.png", bytes);
    h.frame(vec![]);
    let (name, img) = h.app.drop_dialog.take().unwrap();
    h.app.open_image(name, img);
    assert_eq!(h.app.name, "test_crossing");
    assert_ne!(h.app.img, before);

    // Not a PNG: no dialog, just a message
    drop(&mut h, "notes.txt", b"hello".to_vec());
    h.frame(vec![]);
    assert!(h.app.drop_dialog.is_none());
    assert!(h.app.message.starts_with("Could not open"), "{}", h.app.message);
  }

  #[test]
  fn shift_wraps_and_recompiles() {
    let mut h = Harness::new();
    let (w, _) = h.app.img.dimensions();
    let edge = h.px(w - 1, 3);
    let first = h.px(0, 3);
    h.key(Key::ArrowRight, Modifiers::SHIFT);
    assert_eq!(h.px(0, 3), edge);
    assert_eq!(h.px(1, 3), first);
    assert!(!h.app.stale());
  }

  #[test]
  fn decoration_survives_running() {
    let mut h = Harness::new();
    let deco = Rgba([12, 34, 56, 255]);
    h.app.edit(|img| doc::put(img, 0, 0, deco));
    for _ in 0..5 {
      h.app.step(1);
    }
    assert_eq!(h.px(0, 0), deco);
    let saved = doc::decode_png(&doc::encode_png(&h.app.img).unwrap()).unwrap();
    assert_eq!(*saved.get_pixel(0, 0), deco);
  }

  #[test]
  fn edits_while_not_live_wait_for_compile() {
    let mut h = Harness::new();
    h.app.live = false;
    h.app.edit(|img| doc::put(img, 1, 1, doc::px_of(Resel::XOR)));
    h.frame(vec![]);
    assert!(h.app.stale());
    h.app.step(1);
    assert_eq!(h.px(1, 1), doc::px_of(Resel::XOR), "stale circuit must not overwrite the edit");
    h.app.compile();
    assert!(!h.app.stale());
  }

  #[test]
  #[ignore = "timing; run with --release --ignored --nocapture"]
  fn bench_compile_logo() {
    let img = doc::decode_png(EXAMPLES[1].1).unwrap();
    let t = std::time::Instant::now();
    let mut rc = sim::compile(&img);
    let c = t.elapsed();
    let t = std::time::Instant::now();
    for _ in 0..100 {
      rc.iterate();
    }
    eprintln!("logo {:?}: compile {c:?}, 100 steps {:?}", img.dimensions(), t.elapsed());
  }

  /// Render the whole editor offscreen to a PNG, to look at the theme:
  /// RESO_SCREENSHOT=/tmp/shot.png cargo test -p reso-editor screenshot -- --ignored
  #[test]
  #[ignore = "needs a GPU adapter; writes a PNG to $RESO_SCREENSHOT"]
  fn screenshot() {
    let path = std::env::var("RESO_SCREENSHOT").expect("set RESO_SCREENSHOT");
    let mut app = EditorApp::with_storage(None);
    app.tool = Tool::Cursor;
    // A see-through color of your choice shows the split swatch
    app.custom = Rgba([0x8a, 0x6f, 0xb0, 0x60]);
    let mut harness = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), app);
    harness.run_steps(4);
    harness.state_mut().region_anchor = Some((1, 1));
    harness.state_mut().refresh_region_selection();
    harness.state_mut().toggle_watch((1, 1));
    for _ in 0..6 {
      harness.state_mut().step(1);
    }
    harness.state_mut().run_start = Some(doc::blank(1, 1));
    harness.run_steps(4);
    harness.render().expect("render").save(&path).expect("save");

    // Keyboard focus on a tool (its focus ring)
    {
      use egui_kittest::kittest::Queryable as _;
      harness.get_by_label("Pencil").focus();
    }
    harness.run_steps(2);
    harness.render().expect("render").save(path.replace(".png", "-focus.png")).expect("save");

    // A round brush, zoomed in: its outline follows the pixels it covers
    let st = harness.state_mut();
    st.tool = Tool::Pencil;
    st.brush = 7;
    st.brush_round = true;
    st.zoom = 16.0;
    harness.run_steps(1);
    let center = harness.state().last_img_rect.min + Vec2::splat(16.0 * 10.5);
    harness.event(egui::Event::PointerMoved(center));
    harness.run_steps(2);
    harness.render().expect("render").save(path.replace(".png", "-brush.png")).expect("save");
    // The brush in the primary color, recent colors under the palette, Play
    // held down while running, and the glow of a file dragged over the window
    {
      let st = harness.state_mut();
      st.primary = doc::px_of(Resel::WireLimeOn);
      st.recent_colors = vec![Rgba([0xe0, 0x40, 0x80, 0xff]), Rgba([0x20, 0xc0, 0xc0, 0x80]), Rgba([0xff, 0xff, 0xff, 0xff])];
      st.running = true;
    }
    harness.input_mut().hovered_files.push(egui::HoveredFile::default());
    harness.event(egui::Event::PointerMoved(center));
    harness.run_steps(2);
    harness.render().expect("render").save(path.replace(".png", "-recent.png")).expect("save");
    harness.input_mut().hovered_files.clear();
    harness.state_mut().running = false;
    // Zoomed past the window: the minimap in the corner
    harness.state_mut().zoom = 64.0;
    harness.state_mut().pan = Vec2::new(300.0, 200.0);
    harness.run_steps(3);
    harness.render().expect("render").save(path.replace(".png", "-minimap.png")).expect("save");
    // The palette's ASCII characters made easy to read (View menu)
    harness.state_mut().bold_ascii = true;
    harness.run_steps(2);
    harness.render().expect("render").save(path.replace(".png", "-ascii.png")).expect("save");
    harness.state_mut().bold_ascii = false;
    // Zoomed out: the desk around the board, a cutting mat
    harness.state_mut().zoom = 6.0;
    harness.state_mut().pan = Vec2::ZERO;
    harness.run_steps(3);
    harness.render().expect("render").save(path.replace(".png", "-mat.png")).expect("save");

    // Fill's options, Region mode, in the wide and thin panels
    let st = harness.state_mut();
    st.tool = Tool::Fill;
    st.fill_region = true;
    st.fit_pending = true;
    harness.run_steps(3);
    harness.render().expect("render").save(path.replace(".png", "-fill.png")).expect("save");
    harness.state_mut().side_collapsed = true;
    harness.run_steps(3);
    harness.render().expect("render").save(path.replace(".png", "-fill-thin.png")).expect("save");
    let st = harness.state_mut();
    st.side_collapsed = false;
    st.tool = Tool::Cursor;
    // Eraser and Shape (an ellipse) options, wide and thin
    for (tool, name) in [(Tool::Eraser, "eraser"), (Tool::Shape, "shape")] {
      let st = harness.state_mut();
      st.tool = tool;
      st.shape_ellipse = true;
      harness.run_steps(3);
      harness.render().expect("render").save(path.replace(".png", &format!("-{name}.png"))).expect("save");
      harness.state_mut().side_collapsed = true;
      harness.run_steps(3);
      harness.render().expect("render").save(path.replace(".png", &format!("-{name}-thin.png"))).expect("save");
      harness.state_mut().side_collapsed = false;
    }
    let st = harness.state_mut();
    st.shape_ellipse = false;
    st.tool = Tool::Cursor;
    let st = harness.state_mut();
    st.tool = Tool::Cursor;
    st.zoom = 1.0;
    st.fit_pending = true;
    harness.event(egui::Event::PointerGone);
    harness.run_steps(2);

    // The help window, and the player
    harness.state_mut().show_help = true;
    harness.run_steps(3);
    harness.render().expect("render").save(path.replace(".png", "-help.png")).expect("save");
    let mut player = egui_kittest::Harness::builder()
      .with_size(Vec2::new(520.0, 400.0))
      .build_ui_state(|ui, p: &mut crate::player::Player| p.show(ui), crate::player::Player::for_tests());
    player.run_steps(30);
    player.render().expect("render").save(path.replace(".png", "-player.png")).expect("save");

    // Wrap-around shown, a selection hanging off the left edge, and a moved block's transparent hole
    let st = harness.state_mut();
    st.show_help = false;
    st.show_wrap = true;
    st.zoom = 12.0;
    st.region_anchor = None;
    st.refresh_region_selection();
    st.sel_rect = Some(((3, 1), (5, 3)));
    st.nudge(0, 3);
    st.sel_rect = Some(((-2, 8), (1, 11)));
    harness.run_steps(3);
    harness.render().expect("render").save(path.replace(".png", "-wrap.png")).expect("save");

    // Dark theme
    harness.ctx.set_theme(egui::ThemePreference::Dark);
    harness.state_mut().show_wrap = false;
    harness.state_mut().fit_pending = true;
    harness.state_mut().running = true;
    harness.run_steps(6);
    harness.render().expect("render").save(path.replace(".png", "-dark.png")).expect("save");
    harness.state_mut().side_collapsed = true;
    harness.state_mut().tool = Tool::Line;
    harness.run_steps(3);
    harness.render().expect("render").save(path.replace(".png", "-dark-thin.png")).expect("save");
    harness.state_mut().side_collapsed = false;
    harness.state_mut().tool = Tool::Pencil;
    // The other looks: Chrome (dark, then light) and OLED
    for (look, pref, name) in [
      (theme::Look::Chrome, egui::ThemePreference::Dark, "chrome-dark"),
      (theme::Look::Chrome, egui::ThemePreference::Light, "chrome"),
      (theme::Look::Oled, egui::ThemePreference::Light, "oled"),
    ] {
      harness.ctx.set_theme(pref);
      harness.state_mut().look = look;
      theme::set_look(&harness.ctx.clone(), look);
      harness.run_steps(3);
      harness.render().expect("render").save(path.replace(".png", &format!("-{name}.png"))).expect("save");
    }
    harness.state_mut().look = theme::Look::Aqua;
    theme::set_look(&harness.ctx.clone(), theme::Look::Aqua);
    harness.ctx.set_theme(egui::ThemePreference::Dark);
    // Zoomed in: see-through pixels on checks, a selection's ants, and a
    // paste floating over the board
    {
      let mut img = doc::blank(24, 16);
      let orange = doc::px_of(Resel::WireOrangeOn);
      for x in 0..24 {
        for y in 0..16 {
          if x < 8 {
            img.put_pixel(x, y, doc::CLEAR);
          } else if (x + y) % 5 == 0 {
            img.put_pixel(x, y, orange);
          }
        }
      }
      let st = harness.state_mut();
      st.running = false;
      st.set_image(img);
      st.sel_rect = Some(((2, 2), (6, 6)));
      st.tool = Tool::Select;
      st.float(RgbaImage::from_fn(4, 3, |x, _| if x % 2 == 0 { doc::px_of(Resel::Output) } else { doc::px_of(Resel::Input) }));
      st.fit_pending = true;
    }
    harness.run_steps(3);
    let target = harness.state().last_img_rect.min + Vec2::new(15.0, 9.0) * harness.state().zoom;
    harness.input_mut().events.push(egui::Event::PointerMoved(target));
    harness.run_steps(2);
    harness.render().expect("render").save(path.replace(".png", "-checks.png")).expect("save");
    let st = harness.state_mut();
    st.pasting = false;
    st.sel_rect = None;

    // Touch sizing (as on an iPad), at 2x
    let mut app = EditorApp::with_storage(None);
    app.tool = Tool::Fill;
    app.custom = Rgba([0x8a, 0x6f, 0xb0, 0x60]);
    let mut touch = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1024.0, 768.0))
      .with_pixels_per_point(2.0)
      .with_context_setup(|ctx| theme::set_touch(ctx, true))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), app);
    touch.run_steps(4);
    touch.render().expect("render").save(path.replace(".png", "-touch.png")).expect("save");
    touch.state_mut().side_collapsed = true;
    touch.run_steps(3);
    touch.render().expect("render").save(path.replace(".png", "-touch-thin.png")).expect("save");

    // Last, since the menu stays open
    // File > Examples, with pictures of the boards
    {
      use egui_kittest::kittest::Queryable as _;
      harness.get_by_label("File").click();
      harness.run_steps(2);
      harness.get_by_label("Examples").hover();
      harness.run_steps(3);
      harness.render().expect("render").save(path.replace(".png", "-examples.png")).expect("save");
      // The View menu, with its Theme submenu open
      harness.get_by_label("View").hover();
      harness.run_steps(2);
      harness.get_by_label("Theme").hover();
      harness.run_steps(3);
      harness.render().expect("render").save(path.replace(".png", "-view.png")).expect("save");
    }
  }

  /// Render the screenshots used by README.md and the book into book/src/images/:
  /// cargo test -p reso-editor --release --lib readme_images -- --ignored
  #[test]
  #[ignore = "needs a GPU adapter; overwrites book/src/images/editor_*.png"]
  fn readme_images() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../book/src/images");
    let size = Vec2::new(1200.0, 700.0);

    // The logo, mid-run, light and dark
    for (theme, name) in [(egui::ThemePreference::Light, "editor_light"), (egui::ThemePreference::Dark, "editor_dark")] {
      let mut app = EditorApp::with_storage(None);
      app.load_example(1);
      app.tool = Tool::Pencil;
      // Big enough for the 576x288 logo to fit at 2x
      let mut h = egui_kittest::Harness::builder()
        .with_size(Vec2::new(1460.0, 760.0))
        .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), app);
      h.ctx.set_theme(theme);
      h.run_steps(4);
      for _ in 0..12 {
        h.state_mut().step(1);
      }
      h.state_mut().run_start = Some(doc::blank(1, 1));
      h.state_mut().fit_pending = true;
      h.run_steps(4);
      h.render().expect("render").save(format!("{dir}/{name}.png")).expect("save");
    }

    // A selected wire group, watched, on the showcase circuit
    let mut app = EditorApp::with_storage(None);
    app.load_example(0);
    app.tool = Tool::Cursor;
    let mut h = egui_kittest::Harness::builder()
      .with_size(size)
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), app);
    h.ctx.set_theme(egui::ThemePreference::Light);
    h.run_steps(4);
    h.state_mut().region_anchor = Some((1, 1));
    h.state_mut().refresh_region_selection();
    h.state_mut().toggle_watch((1, 1));
    for _ in 0..6 {
      h.state_mut().step(1);
    }
    h.state_mut().run_start = Some(doc::blank(1, 1));
    h.run_steps(4);
    h.render().expect("render").save(format!("{dir}/editor_select.png")).expect("save");

    // The player
    let mut player = egui_kittest::Harness::builder()
      .with_size(Vec2::new(520.0, 400.0))
      .build_ui_state(|ui, p: &mut crate::player::Player| p.show(ui), crate::player::Player::for_tests());
    player.ctx.set_theme(egui::ThemePreference::Light);
    player.run_steps(30);
    player.render().expect("render").save(format!("{dir}/editor_player.png")).expect("save");
  }

  /// Only bundled fonts are installed, and they have no symbol glyphs:
  /// UI text must stay within ASCII plus a few characters Nunito has.
  #[test]
  fn ui_text_uses_only_bundled_glyphs() {
    const ALLOWED: &[char] = &['×', '–', '…'];
    for (file, src) in [
      ("app.rs", include_str!("app.rs")),
      ("theme.rs", include_str!("theme.rs")),
      ("player.rs", include_str!("player.rs")),
      ("en-US/editor.ftl", include_str!("../locales/en-US/editor.ftl")),
    ] {
      for (n, line) in src.lines().enumerate() {
        let code = line.trim_start();
        if code.starts_with("//") || code.starts_with('#') || code.contains("ALLOWED") {
          continue;
        }
        if let Some(ch) = code.chars().find(|c| !c.is_ascii() && !ALLOWED.contains(c)) {
          panic!("{file}:{}: {ch:?} has no glyph in the bundled fonts", n + 1);
        }
      }
    }
  }

  #[test]
  fn settings_roundtrip() {
    let mut h = Harness::new();
    h.app.live = false;
    h.app.speed = 42.0;
    h.app.show_wrap = true;
    h.app.theme_pref = egui::ThemePreference::Dark;
    h.app.look = theme::Look::Oled;
    h.app.brush = 5;
    h.app.brush_round = true;
    h.app.show_glyphs = false;
    h.app.bold_ascii = true;
    h.app.show_minimap = false;
    h.app.status.stats = true;
    h.app.status.pixel = false;
    let s = h.app.settings_string();
    let mut other = EditorApp::with_storage(None);
    other.load_settings(&s);
    assert!(!other.live && other.show_wrap);
    assert_eq!(other.speed, 42.0);
    assert_eq!(other.theme_pref, egui::ThemePreference::Dark);
    assert_eq!(other.look, theme::Look::Oled);
    assert_eq!(EditorApp::with_storage(None).look, theme::Look::Aqua, "Aqua by default");
    assert_eq!(other.brush, 5);
    assert!(other.brush_round);
    assert!(!other.show_glyphs);
    assert!(other.bold_ascii);
    assert!(!other.show_minimap);
    assert_eq!(other.status, StatusParts { stats: true, pixel: false, ..StatusParts::default() });
    assert!(!StatusParts::default().stats, "wire stats are off until turned on");
    other.load_settings("status=ZT");
    assert!(!other.status.any());
    // Saved before the zoom part existed: it shows
    other.load_settings("status=bwpm");
    assert_eq!(other.status, StatusParts::default());
    other.load_settings("brush=200");
    assert_eq!(other.brush, doc::MAX_BRUSH);
  }

  #[test]
  fn brush_size_for_pencil_and_line() {
    let mut h = Harness::new();
    h.app.set_image(doc::blank(24, 16));
    h.frame(vec![]);
    h.frame(vec![]);
    let out = doc::px_of(Resel::Output);
    h.app.primary = out;
    h.key(Key::B, Modifiers::NONE);
    // [ and ] change the size, within 1..=MAX_BRUSH
    h.key(Key::OpenBracket, Modifiers::NONE);
    assert_eq!(h.app.brush, 1);
    for _ in 0..doc::MAX_BRUSH + 2 {
      h.key(Key::CloseBracket, Modifiers::NONE);
    }
    assert_eq!(h.app.brush, doc::MAX_BRUSH);
    // A 3 px pencil click paints the 3x3 square around it
    h.app.brush = 3;
    h.click(4, 4);
    for y in 0..8 {
      for x in 0..8 {
        let inside = (3..=5).contains(&x) && (3..=5).contains(&y);
        assert_eq!(h.px(x, y) == out, inside, "pencil at ({x}, {y})");
      }
    }
    // ... and one undo removes it
    h.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(h.px(4, 4), EMPTY);
    // A 2 px line from (10, 2) to (20, 2): rows 2 and 3, columns 10 to 21
    h.app.brush = 2;
    h.key(Key::L, Modifiers::NONE);
    h.drag((10, 2), (20, 2));
    for y in 0..6 {
      for x in 8..24 {
        let inside = (10..=21).contains(&x) && (2..=3).contains(&y);
        assert_eq!(h.px(x, y) == out, inside, "line at ({x}, {y})");
      }
    }
    // A round 3 px pencil paints a plus
    h.app.set_image(doc::blank(24, 16));
    h.app.brush = 3;
    h.app.brush_round = true;
    h.key(Key::B, Modifiers::NONE);
    h.click(4, 4);
    assert_eq!((h.px(4, 3), h.px(3, 4), h.px(4, 4), h.px(3, 3)), (out, out, out, EMPTY));
  }

  #[test]
  fn measures_the_actual_rate() {
    let mut h = Harness::new();
    h.app.speed = 30.0;
    h.key(Key::Space, Modifiers::NONE);
    for _ in 0..90 {
      h.frame(vec![]);
    }
    let rate = h.app.measured_rate().expect("measured while running");
    assert!((25.0..=35.0).contains(&rate), "{rate}");
    h.key(Key::Space, Modifiers::NONE);
    assert_eq!(h.app.measured_rate(), None, "paused");
  }

  #[test]
  fn tile_grows_the_board() {
    let mut h = Harness::new();
    let (w, hh) = h.app.img.dimensions();
    let corner = h.px(1, 1);
    h.app.tile_dialog = Some((3, 2));
    h.app.transform(|img| doc::tile(img, 3, 2));
    assert_eq!(h.app.img.dimensions(), (w * 3, hh * 2));
    assert_eq!(h.px(2 * w + 1, hh + 1), corner);
    assert!(!h.app.stale());
  }

  #[test]
  fn help_window_and_dialogs_have_their_text() {
    use egui_kittest::kittest::Queryable as _;
    let mut h = egui_kittest::Harness::builder()
      .with_size(Vec2::new(1280.0, 800.0))
      .build_ui_state(|ui, app: &mut EditorApp| app.show(ui), EditorApp::with_storage(None));
    h.run_steps(2);
    // Every message the help window, the dialogs and the status bar look up exists
    let st = h.state_mut();
    st.show_help = true;
    st.new_dialog = Some((8, 8));
    st.resize_dialog = Some((8, 8));
    st.tile_dialog = Some((2, 2));
    st.gif_dialog = Some(GifDialog { steps: 4, delay_ms: 100, scale: 2 });
    st.url_dialog = Some(String::new());
    h.run_steps(2);
    h.get_by_label("Reso editor help");
    h.get_by_label("Pan (any tool)");
    h.get_by_label("Tile board");
    for px in [EMPTY, doc::CLEAR, Rgba([1, 2, 3, 255])].into_iter().chain(reso::resel::PALETTE_RESEL.map(doc::px_of)) {
      assert!(!px_name(px).is_empty());
    }
    assert_eq!(px_name(doc::px_of(Resel::WireLimeOn)).split_once(' ').unwrap().1, "lime wire (on)");
  }

  #[test]
  fn examples_all_load() {
    let mut h = Harness::new();
    for (i, (name, _)) in EXAMPLES.iter().enumerate() {
      h.app.load_example(i);
      assert_eq!(h.app.name, *name);
      h.frame(vec![]);
    }
  }

  #[test]
  fn cursor_outlines_what_a_click_would_select() {
    let mut h = Harness::new();
    h.key(Key::V, Modifiers::NONE);
    assert!(h.app.zoom >= outline::MIN_EDGE_ZOOM, "the demo is fitted large");
    // Over the orange wire in the demo's top left: its whole group
    let pos = h.at(1, 1);
    h.frame(vec![Event::PointerMoved(pos)]);
    h.frame(vec![]);
    let hovered = h.app.hover_outline.as_ref().map(|o| o.key.1).expect("outlined under the pointer");
    assert!(hovered.0, "a wire group");
    assert!(h.app.hover_outline.as_ref().unwrap().outline.edges().is_some_and(|e| !e.is_empty()));
    // Once selected, it has the selection's outline and no hover outline
    h.click(1, 1);
    h.frame(vec![]);
    assert!(h.app.sel_outline.is_some());
    assert!(h.app.hover_outline.is_none());
    // Over empty board: nothing
    let pos = h.at(0, 0);
    h.frame(vec![Event::PointerMoved(pos)]);
    assert!(h.app.hover_outline.is_none());
    // Other tools don't outline
    h.key(Key::B, Modifiers::NONE);
    let pos = h.at(1, 1);
    h.frame(vec![Event::PointerMoved(pos)]);
    assert!(h.app.hover_outline.is_none());
  }

  #[test]
  fn opening_a_board_is_undoable_and_edits_mark_it_unsaved() {
    let mut h = Harness::new();
    assert!(!h.app.history.can_undo(), "nothing to undo at startup");
    assert!(!h.app.unsaved());
    h.app.set_image(doc::blank(16, 12));
    h.app.name = "mine".into();
    h.key(Key::B, Modifiers::NONE);
    h.click(2, 2);
    assert!(h.app.unsaved());
    assert!(h.app.shown_name().ends_with('*'));
    let mine = h.app.img.clone();
    h.app.load_example(1);
    assert!(!h.app.unsaved(), "a freshly opened board has no unsaved changes");
    h.key(Key::Z, Modifiers::COMMAND);
    assert_eq!((&h.app.img, h.app.name.as_str()), (&mine, "mine"), "undo brings back the board and its name");
    h.key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(h.app.name, EXAMPLES[1].0);
  }

  /// A blank board with these pixels
  fn board(w: u32, h: u32, dots: &[(u32, u32, Resel)]) -> Harness {
    let mut h_ = Harness::new();
    let mut img = doc::blank(w, h);
    for &(x, y, r) in dots { img.put_pixel(x, y, doc::px_of(r)); }
    h_.app.set_image(img);
    h_.frame(vec![]); h_.frame(vec![]);
    h_
  }
  const ON: Resel = Resel::WireOrangeOn;
  const OFF: Resel = Resel::WireOrangeOff;

  #[test]
  fn cut_leaves_what_it_cannot_copy() {
    let mut h = board(6, 6, &[(1, 1, ON), (4, 4, OFF)]);
    h.app.sel_rect = Some(((0, 0), (0, 0)));
    h.app.invert_selection();
    h.frame(vec![Event::Cut]);
    assert!(h.app.clipboard.is_some() || h.px(1, 1) == doc::px_of(ON), "nothing copied, so nothing deleted");
  }

  #[test]
  fn a_region_can_be_copied_cut_and_deleted() {
    let input = doc::px_of(Resel::Input);
    // An L of wire with an input in its corner
    let mut h = board(16, 16, &[(2, 2, ON), (2, 3, ON), (3, 3, ON), (3, 2, Resel::Input), (11, 10, Resel::Input)]);
    let start = h.app.img.clone();
    h.app.tool = Tool::Cursor;
    h.click(2, 2);
    h.frame(vec![Event::Copy]);
    assert_eq!(h.app.clipboard.as_ref().unwrap().dimensions(), (2, 2));
    assert!(h.app.img == start);
    h.app.start_paste();
    h.app.place_paste((10, 10));
    h.frame(vec![]);
    assert_eq!((h.px(10, 10), h.px(10, 11), h.px(11, 11)), (doc::px_of(ON), doc::px_of(ON), doc::px_of(ON)));
    assert_eq!(h.px(11, 10), input, "only the region lands, not the rest of its box");
    // Moved after a step: what shows through its corner stays on the board
    h.app.step(1);
    h.drag((10, 10), (6, 6));
    assert_eq!((h.px(6, 6), h.px(7, 6), h.px(11, 10), h.px(10, 10)), (doc::px_of(OFF), EMPTY, input, EMPTY));
    h.key(Key::Z, Modifiers::COMMAND);
    h.app.sel_rect = None;
    h.click(2, 2);
    h.key(Key::Delete, Modifiers::NONE);
    assert_eq!((h.px(2, 2), h.px(3, 3), h.px(3, 2)), (doc::CLEAR, doc::CLEAR, input));
    assert!(h.app.region_sel.is_none());
    h.click(3, 2);
    h.frame(vec![Event::Cut]);
    assert_eq!(h.px(3, 2), doc::CLEAR);
    assert_eq!(h.app.clipboard.as_ref().unwrap().dimensions(), (1, 1));
  }

  #[test]
  fn a_full_storage_is_reported() {
    /// Storage with room for values up to `max` bytes, like a browser's
    struct Small {
      max: usize,
      kv: std::collections::HashMap<String, String>,
    }
    impl eframe::Storage for Small {
      fn get_string(&self, k: &str) -> Option<String> { self.kv.get(k).cloned() }
      fn set_string(&mut self, k: &str, v: String) { if v.len() <= self.max { self.kv.insert(k.into(), v); } }
      fn remove_string(&mut self, k: &str) { self.kv.remove(k); }
      fn flush(&mut self) {}
    }
    let mut st = Small { max: 1 << 20, kv: Default::default() };
    let mut h = board(8, 8, &[(1, 1, ON)]);
    h.app.name = "first".into();
    eframe::App::save(&mut h.app, &mut st);
    assert!(!h.app.autosave_failed);
    st.max = 10;
    h.app.name = "second".into();
    h.app.edit(|img| doc::put(img, 5, 5, EMPTY) | doc::put(img, 6, 6, doc::px_of(ON)));
    eframe::App::save(&mut h.app, &mut st);
    assert!(h.app.autosave_failed);
    assert_eq!(h.app.message, tr("msg-autosave-failed"));
    assert_eq!(st.kv[KEY_NAME], "first", "the name stored is still the stored board's");
    h.frame(vec![]);
    st.max = 1 << 20;
    h.app.edit(|img| doc::put(img, 6, 6, EMPTY));
    eframe::App::save(&mut h.app, &mut st);
    assert!(!h.app.autosave_failed && st.kv[KEY_NAME] == "second");
  }

  #[test]
  fn undoing_an_open_ends_the_other_boards_run() {
    let mut h = board(8, 8, &[(1, 1, ON)]);
    h.app.name = "A".into();
    let a = h.app.img.clone();
    let mut b = doc::blank(5, 5); b.put_pixel(2, 2, doc::px_of(ON));
    h.app.replace_doc("B".into(), b);
    h.app.step(1);
    h.app.running = true;
    h.app.undo();
    assert!(!h.app.running && h.app.run_start.is_none());
    assert_eq!((h.app.name.as_str(), h.app.img == a), ("A", true));
    h.app.reset();
    assert_eq!(h.app.img.dimensions(), (8, 8), "Reset leaves board {} alone", h.app.name);
  }

  #[test]
  fn escape_puts_a_moved_rectangle_back() {
    let mut h = board(16, 16, &[(2, 2, ON)]);
    h.app.tool = Tool::Cursor;
    h.app.sel_rect = Some(((1, 1), (3, 3)));
    let (a, b) = (h.at(2, 2), h.at(9, 9));
    h.frame(vec![Event::PointerMoved(a)]);
    h.frame(vec![Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    for i in 1..=8 { h.frame(vec![Event::PointerMoved(a + (b - a) * (i as f32 / 8.0))]); }
    assert!(h.app.move_drag.is_some());
    h.key(Key::Escape, Modifiers::NONE);
    assert_eq!(h.px(2, 2), doc::px_of(ON), "image put back");
    assert_eq!(h.app.sel_rect, Some(((1, 1), (3, 3))), "selection put back");
    // The same for a placed paste, which goes on floating
    let mut h = board(16, 16, &[(9, 9, ON)]);
    h.app.clipboard = Some(RgbaImage::from_pixel(2, 2, doc::px_of(Resel::Input)));
    h.app.start_paste();
    h.app.place_paste((2, 2));
    h.frame(vec![]);
    let placed = h.app.img.clone();
    h.frame(vec![Event::PointerMoved(a)]);
    h.frame(vec![Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    for i in 1..=8 { h.frame(vec![Event::PointerMoved(a + (b - a) * (i as f32 / 8.0))]); }
    assert!(h.app.img != placed);
    h.key(Key::Escape, Modifiers::NONE);
    assert!(h.app.img == placed && h.app.layer_live().is_some());
  }

  #[test]
  fn moving_a_placed_paste_keeps_what_the_run_did() {
    let mut h = board(16, 16, &[(1, 1, ON)]);
    h.app.clipboard = Some(RgbaImage::from_pixel(2, 2, doc::px_of(Resel::Input)));
    h.app.start_paste();
    h.app.place_paste((10, 10));
    h.frame(vec![]);
    h.app.step(1);
    assert_eq!(h.px(1, 1), doc::px_of(OFF), "undriven wire went off");
    h.drag((10, 10), (12, 12));
    assert_eq!(h.px(1, 1), doc::px_of(OFF), "the rest of the board stays as it ran");
    h.key(Key::Z, Modifiers::COMMAND);
    assert_eq!(h.px(12, 12), EMPTY, "one undo takes back the placing");
  }

  #[test]
  fn moving_a_paste_that_changed_nothing_is_undoable() {
    let mut h = board(16, 16, &[(6, 6, ON)]);
    h.app.clipboard = Some(doc::blank(3, 3));
    h.app.start_paste();
    h.app.place_paste((12, 12));
    h.frame(vec![]);
    h.drag((12, 12), (6, 6));
    assert_ne!(h.px(6, 6), doc::px_of(ON), "covered");
    assert!(h.app.history.can_undo(), "covering the wire can be undone");
  }

  #[test]
  fn undoing_a_nudge_leaves_no_misfit_selection() {
    let mut h = board(16, 16, &[(3, 3, ON), (4, 3, ON), (5, 3, ON)]);
    h.app.tool = Tool::Cursor;
    h.click(4, 3);
    assert_eq!(h.app.region_sel.as_ref().unwrap().xys.len(), 3);
    h.key(Key::ArrowRight, Modifiers::SHIFT);
    h.app.undo();
    h.frame(vec![]);
    if let Some(sel) = &h.app.region_sel {
      let mut xys = sel.xys.clone(); xys.sort();
      assert_eq!(xys, vec![(3, 3), (4, 3), (5, 3)], "the selection is the region");
    }
  }

  #[test]
  fn a_moved_region_survives_a_smaller_board() {
    let dots: Vec<_> = (2..14).map(|x| (x, 3, ON)).collect();
    let mut h = board(16, 16, &dots);
    h.app.tool = Tool::Cursor;
    h.click(3, 3);
    h.key(Key::ArrowDown, Modifiers::SHIFT);
    h.app.transform(|img| doc::resize(img, 8, 8)); // what Board > Resize does
    h.frame(vec![]);
    h.key(Key::ArrowDown, Modifiers::SHIFT);
  }

  #[test]
  fn select_all_replaces_a_region_selection() {
    let mut h = board(16, 16, &[(3, 3, ON), (10, 10, OFF)]);
    h.app.tool = Tool::Cursor;
    h.click(3, 3);
    h.key(Key::A, Modifiers::COMMAND);
    h.key(Key::ArrowRight, Modifiers::SHIFT);
    assert_eq!(h.px(11, 10), doc::px_of(OFF), "everything moved");
  }

  #[test]
  fn watches_move_with_their_wires_and_undo() {
    let mut h = board(16, 16, &[(3, 3, ON)]);
    h.app.toggle_watch((3, 3));
    h.app.nudge(1, 0);
    h.frame(vec![]);
    assert_eq!(h.app.watches, [(4, 3)], "the board shifted");
    h.app.turn(doc::Turn::Cw);
    assert_eq!(h.app.watches, [(12, 4)], "the board turned");
    h.app.undo();
    h.app.undo();
    assert_eq!(h.app.watches, [(3, 3)], "undo takes them back");
    h.app.sel_rect = Some(((2, 2), (4, 6)));
    h.app.turn(doc::Turn::FlipV);
    assert_eq!(h.app.watches, [(3, 5)], "a selection flipped");
    h.app.tool = Tool::Cursor;
    h.frame(vec![]);
    h.drag((3, 5), (8, 7));
    assert_eq!((h.app.watches[0], h.px(8, 7)), ((8, 7), doc::px_of(ON)), "a selection dragged");
    // Another board has its own watches; going back brings these back
    h.app.replace_doc("B".into(), doc::blank(4, 4));
    assert!(h.app.watches.is_empty());
    h.app.undo();
    assert_eq!(h.app.watches, [(8, 7)]);
  }

  #[test]
  fn run_and_reset_is_not_an_edit() {
    let mut h = board(8, 8, &[(1, 1, ON)]);
    assert!(!h.app.unsaved());
    h.app.step(1);
    h.app.reset();
    assert!(!h.app.unsaved(), "back to what the file has");
  }

  #[test]
  fn tool_keys_wait_for_a_move_to_end() {
    let mut h = board(16, 16, &[(2, 2, ON)]);
    h.app.tool = Tool::Cursor;
    h.app.sel_rect = Some(((1, 1), (3, 3)));
    let (a, b) = (h.at(2, 2), h.at(9, 9));
    h.frame(vec![Event::PointerMoved(a)]);
    h.frame(vec![Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    for i in 1..=8 { h.frame(vec![Event::PointerMoved(a + (b - a) * (i as f32 / 8.0))]); }
    h.key(Key::B, Modifiers::NONE);
    h.frame(vec![Event::PointerButton { pos: b, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    assert_eq!((h.app.tool, h.px(9, 9)), (Tool::Cursor, doc::px_of(ON)), "B waited, and the move went through");
    assert!(h.app.move_drag.is_none());
    h.key(Key::B, Modifiers::NONE);
    h.app.primary = doc::px_of(Resel::XOR);
    h.click(14, 2);
    h.key(Key::V, Modifiers::NONE);
    let p = h.at(5, 12);
    h.frame(vec![Event::PointerMoved(p)]);
    assert_eq!(h.px(14, 2), doc::px_of(Resel::XOR), "nothing left of the move to undo the edit");
  }

  #[test]
  fn tool_keys_wait_for_a_stroke_to_end() {
    let mut h = board(16, 16, &[]);
    let clean = h.app.img.clone();
    h.app.tool = Tool::Pencil; h.app.primary = doc::px_of(ON);
    let (a, b) = (h.at(2, 2), h.at(9, 2));
    h.frame(vec![Event::PointerMoved(a)]);
    h.frame(vec![Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    for i in 1..=8 { h.frame(vec![Event::PointerMoved(a + (b - a) * (i as f32 / 8.0))]); }
    h.key(Key::M, Modifiers::NONE);
    h.frame(vec![Event::PointerButton { pos: b, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    h.frame(vec![]);
    while h.app.history.can_undo() { h.app.undo(); }
    assert!(h.app.img == clean, "the stroke can be undone");
  }

  #[test]
  fn a_paste_once_set_down_stays_down() {
    let mut h = board(20, 20, &[]);
    h.app.clipboard = Some(RgbaImage::from_pixel(2, 2, doc::px_of(Resel::Input)));
    h.app.start_paste();
    h.app.place_paste((5, 5));
    h.frame(vec![]);
    h.app.tool = Tool::Pencil; h.app.primary = doc::px_of(Resel::XOR);
    h.click(15, 15);
    h.app.tool = Tool::Cursor;
    h.frame(vec![]);
    h.drag((5, 5), (9, 9));
    h.drag((9, 9), (5, 5));
    h.drag((5, 5), (8, 8));
    assert_eq!(h.px(15, 15), doc::px_of(Resel::XOR), "the pencil edit stays");
  }

  #[test]
  fn opened_names_lose_png_in_either_case() {
    let mut h = Harness::new();
    h.app.open_image("ADDER.PNG".into(), doc::blank(2, 2));
    assert_eq!(h.app.display_name(), "ADDER");
  }

  #[test]
  fn settings_load_without_a_stored_board() {
    #[derive(Default)]
    struct Mem(std::collections::HashMap<String, String>);
    impl eframe::Storage for Mem {
      fn get_string(&self, k: &str) -> Option<String> { self.0.get(k).cloned() }
      fn set_string(&mut self, k: &str, v: String) { self.0.insert(k.into(), v); }
      fn remove_string(&mut self, k: &str) { self.0.remove(k); }
      fn flush(&mut self) {}
    }
    let mut m = Mem::default();
    m.0.insert(KEY_SETTINGS.into(), "brush=7".into());
    assert_eq!(EditorApp::with_storage(Some(&m)).brush, 7, "settings are apart from the board");
  }

  #[test]
  fn a_rename_follows_its_component() {
    let mut h = Harness::new();
    let c = |n: &str| Component { name: n.into(), img: doc::blank(2, 2), builtin: false };
    h.app.custom_components = vec![c("one"), c("two"), c("three")];
    h.app.component_dialog = Some(ComponentDialog { name: "two".into(), target: ComponentTarget::Rename(1) });
    h.app.delete_component(0);
    let i = match h.app.component_dialog.as_ref().unwrap().target { ComponentTarget::Rename(i) => i, _ => 9 };
    assert_eq!(h.app.custom_components[i].name, "two", "still the one being renamed");
    h.app.delete_component(i);
    assert!(h.app.component_dialog.is_none(), "it is gone, so its rename is too");
  }

  #[test]
  fn a_stroke_that_drew_nothing_is_no_undo_step() {
    let mut h = board(16, 16, &[(1, 1, ON)]);
    h.app.tool = Tool::Pencil; h.app.primary = EMPTY;
    let a = h.at(8, 8);
    h.frame(vec![Event::PointerMoved(a)]);
    h.frame(vec![Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    h.frame(vec![Event::PointerMoved(h.at(10, 8))]);
    h.app.step(1);
    h.frame(vec![Event::PointerButton { pos: h.at(10, 8), button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    assert!(!h.app.history.can_undo(), "only the run changed pixels");
  }

  #[test]
  fn a_turned_selection_keeps_what_it_passes_over() {
    let xor = Resel::XOR;
    // A 3x1 wire, with a node above and below its middle
    let dots = [(4, 5, ON), (5, 5, ON), (6, 5, ON), (5, 3, xor), (5, 7, xor), (5, 4, Resel::Input), (5, 6, Resel::Input)];
    for region in [false, true] {
      let mut h = board(12, 12, &dots);
      let start = h.app.img.clone();
      h.app.tool = Tool::Cursor;
      if region { h.click(5, 5) } else { h.app.sel_rect = Some(((4, 5), (6, 5))) }
      h.frame(vec![]);
      h.key(Key::R, Modifiers::SHIFT);
      assert_eq!((h.px(5, 4), h.px(5, 6), h.px(4, 5)), (doc::px_of(ON), doc::px_of(ON), doc::CLEAR));
      for _ in 0..3 { h.key(Key::R, Modifiers::SHIFT); }
      assert!(h.app.img == start, "all the way round: nothing lost (region: {region})");
      // Turn, move away by key, then by mouse: the inputs come back
      h.key(Key::R, Modifiers::SHIFT);
      h.key(Key::ArrowRight, Modifiers::SHIFT);
      h.drag((6, 5), (9, 8));
      let input = doc::px_of(Resel::Input);
      assert_eq!((h.px(5, 4), h.px(5, 6), h.px(9, 7)), (input, input, doc::px_of(ON)));
      // Undo goes back a step at a time, and it still floats
      h.app.undo();
      assert_eq!(h.px(6, 4), doc::px_of(ON));
      h.app.undo();
      assert_eq!(h.px(5, 4), doc::px_of(ON));
      assert!(h.app.layer_live().is_some());
      h.key(Key::R, Modifiers::SHIFT | Modifiers::ALT);
      assert!(h.app.img == start);
      h.app.undo();
      h.app.undo();
      h.app.redo();
      h.key(Key::ArrowLeft, Modifiers::SHIFT);
      assert_eq!(h.px(5, 4), doc::px_of(Resel::Input), "redone, it still floats");
      // Delete takes it away; a click off it sets it down
      h.app.delete_selection();
      assert_eq!((h.px(5, 4), h.px(4, 5), h.px(4, 4)), (input, doc::CLEAR, EMPTY));
    }
  }

  #[test]
  fn inverted_pixels_float_too() {
    let mut h = board(8, 8, &[(1, 1, ON), (5, 1, Resel::AND)]);
    h.app.sel_mask = Some(vec![(1, 1), (1, 2)]);
    let start = h.app.img.clone();
    for _ in 0..4 { h.app.nudge(1, 0); }
    assert_eq!((h.px(5, 1), h.px(4, 1)), (doc::px_of(ON), EMPTY));
    h.app.nudge(1, 0);
    assert_eq!(h.px(5, 1), doc::px_of(Resel::AND));
    for _ in 0..5 { h.app.undo(); }
    assert!(h.app.img == start);
    assert_eq!(h.app.sel_mask, Some(vec![(1, 1), (1, 2)]), "undo gives the selection back");
  }

  #[test]
  fn a_floating_region_can_be_recolored_and_run() {
    let mut h = board(12, 12, &[(2, 2, ON), (3, 2, ON), (6, 2, Resel::AND), (9, 9, ON)]);
    h.app.tool = Tool::Cursor;
    h.click(2, 2);
    h.drag((2, 2), (6, 2));
    let xys = h.app.region_sel.as_ref().unwrap().xys.clone();
    h.app.recolor_selected(&xys, WireColor::Lime);
    h.app.compile();
    h.app.step(1);
    h.drag((6, 2), (2, 6));
    assert_eq!(h.px(6, 2), doc::px_of(Resel::AND), "still floating after the recolor");
    assert_eq!((h.px(2, 6), h.px(9, 9)), (doc::px_of(Resel::WireLimeOff), doc::px_of(OFF)), "with the states of the run");
  }

  #[test]
  fn some_of_the_board_stays_in_view() {
    let mut h = board(16, 16, &[]);
    let seen = |h: &Harness| h.app.last_canvas.intersect(h.app.last_img_rect).size();
    for zoom in [0.25, 1.0, 8.0, 128.0] {
      h.app.zoom_to(zoom, h.app.last_canvas.center());
      assert_eq!(h.app.zoom, zoom, "as far out as ever");
      let keep = (16.0 * zoom).min(KEEP_IN_VIEW);
      for (x, y) in [(1e6, 1e6), (-1e6, 1e6), (1e6, -1e6), (-1e6, -1e6)] {
        h.app.pan = Vec2::new(x, y);
        h.frame(vec![]);
        let s = seen(&h);
        assert!((s.x - keep).abs() < 0.1 && (s.y - keep).abs() < 0.1, "{s:?} at {zoom}");
      }
    }
    // Zooming in about a point far from the board can't push it out of view either
    h.app.fit_pending = true;
    h.frame(vec![]);
    let corner = h.app.last_canvas.left_top();
    h.app.zoom_to(128.0, corner);
    h.frame(vec![]);
    assert!(seen(&h).min_elem() >= KEEP_IN_VIEW - 0.1);
    // Dragged past the limit with the Cursor, then back: it follows at once
    h.app.tool = Tool::Cursor;
    h.app.zoom_to(8.0, h.app.last_canvas.center());
    h.app.pan = Vec2::new(1e6, 0.0);
    h.frame(vec![]);
    let limit = h.app.pan.x;
    let (a, b) = (h.app.last_canvas.center(), h.app.last_canvas.center() - Vec2::new(80.0, 0.0));
    h.frame(vec![Event::PointerMoved(a)]);
    h.frame(vec![Event::PointerButton { pos: a, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    for i in 1..=8 { h.frame(vec![Event::PointerMoved(a + (b - a) * (i as f32 / 8.0))]); }
    h.frame(vec![Event::PointerButton { pos: b, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    assert!(h.app.pan.x < limit - 40.0);
  }

  #[test]
  fn only_small_boards_fit_a_link() {
    let mut h = board(16, 16, &[(1, 1, ON)]);
    assert!(h.app.fits_share_link());
    // Noise does not compress
    let mut n = 1u32;
    h.app.edit(|img| {
      *img = RgbaImage::from_fn(200, 200, |_, _| {
        n = n.wrapping_mul(1664525).wrapping_add(1013904223);
        Rgba(n.to_le_bytes())
      });
      true
    });
    assert!(!h.app.fits_share_link());
    h.app.undo();
    assert!(h.app.fits_share_link());
  }
}
