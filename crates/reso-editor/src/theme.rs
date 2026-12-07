//! theme.rs: The editor's look. Light, glossy, "web 2.0":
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

pub const BOLD: &str = "nunito-bold";
pub const HEAVY: &str = "nunito-heavy";

/// Colors, top to bottom where there are pairs
pub mod c {
  use super::Color32;
  pub const PANEL: (Color32, Color32) = (Color32::from_rgb(0xf8, 0xfa, 0xfc), Color32::from_rgb(0xe4, 0xe9, 0xef));
  pub const BAR: (Color32, Color32) = (Color32::from_rgb(0xfe, 0xfe, 0xff), Color32::from_rgb(0xd9, 0xe0, 0xe8));
  pub const STATUS: (Color32, Color32) = (Color32::from_rgb(0xec, 0xf0, 0xf4), Color32::from_rgb(0xd5, 0xdc, 0xe4));
  pub const CANVAS: (Color32, Color32) = (Color32::from_rgb(0x46, 0x50, 0x5d), Color32::from_rgb(0x22, 0x28, 0x30));
  pub const BUTTON: (Color32, Color32) = (Color32::from_rgb(0xff, 0xff, 0xff), Color32::from_rgb(0xdd, 0xe3, 0xea));
  pub const BUTTON_HOVER: (Color32, Color32) = (Color32::from_rgb(0xff, 0xff, 0xff), Color32::from_rgb(0xcf, 0xe1, 0xf4));
  pub const BUTTON_DOWN: (Color32, Color32) = (Color32::from_rgb(0xd2, 0xd9, 0xe1), Color32::from_rgb(0xf2, 0xf5, 0xf8));
  pub const ACCENT: (Color32, Color32) = (Color32::from_rgb(0x79, 0xb8, 0xf7), Color32::from_rgb(0x2a, 0x79, 0xd1));
  pub const ACCENT_HOVER: (Color32, Color32) = (Color32::from_rgb(0x8d, 0xc4, 0xfa), Color32::from_rgb(0x34, 0x86, 0xdd));
  pub const BORDER: Color32 = Color32::from_rgb(0xa7, 0xb2, 0xbe);
  pub const ACCENT_BORDER: Color32 = Color32::from_rgb(0x1f, 0x5f, 0xa8);
  pub const RULE: Color32 = Color32::from_rgb(0xb8, 0xc2, 0xcd);
  pub const TEXT: Color32 = Color32::from_rgb(0x2f, 0x38, 0x42);
  pub const TEXT_WEAK: Color32 = Color32::from_rgb(0x5d, 0x69, 0x75);
  pub const ENGRAVE_LIGHT: Color32 = Color32::from_rgba_premultiplied(0xff, 0xff, 0xff, 0xd0);
  pub const ENGRAVE_DARK: Color32 = Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 0x60);
}

/// Install fonts, text sizes, and visuals.
pub fn install(ctx: &egui::Context) {
  ctx.set_fonts(fonts());
  ctx.set_theme(egui::Theme::Light);
  ctx.style_mut_of(egui::Theme::Light, style);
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

fn style(style: &mut egui::Style) {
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
  v.override_text_color = Some(c::TEXT);
  v.panel_fill = c::PANEL.1;
  v.window_fill = c::PANEL.0;
  v.window_stroke = Stroke::new(1.0, c::BORDER);
  v.window_corner_radius = CornerRadius::same(10);
  v.menu_corner_radius = CornerRadius::same(8);
  v.extreme_bg_color = Color32::WHITE;
  v.faint_bg_color = Color32::from_rgb(0xee, 0xf2, 0xf6);
  v.selection.bg_fill = c::ACCENT.1;
  v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
  v.hyperlink_color = c::ACCENT.1;
  let r = CornerRadius::same(6);
  let w = &mut v.widgets;
  w.noninteractive.bg_stroke = Stroke::new(1.0, c::RULE);
  w.noninteractive.corner_radius = r;
  w.inactive.weak_bg_fill = c::BUTTON.1;
  w.inactive.bg_fill = Color32::from_rgb(0xd6, 0xdd, 0xe5);
  w.inactive.bg_stroke = Stroke::new(1.0, c::BORDER);
  w.inactive.corner_radius = r;
  w.hovered.weak_bg_fill = c::BUTTON_HOVER.1;
  w.hovered.bg_fill = c::BUTTON_HOVER.1;
  w.hovered.bg_stroke = Stroke::new(1.0, c::ACCENT.1);
  w.hovered.corner_radius = r;
  w.active.weak_bg_fill = c::ACCENT.1;
  w.active.bg_fill = c::ACCENT.1;
  w.active.bg_stroke = Stroke::new(1.0, c::ACCENT_BORDER);
  w.active.corner_radius = r;
  w.open.weak_bg_fill = c::BUTTON_HOVER.1;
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
  painter.text(pos + Vec2::new(0.0, 1.0), align, text, font.clone(), c::ENGRAVE_LIGHT);
  painter.text(pos, align, text, font, color)
}

/// An engraved section heading, small caps style.
pub fn heading(ui: &mut egui::Ui, text: &str) {
  let font = FontId::new(12.5, FontFamily::Name(BOLD.into()));
  let galley_h = ui.fonts_mut(|f| f.row_height(&font));
  let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), galley_h + 6.0), Sense::hover());
  let upper = text.to_uppercase();
  let spaced: String = upper.chars().flat_map(|c| [c, '\u{200A}']).collect();
  engraved(ui.painter(), rect.left_bottom() - Vec2::new(0.0, 3.0), Align2::LEFT_BOTTOM, &spaced, font, c::TEXT_WEAK);
}

/// Small vector icons for the run controls (the bundled fonts have no symbols).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
  None,
  Play,
  Pause,
  Step,
  Reset,
}

const ICON_W: f32 = 12.0;

fn paint_icon(painter: &egui::Painter, icon: Icon, center: Pos2, color: Color32) {
  let h = 5.0; // half height
  let tri = |x0: f32, x1: f32| {
    Shape::convex_polygon(
      vec![Pos2::new(center.x + x0, center.y - h), Pos2::new(center.x + x1, center.y), Pos2::new(center.x + x0, center.y + h)],
      color,
      Stroke::NONE,
    )
  };
  let bar = |x: f32| Shape::rect_filled(Rect::from_min_size(Pos2::new(center.x + x, center.y - h), Vec2::new(3.0, 2.0 * h)), 0.5, color);
  let shapes = match icon {
    Icon::None => vec![],
    Icon::Play => vec![tri(-4.0, 5.0)],
    Icon::Pause => vec![bar(-4.5), bar(1.5)],
    Icon::Step => vec![tri(-5.0, 2.5), bar(2.5)],
    Icon::Reset => vec![bar(-5.5), tri(5.0, -2.5)],
  };
  for s in shapes {
    painter.add(s);
  }
}

/// An engraved heading only as wide as its text, with room above (for grids).
pub fn heading_compact(ui: &mut egui::Ui, text: &str) {
  let font = FontId::new(12.5, FontFamily::Name(BOLD.into()));
  let spaced: String = text.to_uppercase().chars().flat_map(|c| [c, '\u{200A}']).collect();
  let galley = ui.painter().layout_no_wrap(spaced.clone(), font.clone(), c::TEXT_WEAK);
  let (rect, _) = ui.allocate_exact_size(galley.size() + Vec2::new(0.0, 12.0), Sense::hover());
  engraved(ui.painter(), rect.left_bottom() - Vec2::new(0.0, 2.0), Align2::LEFT_BOTTOM, &spaced, font, c::TEXT_WEAK);
}

/// A glossy, gradient button with an optional icon. `selected` makes it the blue accent.
pub fn button(ui: &mut egui::Ui, icon: Icon, text: &str, selected: bool, enabled: bool) -> Response {
  let font = FontId::new(14.5, FontFamily::Name(BOLD.into()));
  let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), c::TEXT);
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
      let color = if selected { Color32::WHITE } else if enabled { c::ACCENT.1 } else { Color32::from_rgb(0xa0, 0xa8, 0xb2) };
      if !selected {
        paint_icon(ui.painter(), icon, center + Vec2::new(0.0, 1.0), c::ENGRAVE_LIGHT);
      }
      paint_icon(ui.painter(), icon, center, color);
    }
  }
  resp
}

/// Like `button`, but fills the given width (for tool grids), with an optional
/// subtle keyboard-shortcut hint in the right corner.
pub fn button_wide(ui: &mut egui::Ui, text: &str, hint: Option<&str>, width: f32, selected: bool) -> Response {
  wide_button(ui, None, text, hint, width, selected)
}

/// Like `button_wide`, with a color swatch on the left (for the palette).
pub fn swatch_button(ui: &mut egui::Ui, swatch: Color32, text: &str, hint: Option<&str>, width: f32, selected: bool) -> Response {
  wide_button(ui, Some(swatch), text, hint, width, selected)
}

fn wide_button(ui: &mut egui::Ui, swatch: Option<Color32>, text: &str, hint: Option<&str>, width: f32, selected: bool) -> Response {
  let font = FontId::new(14.0, FontFamily::Name(BOLD.into()));
  let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::click());
  resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
  if ui.is_rect_visible(rect) {
    let down = resp.is_pointer_button_down_on();
    let nudge = Vec2::new(0.0, if down { 1.0 } else { 0.0 });
    // With a swatch, center the text between the swatch and the hint
    let text_rect = match swatch {
      Some(_) => Rect::from_min_max(rect.min + Vec2::new(26.0, 0.0), rect.max - Vec2::new(if hint.is_some() { 14.0 } else { 4.0 }, 0.0)),
      None => rect,
    };
    paint_button(ui.painter(), rect, text_rect, text, font, selected, true, resp.hovered(), down);
    if let Some(color) = swatch {
      let sw = Rect::from_center_size(rect.left_center() + Vec2::new(15.0, 0.0) + nudge, Vec2::splat(13.0));
      ui.painter().rect_filled(sw.translate(Vec2::new(0.0, 1.0)), 3.0, c::ENGRAVE_LIGHT);
      ui.painter().rect_filled(sw, 3.0, color);
      ui.painter().rect_stroke(sw, 3.0, Stroke::new(1.0, Color32::from_black_alpha(90)), egui::StrokeKind::Inside);
    }
    if let Some(hint) = hint {
      let pos = rect.right_center() + Vec2::new(-8.0, 0.0) + nudge;
      let small = FontId::new(10.5, FontFamily::Name(BOLD.into()));
      if selected {
        ui.painter().text(pos, Align2::RIGHT_CENTER, hint, small, Color32::from_white_alpha(150));
      } else {
        engraved(ui.painter(), pos, Align2::RIGHT_CENTER, hint, small, Color32::from_rgb(0x9a, 0xa5, 0xb1));
      }
    }
  }
  resp
}

/// Small engraved text in a fixed-size cell (row labels in grids).
pub fn cell_label(ui: &mut egui::Ui, text: &str, width: f32) {
  let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::hover());
  let font = FontId::new(13.0, FontFamily::Name(BOLD.into()));
  engraved(ui.painter(), rect.left_center(), Align2::LEFT_CENTER, text, font, c::TEXT_WEAK);
}

/// A key label drawn as a small raised keycap (for the help table).
pub fn keycap(ui: &mut egui::Ui, keys: &str) {
  let font = FontId::new(12.5, FontFamily::Name(BOLD.into()));
  let galley = ui.painter().layout_no_wrap(keys.to_owned(), font.clone(), c::TEXT);
  let (rect, _) = ui.allocate_exact_size(galley.size() + Vec2::new(14.0, 6.0), Sense::hover());
  let painter = ui.painter();
  painter.rect_filled(rect.translate(Vec2::new(0.0, 1.0)), 4.0, Color32::from_black_alpha(30));
  painter.add(vgradient(rect, 4.0, c::BUTTON));
  painter.rect_stroke(rect, 4.0, Stroke::new(1.0, c::BORDER), egui::StrokeKind::Inside);
  engraved(painter, rect.center(), Align2::CENTER_CENTER, keys, font, c::TEXT);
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
    (true, _, true) => (c::ACCENT_HOVER, c::ACCENT_BORDER),
    (true, _, _) => (c::ACCENT, c::ACCENT_BORDER),
    (false, true, _) => (c::BUTTON_DOWN, c::BORDER),
    (false, false, true) => (c::BUTTON_HOVER, c::ACCENT.1),
    _ => (c::BUTTON, c::BORDER),
  };
  // soft drop shadow, gradient body, glossy top highlight, border
  painter.rect_filled(rect.translate(Vec2::new(0.0, 1.0)), radius, Color32::from_black_alpha(22));
  painter.add(vgradient(rect, radius, fill));
  let gloss = Rect::from_min_max(rect.min + Vec2::splat(1.5), Pos2::new(rect.max.x - 1.5, rect.center().y));
  painter.add(vgradient(gloss, radius - 1.5, (Color32::from_white_alpha(if selected { 90 } else { 150 }), Color32::from_white_alpha(0))));
  painter.rect_stroke(rect, radius, Stroke::new(1.0, border), egui::StrokeKind::Inside);

  let pos = text_rect.center() + if down { Vec2::new(0.0, 1.0) } else { Vec2::ZERO };
  if selected {
    // light text, embossed with a dark shadow above
    painter.text(pos - Vec2::new(0.0, 1.0), Align2::CENTER_CENTER, text, font.clone(), c::ENGRAVE_DARK);
    painter.text(pos, Align2::CENTER_CENTER, text, font, Color32::WHITE);
  } else {
    let color = if enabled { c::TEXT } else { Color32::from_rgb(0xa0, 0xa8, 0xb2) };
    engraved(painter, pos, Align2::CENTER_CENTER, text, font, color);
  }
}

/// A frame with no fill (the gradient is painted underneath), and some margin.
pub fn bare_frame(x: i8, y: i8) -> egui::Frame {
  egui::Frame::NONE.inner_margin(Margin::symmetric(x, y))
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
    let stroke = Stroke::new(1.0, c::RULE);
    let light = Stroke::new(1.0, Color32::from_white_alpha(200));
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
