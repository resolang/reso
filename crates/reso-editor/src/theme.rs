//! theme.rs: The editor's look. Glossy, "web 2.0", light or dark (following the system):
//! subtle top-down gradients on panels and buttons, and engraved headings
//! (dark text with a 1px light shadow underneath).
//!
//! Fonts are bundled (Nunito, SIL OFL; see assets/fonts/OFL.txt). Nothing is
//! loaded from the system or the network. egui's bundled fonts stay as
//! fallbacks for symbols and emoji.

use eframe::egui::{
  self, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Pos2, Rect,
  Response, Sense, Shape, Stroke, TextStyle, Vec2,
};
use eframe::epaint::{tessellator::path, Mesh, RoundedRect};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

pub const BOLD: &str = "nunito-bold";
pub const HEAVY: &str = "nunito-heavy";

/// The colors of one theme. Pairs are (top, bottom) of a gradient.
#[allow(non_snake_case)]
pub struct Palette {
  pub PANEL: (Color32, Color32),
  pub BAR: (Color32, Color32),
  pub STATUS: (Color32, Color32),
  pub CANVAS: (Color32, Color32),
  pub BUTTON: (Color32, Color32),
  pub BUTTON_HOVER: (Color32, Color32),
  pub BUTTON_DOWN: (Color32, Color32),
  pub ACCENT: (Color32, Color32),
  pub ACCENT_HOVER: (Color32, Color32),
  pub BORDER: Color32,
  pub ACCENT_BORDER: Color32,
  /// Separator line, and the highlight next to it
  pub RULE: Color32,
  pub RULE_LIGHT: Color32,
  pub TEXT: Color32,
  pub TEXT_WEAK: Color32,
  pub TEXT_DISABLED: Color32,
  /// Keyboard hints on buttons
  pub HINT: Color32,
  /// Icons on unselected buttons
  pub ICON: Color32,
  pub WARN: Color32,
  /// The engraving: a 1px shadow ENGRAVE_DY below (or above, if negative) text
  pub ENGRAVE_LIGHT: Color32,
  pub ENGRAVE_DY: f32,
  /// The shadow above light text on accent buttons
  pub ENGRAVE_DARK: Color32,
  /// Alpha of the glossy highlight on buttons, and of their drop shadow
  pub GLOSS: u8,
  pub SHADOW: u8,
  /// A crisp 1px highlight along the top inside edge of raised keys (the dark
  /// theme's smoked glass catching the light; clear in the light theme)
  pub RIM: Color32,
  pub FIELD_BG: Color32,
  pub FAINT_BG: Color32,
  pub WIDGET_BG: Color32,
  /// Inset sections: a lighter fill, the shadow along their top inside edge,
  /// the highlight along their bottom, and a faint border
  pub INSET: Color32,
  pub INSET_SHADOW: u8,
  pub INSET_LIGHT: Color32,
  pub INSET_EDGE: Color32,
  /// The run controls: darker "hardware" keys, with light text
  pub KEY: (Color32, Color32),
  pub KEY_HOVER: (Color32, Color32),
  pub KEY_DOWN: (Color32, Color32),
  pub KEY_BORDER: Color32,
  pub KEY_TEXT: Color32,
  pub KEY_TEXT_DISABLED: Color32,
  /// Wells grouping the side panel: a tray a little darker than the panel,
  /// the alpha of the shadow along its top inside edge, and the light lip below it
  pub WELL: Color32,
  pub WELL_SHADOW: u8,
  pub WELL_LIP: Color32,
  /// Readouts of live numbers (the speed): a small LCD
  pub LCD: Color32,
  pub LCD_TEXT: Color32,
  /// Lines that mark focus, hover and the current tool (the accent, for lines)
  pub FOCUS: Color32,
  /// Text and icons on accent (selected) buttons
  pub ACCENT_INK: Color32,
  /// How much of the white gloss and sheen on keys and the bezel shows, 0 to 1
  pub SHEEN: f32,
  /// The cutting mat's marks (drawn faint)
  pub MAT: Color32,
  /// The board's bezel, top to bottom
  pub BEZEL: (Color32, Color32),
  /// The outline of wells and status segments; transparent: a faint shadow line
  pub WELL_EDGE: Color32,
  /// The status light, lit
  pub LED: Color32,
  /// Lines in egui's own widgets (check marks, slider rails); None: egui's
  pub FG: Option<Color32>,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
  Color32::from_rgb(r, g, b)
}

pub const LIGHT: Palette = Palette {
  PANEL: (rgb(0xf8, 0xfa, 0xfc), rgb(0xe4, 0xe9, 0xef)),
  BAR: (rgb(0xfe, 0xfe, 0xff), rgb(0xd9, 0xe0, 0xe8)),
  STATUS: (rgb(0xec, 0xf0, 0xf4), rgb(0xd5, 0xdc, 0xe4)),
  CANVAS: (rgb(0x46, 0x50, 0x5d), rgb(0x22, 0x28, 0x30)),
  BUTTON: (rgb(0xff, 0xff, 0xff), rgb(0xdd, 0xe3, 0xea)),
  BUTTON_HOVER: (rgb(0xff, 0xff, 0xff), rgb(0xcf, 0xe1, 0xf4)),
  BUTTON_DOWN: (rgb(0xd2, 0xd9, 0xe1), rgb(0xf2, 0xf5, 0xf8)),
  ACCENT: (rgb(0x79, 0xb8, 0xf7), rgb(0x2a, 0x79, 0xd1)),
  ACCENT_HOVER: (rgb(0x8d, 0xc4, 0xfa), rgb(0x34, 0x86, 0xdd)),
  BORDER: rgb(0xa7, 0xb2, 0xbe),
  ACCENT_BORDER: rgb(0x1f, 0x5f, 0xa8),
  RULE: rgb(0xb8, 0xc2, 0xcd),
  RULE_LIGHT: Color32::from_rgba_premultiplied(0xc8, 0xc8, 0xc8, 0xc8),
  TEXT: rgb(0x2f, 0x38, 0x42),
  TEXT_WEAK: rgb(0x5d, 0x69, 0x75),
  TEXT_DISABLED: rgb(0xa0, 0xa8, 0xb2),
  HINT: rgb(0x9a, 0xa5, 0xb1),
  ICON: rgb(0x2a, 0x79, 0xd1),
  WARN: rgb(0xb0, 0x5a, 0x00),
  ENGRAVE_LIGHT: Color32::from_rgba_premultiplied(0xff, 0xff, 0xff, 0xd0),
  ENGRAVE_DY: 1.0,
  ENGRAVE_DARK: Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 0x60),
  GLOSS: 150,
  SHADOW: 22,
  RIM: Color32::TRANSPARENT,
  FIELD_BG: Color32::WHITE,
  FAINT_BG: rgb(0xee, 0xf2, 0xf6),
  WIDGET_BG: rgb(0xd6, 0xdd, 0xe5),
  INSET: Color32::from_rgba_premultiplied(0x99, 0x99, 0x99, 0x99),
  INSET_SHADOW: 26,
  INSET_LIGHT: Color32::from_rgba_premultiplied(0xe6, 0xe6, 0xe6, 0xe6),
  INSET_EDGE: Color32::from_rgba_premultiplied(0, 0, 0, 0x10),
  KEY: (rgb(0x80, 0x8a, 0x97), rgb(0x55, 0x5e, 0x6a)),
  KEY_HOVER: (rgb(0x8c, 0x97, 0xa6), rgb(0x55, 0x68, 0x80)),
  KEY_DOWN: (rgb(0x48, 0x50, 0x5a), rgb(0x60, 0x69, 0x74)),
  KEY_BORDER: rgb(0x3a, 0x40, 0x49),
  KEY_TEXT: rgb(0xf4, 0xf6, 0xf8),
  KEY_TEXT_DISABLED: rgb(0xa8, 0xaf, 0xb8),
  WELL: Color32::from_rgba_premultiplied(0, 0, 0, 12),
  WELL_SHADOW: 34,
  WELL_LIP: Color32::from_rgba_premultiplied(0x50, 0x50, 0x50, 0x50),
  LCD: rgb(0xd3, 0xdf, 0xc9),
  LCD_TEXT: rgb(0x22, 0x30, 0x1c),
  FOCUS: rgb(0x2a, 0x79, 0xd1),
  ACCENT_INK: Color32::WHITE,
  SHEEN: 1.0,
  MAT: Color32::WHITE,
  BEZEL: (rgb(0x34, 0x3a, 0x42), rgb(0x15, 0x18, 0x1c)),
  WELL_EDGE: Color32::TRANSPARENT,
  LED: LED_GREEN,
  FG: None,
};

pub const DARK: Palette = Palette {
  // Graphite, lit coolly from above
  PANEL: (rgb(0x33, 0x39, 0x43), rgb(0x22, 0x27, 0x2e)),
  BAR: (rgb(0x3d, 0x44, 0x4f), rgb(0x24, 0x29, 0x30)),
  STATUS: (rgb(0x2b, 0x30, 0x38), rgb(0x1e, 0x22, 0x28)),
  CANVAS: (rgb(0x16, 0x19, 0x1e), rgb(0x07, 0x08, 0x0a)),
  // Keys of smoked glass: darker, with a crisp rim of light on top
  BUTTON: (rgb(0x4e, 0x57, 0x63), rgb(0x2a, 0x2f, 0x36)),
  BUTTON_HOVER: (rgb(0x58, 0x64, 0x72), rgb(0x2a, 0x3b, 0x50)),
  BUTTON_DOWN: (rgb(0x1e, 0x22, 0x27), rgb(0x30, 0x35, 0x3c)),
  ACCENT: (rgb(0x5a, 0xa4, 0xef), rgb(0x1f, 0x62, 0xb0)),
  ACCENT_HOVER: (rgb(0x6c, 0xb2, 0xf5), rgb(0x27, 0x6f, 0xc0)),
  BORDER: rgb(0x0e, 0x11, 0x15),
  ACCENT_BORDER: rgb(0x10, 0x3c, 0x70),
  RULE: rgb(0x14, 0x17, 0x1b),
  RULE_LIGHT: Color32::from_rgba_premultiplied(0x16, 0x16, 0x16, 0x16),
  TEXT: rgb(0xe4, 0xe9, 0xef),
  TEXT_WEAK: rgb(0xa4, 0xae, 0xba),
  TEXT_DISABLED: rgb(0x78, 0x82, 0x8e),
  HINT: rgb(0x9a, 0xa5, 0xb1),
  ICON: rgb(0x7c, 0xbc, 0xff),
  WARN: rgb(0xff, 0xc0, 0x60),
  ENGRAVE_LIGHT: Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 0x90),
  ENGRAVE_DY: -1.0,
  ENGRAVE_DARK: Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 0x70),
  GLOSS: 30,
  SHADOW: 70,
  RIM: Color32::from_rgba_premultiplied(0x3c, 0x3c, 0x3c, 0x3c),
  FIELD_BG: rgb(0x15, 0x18, 0x1d),
  FAINT_BG: rgb(0x2a, 0x2f, 0x36),
  WIDGET_BG: rgb(0x3a, 0x41, 0x4b),
  INSET: Color32::from_rgba_premultiplied(0x0b, 0x0b, 0x0b, 0x0b),
  INSET_SHADOW: 70,
  INSET_LIGHT: Color32::from_rgba_premultiplied(0x10, 0x10, 0x10, 0x10),
  INSET_EDGE: Color32::from_rgba_premultiplied(0, 0, 0, 0x28),
  KEY: (rgb(0x5c, 0x64, 0x70), rgb(0x34, 0x3a, 0x42)),
  KEY_HOVER: (rgb(0x68, 0x72, 0x7f), rgb(0x34, 0x47, 0x5c)),
  KEY_DOWN: (rgb(0x26, 0x2b, 0x31), rgb(0x3a, 0x40, 0x48)),
  KEY_BORDER: rgb(0x15, 0x18, 0x1c),
  KEY_TEXT: rgb(0xe8, 0xec, 0xf0),
  KEY_TEXT_DISABLED: rgb(0x80, 0x88, 0x92),
  WELL: Color32::from_rgba_premultiplied(0, 0, 0, 44),
  WELL_SHADOW: 90,
  WELL_LIP: Color32::from_rgba_premultiplied(0x12, 0x12, 0x12, 0x12),
  LCD: rgb(0x13, 0x1a, 0x15),
  LCD_TEXT: rgb(0x8c, 0xf0, 0x9a),
  FOCUS: rgb(0x1f, 0x62, 0xb0),
  ACCENT_INK: Color32::WHITE,
  SHEEN: 1.0,
  MAT: Color32::WHITE,
  BEZEL: (rgb(0x34, 0x3a, 0x42), rgb(0x15, 0x18, 0x1c)),
  WELL_EDGE: Color32::TRANSPARENT,
  LED: LED_GREEN,
  FG: None,
};

/// Chrome, light: Aqua with the blue taken out. Selected keys are polished
/// white metal with dark text; lines that were blue are steel (white would
/// vanish on the light panel).
pub const CHROME_LIGHT: Palette = Palette {
  BUTTON_HOVER: (rgb(0xff, 0xff, 0xff), rgb(0xe6, 0xea, 0xee)),
  // Polished silver: white at the top, so it reads as metal beside the
  // flatter white keys, and a steel edge
  ACCENT: (rgb(0xff, 0xff, 0xff), rgb(0xae, 0xb7, 0xc1)),
  ACCENT_HOVER: (rgb(0xff, 0xff, 0xff), rgb(0xbd, 0xc5, 0xce)),
  ACCENT_BORDER: rgb(0x4a, 0x53, 0x5d),
  ICON: rgb(0x2f, 0x38, 0x42),
  ENGRAVE_DARK: Color32::from_rgba_premultiplied(0xc0, 0xc0, 0xc0, 0xc0),
  KEY_HOVER: (rgb(0x8c, 0x96, 0xa2), rgb(0x5c, 0x64, 0x6e)),
  FOCUS: rgb(0x56, 0x60, 0x6b),
  ACCENT_INK: rgb(0x2f, 0x38, 0x42),
  ..LIGHT
};

/// Chrome, dark: the blue highlight becomes white.
pub const CHROME_DARK: Palette = Palette {
  BUTTON_HOVER: (rgb(0x5c, 0x63, 0x6c), rgb(0x31, 0x36, 0x3d)),
  ACCENT: (rgb(0xf6, 0xf8, 0xfa), rgb(0xbf, 0xc6, 0xce)),
  ACCENT_HOVER: (rgb(0xff, 0xff, 0xff), rgb(0xcd, 0xd3, 0xda)),
  ACCENT_BORDER: rgb(0x7a, 0x83, 0x8e),
  ICON: rgb(0xf4, 0xf6, 0xf8),
  ENGRAVE_DARK: Color32::from_rgba_premultiplied(0x80, 0x80, 0x80, 0x80),
  KEY_HOVER: (rgb(0x6c, 0x73, 0x7c), rgb(0x3a, 0x40, 0x47)),
  FOCUS: rgb(0xf0, 0xf3, 0xf6),
  ACCENT_INK: rgb(0x1c, 0x20, 0x26),
  ..DARK
};

const RED: Color32 = rgb(0xff, 0x00, 0x00);

/// OLED: black everywhere, drawn in red lines and red text, flat (no gloss,
/// no shadows). The same in light and dark mode.
pub const OLED: Palette = Palette {
  PANEL: (Color32::BLACK, Color32::BLACK),
  BAR: (Color32::BLACK, Color32::BLACK),
  STATUS: (Color32::BLACK, Color32::BLACK),
  CANVAS: (Color32::BLACK, Color32::BLACK),
  BUTTON: (Color32::BLACK, Color32::BLACK),
  BUTTON_HOVER: (rgb(0x24, 0x00, 0x00), rgb(0x24, 0x00, 0x00)),
  BUTTON_DOWN: (rgb(0x40, 0x00, 0x00), rgb(0x40, 0x00, 0x00)),
  ACCENT: (RED, RED),
  ACCENT_HOVER: (rgb(0xff, 0x30, 0x30), rgb(0xff, 0x30, 0x30)),
  BORDER: rgb(0x6a, 0x00, 0x00),
  ACCENT_BORDER: RED,
  RULE: rgb(0x50, 0x00, 0x00),
  RULE_LIGHT: Color32::TRANSPARENT,
  TEXT: RED,
  TEXT_WEAK: rgb(0xc0, 0x00, 0x00),
  TEXT_DISABLED: rgb(0x60, 0x00, 0x00),
  HINT: rgb(0x90, 0x00, 0x00),
  ICON: RED,
  WARN: rgb(0xff, 0x60, 0x30),
  ENGRAVE_LIGHT: Color32::TRANSPARENT,
  ENGRAVE_DY: 0.0,
  ENGRAVE_DARK: Color32::TRANSPARENT,
  GLOSS: 0,
  SHADOW: 0,
  RIM: Color32::TRANSPARENT,
  FIELD_BG: Color32::BLACK,
  FAINT_BG: rgb(0x10, 0x00, 0x00),
  WIDGET_BG: rgb(0x30, 0x00, 0x00),
  INSET: Color32::TRANSPARENT,
  INSET_SHADOW: 0,
  INSET_LIGHT: Color32::TRANSPARENT,
  INSET_EDGE: rgb(0x40, 0x00, 0x00),
  KEY: (Color32::BLACK, Color32::BLACK),
  KEY_HOVER: (rgb(0x24, 0x00, 0x00), rgb(0x24, 0x00, 0x00)),
  KEY_DOWN: (rgb(0x40, 0x00, 0x00), rgb(0x40, 0x00, 0x00)),
  KEY_BORDER: rgb(0x8a, 0x00, 0x00),
  KEY_TEXT: RED,
  KEY_TEXT_DISABLED: rgb(0x60, 0x00, 0x00),
  WELL: Color32::TRANSPARENT,
  WELL_SHADOW: 0,
  WELL_LIP: Color32::TRANSPARENT,
  LCD: Color32::BLACK,
  LCD_TEXT: RED,
  FOCUS: RED,
  ACCENT_INK: Color32::BLACK,
  SHEEN: 0.0,
  MAT: RED,
  BEZEL: (Color32::BLACK, Color32::BLACK),
  WELL_EDGE: rgb(0x40, 0x00, 0x00),
  LED: RED,
  FG: Some(RED),
};

/// The family of colors (light and dark come from the system or View > Theme)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
  Aqua,
  Chrome,
  Oled,
}

impl Look {
  pub const ALL: [Look; 3] = [Look::Aqua, Look::Chrome, Look::Oled];

  /// From a word ("aqua", "chrome", "oled"); anything else is Aqua
  pub fn parse(s: &str) -> Look {
    match s {
      "chrome" => Look::Chrome,
      "oled" => Look::Oled,
      _ => Look::Aqua,
    }
  }

  pub fn name(self) -> &'static str {
    match self {
      Look::Aqua => "aqua",
      Look::Chrome => "chrome",
      Look::Oled => "oled",
    }
  }

  /// The palette for light or dark mode
  pub fn palette(self, dark: bool) -> &'static Palette {
    match (self, dark) {
      (Look::Aqua, false) => &LIGHT,
      (Look::Aqua, true) => &DARK,
      (Look::Chrome, false) => &CHROME_LIGHT,
      (Look::Chrome, true) => &CHROME_DARK,
      (Look::Oled, _) => &OLED,
    }
  }

  fn index(self) -> u8 {
    self as u8
  }
}

static LOOK: AtomicU8 = AtomicU8::new(0);

fn look() -> Look {
  Look::ALL[LOOK.load(Ordering::Relaxed) as usize % 3]
}

static DARK_MODE: AtomicBool = AtomicBool::new(false);

/// The current palette (see `sync` and `install`).
pub fn c() -> &'static Palette {
  look().palette(DARK_MODE.load(Ordering::Relaxed))
}

/// White at `alpha`, scaled by the palette's `SHEEN` (gloss and sheen on keys)
fn sheen(alpha: u8) -> Color32 {
  Color32::from_white_alpha((alpha as f32 * c().SHEEN) as u8)
}

/// Follow the context's theme (light or dark), and notice touch screens. Call at the start of each frame.
pub fn sync(ctx: &egui::Context) {
  DARK_MODE.store(ctx.theme() == egui::Theme::Dark, Ordering::Relaxed);
  if !touch(ctx) && (coarse_pointer() || ctx.input(|i| i.has_touch_screen())) {
    set_touch(ctx, true);
  }
}

fn touch_id() -> egui::Id {
  egui::Id::unique("reso-touch")
}

/// Whether to size controls for fingers: the browser says the main pointer is
/// coarse (phones, tablets; iPads say so even though Safari claims to be a Mac),
/// or a touch has been seen. Kept in the context, so it holds for one window.
pub fn touch(ctx: &egui::Context) -> bool {
  ctx.data(|d| d.get_temp(touch_id())).unwrap_or(false)
}

/// Turn touch sizing on or off.
pub fn set_touch(ctx: &egui::Context, on: bool) {
  ctx.data_mut(|d| d.insert_temp(touch_id(), on));
}

#[cfg(target_arch = "wasm32")]
fn coarse_pointer() -> bool {
  static COARSE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
  *COARSE.get_or_init(|| {
    web_sys::window()
      .and_then(|w| w.match_media("(pointer: coarse)").ok().flatten())
      .is_some_and(|m| m.matches())
  })
}

#[cfg(not(target_arch = "wasm32"))]
fn coarse_pointer() -> bool {
  false
}

/// Whether the system asks for less motion (the browser's
/// prefers-reduced-motion); then nothing moves on its own, such as the
/// selection's marching ants.
#[cfg(target_arch = "wasm32")]
pub fn reduced_motion() -> bool {
  static REDUCED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
  *REDUCED.get_or_init(|| {
    web_sys::window()
      .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
      .is_some_and(|m| m.matches())
  })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn reduced_motion() -> bool {
  false
}

/// Height of the side panel's buttons: taller on touch screens.
pub fn row_h(ui: &egui::Ui) -> f32 {
  if touch(ui.ctx()) { 36.0 } else { 26.0 }
}

/// A theme preference from a word: "light", "dark", or anything else for the system's.
pub fn parse_preference(s: &str) -> egui::ThemePreference {
  match s {
    "light" => egui::ThemePreference::Light,
    "dark" => egui::ThemePreference::Dark,
    _ => egui::ThemePreference::System,
  }
}

pub fn preference_name(p: egui::ThemePreference) -> &'static str {
  match p {
    egui::ThemePreference::Light => "light",
    egui::ThemePreference::Dark => "dark",
    egui::ThemePreference::System => "system",
  }
}

/// Install fonts, text sizes, and visuals for both themes, in `look`'s
/// colors. `preference` picks light or dark, or follows the system's mode.
pub fn install(ctx: &egui::Context, preference: egui::ThemePreference, look: Look) {
  ctx.set_fonts(fonts());
  set_look(ctx, look);
  // When the system's mode is unknown, be light
  ctx.options_mut(|o| o.fallback_theme = egui::Theme::Light);
  ctx.set_theme(preference);
  sync(ctx);
}

/// Switch to `look`'s colors (fonts and sizes stay).
pub fn set_look(ctx: &egui::Context, look: Look) {
  LOOK.store(look.index(), Ordering::Relaxed);
  ctx.style_mut_of(egui::Theme::Light, |s| style(s, look.palette(false)));
  ctx.style_mut_of(egui::Theme::Dark, |s| style(s, look.palette(true)));
}

fn fonts() -> FontDefinitions {
  let mut fonts = FontDefinitions::default();
  for (name, bytes) in [
    ("nunito", &include_bytes!("../assets/fonts/Nunito-Regular.ttf")[..]),
    (BOLD, &include_bytes!("../assets/fonts/Nunito-Bold.ttf")[..]),
    (HEAVY, &include_bytes!("../assets/fonts/Nunito-ExtraBold.ttf")[..]),
  ] {
    fonts.font_data.insert(name.to_owned(), FontData::from_static(bytes).into());
  }
  let fallbacks: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
  fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "nunito".to_owned());
  for name in [BOLD, HEAVY] {
    let mut list = vec![name.to_owned()];
    list.extend(fallbacks.iter().cloned());
    fonts.families.insert(FontFamily::Name(name.into()), list);
  }
  fonts
}

fn style(style: &mut egui::Style, c: &Palette) {
  style.text_styles = [
    (TextStyle::Small, FontId::proportional(12.0)),
    (TextStyle::Body, FontId::proportional(14.5)),
    (TextStyle::Button, FontId::proportional(14.5)),
    (TextStyle::Heading, FontId::new(17.0, FontFamily::Name(BOLD.into()))),
    (TextStyle::Monospace, FontId::monospace(13.0)),
  ]
  .into();
  style.spacing.item_spacing = Vec2::new(7.0, 5.0);
  style.spacing.button_padding = Vec2::new(9.0, 4.0);
  style.spacing.interact_size.y = 24.0;

  let v = &mut style.visuals;
  v.override_text_color = Some(c.TEXT);
  v.panel_fill = c.PANEL.1;
  v.window_fill = c.PANEL.0;
  v.window_stroke = Stroke::new(1.0, c.BORDER);
  v.window_corner_radius = CornerRadius::same(10);
  v.menu_corner_radius = CornerRadius::same(8);
  v.extreme_bg_color = c.FIELD_BG;
  v.faint_bg_color = c.FAINT_BG;
  v.selection.bg_fill = c.ACCENT.1;
  v.selection.stroke = Stroke::new(1.0, c.ACCENT_INK);
  v.hyperlink_color = c.FOCUS;
  if c.SHADOW == 0 {
    v.window_shadow = egui::Shadow::NONE;
    v.popup_shadow = egui::Shadow::NONE;
  }
  let r = CornerRadius::same(6);
  let w = &mut v.widgets;
  w.noninteractive.bg_stroke = Stroke::new(1.0, c.RULE);
  w.noninteractive.corner_radius = r;
  w.inactive.weak_bg_fill = c.BUTTON.1;
  w.inactive.bg_fill = c.WIDGET_BG;
  w.inactive.bg_stroke = Stroke::new(1.0, c.BORDER);
  w.inactive.corner_radius = r;
  w.hovered.weak_bg_fill = c.BUTTON_HOVER.1;
  w.hovered.bg_fill = c.BUTTON_HOVER.1;
  w.hovered.bg_stroke = Stroke::new(1.0, c.FOCUS);
  w.hovered.corner_radius = r;
  w.active.weak_bg_fill = c.ACCENT.1;
  w.active.bg_fill = c.ACCENT.1;
  w.active.bg_stroke = Stroke::new(1.0, c.ACCENT_BORDER);
  w.active.corner_radius = r;
  w.open.weak_bg_fill = c.BUTTON_HOVER.1;
  w.open.corner_radius = r;
  if let Some(fg) = c.FG {
    for w in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
      w.fg_stroke.color = fg;
    }
    w.active.fg_stroke.color = c.ACCENT_INK;
  }
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
  let t = t.clamp(0.0, 1.0);
  let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
  Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// A rounded rectangle filled with a top-to-bottom gradient.
pub fn vgradient(rect: Rect, radius: f32, (top, bottom): (Color32, Color32)) -> Shape {
  let mut points = Vec::new();
  path::rounded_rectangle(&mut points, RoundedRect::new(rect, radius));
  let mut mesh = Mesh::default();
  let color_at = |p: Pos2| lerp(top, bottom, (p.y - rect.top()) / rect.height().max(1.0));
  mesh.colored_vertex(rect.center(), color_at(rect.center()));
  for p in &points {
    mesh.colored_vertex(*p, color_at(*p));
  }
  let n = points.len() as u32;
  for i in 0..n {
    mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
  }
  Shape::mesh(mesh)
}

/// Text that looks pressed into the surface: a 1px light shadow below dark text.
pub fn engraved(painter: &egui::Painter, pos: Pos2, align: Align2, text: &str, font: FontId, color: Color32) -> Rect {
  painter.text(pos + Vec2::new(0.0, c().ENGRAVE_DY), align, text, font.clone(), c().ENGRAVE_LIGHT);
  painter.text(pos, align, text, font, color)
}

/// An engraved section heading, small caps style.
pub fn heading(ui: &mut egui::Ui, text: &str) {
  let font = FontId::new(12.5, FontFamily::Name(BOLD.into()));
  let galley_h = ui.fonts_mut(|f| f.row_height(&font));
  let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), galley_h + 6.0), Sense::hover());
  let upper = text.to_uppercase();
  let spaced: String = upper.chars().flat_map(|c| [c, '\u{200A}']).collect();
  engraved(ui.painter(), rect.left_bottom() - Vec2::new(0.0, 3.0), Align2::LEFT_BOTTOM, &spaced, font, c().TEXT_WEAK);
}

/// Small vector icons for buttons (the bundled fonts have no symbols).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
  None,
  Play,
  Pause,
  Step,
  Reset,
  Back,
  // Tools (about 14px square)
  Cursor,
  Select,
  Pencil,
  Eraser,
  Eyedropper,
  Line,
  Fill,
  Rect,
  Circle,
  /// Brush shapes: a filled square, a filled circle
  BrushSquare,
  BrushRound,
  /// Flip left to right, top to bottom
  FlipH,
  FlipV,
  /// Rotate clockwise, counterclockwise
  RotateCw,
  RotateCcw,
  Undo,
  Redo,
  /// A "1" in a circular arrow: compile once
  CompileOnce,
  /// Chevrons: collapse (pointing left) and expand (right) the side panel
  Collapse,
  Expand,
}

const ICON_W: f32 = 12.0;
/// Every icon's lines are this wide...
const ICON_STROKE: f32 = 2.0;
/// ...but for details: dashed lines (marching ants, the flip axis), which look
/// heavier, and the mirrored outline in Flip, which would fill in
const ICON_DETAIL: f32 = 1.5;

fn paint_icon(painter: &egui::Painter, icon: Icon, center: Pos2, color: Color32) {
  for s in icon_shapes(icon, center, color) {
    painter.add(s);
  }
}

/// Paint an icon embossed like button text: with a light shadow below, or,
/// on a selected (accent) button, white with a dark shadow above.
fn paint_icon_embossed(painter: &egui::Painter, icon: Icon, center: Pos2, color: Color32, selected: bool, enabled: bool) {
  if selected {
    paint_icon(painter, icon, center - Vec2::new(0.0, 1.0), c().ENGRAVE_DARK);
    paint_icon(painter, icon, center, c().ACCENT_INK);
  } else {
    paint_icon(painter, icon, center + Vec2::new(0.0, c().ENGRAVE_DY), c().ENGRAVE_LIGHT);
    paint_icon(painter, icon, center, if enabled { color } else { c().TEXT_DISABLED });
  }
}

fn icon_shapes(icon: Icon, center: Pos2, color: Color32) -> Vec<Shape> {
  let at = |x: f32, y: f32| center + Vec2::new(x, y);
  let poly = |pts: &[(f32, f32)]| Shape::convex_polygon(pts.iter().map(|&(x, y)| at(x, y)).collect(), color, Stroke::NONE);
  let stroke = |w: f32| Stroke::new(w, color);
  // Tools drawn along the diagonal from bottom left (the tip) to top right:
  // `t` along it, `s` across it
  let diag = |t: f32, s: f32| {
    let k = std::f32::consts::FRAC_1_SQRT_2;
    (-6.0 + (t + s) * k, 6.0 + (-t + s) * k)
  };
  let band = |t0: f32, t1: f32, w0: f32, w1: f32| poly(&[diag(t0, -w0), diag(t1, -w1), diag(t1, w1), diag(t0, w0)]);
  // A curved arrow, counterclockwise over the top (undo), or mirrored (redo)
  let curl = |dir: f32| {
    let (cx, cy, r) = (0.5, 2.5, 5.0);
    let arc: Vec<Pos2> = (0..=12)
      .map(|i| {
        let a = (-175.0 + 205.0 * i as f32 / 12.0f32).to_radians();
        at(dir * (cx + r * a.cos()), cy + r * a.sin())
      })
      .collect();
    let x = dir * (cx - r);
    vec![Shape::line(arc, stroke(ICON_STROKE)), poly(&[(x - 3.2, 1.5), (x + 3.2, 1.5), (x, 6.0)])]
  };
  let tri = |x0: f32, x1: f32| poly(&[(x0, -5.0), (x1, 0.0), (x0, 5.0)]);
  let bar = |x: f32| Shape::rect_filled(Rect::from_min_size(at(x, -5.0), Vec2::new(3.0, 10.0)), 0.5, color);
  match icon {
    Icon::None => vec![],
    Icon::Play => vec![tri(-4.0, 5.0)],
    Icon::Pause => vec![bar(-4.5), bar(1.5)],
    Icon::Step => vec![tri(-5.0, 2.5), bar(2.5)],
    Icon::Reset => vec![bar(-5.5), tri(5.0, -2.5)],
    Icon::Back => vec![tri(1.5, -6.0), bar(2.5)],
    // An arrow pointer: head and tail
    Icon::Cursor => vec![
      poly(&[(-4.5, -7.0), (-4.5, 4.0), (3.5, 1.5)]),
      poly(&[(-1.6, 1.8), (0.6, 0.9), (3.2, 6.4), (1.0, 7.3)]),
    ],
    // Marching ants
    Icon::Select => {
      let r = Rect::from_center_size(center, Vec2::new(13.0, 11.0));
      let pts = vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
      Shape::dashed_line(&pts, stroke(ICON_DETAIL), 3.0, 2.0)
    }
    // Tip, body, eraser
    Icon::Pencil => vec![band(0.0, 4.2, 0.3, 2.6), band(5.0, 12.5, 2.6, 2.6), band(13.5, 15.5, 2.6, 2.6)],
    // A block on the diagonal: the rubber end in outline, the sleeve solid
    Icon::Eraser => {
      let corners = |t0: f32, t1: f32, w: f32| vec![diag(t0, -w), diag(t1, -w), diag(t1, w), diag(t0, w)];
      let tip: Vec<Pos2> = corners(0.8, 6.0, 3.6).into_iter().map(|(x, y)| at(x, y)).collect();
      vec![Shape::closed_line(tip, stroke(ICON_STROKE)), band(7.0, 15.0, 3.6, 3.6)]
    }
    // Tube, collar, bulb
    Icon::Eyedropper => {
      let (bx, by) = diag(13.2, 0.0);
      vec![
        band(0.0, 9.0, 0.6, 1.4),
        band(8.6, 10.4, 3.2, 3.2),
        Shape::circle_filled(at(bx, by), 3.0, color),
      ]
    }
    Icon::Line => vec![
      Shape::line_segment([at(-5.0, 5.0), at(5.0, -5.0)], stroke(ICON_STROKE)),
      Shape::circle_filled(at(-5.0, 5.0), 2.2, color),
      Shape::circle_filled(at(5.0, -5.0), 2.2, color),
    ],
    // A tipped bucket, with paint pooled inside and a drop falling off its lip
    Icon::Fill => {
      let (l, t, r, b) = ((-7.0, 0.5), (-1.5, -5.0), (4.0, 0.5), (-1.5, 6.0));
      let pts: Vec<Pos2> = [l, t, r, b, l].iter().map(|&(x, y)| at(x, y)).collect();
      vec![
        Shape::line(pts, stroke(ICON_STROKE)),
        poly(&[l, r, b]),
        poly(&[(5.3, 1.6), (3.7, 4.6), (6.9, 4.6)]),
        Shape::circle_filled(at(5.3, 5.0), 1.6, color),
      ]
    }
    Icon::Rect => vec![Shape::rect_stroke(
      Rect::from_center_size(center, Vec2::new(12.0, 10.0)),
      0.5,
      stroke(ICON_STROKE),
      egui::StrokeKind::Middle,
    )],
    Icon::Circle => vec![Shape::circle_stroke(center, 6.0, stroke(ICON_STROKE))],
    Icon::BrushSquare => vec![Shape::rect_filled(Rect::from_center_size(center, Vec2::splat(10.0)), 1.0, color)],
    Icon::BrushRound => vec![Shape::circle_filled(center, 5.5, color)],
    // A solid shape, its mirror image in outline, and the dashed axis between
    Icon::FlipH | Icon::FlipV => {
      let t = |x: f32, y: f32| if icon == Icon::FlipH { at(x, y) } else { at(y, x) };
      let mut shapes = Shape::dashed_line(&[t(0.0, -7.0), t(0.0, 7.0)], stroke(ICON_DETAIL), 2.0, 1.5);
      shapes.push(Shape::convex_polygon(vec![t(-7.0, 5.0), t(-2.0, 5.0), t(-2.0, -5.0)], color, Stroke::NONE));
      shapes.push(Shape::closed_line(vec![t(7.0, 5.0), t(2.5, 5.0), t(2.5, -4.0)], stroke(ICON_DETAIL)));
      shapes
    }
    // Three quarters of a circle, with an arrowhead on top
    Icon::RotateCw | Icon::RotateCcw => {
      let d = if icon == Icon::RotateCw { 1.0 } else { -1.0 };
      let r = 5.5;
      // From the right, around the bottom and left, to the top (clockwise on screen)
      let arc: Vec<Pos2> = (0..=18).map(|i| (i as f32 * 15.0).to_radians()).map(|a| at(d * r * a.cos(), r * a.sin())).collect();
      vec![Shape::line(arc, stroke(ICON_STROKE)), poly(&[(d * 0.5, -r - 3.5), (d * 4.0, -r), (d * 0.5, -r + 3.5)])]
    }
    Icon::Collapse | Icon::Expand => {
      let d = if icon == Icon::Collapse { 1.0 } else { -1.0 };
      [-3.5, 2.0]
        .iter()
        .map(|&x| Shape::line(vec![at(d * (x + 3.0), -5.0), at(d * x, 0.0), at(d * (x + 3.0), 5.0)], stroke(ICON_STROKE)))
        .collect()
    }
    // Most of a circle, clockwise from the top, with an arrowhead closing the gap; a "1" inside
    Icon::CompileOnce => {
      let r = 6.5;
      // From the upper right, clockwise around to just left of the top
      let arc: Vec<Pos2> = (0..=16)
        .map(|i| (-45.0 + 290.0 * i as f32 / 16.0f32).to_radians())
        .map(|a| at(r * a.cos(), r * a.sin()))
        .collect();
      vec![
        Shape::line(arc, stroke(ICON_STROKE)),
        poly(&[(-2.2, -r - 2.6), (1.8, -r), (-2.2, -r + 2.6)]),
        Shape::line(vec![at(-1.7, -0.6), at(0.4, -2.4), at(0.4, 3.0)], stroke(ICON_STROKE)),
      ]
    }
    Icon::Undo => curl(1.0),
    Icon::Redo => curl(-1.0),
  }
}

/// An engraved heading only as wide as its text, with room above (for grids).
pub fn heading_compact(ui: &mut egui::Ui, text: &str) {
  let font = FontId::new(12.5, FontFamily::Name(BOLD.into()));
  let spaced: String = text.to_uppercase().chars().flat_map(|c| [c, '\u{200A}']).collect();
  let galley = ui.painter().layout_no_wrap(spaced.clone(), font.clone(), c().TEXT_WEAK);
  let (rect, _) = ui.allocate_exact_size(galley.size() + Vec2::new(0.0, 12.0), Sense::hover());
  engraved(ui.painter(), rect.left_bottom() - Vec2::new(0.0, 2.0), Align2::LEFT_BOTTOM, &spaced, font, c().TEXT_WEAK);
}

/// A glossy, gradient button with an optional icon. `selected` makes it the blue accent.
pub fn button(ui: &mut egui::Ui, icon: Icon, text: &str, selected: bool, enabled: bool) -> Response {
  let font = FontId::new(14.5, FontFamily::Name(BOLD.into()));
  let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), c().TEXT);
  let icon_w = if icon == Icon::None { 0.0 } else { ICON_W + 6.0 };
  let size = Vec2::new(galley.size().x + icon_w + 22.0, ui.spacing().interact_size.y.max(galley.size().y + 8.0));
  let sense = if enabled { Sense::click() } else { Sense::hover() };
  let (rect, resp) = ui.allocate_exact_size(size, sense);
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, text));
  if ui.is_rect_visible(rect) {
    let down = resp.is_pointer_button_down_on();
    let text_rect = Rect::from_min_max(rect.min + Vec2::new(icon_w, 0.0), rect.max);
    paint_button(ui.painter(), rect, text_rect, text, font, selected, enabled, resp.hovered(), down);
    if icon != Icon::None {
      let center = Pos2::new(rect.left() + 11.0 + ICON_W / 2.0, rect.center().y + if down { 1.0 } else { 0.0 });
      paint_icon_embossed(ui.painter(), icon, center, c().ICON, selected, enabled);
    }
    focus_ring(ui, &resp, rect, 6.0);
  }
  resp
}

/// Like `button`, but fills the given width (for tool grids), with an icon on
/// the left and an optional subtle keyboard-shortcut hint in the right corner.
pub fn button_wide(ui: &mut egui::Ui, icon: Icon, text: &str, hint: Option<&str>, width: f32, selected: bool, enabled: bool) -> Response {
  wide_button(ui, Lead::Icon(icon), (text, text), hint, width, selected, enabled)
}

/// A square button with only an icon (the collapsed side panel). Give it a hover text.
pub fn icon_button(ui: &mut egui::Ui, icon: Icon, label: &str, width: f32, selected: bool, enabled: bool) -> Response {
  wide_button(ui, Lead::Icon(icon), ("", label), None, width, selected, enabled)
}

/// A bare icon that is clicked like a button (no button around it): muted,
/// brighter on hover. `label` names it for screen readers.
pub fn icon_toggle(ui: &mut egui::Ui, icon: Icon, label: &str, width: f32) -> Response {
  let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, row_h(ui)), Sense::click());
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
  if ui.is_rect_visible(rect) {
    let color = if resp.hovered() { c().TEXT } else { c().TEXT_WEAK };
    let nudge = Vec2::new(0.0, if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 });
    paint_icon(ui.painter(), icon, rect.center() + nudge, color);
  }
  resp
}

/// A small tab sticking out of the side panel's right edge (over the canvas),
/// in the panel's color, with an icon: muted, brighter on hover.
pub fn side_tab(ui: &mut egui::Ui, icon: Icon, label: &str) -> Response {
  edge_tab(ui, icon, label, false)
}

/// The size of a tab on a panel's edge (`side_tab`, `edge_tab`).
pub fn edge_tab_size(ctx: &egui::Context) -> Vec2 {
  if touch(ctx) { Vec2::new(24.0, 52.0) } else { Vec2::new(18.0, 40.0) }
}

/// A tab on a panel's edge: on the left panel's right edge, or (`on_right`)
/// on the right panel's left edge, or the window's right edge when that
/// panel is hidden.
pub fn edge_tab(ui: &mut egui::Ui, icon: Icon, label: &str, on_right: bool) -> Response {
  let size = edge_tab_size(ui.ctx());
  let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
  if ui.is_rect_visible(rect) {
    let p = ui.painter();
    let radius = if on_right { egui::CornerRadius { nw: 6, sw: 6, ne: 0, se: 0 } } else { egui::CornerRadius { nw: 0, sw: 0, ne: 6, se: 6 } };
    let shadow = if on_right { Vec2::new(-1.0, 1.0) } else { Vec2::new(1.0, 1.0) };
    p.rect_filled(rect.translate(shadow), radius, Color32::from_black_alpha(c().SHADOW));
    p.rect_filled(rect, radius, if resp.hovered() { c().PANEL.1 } else { c().PANEL.0 });
    p.rect_stroke(rect, radius, Stroke::new(1.0, c().RULE), egui::StrokeKind::Inside);
    // Cover the stroke's side toward the panel, so the tab joins it
    let (top, bottom) = if on_right { (rect.right_top() - Vec2::new(0.5, -1.0), rect.right_bottom() - Vec2::new(0.5, 1.0)) } else { (rect.left_top() + Vec2::new(0.5, 1.0), rect.left_bottom() + Vec2::new(0.5, -1.0)) };
    p.line_segment([top, bottom], Stroke::new(1.0, c().PANEL.0));
    let color = if resp.hovered() { c().TEXT } else { c().TEXT_WEAK };
    let nudge = Vec2::new(0.0, if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 });
    // The chevrons are drawn for a wider button: scale them down a little
    let center = rect.center() + nudge;
    let shapes = icon_shapes(icon, center, color);
    for mut s in shapes {
      s.scale(0.8);
      s.translate(center.to_vec2() * 0.2);
      p.add(s);
    }
  }
  resp
}

/// A palette key with no text (the thin side panel): the whole key is the color.
pub fn swatch_only(ui: &mut egui::Ui, swatch: Color32, label: &str, width: f32, selected: bool, lit: bool, ascii: Ascii) -> Response {
  keycap_button(ui, swatch, ("", label), None, width, selected, lit, ascii)
}

/// A class's ASCII character on its palette key, and how strongly it shows:
/// faint (`bold` false) or easy to read
#[derive(Clone, Copy)]
pub struct Ascii<'a> {
  pub text: &'a str,
  pub bold: bool,
}

impl Ascii<'_> {
  pub const NONE: Ascii<'static> = Ascii { text: "", bold: false };

  /// How much of the key's ink color it gets
  pub fn alpha(&self) -> f32 {
    if self.bold { 0.85 } else { 0.22 }
  }
}

/// A palette key: a keycap made of the color itself (lighter at the top,
/// darker at the bottom, glossy), its text dark or white, whichever reads
/// better on it. `selected` presses it in and rings it; `lit` (an "on" wire)
/// gives it a faint glow.
#[allow(clippy::too_many_arguments)]
pub fn swatch_button(ui: &mut egui::Ui, swatch: Color32, text: &str, hint: Option<&str>, width: f32, selected: bool, lit: bool, ascii: Ascii) -> Response {
  keycap_button(ui, swatch, (text, text), hint, width, selected, lit, ascii)
}

#[allow(clippy::too_many_arguments)]
fn keycap_button(ui: &mut egui::Ui, swatch: Color32, (text, label): (&str, &str), hint: Option<&str>, width: f32, selected: bool, lit: bool, ascii: Ascii) -> Response {
  let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, row_h(ui)), Sense::click());
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
  if ui.is_rect_visible(rect) {
    let state = KeyState { selected, hovered: resp.hovered(), down: resp.is_pointer_button_down_on(), lit };
    paint_keycap(ui.painter(), rect, swatch, text, hint, state, ascii);
    focus_ring(ui, &resp, rect, 6.0);
  }
  resp
}

#[derive(Clone, Copy)]
struct KeyState {
  selected: bool,
  hovered: bool,
  down: bool,
  lit: bool,
}

fn paint_keycap(painter: &egui::Painter, rect: Rect, color: Color32, text: &str, hint: Option<&str>, s: KeyState, ascii: Ascii) {
  let radius = 6.0;
  let pressed = s.selected || s.down;
  // Pressed in, the key sits 1px lower and casts no shadow
  let body = if pressed { rect.translate(Vec2::new(0.0, 1.0)) } else { rect };
  let solid = Color32::from_rgb(color.r(), color.g(), color.b());
  if s.lit {
    for (grow, alpha) in [(4.0, 0.10), (2.5, 0.16), (1.0, 0.24)] {
      painter.rect_filled(body.expand(grow), radius + grow, solid.gamma_multiply(alpha));
    }
  }
  if !pressed {
    painter.rect_filled(rect.translate(Vec2::new(0.0, 1.0)), radius, Color32::from_black_alpha(c().SHADOW + 20));
  }
  if color.a() < 255 {
    paint_checkerboard(painter, body, radius);
  }
  let (top, bottom) = keycap_gradient(color);
  painter.add(vgradient(body, radius, (top, bottom)));
  // Gloss on the top half, above the text line, so it never lowers the text's contrast
  if pressed {
    paint_pressed(painter, body, radius);
  } else {
    let gloss_alpha = if s.hovered { 70 } else { 50 };
    let gloss = Rect::from_min_max(body.min + Vec2::splat(1.5), Pos2::new(body.max.x - 1.5, body.center().y - 3.0));
    painter.add(vgradient(gloss, radius - 1.5, (sheen(gloss_alpha), sheen(0))));
    // A rim of light along the top, so dark keys (Empty) still show their edge
    let rim = [body.left_top() + Vec2::new(radius, 1.0), body.right_top() + Vec2::new(-radius, 1.0)];
    painter.line_segment(rim, Stroke::new(1.0, sheen(60)));
  }
  let edge = if s.hovered && !s.selected { c().FOCUS } else { lerp(solid, Color32::BLACK, 0.45) };
  painter.rect_stroke(body, radius, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
  if s.selected {
    // an accent ring with a white ring inside it shows on any color
    painter.rect_stroke(body.expand(1.0), radius + 1.0, Stroke::new(2.5, c().FOCUS), egui::StrokeKind::Inside);
    painter.rect_stroke(body.shrink(1.5), radius - 1.5, Stroke::new(1.0, Color32::from_white_alpha(220)), egui::StrokeKind::Inside);
  }

  let ink = keycap_ink(color);
  let dark_ink = ink != Color32::WHITE;
  // Engraved: dark text with light below; white text with dark above
  let (shadow, dy) = if dark_ink { (Color32::from_white_alpha(70), 1.0) } else { (Color32::from_black_alpha(90), -1.0) };
  let nudge = Vec2::new(0.0, if pressed { 1.0 } else { 0.0 });
  if !text.is_empty() {
    let font = FontId::new(14.0, FontFamily::Name(BOLD.into()));
    let right = if hint.is_some() { 14.0 } else { 4.0 };
    // Clear of the ASCII character at the left, if there is one
    let left = if ascii.text.is_empty() { 4.0 } else { 16.0 };
    let pos = Rect::from_min_max(rect.min + Vec2::new(left, 0.0), rect.max - Vec2::new(right, 0.0)).center() + nudge;
    painter.text(pos + Vec2::new(0.0, dy), Align2::CENTER_CENTER, text, font.clone(), shadow);
    painter.text(pos, Align2::CENTER_CENTER, text, font, ink);
  }
  if !ascii.text.is_empty() {
    // At the left of a named key; in the middle of a bare swatch
    let font = FontId::new(14.0, FontFamily::Name(BOLD.into()));
    let (pos, align) = if text.is_empty() { (rect.center(), Align2::CENTER_CENTER) } else { (rect.left_center() + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER) };
    painter.text(pos + nudge, align, ascii.text, font, ink.gamma_multiply(ascii.alpha()));
  }
  if let Some(hint) = hint {
    let pos = rect.right_center() + Vec2::new(-8.0, 0.0) + nudge;
    let small = FontId::new(10.5, FontFamily::Name(BOLD.into()));
    painter.text(pos, Align2::RIGHT_CENTER, hint, small, ink.gamma_multiply(0.7));
  }
}

/// The top and bottom of a keycap's gradient: the color, a little lighter and a
/// little darker, so the middle (where the text is) is the color itself.
fn keycap_gradient(color: Color32) -> (Color32, Color32) {
  let solid = Color32::from_rgb(color.r(), color.g(), color.b());
  let (top, bottom) = (lerp(solid, Color32::WHITE, 0.15), lerp(solid, Color32::BLACK, 0.15));
  let a = color.a();
  (Color32::from_rgba_unmultiplied(top.r(), top.g(), top.b(), a), Color32::from_rgba_unmultiplied(bottom.r(), bottom.g(), bottom.b(), a))
}

/// Text on a keycap: near-black or white, whichever has more contrast with the color.
fn keycap_ink(color: Color32) -> Color32 {
  const DARK: Color32 = Color32::from_rgb(20, 20, 20);
  if color.a() < 128 {
    return c().TEXT;
  }
  if contrast(DARK, color) > contrast(Color32::WHITE, color) {
    DARK
  } else {
    Color32::WHITE
  }
}

/// WCAG relative luminance of an sRGB color
fn luminance(c: Color32) -> f32 {
  let lin = |v: u8| {
    let v = v as f32 / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
  };
  0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG contrast ratio, 1 to 21
fn contrast(a: Color32, b: Color32) -> f32 {
  let (la, lb) = (luminance(a), luminance(b));
  (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Gray checks, for see-through colors to show through.
fn paint_checkerboard(painter: &egui::Painter, body: Rect, radius: f32) {
  let n = 4;
  let cell = Vec2::new(body.width() / (2 * n) as f32, body.height() / n as f32);
  painter.rect_filled(body, radius, Color32::from_gray(200));
  for i in 0..2 * n {
    for j in 0..n {
      if (i + j) % 2 == 0 {
        let min = body.min + Vec2::new(i as f32 * cell.x, j as f32 * cell.y);
        painter.rect_filled(Rect::from_min_size(min, cell).intersect(body.shrink(2.0)), 0.0, Color32::from_gray(150));
      }
    }
  }
}

/// Frame a board like a screen set into a device: a dark rounded bezel
/// `width` wide around `board`, with a drop shadow, a faint sheen across its
/// top, a light lip along its bottom outside, and a shadow along the board's
/// inside edge. Nothing is painted over the board itself. Call before
/// painting the board.
pub fn bezel(painter: &egui::Painter, board: Rect, width: f32) {
  let outer = board.expand(width);
  let radius = (width + 2.0).min(8.0);
  painter.rect_filled(outer.translate(Vec2::new(0.0, 2.0)).expand(1.0), radius + 1.0, Color32::from_black_alpha(70));
  painter.add(vgradient(outer, radius, c().BEZEL));
  // The sheen: lighter at the top of the bezel, fading out before the board
  let band = Rect::from_min_max(outer.min, Pos2::new(outer.max.x, board.min.y));
  painter.add(vgradient(band, radius, (sheen(26), sheen(4))));
  // The edge: dark, or in OLED a dim line of the theme's color
  let edge = if c().SHEEN > 0.0 { Color32::from_black_alpha(160) } else { c().BORDER };
  painter.rect_stroke(outer, radius, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
  painter.line_segment(
    [outer.left_top() + Vec2::new(radius, 1.5), outer.right_top() + Vec2::new(-radius, 1.5)],
    Stroke::new(1.0, sheen(40)),
  );
  // Where the board meets the bezel: a dark recess line, just outside the board
  painter.rect_stroke(board.expand(1.0), 1.0, Stroke::new(1.0, Color32::from_black_alpha(200)), egui::StrokeKind::Inside);
}

/// The desk around the board as a cutting mat: faint dots on a grid that
/// lines up with the board's pixels (so it moves with the board when
/// panning), with a small cross every fifth dot. `origin` is the board's
/// top-left corner on screen, `zoom` its pixel size.
pub fn mat(painter: &egui::Painter, rect: Rect, origin: Pos2, zoom: f32) {
  // A whole number of board pixels between dots, at least MAT_STEP apart
  let step = zoom * (MAT_STEP / zoom).ceil().max(1.0);
  let first = |o: f32, lo: f32| ((lo - o) / step).ceil() as i64;
  let (i0, j0) = (first(origin.x, rect.min.x), first(origin.y, rect.min.y));
  let (minor, major) = (c().MAT.gamma_multiply(14.0 / 255.0), c().MAT.gamma_multiply(26.0 / 255.0));
  let mut j = j0;
  loop {
    let y = origin.y + j as f32 * step;
    if y > rect.max.y {
      break;
    }
    let mut i = i0;
    loop {
      let x = origin.x + i as f32 * step;
      if x > rect.max.x {
        break;
      }
      let p = Pos2::new(x, y).round();
      if i.rem_euclid(5) == 0 && j.rem_euclid(5) == 0 {
        painter.rect_filled(Rect::from_center_size(p, Vec2::new(7.0, 1.0)), 0.0, major);
        painter.rect_filled(Rect::from_center_size(p, Vec2::new(1.0, 7.0)), 0.0, major);
      } else {
        painter.rect_filled(Rect::from_center_size(p, Vec2::splat(1.5)), 0.0, minor);
      }
      i += 1;
    }
    j += 1;
  }
}

/// The least distance between the mat's dots, in points
const MAT_STEP: f32 = 24.0;

/// Darken the edges of `rect` toward its corners (the desk under the board),
/// so the middle, where the board is, is the brightest part.
pub fn vignette(painter: &egui::Painter, rect: Rect, alpha: u8) {
  let mut mesh = Mesh::default();
  mesh.colored_vertex(rect.center(), Color32::TRANSPARENT);
  let ring = [
    (rect.left_top(), alpha),
    (rect.center_top(), alpha / 2),
    (rect.right_top(), alpha),
    (rect.right_center(), alpha / 2),
    (rect.right_bottom(), alpha),
    (rect.center_bottom(), alpha / 2),
    (rect.left_bottom(), alpha),
    (rect.left_center(), alpha / 2),
  ];
  for (p, a) in ring {
    mesh.colored_vertex(p, Color32::from_black_alpha(a));
  }
  for i in 0..8u32 {
    mesh.add_triangle(0, 1 + i, 1 + (i + 1) % 8);
  }
  painter.add(Shape::mesh(mesh));
}

/// A small LCD readout showing `text` (not editable), at least `min_width`
/// wide. The text is right-aligned, so a growing number stays in place.
pub fn lcd_label(ui: &mut egui::Ui, text: &str, min_width: f32) -> Response {
  let font = FontId::new(13.5, FontFamily::Name(BOLD.into()));
  let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), c().LCD_TEXT);
  let (rect, resp) = ui.allocate_exact_size(Vec2::new((galley.size().x + 16.0).max(min_width), 22.0), Sense::hover());
  if ui.is_rect_visible(rect) {
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, c().LCD);
    let band = Rect::from_min_max(rect.min + Vec2::new(1.0, 1.0), Pos2::new(rect.max.x - 1.0, rect.min.y + 5.0));
    painter.add(vgradient(band, 3.0, (Color32::from_black_alpha(60), Color32::from_black_alpha(0))));
    painter.rect_stroke(rect, 4.0, Stroke::new(1.0, c().BORDER), egui::StrokeKind::Inside);
    painter.text(rect.right_center() - Vec2::new(8.0, 0.0), Align2::RIGHT_CENTER, text, font, c().LCD_TEXT);
  }
  resp
}

/// One key of `transport`.
pub struct TransportKey<'a> {
  pub icon: Icon,
  pub text: &'a str,
  /// Another text the key can show (Pause, for Play): the key is sized for the wider one
  pub alt: &'a str,
  pub enabled: bool,
  /// A status light at the key's left: `Some(true)` lit (running), `Some(false)` dark
  pub led: Option<bool>,
  /// Held down (Play while running): drawn pressed in until released
  pub latched: bool,
}

/// The run controls as one row of hardware keys: darker and a little taller
/// than other buttons, joined in one pill with dividers between them. A
/// pressed key sinks 1px and loses its gloss to an inner shadow.
pub fn transport(ui: &mut egui::Ui, keys: &[TransportKey]) -> Vec<Response> {
  let font = FontId::new(14.5, FontFamily::Name(BOLD.into()));
  let height = row_h(ui) + 4.0;
  let led_w = 12.0;
  let widths: Vec<f32> = keys
    .iter()
    .map(|k| {
      let measure = |t: &str| ui.painter().layout_no_wrap(t.to_owned(), font.clone(), Color32::WHITE).size().x;
      let text_w = measure(k.text).max(measure(k.alt));
      let icon_w = if k.icon == Icon::None { 0.0 } else { ICON_W + 6.0 };
      text_w + icon_w + if k.led.is_some() { led_w } else { 0.0 } + 24.0
    })
    .collect();
  let (pill, _) = ui.allocate_exact_size(Vec2::new(widths.iter().sum(), height), Sense::hover());
  let radius = 7.0;
  let id = ui.make_persistent_id("transport");
  let mut x = pill.left();
  let rects: Vec<Rect> = widths
    .iter()
    .map(|w| {
      let r = Rect::from_min_size(Pos2::new(x, pill.top()), Vec2::new(*w, height));
      x += w;
      r
    })
    .collect();
  let responses: Vec<Response> = keys
    .iter()
    .zip(&rects)
    .enumerate()
    .map(|(i, (k, r))| {
      let resp = ui.interact(*r, id.with(i), if k.enabled { Sense::click() } else { Sense::hover() });
      resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, k.enabled, k.text));
      resp
    })
    .collect();
  if !ui.is_rect_visible(pill) {
    return responses;
  }
  let painter = ui.painter();
  painter.rect_filled(pill.translate(Vec2::new(0.0, 1.5)), radius, Color32::from_black_alpha(c().SHADOW + 30));
  for (i, ((k, r), resp)) in keys.iter().zip(&rects).zip(&responses).enumerate() {
    let down = k.latched || (k.enabled && resp.is_pointer_button_down_on());
    let hovered = k.enabled && resp.hovered();
    let fill = if down { c().KEY_DOWN } else if hovered { c().KEY_HOVER } else { c().KEY };
    // Paint the whole pill clipped to this key, so only the ends are rounded
    let p = painter.with_clip_rect(r.intersect(painter.clip_rect()));
    p.add(vgradient(pill, radius, fill));
    if down {
      paint_pressed(&p, pill, radius);
    } else {
      let gloss = Rect::from_min_max(pill.min + Vec2::splat(1.5), Pos2::new(pill.max.x - 1.5, pill.center().y - 2.0));
      p.add(vgradient(gloss, radius - 1.5, (sheen(if hovered { 60 } else { 45 }), sheen(0))));
      paint_rim(&p, pill, radius);
    }
    if i > 0 {
      // A divider: a dark groove with a light edge after it
      let x = r.left();
      painter.line_segment([Pos2::new(x - 0.5, r.top() + 1.0), Pos2::new(x - 0.5, r.bottom() - 1.0)], Stroke::new(1.0, c().KEY_BORDER));
      painter.line_segment([Pos2::new(x + 0.5, r.top() + 2.0), Pos2::new(x + 0.5, r.bottom() - 2.0)], Stroke::new(1.0, sheen(28)));
    }
    let nudge = Vec2::new(0.0, if down { 1.0 } else { 0.0 });
    let mut left = r.left() + 12.0;
    if let Some(lit) = k.led {
      paint_led(painter, Pos2::new(left + 3.0, r.center().y) + nudge, 3.5, c().LED, if lit { 1.0 } else { 0.0 });
      left += led_w;
    }
    let color = if k.enabled { c().KEY_TEXT } else { c().KEY_TEXT_DISABLED };
    let shadow = Color32::from_black_alpha(if c().SHEEN == 0.0 { 0 } else if k.enabled { 110 } else { 50 });
    if k.icon != Icon::None {
      let center = Pos2::new(left + ICON_W / 2.0, r.center().y) + nudge;
      for s in icon_shapes(k.icon, center - Vec2::new(0.0, 1.0), shadow) {
        painter.add(s);
      }
      for s in icon_shapes(k.icon, center, color) {
        painter.add(s);
      }
      left += ICON_W + 6.0;
    }
    let pos = Pos2::new((left + r.right() - 12.0) / 2.0, r.center().y) + nudge;
    painter.text(pos - Vec2::new(0.0, 1.0), Align2::CENTER_CENTER, k.text, font.clone(), shadow);
    painter.text(pos, Align2::CENTER_CENTER, k.text, font.clone(), color);
  }
  painter.rect_stroke(pill, radius, Stroke::new(1.0, c().KEY_BORDER), egui::StrokeKind::Inside);
  for (resp, r) in responses.iter().zip(&rects) {
    focus_ring(ui, resp, r.shrink(2.0), 4.0);
  }
  responses
}

/// A small round status light, green and glowing when lit, a dark lens when not.
/// Status light colors
pub const LED_GREEN: Color32 = Color32::from_rgb(0x5c, 0xf0, 0x6a);
pub const LED_AMBER: Color32 = Color32::from_rgb(0xff, 0xb0, 0x30);

/// A small round status light of `color`: `level` 1 lit and glowing, 0 a dark
/// lens (the color, much darkened), and in between as it fades.
fn paint_led(painter: &egui::Painter, center: Pos2, r: f32, color: Color32, level: f32) {
  let level = level.clamp(0.0, 1.0);
  let dark = lerp(color, Color32::BLACK, 0.8);
  if level > 0.0 {
    for (grow, alpha) in [(r + 0.5, 0.12), (r * 0.6, 0.25)] {
      painter.circle_filled(center, r + grow, color.gamma_multiply(alpha * level));
    }
  }
  painter.circle_filled(center, r, lerp(dark, color, level));
  painter.circle_stroke(center, r, Stroke::new(1.0, Color32::from_black_alpha(140)));
  // A glint on the lens
  painter.circle_filled(center + Vec2::new(-0.3, -0.35) * r, r * 0.32, Color32::from_white_alpha((70.0 + 130.0 * level) as u8));
}

/// A status light in the layout (see `paint_led`).
pub fn led(ui: &mut egui::Ui, color: Color32, level: f32) -> Response {
  let (rect, resp) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
  if ui.is_rect_visible(rect) {
    paint_led(ui.painter(), rect.center(), 3.0, color, level);
  }
  resp
}

/// A small count in a rounded pill (the status bar), with a status light in
/// front if `led` is given (lit if true).
pub fn badge(ui: &mut egui::Ui, text: &str, led: Option<bool>) -> Response {
  let font = FontId::new(12.0, FontFamily::Name(BOLD.into()));
  let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), c().TEXT);
  let led_w = if led.is_some() { 10.0 } else { 0.0 };
  let (rect, resp) = ui.allocate_exact_size(Vec2::new(galley.size().x + led_w + 14.0, 18.0), Sense::hover());
  if ui.is_rect_visible(rect) {
    let painter = ui.painter();
    let radius = rect.height() / 2.0;
    painter.rect_filled(rect.translate(Vec2::new(0.0, 1.0)), radius, Color32::from_black_alpha(c().SHADOW));
    painter.add(vgradient(rect, radius, c().BUTTON));
    painter.rect_stroke(rect, radius, Stroke::new(1.0, c().BORDER), egui::StrokeKind::Inside);
    let mut left = rect.left() + 7.0;
    if let Some(lit) = led {
      paint_led(painter, Pos2::new(left + 3.0, rect.center().y), 3.0, c().LED, if lit { 1.0 } else { 0.0 });
      left += led_w;
    }
    engraved(painter, Pos2::new(left, rect.center().y), Align2::LEFT_CENTER, text, font, c().TEXT);
  }
  resp
}

/// A slider on a logarithmic scale: a recessed groove, lit up to the thumb,
/// and a knurled thumb (grip lines across it). Drag it or click the groove;
/// with focus, the arrow keys move it, Home and End go to the ends.
pub fn knurled_slider(ui: &mut egui::Ui, value: &mut f32, range: std::ops::RangeInclusive<f32>, width: f32, label: &str) -> Response {
  let (lo, hi) = (*range.start(), *range.end());
  let height = row_h(ui);
  let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click_and_drag());
  let thumb = Vec2::new(12.0, (height - 6.0).min(20.0));
  let track = Rect::from_center_size(rect.center(), Vec2::new(rect.width() - thumb.x, 6.0));
  let old = *value;
  if let Some(pos) = resp.interact_pointer_pos() {
    *value = log_value(((pos.x - track.left()) / track.width()).clamp(0.0, 1.0), lo, hi);
    resp.request_focus();
  }
  // The value may lie outside the slider's range (typed in elsewhere): it
  // stays as it is until the slider itself is moved
  if resp.has_focus() {
    ui.input(|i| {
      let mut v = *value;
      let mut moved = false;
      for (key, factor) in [(egui::Key::ArrowRight, 1.12), (egui::Key::ArrowUp, 1.12), (egui::Key::ArrowLeft, 1.0 / 1.12), (egui::Key::ArrowDown, 1.0 / 1.12)] {
        if i.key_pressed(key) {
          v *= factor;
          moved = true;
        }
      }
      if i.key_pressed(egui::Key::Home) {
        (v, moved) = (lo, true);
      }
      if i.key_pressed(egui::Key::End) {
        (v, moved) = (hi, true);
      }
      if moved {
        *value = v.clamp(lo, hi);
      }
    });
  }
  if *value != old {
    resp.mark_changed();
  }
  let v = *value;
  resp.widget_info(|| egui::WidgetInfo::slider(true, v as f64, label));
  if ui.is_rect_visible(rect) {
    let painter = ui.painter();
    let x = track.left() + log_fraction(v, lo, hi) * track.width();
    // The groove, pressed into the bar
    painter.rect_filled(track, 3.0, Color32::from_black_alpha(c().INSET_SHADOW + 20));
    let lit = Rect::from_min_max(track.min, Pos2::new(x, track.max.y));
    painter.add(vgradient(lit, 3.0, c().ACCENT));
    painter.line_segment([track.left_top() + Vec2::new(3.0, 0.5), track.right_top() + Vec2::new(-3.0, 0.5)], Stroke::new(1.0, Color32::from_black_alpha(70)));
    painter.line_segment([track.left_bottom() + Vec2::new(3.0, 0.5), track.right_bottom() + Vec2::new(-3.0, 0.5)], Stroke::new(1.0, c().ENGRAVE_LIGHT));
    // The thumb
    let down = resp.is_pointer_button_down_on();
    let body = Rect::from_center_size(Pos2::new(x, rect.center().y), thumb);
    painter.rect_filled(body.translate(Vec2::new(0.0, 1.5)), 3.0, Color32::from_black_alpha(c().SHADOW + 30));
    painter.add(vgradient(body, 3.0, if down { c().BUTTON_DOWN } else { c().BUTTON }));
    for dx in [-3.0, 0.0, 3.0] {
      let gx = body.center().x + dx;
      painter.line_segment([Pos2::new(gx - 0.5, body.top() + 5.0), Pos2::new(gx - 0.5, body.bottom() - 5.0)], Stroke::new(1.0, Color32::from_black_alpha(90)));
      painter.line_segment([Pos2::new(gx + 0.5, body.top() + 5.0), Pos2::new(gx + 0.5, body.bottom() - 5.0)], Stroke::new(1.0, sheen(120)));
    }
    let edge = if resp.hovered() || resp.dragged() { c().FOCUS } else { c().BORDER };
    painter.rect_stroke(body, 3.0, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    if resp.has_focus() {
      painter.rect_stroke(body.expand(2.5), 5.0, Stroke::new(2.0, c().FOCUS), egui::StrokeKind::Outside);
    }
  }
  resp
}

/// Where `v` sits between `lo` and `hi` on a log scale, 0 to 1.
fn log_fraction(v: f32, lo: f32, hi: f32) -> f32 {
  ((v / lo).ln() / (hi / lo).ln()).clamp(0.0, 1.0)
}

fn log_value(t: f32, lo: f32, hi: f32) -> f32 {
  (lo * (hi / lo).powf(t)).clamp(lo, hi)
}

/// Show `add_contents` (a `DragValue`) as a small LCD readout: a recessed
/// screen with tinted digits.
pub fn lcd<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
  ui.scope(|ui| {
    let s = ui.style_mut();
    s.override_font_id = Some(FontId::new(13.5, FontFamily::Name(BOLD.into())));
    let v = &mut s.visuals;
    v.override_text_color = Some(c().LCD_TEXT);
    v.extreme_bg_color = c().LCD;
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
      w.weak_bg_fill = c().LCD;
      w.bg_fill = c().LCD;
      w.corner_radius = CornerRadius::same(4);
      w.expansion = 0.0;
    }
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, c().BORDER);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, c().FOCUS);
    v.widgets.active.bg_stroke = Stroke::new(1.0, c().FOCUS);
    let out = add_contents(ui);
    // An inner shadow along the top makes it a screen set into the bar
    let r = ui.min_rect();
    let band = Rect::from_min_max(r.min + Vec2::new(1.0, 1.0), Pos2::new(r.max.x - 1.0, r.min.y + 5.0));
    ui.painter().add(vgradient(band, 3.0, (Color32::from_black_alpha(60), Color32::from_black_alpha(0))));
    out
  })
  .inner
}

/// What was clicked in `color_pair`.
pub struct PairResponse {
  pub primary: Response,
  pub secondary: Response,
  pub swap: Response,
}

/// The two current colors, as in a paint program: the primary in front at
/// the top left, the secondary behind it at the bottom right, and a curved
/// double arrow (swap) in the free corner. `size` is one swatch's side.
/// Colors are unmultiplied RGBA. `labels` name the three parts for screen readers.
pub fn color_pair(ui: &mut egui::Ui, primary: [u8; 4], secondary: [u8; 4], size: f32, labels: [&str; 3]) -> PairResponse {
  let off = (size * 0.55).round();
  let (rect, _) = ui.allocate_exact_size(Vec2::splat(size + off), Sense::hover());
  let front = Rect::from_min_size(rect.min, Vec2::splat(size));
  let back = front.translate(Vec2::splat(off));
  let arrow = Rect::from_min_max(Pos2::new(front.right(), rect.top()), Pos2::new(rect.right(), back.top()));
  let id = ui.make_persistent_id("color-pair");
  // The front swatch covers the back one where they overlap: interact with it last, so it wins
  // The arrow's corner is small: let its click area reach a little past it
  let swap = ui.interact(arrow.expand(3.0), id.with("swap"), Sense::click());
  let secondary_r = ui.interact(back, id.with("secondary"), Sense::click());
  let primary_r = ui.interact(front, id.with("primary"), Sense::click());
  for (r, label) in [(&primary_r, labels[0]), (&secondary_r, labels[1]), (&swap, labels[2])] {
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
  }
  if ui.is_rect_visible(rect) {
    let painter = ui.painter();
    paint_color_well(painter, back, secondary, secondary_r.hovered() && !primary_r.hovered());
    paint_color_well(painter, front, primary, primary_r.hovered());
    let color = if swap.hovered() { c().FOCUS } else { c().TEXT_WEAK };
    let nudge = Vec2::new(0.0, if swap.is_pointer_button_down_on() { 1.0 } else { 0.0 });
    for s in swap_arrow_shapes(arrow.shrink(1.0).translate(nudge), color) {
      painter.add(s);
    }
  }
  focus_ring(ui, &primary_r, front, 3.0);
  focus_ring(ui, &secondary_r, back, 3.0);
  focus_ring(ui, &swap, arrow, 3.0);
  PairResponse { primary: primary_r, secondary: secondary_r, swap }
}

/// One swatch of `color_pair`: a drop shadow, the color (over checks if
/// see-through), a white inner frame, a dark outline, and gloss on top.
fn paint_color_well(painter: &egui::Painter, rect: Rect, [r, g, b, a]: [u8; 4], hovered: bool) {
  let radius = 3.0;
  painter.rect_filled(rect.translate(Vec2::new(1.0, 1.5)), radius, Color32::from_black_alpha(c().SHADOW + 30));
  painter.rect_filled(rect, radius, Color32::WHITE);
  let inner = rect.shrink(2.5);
  if a < 255 {
    paint_checkerboard(painter, inner, 1.0);
  }
  painter.rect_filled(inner, 1.0, Color32::from_rgba_unmultiplied(r, g, b, a));
  let gloss = Rect::from_min_max(inner.min, Pos2::new(inner.max.x, inner.center().y));
  painter.add(vgradient(gloss, 1.0, (sheen(55), sheen(0))));
  painter.rect_stroke(inner, 1.0, Stroke::new(1.0, Color32::from_black_alpha(50)), egui::StrokeKind::Inside);
  let edge = if hovered { c().FOCUS } else if c().SHEEN == 0.0 { c().BORDER } else { Color32::from_black_alpha(150) };
  painter.rect_stroke(rect, radius, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
}

/// A quarter-circle arrow with heads at both ends, from the top left of
/// `rect` round to its bottom right (bulging to the top right).
fn swap_arrow_shapes(rect: Rect, color: Color32) -> Vec<Shape> {
  let stroke = Stroke::new(1.5, color);
  let center = rect.left_bottom();
  let (rx, ry) = (rect.width() - 2.5, rect.height() - 2.5);
  // From 270 degrees (up, screen y down) to 360 (right)
  let points: Vec<Pos2> = (0..=12)
    .map(|i| (270.0 + 90.0 * i as f32 / 12.0f32).to_radians())
    .map(|t| center + Vec2::new(rx * t.cos(), ry * t.sin()))
    .collect();
  let head = 3.0;
  let (start, end) = (points[0], points[points.len() - 1]);
  vec![
    Shape::line(points, stroke),
    // At the start, pointing left; at the end, pointing down
    Shape::convex_polygon(vec![start + Vec2::new(-head, 0.0), start + Vec2::new(0.5, -head), start + Vec2::new(0.5, head)], color, Stroke::NONE),
    Shape::convex_polygon(vec![end + Vec2::new(0.0, head), end + Vec2::new(-head, -0.5), end + Vec2::new(head, -0.5)], color, Stroke::NONE),
  ]
}

/// A palette button for a color of your choice, with no button around it (so
/// it stands apart from the palette's keys): a rounded bar the size of a
/// palette key (`radius` its corners, at most half its height: round ends),
/// split along a diagonal, the top-left half at full opacity
/// and the bottom-right half as the color really is, over a checkerboard.
pub fn split_swatch_button(ui: &mut egui::Ui, rgba: [u8; 4], label: &str, width: f32, selected: bool, radius: f32) -> Response {
  let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, row_h(ui)), Sense::click());
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
  if ui.is_rect_visible(rect) {
    let painter = ui.painter();
    let shape = rect;
    let down = resp.is_pointer_button_down_on();
    let body = shape.translate(Vec2::new(0.0, if down { 1.0 } else { 0.0 }));
    let radius = radius.min(shape.height() / 2.0);
    painter.rect_filled(shape.translate(Vec2::new(0.0, 1.0)), radius, Color32::from_black_alpha(c().SHADOW));
    paint_split(painter, body, radius, rgba);
    if selected {
      // as on the keys: an accent ring with a white ring inside it
      painter.rect_stroke(body, radius, Stroke::new(3.0, c().FOCUS), egui::StrokeKind::Inside);
      painter.rect_stroke(body.shrink(3.0), radius - 3.0, Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Inside);
    } else if resp.hovered() {
      painter.rect_stroke(body, radius, Stroke::new(1.0, c().FOCUS), egui::StrokeKind::Inside);
    }
  }
  focus_ring(ui, &resp, rect, radius.min(rect.height() / 2.0));
  resp
}

/// Paint a rounded rectangle filling `rect` (`radius` at most half its
/// shorter side: round ends) split along a 45 degree line through its center: the top-left half opaque,
/// the bottom-right half the color as it is, over a checkerboard. `rgba` is
/// unmultiplied, so a fully see-through color still shows its hue.
pub fn paint_split(painter: &egui::Painter, rect: Rect, radius: f32, rgba: [u8; 4]) {
  let (opaque, color) = split_colors(rgba);
  let radius = radius.min(rect.height().min(rect.width()) / 2.0);
  let center = rect.center();
  let (top_left, bottom_right) = split_halves(rect, radius);
  painter.add(Shape::convex_polygon(top_left, opaque, Stroke::NONE));
  // The checkerboard, each cell cut to the bottom-right half
  painter.add(Shape::convex_polygon(bottom_right.clone(), Color32::from_gray(200), Stroke::NONE));
  let cell = (rect.height().min(rect.width()) / 5.0).max(2.0);
  let (nx, ny) = ((rect.width() / 2.0 / cell).ceil() as i32 + 1, (rect.height() / 2.0 / cell).ceil() as i32 + 1);
  for i in -nx..nx {
    for j in -ny..ny {
      if (i + j).rem_euclid(2) == 0 {
        let min = center + Vec2::new(i as f32, j as f32) * cell;
        let square = vec![min, min + Vec2::new(cell, 0.0), min + Vec2::splat(cell), min + Vec2::new(0.0, cell)];
        let cut = clip_convex(&square, &bottom_right);
        if cut.len() >= 3 {
          painter.add(Shape::convex_polygon(cut, Color32::from_gray(150), Stroke::NONE));
        }
      }
    }
  }
  painter.add(Shape::convex_polygon(bottom_right, color, Stroke::NONE));
  painter.rect_stroke(rect, radius, Stroke::new(1.0, Color32::from_black_alpha(90)), egui::StrokeKind::Inside);
}

/// The outline of a shape with round ends filling `rect`, cut in two along a
/// 45 degree line through its center: (top-left half, bottom-right half).
fn split_halves(rect: Rect, radius: f32) -> (Vec<Pos2>, Vec<Pos2>) {
  let mut outline = Vec::new();
  path::rounded_rectangle(&mut outline, RoundedRect::new(rect, radius));
  // The two half planes either side of the line, as large quads
  let (center, far) = (rect.center(), rect.size().max_elem() * 2.0);
  let along = Vec2::new(1.0, -1.0).normalized() * far;
  let toward_top_left = Vec2::new(-1.0, -1.0).normalized() * far;
  let half_plane = |n: Vec2| vec![center - along, center + along, center + along + n, center - along + n];
  (clip_convex(&outline, &half_plane(toward_top_left)), clip_convex(&outline, &half_plane(-toward_top_left)))
}

/// The two halves of a split circle: the color at full opacity, and as it is.
/// From unmultiplied RGBA: a premultiplied `Color32` at alpha 0 has lost its hue.
fn split_colors([r, g, b, a]: [u8; 4]) -> (Color32, Color32) {
  (Color32::from_rgb(r, g, b), Color32::from_rgba_unmultiplied(r, g, b, a))
}

/// The part of convex polygon `subject` inside convex polygon `clip` (Sutherland-Hodgman)
fn clip_convex(subject: &[Pos2], clip: &[Pos2]) -> Vec<Pos2> {
  let area: f32 = clip.iter().zip(clip.iter().cycle().skip(1)).map(|(a, b)| a.x * b.y - b.x * a.y).sum();
  let sign = area.signum();
  let mut out = subject.to_vec();
  for (k, &a) in clip.iter().enumerate() {
    let b = clip[(k + 1) % clip.len()];
    let side = |p: Pos2| {
      let (e, v) = (b - a, p - a);
      sign * (e.x * v.y - e.y * v.x)
    };
    let input = std::mem::take(&mut out);
    for (m, &p) in input.iter().enumerate() {
      let q = input[(m + 1) % input.len()];
      let (sp, sq) = (side(p), side(q));
      if sp >= 0.0 {
        out.push(p);
      }
      if (sp >= 0.0) != (sq >= 0.0) {
        out.push(p + (q - p) * (sp / (sp - sq)));
      }
    }
    if out.is_empty() {
      break;
    }
  }
  out
}

/// What a wide button shows left of its text.
enum Lead {
  Icon(Icon),
}

/// `(text, label)`: what it shows, and its name for screen readers.
fn wide_button(ui: &mut egui::Ui, lead: Lead, (text, label): (&str, &str), hint: Option<&str>, width: f32, selected: bool, enabled: bool) -> Response {
  let font = FontId::new(14.0, FontFamily::Name(BOLD.into()));
  let sense = if enabled { Sense::click() } else { Sense::hover() };
  let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, row_h(ui)), sense);
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
  if ui.is_rect_visible(rect) {
    let down = resp.is_pointer_button_down_on();
    let nudge = Vec2::new(0.0, if down { 1.0 } else { 0.0 });
    // Alone (no text), the swatch or icon is centered
    let lead_center = if text.is_empty() { rect.center() } else { rect.left_center() + Vec2::new(15.0, 0.0) } + nudge;
    // Center the text between the swatch or icon and the hint
    let text_rect = match lead {
      Lead::Icon(Icon::None) => rect,
      _ => Rect::from_min_max(rect.min + Vec2::new(26.0, 0.0), rect.max - Vec2::new(if hint.is_some() { 14.0 } else { 4.0 }, 0.0)),
    };
    paint_button(ui.painter(), rect, text_rect, text, font, selected, enabled, resp.hovered(), down);
    match lead {
      Lead::Icon(icon) => paint_icon_embossed(ui.painter(), icon, lead_center, c().TEXT_WEAK, selected, enabled),
    }
    if let Some(hint) = hint {
      let pos = rect.right_center() + Vec2::new(-8.0, 0.0) + nudge;
      let small = FontId::new(10.5, FontFamily::Name(BOLD.into()));
      if selected {
        ui.painter().text(pos, Align2::RIGHT_CENTER, hint, small, c().ACCENT_INK.gamma_multiply(0.6));
      } else {
        engraved(ui.painter(), pos, Align2::RIGHT_CENTER, hint, small, c().HINT);
      }
    }
  }
  focus_ring(ui, &resp, rect, 6.0);
  resp
}

/// A tool in the tool palette: a key with its icon, its name (if any) and its
/// keyboard shortcut drawn as a tiny keycap. The current tool stays pressed
/// in (lower, no gloss, a shadow inside its top edge) with its icon and edge
/// in the accent color, instead of turning blue.
pub fn tool_button(ui: &mut egui::Ui, icon: Icon, text: &str, label: &str, hint: Option<&str>, width: f32, selected: bool) -> Response {
  let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, row_h(ui)), Sense::click());
  resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
  if !ui.is_rect_visible(rect) {
    return resp;
  }
  let painter = ui.painter();
  let radius = 6.0;
  let pressed = selected || resp.is_pointer_button_down_on();
  let nudge = Vec2::new(0.0, if pressed { 1.0 } else { 0.0 });
  let hovered = resp.hovered();
  if selected {
    let body = rect.translate(nudge);
    painter.add(vgradient(body, radius, c().BUTTON_DOWN));
    paint_pressed(painter, body, radius);
    painter.rect_stroke(body, radius, Stroke::new(1.5, c().FOCUS), egui::StrokeKind::Inside);
  } else {
    paint_button(painter, rect, rect, "", FontId::default(), false, true, hovered, pressed);
  }
  let font = FontId::new(14.0, FontFamily::Name(BOLD.into()));
  let lead = if text.is_empty() { rect.center() } else { rect.left_center() + Vec2::new(15.0, 0.0) } + nudge;
  let icon_color = if selected { c().ICON } else { c().TEXT_WEAK };
  paint_icon(painter, icon, lead + Vec2::new(0.0, c().ENGRAVE_DY), c().ENGRAVE_LIGHT);
  paint_icon(painter, icon, lead, icon_color);
  let cap_w = hint.map(|h| painter.layout_no_wrap(h.to_owned(), FontId::new(9.5, FontFamily::Name(BOLD.into())), c().TEXT).size().x.max(7.0) + 6.0);
  if !text.is_empty() {
    let right = cap_w.map_or(4.0, |w| w + 8.0);
    let text_rect = Rect::from_min_max(rect.min + Vec2::new(26.0, 0.0), rect.max - Vec2::new(right, 0.0));
    engraved(painter, text_rect.center() + nudge, Align2::CENTER_CENTER, text, font, c().TEXT);
  }
  if let (Some(hint), Some(w)) = (hint, cap_w) {
    let cap = Rect::from_center_size(Pos2::new(rect.right() - 6.0 - w / 2.0, rect.center().y), Vec2::new(w, 13.0)).translate(nudge);
    paint_mini_keycap(painter, cap, hint);
  }
  focus_ring(ui, &resp, rect, 6.0);
  resp
}

/// A tiny raised keycap with a letter on it (the shortcut on a tool button).
/// The one look of a pressed key, for every button and key: a shadow inside
/// its top edge that fades downward. (The caller also moves it 1px down and
/// leaves out its gloss and drop shadow.)
fn paint_pressed(painter: &egui::Painter, body: Rect, radius: f32) {
  let band = Rect::from_min_max(body.min, Pos2::new(body.max.x, body.min.y + 7.0));
  painter.add(vgradient(band, radius, (Color32::from_black_alpha(c().INSET_SHADOW + 30), Color32::from_black_alpha(0))));
}

/// The keyboard focus ring, the same on every button and key: a 1px white gap
/// around `rect`, then a 2px accent ring. Shown whenever `resp` has focus,
/// which in egui comes from the keyboard (Tab), not from clicking.
pub fn focus_ring(ui: &egui::Ui, resp: &Response, rect: Rect, radius: f32) {
  if resp.has_focus() {
    let p = ui.painter();
    // The gap is white, or black in the flat OLED look
    let gap = if c().SHEEN > 0.0 { Color32::WHITE } else { Color32::BLACK };
    p.rect_stroke(rect, radius, Stroke::new(1.0, gap), egui::StrokeKind::Outside);
    p.rect_stroke(rect.expand(1.0), radius + 1.0, Stroke::new(2.0, c().FOCUS), egui::StrokeKind::Outside);
  }
}

/// A small square swatch of a color of your choice (recent colors), split
/// like the "other" button: opaque at the top left, as it is (over checks)
/// at the bottom right. Ringed when `selected`, outlined on hover.
pub fn mini_swatch(ui: &mut egui::Ui, rgba: [u8; 4], label: &str, size: f32, selected: bool) -> Response {
  let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
  if ui.is_rect_visible(rect) {
    let painter = ui.painter();
    let body = rect.translate(Vec2::new(0.0, if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 }));
    painter.rect_filled(rect.translate(Vec2::new(0.0, 1.0)), 4.0, Color32::from_black_alpha(c().SHADOW));
    paint_split(painter, body, 4.0, rgba);
    if selected {
      painter.rect_stroke(body.expand(1.5), 5.5, Stroke::new(2.0, c().FOCUS), egui::StrokeKind::Inside);
    } else if resp.hovered() {
      painter.rect_stroke(body, 4.0, Stroke::new(1.0, c().FOCUS), egui::StrokeKind::Inside);
    }
  }
  focus_ring(ui, &resp, rect, 4.0);
  resp
}

/// A glow in the accent color around `rect` (the board, while a file is
/// dragged over the window): it will open there.
pub fn drop_glow(painter: &egui::Painter, rect: Rect) {
  for (grow, alpha) in [(10.0, 0.08), (7.0, 0.14), (4.5, 0.24), (2.5, 0.4)] {
    painter.rect_stroke(rect.expand(grow), 4.0 + grow, Stroke::new(3.0, c().FOCUS.gamma_multiply(alpha)), egui::StrokeKind::Middle);
  }
  painter.rect_stroke(rect.expand(1.0), 3.0, Stroke::new(2.0, c().FOCUS), egui::StrokeKind::Outside);
}

/// The `RIM` highlight along the top inside edge of a raised key.
fn paint_rim(painter: &egui::Painter, rect: Rect, radius: f32) {
  if c().RIM.a() == 0 {
    return;
  }
  let y = rect.top() + 1.5;
  painter.line_segment([Pos2::new(rect.left() + radius, y), Pos2::new(rect.right() - radius, y)], Stroke::new(1.0, c().RIM));
}

fn paint_mini_keycap(painter: &egui::Painter, cap: Rect, key: &str) {
  let radius = 3.0;
  painter.rect_filled(cap.translate(Vec2::new(0.0, 1.0)), radius, Color32::from_black_alpha(c().SHADOW + 10));
  // A gentle gradient: a bright top edge reads as a bar over the letter at this size
  let (top, bottom) = c().BUTTON;
  painter.add(vgradient(cap, radius, (lerp(top, bottom, 0.5), bottom)));
  painter.rect_stroke(cap, radius, Stroke::new(1.0, lerp(c().BORDER, top, 0.3)), egui::StrokeKind::Inside);
  let font = FontId::new(9.5, FontFamily::Name(BOLD.into()));
  // Not engraved: at this size the 1px shadow merges into the letter (a bar over a V)
  painter.text(cap.center() + Vec2::new(0.0, 0.5), Align2::CENTER_CENTER, key, font, c().TEXT_WEAK);
}

/// Small engraved text in a fixed-size cell (row labels in grids).
pub fn cell_label(ui: &mut egui::Ui, text: &str, width: f32) {
  let (rect, _) = ui.allocate_exact_size(Vec2::new(width, row_h(ui)), Sense::hover());
  let font = FontId::new(13.0, FontFamily::Name(BOLD.into()));
  engraved(ui.painter(), rect.left_center(), Align2::LEFT_CENTER, text, font, c().TEXT_WEAK);
}

/// A key label drawn as a small raised keycap (for the help table).
pub fn keycap(ui: &mut egui::Ui, keys: &str) {
  let font = FontId::new(12.5, FontFamily::Name(BOLD.into()));
  let galley = ui.painter().layout_no_wrap(keys.to_owned(), font.clone(), c().TEXT);
  let (rect, _) = ui.allocate_exact_size(galley.size() + Vec2::new(14.0, 6.0), Sense::hover());
  let painter = ui.painter();
  painter.rect_filled(rect.translate(Vec2::new(0.0, 1.0)), 4.0, Color32::from_black_alpha(30));
  painter.add(vgradient(rect, 4.0, c().BUTTON));
  painter.rect_stroke(rect, 4.0, Stroke::new(1.0, c().BORDER), egui::StrokeKind::Inside);
  engraved(painter, rect.center(), Align2::CENTER_CENTER, keys, font, c().TEXT);
}

#[allow(clippy::too_many_arguments)]
fn paint_button(
  painter: &egui::Painter,
  rect: Rect,
  text_rect: Rect,
  text: &str,
  font: FontId,
  selected: bool,
  enabled: bool,
  hovered: bool,
  down: bool,
) {
  let radius = 6.0;
  let (fill, border) = match (selected, down, hovered) {
    (true, _, true) => (c().ACCENT_HOVER, c().ACCENT_BORDER),
    (true, _, _) => (c().ACCENT, c().ACCENT_BORDER),
    (false, true, _) => (c().BUTTON_DOWN, c().BORDER),
    (false, false, true) => (c().BUTTON_HOVER, c().FOCUS),
    _ => (c().BUTTON, c().BORDER),
  };
  if down {
    // Pressed: 1px lower, no drop shadow and no gloss, a shadow inside the top
    let body = rect.translate(Vec2::new(0.0, 1.0));
    painter.add(vgradient(body, radius, fill));
    paint_pressed(painter, body, radius);
    painter.rect_stroke(body, radius, Stroke::new(1.0, border), egui::StrokeKind::Inside);
  } else {
    // soft drop shadow, gradient body, glossy top highlight, border
    painter.rect_filled(rect.translate(Vec2::new(0.0, 1.0)), radius, Color32::from_black_alpha(c().SHADOW));
    painter.add(vgradient(rect, radius, fill));
    let gloss = Rect::from_min_max(rect.min + Vec2::splat(1.5), Pos2::new(rect.max.x - 1.5, rect.center().y));
    let alpha = if selected { 90 } else { c().GLOSS };
    painter.add(vgradient(gloss, radius - 1.5, (sheen(alpha), sheen(0))));
    painter.rect_stroke(rect, radius, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    paint_rim(painter, rect, radius);
  }

  let pos = text_rect.center() + if down { Vec2::new(0.0, 1.0) } else { Vec2::ZERO };
  if selected {
    // light text, embossed with a dark shadow above
    painter.text(pos - Vec2::new(0.0, 1.0), Align2::CENTER_CENTER, text, font.clone(), c().ENGRAVE_DARK);
    painter.text(pos, Align2::CENTER_CENTER, text, font, c().ACCENT_INK);
  } else {
    let color = if enabled { c().TEXT } else { c().TEXT_DISABLED };
    engraved(painter, pos, Align2::CENTER_CENTER, text, font, color);
  }
}

/// A frame with no fill (the gradient is painted underneath), and some margin.
pub fn bare_frame(x: i8, y: i8) -> egui::Frame {
  egui::Frame::NONE.inner_margin(Margin::symmetric(x, y))
}

/// A section set into the panel: a little lighter, with a soft shadow along its
/// top inside edge (as if pressed in) and a faint highlight along its bottom.
pub fn inset<R>(ui: &mut egui::Ui, margin: Margin, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
  let fill = ui.painter().add(Shape::Noop);
  let out = egui::Frame::NONE.inner_margin(margin).show(ui, add_contents);
  let rect = out.response.rect;
  let radius = 6.0;
  ui.painter().set(fill, Shape::rect_filled(rect, radius, c().INSET));
  soft_recess(ui, rect, radius, c().INSET_SHADOW);
  out.inner
}

/// A tray pressed into the side panel that groups its contents (the tools,
/// the colors, the selection): a little darker than the panel, with a soft
/// shadow along its top inside edge and a light lip along its bottom outside.
/// The contents fill its width.
pub fn well<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
  sunken(ui, Margin::symmetric(6, 4), 8.0, |ui| {
    ui.set_width(ui.available_width());
    add_contents(ui)
  })
}

/// One segment of the status bar: a small window set into it, like a well.
/// `fill` stretches it over the rest of the row.
pub fn segment<R>(ui: &mut egui::Ui, fill: bool, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
  sunken(ui, Margin::symmetric(7, 2), 5.0, |ui| {
    if fill {
      ui.set_min_width(ui.available_width());
    }
    ui.horizontal(add_contents).inner
  })
}

fn sunken<R>(ui: &mut egui::Ui, margin: Margin, radius: f32, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
  let fill = ui.painter().add(Shape::Noop);
  let out = egui::Frame::NONE.inner_margin(margin).show(ui, add_contents);
  let rect = out.response.rect;
  ui.painter().set(fill, Shape::rect_filled(rect, radius, c().WELL));
  soft_recess(ui, rect, radius, c().WELL_SHADOW);
  out.inner
}

/// Shade `rect` as pressed in: a shadow inside its top edge that fades out
/// downward (a gradient, not hard lines), a faint outline, and a soft light lip
/// just below it.
fn soft_recess(ui: &egui::Ui, rect: Rect, radius: f32, shadow: u8) {
  let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
  let depth = (rect.height() / 2.0).min(7.0);
  let band = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, rect.min.y + depth));
  painter.add(vgradient(band, radius, (Color32::from_black_alpha(shadow), Color32::from_black_alpha(0))));
  let edge = if c().WELL_EDGE.a() > 0 { c().WELL_EDGE } else { Color32::from_black_alpha(shadow / 3) };
  painter.rect_stroke(rect, radius, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
  let lip = ui.painter().with_clip_rect(Rect::from_min_max(Pos2::new(rect.left(), rect.center().y), rect.max + Vec2::new(0.0, 1.5)).intersect(ui.clip_rect()));
  lip.rect_stroke(rect.translate(Vec2::new(0.0, 1.0)), radius, Stroke::new(1.0, c().WELL_LIP), egui::StrokeKind::Inside);
}

/// A soft shadow cast to the right of `edge` (the side panel's edge, onto the
/// canvas), so the panel reads as a slab above it.
pub fn edge_shadow(painter: &egui::Painter, edge: Rect) {
  edge_shadow_toward(painter, edge, 7.0);
}

/// A panel's shadow on the canvas, cast to the left of `edge` (a panel on the right).
pub fn edge_shadow_left(painter: &egui::Painter, edge: Rect) {
  edge_shadow_toward(painter, Rect::from_min_max(edge.right_top(), edge.right_bottom()), -7.0);
}

/// A shadow fading from `edge`'s right side over `w` points (to the left when `w` is negative).
fn edge_shadow_toward(painter: &egui::Painter, edge: Rect, w: f32) {
  let mut mesh = Mesh::default();
  let (dark, clear) = (Color32::from_black_alpha(c().SHADOW + 25), Color32::TRANSPARENT);
  mesh.colored_vertex(edge.right_top(), dark);
  mesh.colored_vertex(edge.right_top() + Vec2::new(w, 0.0), clear);
  mesh.colored_vertex(edge.right_bottom() + Vec2::new(w, 0.0), clear);
  mesh.colored_vertex(edge.right_bottom(), dark);
  mesh.add_triangle(0, 1, 2);
  mesh.add_triangle(0, 2, 3);
  painter.add(Shape::mesh(mesh));
}

/// Paint a gradient behind a panel's contents. Call first thing inside the
/// panel; it reserves a shape slot and fills it in with `finish`.
pub struct Backdrop {
  painter: egui::Painter,
  idx: egui::layers::ShapeIdx,
}

impl Backdrop {
  pub fn begin(ui: &egui::Ui) -> Self {
    let painter = ui.painter().clone();
    let idx = painter.add(Shape::Noop);
    Backdrop { painter, idx }
  }

  /// `rule`: which edge gets a separator line (top, bottom, right), if any
  pub fn finish(self, rect: Rect, colors: (Color32, Color32), rule: Option<Edge>) {
    let mut shapes = vec![vgradient(rect, 0.0, colors)];
    let stroke = Stroke::new(1.0, c().RULE);
    let light = Stroke::new(1.0, c().RULE_LIGHT);
    match rule {
      Some(Edge::Bottom) => {
        shapes.push(Shape::line_segment([rect.left_bottom(), rect.right_bottom()], stroke));
        shapes.push(Shape::line_segment([rect.left_top(), rect.right_top()], light));
      }
      Some(Edge::Top) => {
        shapes.push(Shape::line_segment([rect.left_top(), rect.right_top()], stroke));
        shapes.push(Shape::line_segment(
          [rect.left_top() + Vec2::new(0.0, 1.0), rect.right_top() + Vec2::new(0.0, 1.0)],
          light,
        ));
      }
      Some(Edge::Right) => {
        shapes.push(Shape::line_segment([rect.right_top(), rect.right_bottom()], stroke));
        // A highlight just inside, so the edge reads as a bevel
        let x = Vec2::new(-1.0, 0.0);
        shapes.push(Shape::line_segment([rect.right_top() + x, rect.right_bottom() + x], light));
      }
      Some(Edge::Left) => {
        shapes.push(Shape::line_segment([rect.left_top(), rect.left_bottom()], stroke));
        let x = Vec2::new(1.0, 0.0);
        shapes.push(Shape::line_segment([rect.left_top() + x, rect.left_bottom() + x], light));
      }
      None => {}
    }
    self.painter.set(self.idx, Shape::Vec(shapes));
  }
}

#[derive(Clone, Copy)]
pub enum Edge {
  Top,
  Bottom,
  Left,
  Right,
}

#[cfg(test)]
mod tests {
  use super::*;

  fn area(poly: &[Pos2]) -> f32 {
    poly.iter().zip(poly.iter().cycle().skip(1)).map(|(a, b)| a.x * b.y - b.x * a.y).sum::<f32>().abs() / 2.0
  }

  #[test]
  fn the_speed_slider_is_logarithmic() {
    let (lo, hi) = (0.5, 1000.0);
    assert_eq!(log_fraction(lo, lo, hi), 0.0);
    assert_eq!(log_fraction(hi, lo, hi), 1.0);
    // The middle of the groove is the geometric mean
    assert!((log_value(0.5, lo, hi) - (lo * hi).sqrt()).abs() < 0.01);
    for v in [0.5, 8.0, 42.0, 1000.0] {
      assert!((log_value(log_fraction(v, lo, hi), lo, hi) - v).abs() < v * 1e-4);
    }
  }

  #[test]
  fn palette_keys_have_readable_text() {
    // AA (4.5:1) at the text line, where the keycap is the color itself
    for px in reso::resel::PALETTE_RGBA {
      let [r, g, b, _] = px.0;
      let color = Color32::from_rgb(r, g, b);
      let ratio = contrast(keycap_ink(color), color);
      assert!(ratio >= 4.5, "{px:?}: {ratio:.2}");
    }
    let (top, bottom) = keycap_gradient(Color32::from_rgb(0, 128, 64));
    assert!(luminance(top) > luminance(bottom));
  }

  #[test]
  fn a_see_through_color_keeps_its_hue() {
    let (opaque, as_is) = split_colors([0xff, 0, 0, 0]);
    assert_eq!(opaque, Color32::from_rgb(0xff, 0, 0));
    assert_eq!(as_is.a(), 0);
  }

  #[test]
  fn a_pill_splits_into_equal_halves() {
    for size in [Vec2::new(96.0, 26.0), Vec2::splat(23.0)] {
      let rect = Rect::from_min_size(Pos2::new(10.0, 20.0), size);
      let (top_left, bottom_right) = split_halves(rect, size.min_elem() / 2.0);
      let r = size.min_elem() / 2.0;
      let whole = size.x * size.y - (4.0 - std::f32::consts::PI) * r * r;
      let (a, b) = (area(&top_left), area(&bottom_right));
      assert!((a - b).abs() < whole * 0.01, "{size:?}: {a} vs {b}");
      assert!((a + b - whole).abs() < whole * 0.02, "{size:?}: {} vs {whole}", a + b);
      // The top-left half is the one nearer the top-left corner
      let centroid = |p: &[Pos2]| {
        let (mut c, mut a2) = (Vec2::ZERO, 0.0);
        for (k, q) in p.iter().enumerate() {
          let n = p[(k + 1) % p.len()];
          let cross = q.x * n.y - n.x * q.y;
          a2 += cross;
          c += (q.to_vec2() + n.to_vec2()) * cross;
        }
        c / (3.0 * a2)
      };
      let (tl, br) = (centroid(&top_left), centroid(&bottom_right));
      assert!(tl.x < br.x && tl.y < br.y, "{tl:?} {br:?}");
    }
  }

  #[test]
  fn clipping_a_square_to_a_triangle() {
    let square = [Pos2::new(0.0, 0.0), Pos2::new(2.0, 0.0), Pos2::new(2.0, 2.0), Pos2::new(0.0, 2.0)];
    // Half the square, either way round
    let tri = [Pos2::new(0.0, 0.0), Pos2::new(2.0, 0.0), Pos2::new(0.0, 2.0)];
    assert!((area(&clip_convex(&square, &tri)) - 2.0).abs() < 1e-4);
    let rev: Vec<Pos2> = tri.iter().rev().copied().collect();
    assert!((area(&clip_convex(&square, &rev)) - 2.0).abs() < 1e-4);
    // Inside: unchanged; outside: nothing
    let big = [Pos2::new(-5.0, -5.0), Pos2::new(5.0, -5.0), Pos2::new(5.0, 5.0), Pos2::new(-5.0, 5.0)];
    assert!((area(&clip_convex(&square, &big)) - 4.0).abs() < 1e-4);
    let away = [Pos2::new(10.0, 10.0), Pos2::new(11.0, 10.0), Pos2::new(10.0, 11.0)];
    assert!(clip_convex(&square, &away).len() < 3);
  }
}
