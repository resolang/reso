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
use std::sync::atomic::{AtomicBool, Ordering};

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
  pub FIELD_BG: Color32,
  pub FAINT_BG: Color32,
  pub WIDGET_BG: Color32,
  /// Inset sections: a lighter fill, the shadow along their top inside edge,
  /// the highlight along their bottom, and a faint border
  pub INSET: Color32,
  pub INSET_SHADOW: u8,
  pub INSET_LIGHT: Color32,
  pub INSET_EDGE: Color32,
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
  FIELD_BG: Color32::WHITE,
  FAINT_BG: rgb(0xee, 0xf2, 0xf6),
  WIDGET_BG: rgb(0xd6, 0xdd, 0xe5),
  INSET: Color32::from_rgba_premultiplied(0x99, 0x99, 0x99, 0x99),
  INSET_SHADOW: 26,
  INSET_LIGHT: Color32::from_rgba_premultiplied(0xe6, 0xe6, 0xe6, 0xe6),
  INSET_EDGE: Color32::from_rgba_premultiplied(0, 0, 0, 0x10),
};

pub const DARK: Palette = Palette {
  PANEL: (rgb(0x3a, 0x41, 0x4b), rgb(0x2b, 0x31, 0x39)),
  BAR: (rgb(0x4a, 0x52, 0x5d), rgb(0x2e, 0x34, 0x3c)),
  STATUS: (rgb(0x33, 0x39, 0x42), rgb(0x27, 0x2c, 0x33)),
  CANVAS: (rgb(0x24, 0x29, 0x30), rgb(0x10, 0x13, 0x17)),
  BUTTON: (rgb(0x5c, 0x66, 0x72), rgb(0x3f, 0x46, 0x50)),
  BUTTON_HOVER: (rgb(0x66, 0x72, 0x80), rgb(0x3c, 0x53, 0x6c)),
  BUTTON_DOWN: (rgb(0x33, 0x39, 0x41), rgb(0x48, 0x50, 0x5a)),
  ACCENT: (rgb(0x5a, 0xa4, 0xef), rgb(0x1f, 0x62, 0xb0)),
  ACCENT_HOVER: (rgb(0x6c, 0xb2, 0xf5), rgb(0x27, 0x6f, 0xc0)),
  BORDER: rgb(0x1c, 0x21, 0x27),
  ACCENT_BORDER: rgb(0x10, 0x3c, 0x70),
  RULE: rgb(0x1e, 0x23, 0x29),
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
  GLOSS: 40,
  SHADOW: 60,
  FIELD_BG: rgb(0x1c, 0x20, 0x26),
  FAINT_BG: rgb(0x33, 0x39, 0x41),
  WIDGET_BG: rgb(0x4a, 0x52, 0x5d),
  INSET: Color32::from_rgba_premultiplied(0x0b, 0x0b, 0x0b, 0x0b),
  INSET_SHADOW: 70,
  INSET_LIGHT: Color32::from_rgba_premultiplied(0x10, 0x10, 0x10, 0x10),
  INSET_EDGE: Color32::from_rgba_premultiplied(0, 0, 0, 0x28),
};

static DARK_MODE: AtomicBool = AtomicBool::new(false);

/// The current palette (see `sync`).
pub fn c() -> &'static Palette {
  if DARK_MODE.load(Ordering::Relaxed) { &DARK } else { &LIGHT }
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

/// Install fonts, text sizes, and visuals for both themes. `preference`
/// picks one, or follows the system's light or dark mode.
pub fn install(ctx: &egui::Context, preference: egui::ThemePreference) {
  ctx.set_fonts(fonts());
  ctx.style_mut_of(egui::Theme::Light, |s| style(s, &LIGHT));
  ctx.style_mut_of(egui::Theme::Dark, |s| style(s, &DARK));
  // When the system's mode is unknown, be light
  ctx.options_mut(|o| o.fallback_theme = egui::Theme::Light);
  ctx.set_theme(preference);
  sync(ctx);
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
  v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
  v.hyperlink_color = c.ACCENT.1;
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
  w.hovered.bg_stroke = Stroke::new(1.0, c.ACCENT.1);
  w.hovered.corner_radius = r;
  w.active.weak_bg_fill = c.ACCENT.1;
  w.active.bg_fill = c.ACCENT.1;
  w.active.bg_stroke = Stroke::new(1.0, c.ACCENT_BORDER);
  w.active.corner_radius = r;
  w.open.weak_bg_fill = c.BUTTON_HOVER.1;
  w.open.corner_radius = r;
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
    paint_icon(painter, icon, center, Color32::WHITE);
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
    vec![Shape::line(arc, stroke(2.0)), poly(&[(x - 3.2, 1.5), (x + 3.2, 1.5), (x, 6.0)])]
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
      Shape::dashed_line(&pts, stroke(1.6), 2.5, 1.8)
    }
    // Tip, body, eraser
    Icon::Pencil => vec![band(0.0, 4.2, 0.3, 2.6), band(5.0, 12.5, 2.6, 2.6), band(13.5, 15.5, 2.6, 2.6)],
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
      Shape::line_segment([at(-5.0, 5.0), at(5.0, -5.0)], stroke(2.0)),
      Shape::circle_filled(at(-5.0, 5.0), 2.2, color),
      Shape::circle_filled(at(5.0, -5.0), 2.2, color),
    ],
    // A tipped bucket, with paint pooled inside and a drop falling off its lip
    Icon::Fill => {
      let (l, t, r, b) = ((-7.0, 0.5), (-1.5, -5.0), (4.0, 0.5), (-1.5, 6.0));
      let pts: Vec<Pos2> = [l, t, r, b, l].iter().map(|&(x, y)| at(x, y)).collect();
      vec![
        Shape::line(pts, stroke(1.6)),
        poly(&[l, r, b]),
        poly(&[(5.3, 1.6), (3.7, 4.6), (6.9, 4.6)]),
        Shape::circle_filled(at(5.3, 5.0), 1.6, color),
      ]
    }
    Icon::Rect => vec![Shape::rect_stroke(
      Rect::from_center_size(center, Vec2::new(12.0, 10.0)),
      0.5,
      stroke(2.0),
      egui::StrokeKind::Middle,
    )],
    Icon::Circle => vec![Shape::circle_stroke(center, 6.0, stroke(2.0))],
    Icon::BrushSquare => vec![Shape::rect_filled(Rect::from_center_size(center, Vec2::splat(10.0)), 1.0, color)],
    Icon::BrushRound => vec![Shape::circle_filled(center, 5.5, color)],
    // A solid shape, its mirror image in outline, and the dashed axis between
    Icon::FlipH | Icon::FlipV => {
      let t = |x: f32, y: f32| if icon == Icon::FlipH { at(x, y) } else { at(y, x) };
      let mut shapes = Shape::dashed_line(&[t(0.0, -7.0), t(0.0, 7.0)], stroke(1.2), 2.0, 1.5);
      shapes.push(Shape::convex_polygon(vec![t(-7.0, 5.0), t(-2.0, 5.0), t(-2.0, -5.0)], color, Stroke::NONE));
      shapes.push(Shape::closed_line(vec![t(7.0, 5.0), t(2.5, 5.0), t(2.5, -4.0)], stroke(1.4)));
      shapes
    }
    // Three quarters of a circle, with an arrowhead on top
    Icon::RotateCw | Icon::RotateCcw => {
      let d = if icon == Icon::RotateCw { 1.0 } else { -1.0 };
      let r = 5.5;
      // From the right, around the bottom and left, to the top (clockwise on screen)
      let arc: Vec<Pos2> = (0..=18).map(|i| (i as f32 * 15.0).to_radians()).map(|a| at(d * r * a.cos(), r * a.sin())).collect();
      vec![Shape::line(arc, stroke(2.0)), poly(&[(d * 0.5, -r - 3.5), (d * 4.0, -r), (d * 0.5, -r + 3.5)])]
    }
    Icon::Collapse | Icon::Expand => {
      let d = if icon == Icon::Collapse { 1.0 } else { -1.0 };
      [-3.5, 2.0]
        .iter()
        .map(|&x| Shape::line(vec![at(d * (x + 3.0), -5.0), at(d * x, 0.0), at(d * (x + 3.0), 5.0)], stroke(2.0)))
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
        Shape::line(arc, stroke(1.6)),
        poly(&[(-2.2, -r - 2.6), (1.8, -r), (-2.2, -r + 2.6)]),
        Shape::line(vec![at(-1.7, -0.6), at(0.4, -2.4), at(0.4, 3.0)], stroke(1.6)),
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
  let size = if touch(ui.ctx()) { Vec2::new(24.0, 52.0) } else { Vec2::new(18.0, 40.0) };
  let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
  if ui.is_rect_visible(rect) {
    let p = ui.painter();
    let radius = egui::CornerRadius { nw: 0, sw: 0, ne: 6, se: 6 };
    p.rect_filled(rect.translate(Vec2::new(1.0, 1.0)), radius, Color32::from_black_alpha(c().SHADOW));
    p.rect_filled(rect, radius, if resp.hovered() { c().PANEL.1 } else { c().PANEL.0 });
    p.rect_stroke(rect, radius, Stroke::new(1.0, c().RULE), egui::StrokeKind::Inside);
    // Cover the stroke's left side, so the tab joins the panel
    p.line_segment([rect.left_top() + Vec2::new(0.5, 1.0), rect.left_bottom() + Vec2::new(0.5, -1.0)], Stroke::new(1.0, c().PANEL.0));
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

/// A button with only a color swatch (the collapsed palette).
/// The whole button is the color (for the thin side panel's palette).
pub fn swatch_only(ui: &mut egui::Ui, swatch: Color32, label: &str, width: f32, selected: bool) -> Response {
  let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, row_h(ui)), Sense::click());
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
  if ui.is_rect_visible(rect) {
    let painter = ui.painter();
    let radius = 6.0;
    let down = resp.is_pointer_button_down_on();
    let body = if down { rect.translate(Vec2::new(0.0, 1.0)) } else { rect };
    painter.rect_filled(rect.translate(Vec2::new(0.0, 1.0)), radius, Color32::from_black_alpha(c().SHADOW));
    if swatch.a() < 255 {
      // a checkerboard shows through see-through colors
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
    painter.rect_filled(body, radius, swatch);
    let gloss = Rect::from_min_max(body.min + Vec2::splat(1.5), Pos2::new(body.max.x - 1.5, body.center().y));
    painter.add(vgradient(gloss, radius - 1.5, (Color32::from_white_alpha(40), Color32::from_white_alpha(0))));
    if selected {
      // an accent ring with a white ring inside it shows on any color
      painter.rect_stroke(body, radius, Stroke::new(3.0, c().ACCENT.1), egui::StrokeKind::Inside);
      painter.rect_stroke(body.shrink(3.0), radius - 3.0, Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Inside);
    } else {
      let border = if resp.hovered() { c().ACCENT.1 } else { c().BORDER };
      painter.rect_stroke(body, radius, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    }
  }
  resp
}

/// Like `button_wide`, with a color swatch on the left (for the palette).
pub fn swatch_button(ui: &mut egui::Ui, swatch: Color32, text: &str, hint: Option<&str>, width: f32, selected: bool) -> Response {
  wide_button(ui, Lead::Swatch(swatch), (text, text), hint, width, selected, true)
}

/// A palette button for a color of your choice: just a circle, no button
/// around it (so it stands apart from the palette's squares), split along the
/// diagonal, the top-left half at full opacity and the bottom-right half as
/// the color really is, over a checkerboard.
pub fn split_swatch_button(ui: &mut egui::Ui, swatch: Color32, label: &str, width: f32, selected: bool) -> Response {
  let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, row_h(ui)), Sense::click());
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
  if ui.is_rect_visible(rect) {
    let painter = ui.painter();
    let r = rect.height() / 2.0 - 1.5;
    let down = resp.is_pointer_button_down_on();
    let center = rect.center() + Vec2::new(0.0, if down { 1.0 } else { 0.0 });
    painter.circle_filled(rect.center() + Vec2::new(0.0, 1.0), r, Color32::from_black_alpha(c().SHADOW));
    paint_split_circle(painter, center, r, swatch);
    if selected {
      // as on the square swatches: an accent ring with a white ring inside it
      painter.circle_stroke(center, r - 1.5, Stroke::new(3.0, c().ACCENT.1));
      painter.circle_stroke(center, r - 3.75, Stroke::new(1.5, Color32::WHITE));
    } else if resp.hovered() {
      painter.circle_stroke(center, r - 0.5, Stroke::new(1.0, c().ACCENT.1));
    }
  }
  resp
}

/// Paint a circle split along the diagonal (top right to bottom left): the
/// top-left half opaque, the bottom-right half the color as it is, over a checkerboard.
pub fn paint_split_circle(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
  // Half discs, as convex polygons: angles (screen y down) from -45 degrees (top right)
  let half = |from: f32| -> Vec<Pos2> {
    (0..=24).map(|i| (from + 180.0 * i as f32 / 24.0).to_radians()).map(|a| center + radius * Vec2::new(a.cos(), a.sin())).collect()
  };
  let (top_left, bottom_right) = (half(135.0), half(-45.0));
  let [r, g, b, _] = color.to_srgba_unmultiplied();
  painter.add(Shape::convex_polygon(top_left, Color32::from_rgb(r, g, b), Stroke::NONE));
  // The checkerboard, each cell cut to the half disc
  painter.add(Shape::convex_polygon(bottom_right.clone(), Color32::from_gray(200), Stroke::NONE));
  let cell = (radius / 2.5).max(2.0);
  let n = (radius / cell).ceil() as i32 + 1;
  for i in -n..n {
    for j in -n..n {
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
  painter.circle_stroke(center, radius - 0.5, Stroke::new(1.0, Color32::from_black_alpha(90)));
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
  Swatch(Color32),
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
      Lead::Swatch(color) => {
        let sw = Rect::from_center_size(lead_center, Vec2::splat(13.0));
        ui.painter().rect_filled(sw.translate(Vec2::new(0.0, c().ENGRAVE_DY)), 3.0, c().ENGRAVE_LIGHT);
        ui.painter().rect_filled(sw, 3.0, color);
        ui.painter().rect_stroke(sw, 3.0, Stroke::new(1.0, Color32::from_black_alpha(90)), egui::StrokeKind::Inside);
      }
      Lead::Icon(icon) => paint_icon_embossed(ui.painter(), icon, lead_center, c().TEXT_WEAK, selected, enabled),
    }
    if let Some(hint) = hint {
      let pos = rect.right_center() + Vec2::new(-8.0, 0.0) + nudge;
      let small = FontId::new(10.5, FontFamily::Name(BOLD.into()));
      if selected {
        ui.painter().text(pos, Align2::RIGHT_CENTER, hint, small, Color32::from_white_alpha(150));
      } else {
        engraved(ui.painter(), pos, Align2::RIGHT_CENTER, hint, small, c().HINT);
      }
    }
  }
  resp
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
    (false, false, true) => (c().BUTTON_HOVER, c().ACCENT.1),
    _ => (c().BUTTON, c().BORDER),
  };
  // soft drop shadow, gradient body, glossy top highlight, border
  painter.rect_filled(rect.translate(Vec2::new(0.0, 1.0)), radius, Color32::from_black_alpha(c().SHADOW));
  painter.add(vgradient(rect, radius, fill));
  let gloss = Rect::from_min_max(rect.min + Vec2::splat(1.5), Pos2::new(rect.max.x - 1.5, rect.center().y));
  painter.add(vgradient(gloss, radius - 1.5, (Color32::from_white_alpha(if selected { 90 } else { c().GLOSS }), Color32::from_white_alpha(0))));
  painter.rect_stroke(rect, radius, Stroke::new(1.0, border), egui::StrokeKind::Inside);

  let pos = text_rect.center() + if down { Vec2::new(0.0, 1.0) } else { Vec2::ZERO };
  if selected {
    // light text, embossed with a dark shadow above
    painter.text(pos - Vec2::new(0.0, 1.0), Align2::CENTER_CENTER, text, font.clone(), c().ENGRAVE_DARK);
    painter.text(pos, Align2::CENTER_CENTER, text, font, Color32::WHITE);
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
  // The shading: the outline moved down (shadow) or up (highlight), clipped to the section
  let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
  let shade = |dy: f32, color: Color32| {
    Shape::rect_stroke(rect.translate(Vec2::new(0.0, dy)), radius, Stroke::new(1.0, color), egui::StrokeKind::Inside)
  };
  painter.add(shade(1.0, Color32::from_black_alpha(c().INSET_SHADOW)));
  painter.add(shade(2.0, Color32::from_black_alpha(c().INSET_SHADOW / 2)));
  painter.add(shade(3.0, Color32::from_black_alpha(c().INSET_SHADOW / 5)));
  painter.add(shade(-1.0, c().INSET_LIGHT));
  painter.add(Shape::rect_stroke(rect, radius, Stroke::new(1.0, c().INSET_EDGE), egui::StrokeKind::Inside));
  out.inner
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
  Right,
}

#[cfg(test)]
mod tests {
  use super::*;

  fn area(poly: &[Pos2]) -> f32 {
    poly.iter().zip(poly.iter().cycle().skip(1)).map(|(a, b)| a.x * b.y - b.x * a.y).sum::<f32>().abs() / 2.0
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
