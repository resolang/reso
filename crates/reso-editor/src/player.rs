//! player.rs: A simulator-only view of one Reso circuit, for embedding in a page.
//!
//! No editing: it loads a PNG (from `src`, or the bundled demo), fits it to the
//! window, and runs it. Options come from the page URL on the web
//! (`player.html?src=adder.png&autoplay=0&speed=4&controls=0`) or from
//! command-line arguments natively.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, Vec2};
use image::RgbaImage;
use reso::ResoCircuit;

use crate::doc;
use crate::i18n::tr;
use crate::tr;
use crate::io::{self, Inbox};
use crate::sim;
use crate::theme::{self, Backdrop, Edge, Icon};

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerOptions {
  /// PNG to load: URL (or path, natively). None: the bundled demo.
  pub src: Option<String>,
  /// Start running as soon as the circuit loads
  pub autoplay: bool,
  /// Steps per second
  pub speed: f32,
  /// Show the play/step/reset bar
  pub controls: bool,
  /// Light, dark, or follow the system
  pub theme: egui::ThemePreference,
  /// Aqua, Chrome or OLED colors
  pub look: theme::Look,
  /// A board inside the link (`#png=`, base64url), instead of `src`
  pub png: Option<String>,
  /// That board's name (`&name=`), passed on to the editor
  pub name: Option<String>,
}

impl Default for PlayerOptions {
  fn default() -> Self {
    PlayerOptions { src: None, autoplay: true, speed: sim::SPEED_DEFAULT, controls: true, theme: egui::ThemePreference::System, look: theme::Look::Aqua, png: None, name: None }
  }
}

impl PlayerOptions {
  /// Build options from `name -> value` lookups (URL query or flags).
  fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
    let d = PlayerOptions::default();
    let flag = |name: &str, default: bool| match get(name).as_deref() {
      Some("0" | "false" | "no" | "off") => false,
      Some(_) => true,
      None => default,
    };
    PlayerOptions {
      src: get("src").filter(|s| !s.is_empty()),
      autoplay: flag("autoplay", d.autoplay),
      speed: get("speed").and_then(|s| s.parse().ok()).map(sim::clamp_speed).unwrap_or(d.speed),
      controls: flag("controls", d.controls),
      theme: get("theme").map(|t| theme::parse_preference(&t)).unwrap_or(d.theme),
      look: get("look").map(|t| theme::Look::parse(&t)).unwrap_or(d.look),
      png: get("png").filter(|s| !s.is_empty()),
      name: get("name").filter(|s| !s.is_empty()),
    }
  }

  /// From the page URL: `?src=…&autoplay=0|1&speed=N&controls=0|1&theme=light|dark&look=aqua|chrome|oled`,
  /// or a board inside the link, `#png=…` (as the editor's File > Copy share link makes)
  pub fn from_query() -> Self {
    Self::from_lookup(io::page_param)
  }

  /// From arguments: `[--paused] [--speed N] [--no-controls] [--theme light|dark] [--look aqua|chrome|oled] [path or URL]`
  pub fn from_args(args: impl IntoIterator<Item = String>) -> Self {
    let mut map = std::collections::HashMap::new();
    let mut args = args.into_iter();
    while let Some(a) = args.next() {
      match a.as_str() {
        "--paused" => drop(map.insert("autoplay", "0".to_string())),
        "--no-controls" => drop(map.insert("controls", "0".to_string())),
        "--speed" => drop(map.insert("speed", args.next().unwrap_or_default())),
        "--theme" => drop(map.insert("theme", args.next().unwrap_or_default())),
        "--look" => drop(map.insert("look", args.next().unwrap_or_default())),
        _ => drop(map.insert("src", a)),
      }
    }
    Self::from_lookup(|k| map.get(k).cloned())
  }
}

/// Where "Open in editor" goes, for a player at the address `page` showing
/// `start`; None if there is no way to get the board there.
///
/// On the Reso website (or a copy of it) the editor is the folder beside the
/// player's, so it can load the same thing, relative paths included. A player
/// embedded in another site has no editor beside it: it links to resolang.dev,
/// with the board inside the link, if it is small enough.
fn editor_link(page: &str, opts: &PlayerOptions, start: &RgbaImage) -> Option<String> {
  let inside = || doc::encode_png(start).ok().and_then(|png| io::share_fragment(&png, opts.name.as_deref().unwrap_or("")));
  let (folder, index) = page.strip_suffix("index.html").map_or((page, ""), |f| (f, "index.html"));
  if !folder.ends_with("/player/") {
    return inside().map(|board| format!("https://resolang.dev/editor/#{board}"));
  }
  let board = match (&opts.png, &opts.src) {
    (Some(png), _) => format!("#png={png}{}", opts.name.as_ref().map(|n| format!("&name={}", io::percent_encode(n))).unwrap_or_default()),
    (None, Some(src)) => format!("?src={}", io::percent_encode(src)),
    (None, None) => format!("#{}", inside()?),
  };
  Some(format!("../editor/{index}{board}"))
}

enum Status {
  Loading(String),
  Error(String),
  Ready,
}

pub struct Player {
  opts: PlayerOptions,
  status: Status,
  name: String,
  img: RgbaImage,
  start: RgbaImage,
  rc: Option<ResoCircuit>,
  running: bool,
  steps: u64,
  speed: f32,
  step_acc: f64,
  last_time: Option<f64>,
  img_gen: u64,
  tex_gen: u64,
  texture: Option<TextureHandle>,
  inbox: Inbox,
  /// For the "Open in editor" button (web only)
  editor_link: Option<String>,
  started: bool,
  themed: bool,
}

impl Player {
  pub fn new(_cc: &eframe::CreationContext<'_>, opts: PlayerOptions) -> Self {
    Self::with_options(opts)
  }

  #[cfg(test)]
  pub(crate) fn for_tests() -> Self {
    Self::with_options(PlayerOptions::default())
  }

  fn with_options(opts: PlayerOptions) -> Self {
    Player {
      speed: opts.speed,
      status: Status::Loading(opts.src.clone().unwrap_or_default()),
      opts,
      name: String::new(),
      img: doc::blank(1, 1),
      start: doc::blank(1, 1),
      rc: None,
      running: false,
      steps: 0,
      step_acc: 0.0,
      last_time: None,
      img_gen: 1,
      tex_gen: 0,
      texture: None,
      inbox: Inbox::default(),
      editor_link: None,
      started: false,
      themed: false,
    }
  }

  fn load(&mut self, name: String, bytes: &[u8]) {
    match doc::decode_png(bytes) {
      Ok(img) => {
        self.name = name;
        self.editor_link = io::page_url().and_then(|page| editor_link(&page, &self.opts, &img));
        self.start = img.clone();
        self.img = img;
        self.rc = Some(sim::compile(&self.img));
        self.img_gen += 1;
        self.steps = 0;
        self.running = self.opts.autoplay;
        self.last_time = None;
        self.status = Status::Ready;
      }
      Err(e) => self.status = Status::Error(tr!("player-error", name = name.as_str(), error = e)),
    }
  }

  /// Take `n` steps, or with a `limit`, as many as fit in it (at least one).
  fn step(&mut self, n: u64, limit: Option<std::time::Duration>) {
    let Some(rc) = self.rc.as_mut() else { return };
    self.steps += sim::iterate(rc, n, limit, |_| false);
    if sim::write_state(rc, &mut self.img) {
      self.img_gen += 1;
    }
  }

  fn reset(&mut self) {
    self.img = self.start.clone();
    self.rc = Some(sim::compile(&self.img));
    self.img_gen += 1;
    self.steps = 0;
  }

  fn run_frame(&mut self, now: f64) {
    if !self.running {
      self.last_time = None;
      return;
    }
    let dt = self.last_time.map(|t| (now - t).clamp(0.0, 0.25)).unwrap_or(0.0);
    self.last_time = Some(now);
    self.step_acc += dt * self.speed as f64;
    let n = self.step_acc.floor();
    self.step_acc -= n;
    if n >= 1.0 {
      self.step(n as u64, Some(sim::FRAME_BUDGET));
    }
  }

  /// One frame of the player UI.
  pub fn show(&mut self, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    if !self.themed {
      theme::install(&ctx, self.opts.theme, self.opts.look);
      self.themed = true;
    }
    theme::sync(&ctx);
    if !self.started {
      self.started = true;
      match (self.opts.png.clone(), self.opts.src.clone()) {
        (Some(png), _) => self.inbox.lock().unwrap().push((tr("file-shared"), io::decode_share(&png))),
        (None, Some(src)) => io::fetch_url(&src, self.inbox.clone(), ctx.clone()),
        (None, None) => {
          let (name, bytes) = crate::app::EXAMPLES[0];
          self.load(name.to_string(), bytes);
        }
      }
    }
    let incoming: Vec<_> = std::mem::take(&mut *self.inbox.lock().unwrap());
    for (name, result) in incoming {
      match result {
        Ok(bytes) => self.load(name, &bytes),
        Err(e) => self.status = Status::Error(e),
      }
    }

    if self.opts.controls {
      egui::Panel::bottom("player-controls").frame(theme::bare_frame(8, 5)).show(ui, |ui| {
        let bg = Backdrop::begin(ui);
        self.controls(ui);
        bg.finish(ui.min_rect().expand2(Vec2::new(8.0, 5.0)), theme::c().BAR, Some(Edge::Top));
      });
    }
    egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| self.canvas(ui));

    if !self.opts.controls {
      // Without controls, space and click still play/pause
      if space_pressed(&ctx) {
        self.running = !self.running;
      }
    }
    self.run_frame(ctx.input(|i| i.time));
    if self.running {
      ctx.request_repaint();
    }
  }

  /// The controls as a slim hardware strip: the run keys (with a status light
  /// on Play), then on the right the step count and the speed, as LCDs.
  fn controls(&mut self, ui: &mut egui::Ui) {
    let ready = matches!(self.status, Status::Ready);
    ui.horizontal(|ui| {
      let (label, icon) = if self.running { (tr("run-pause"), Icon::Pause) } else { (tr("run-play"), Icon::Play) };
      let other = if self.running { tr("run-play") } else { tr("run-pause") };
      let (step, reset) = (tr("run-step"), tr("run-reset"));
      let key = |icon, text, alt, enabled| theme::TransportKey { icon, text, alt, enabled, latched: false };
      let mut keys = [
        // Play stays pressed in while running
        theme::TransportKey { latched: self.running, ..key(icon, &label, &other, ready) },
        key(Icon::Step, &step, "", ready),
        key(Icon::Reset, &reset, "", ready && self.steps > 0),
      ];
      // Where the pencil would not fit beside them, Step and Reset are only icons
      const PENCIL: f32 = 44.0;
      let words = theme::transport_widths(ui, &keys).iter().sum::<f32>() + ui.spacing().item_spacing.x;
      let narrow = self.editor_link.is_some() && ui.available_width() < words + PENCIL;
      if narrow {
        keys[1].text = "";
        keys[2].text = "";
      }
      let [play_r, mut step_r, mut reset_r]: [egui::Response; 3] = theme::transport(ui, &keys).try_into().unwrap();
      if narrow {
        for (r, label) in [(&mut step_r, &step), (&mut reset_r, &reset)] {
          let enabled = r.sense.senses_click();
          r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
          *r = r.clone().on_hover_text(label);
        }
      }
      if play_r.on_hover_text("Space").clicked() {
        self.running = !self.running;
      }
      if step_r.clicked() {
        self.running = false;
        self.step(1, None);
      }
      if reset_r.clicked() {
        self.reset();
      }
      if let Some(link) = self.editor_link.clone().filter(|_| ready && ui.available_width() >= PENCIL) {
        let label = tr("player-open-editor");
        // The words only where the step count and speed still fit beside them
        let text = if ui.available_width() > 420.0 { label.as_str() } else { "" };
        let open = ui.push_id("open-editor", |ui| theme::transport(ui, &[key(Icon::Pencil, text, "", true)])).inner.remove(0);
        if open.on_hover_text(&label).clicked() {
          self.running = false; // the editor's copy takes over
          ui.ctx().open_url(egui::OpenUrl::new_tab(link));
        }
      }
      ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        // Where only one of them fits, the speed, which can be changed
        const STEPS: f32 = 72.0 + 8.0;
        const SPEED: f32 = 132.0;
        let width = ui.available_width();
        if width >= STEPS + SPEED || (STEPS..SPEED).contains(&width) {
          theme::lcd_label(ui, &tr!("run-step-count", steps = self.steps), 72.0);
        }
        if ui.available_width() >= SPEED {
          let hint = tr("run-speed-hint");
          theme::lcd(ui, |ui| {
            // As wide as the widest value it can show, so it never changes size
            let suffix = tr("unit-per-s");
            let font = ui.style().override_font_id.clone().unwrap_or_else(|| egui::TextStyle::Button.resolve(ui.style()));
            let widest = ui.painter().layout_no_wrap(format!("8888.88{suffix}"), font, Color32::WHITE).size().x;
            let w = widest + 2.0 * ui.spacing().button_padding.x + 2.0;
            ui.add(egui::DragValue::new(&mut self.speed).range(sim::SPEED_TYPED).speed(0.2).max_decimals(2).suffix(suffix).min_size(Vec2::new(w, 22.0)))
              .on_hover_text(&hint)
          });
          let width = (ui.available_width() - 8.0).clamp(40.0, 120.0);
          theme::knurled_slider(ui, &mut self.speed, sim::SPEED_SLIDER, width, &tr("run-speed")).on_hover_text(&hint);
        }
      });
    });
    if space_pressed(ui.ctx()) && ready {
      self.running = !self.running;
    }
  }

  fn canvas(&mut self, ui: &mut egui::Ui) {
    let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click());
    let area = resp.rect;
    painter.add(theme::vgradient(area, 0.0, theme::c().CANVAS));

    let message = |text: &str, color: Color32| {
      painter.text(area.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(15.0), color);
    };
    match &self.status {
      Status::Loading(src) => return message(&tr!("player-loading", name = io::name_from_url(src)), Color32::from_gray(200)),
      Status::Error(e) => return message(e, Color32::from_rgb(0xff, 0xb0, 0xa0)),
      Status::Ready => {}
    }
    if !self.opts.controls && resp.clicked() {
      self.running = !self.running;
    }

    if self.texture.is_none() || self.tex_gen != self.img_gen {
      let image = egui::ColorImage::from_rgba_unmultiplied(
        [self.img.width() as usize, self.img.height() as usize],
        self.img.as_raw(),
      );
      match &mut self.texture {
        Some(t) => t.set(image, TextureOptions::NEAREST),
        None => self.texture = Some(ui.ctx().load_texture("player-board", image, TextureOptions::NEAREST)),
      }
      self.tex_gen = self.img_gen;
    }
    let (w, h) = (self.img.width() as f32, self.img.height() as f32);
    let margin = if area.width().min(area.height()) > 200.0 { 12.0 } else { 0.0 };
    let mut zoom = ((area.width() - 2.0 * margin) / w).min((area.height() - 2.0 * margin) / h).max(0.01);
    if zoom >= 1.0 {
      zoom = zoom.floor(); // crisp pixels
    }
    let rect = Rect::from_center_size(area.center(), Vec2::new(w, h) * zoom);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    if margin > 0.0 {
      // The board as a screen set into the device
      theme::bezel(&painter, rect, margin - 4.0);
    }
    painter.image(self.texture.as_ref().unwrap().id(), rect, uv, Color32::WHITE);
    if margin == 0.0 {
      painter.rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::from_gray(120)), egui::StrokeKind::Outside);
    }
  }
}

/// Space, unless a control has the keyboard focus: Space presses that instead.
fn space_pressed(ctx: &egui::Context) -> bool {
  !ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_pressed(egui::Key::Space))
}

impl eframe::App for Player {
  fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    self.show(ui);
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use egui::RawInput;

  fn frames(ctx: &egui::Context, p: &mut Player, n: usize, t: &mut f64) {
    for _ in 0..n {
      *t += 1.0 / 60.0;
      let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(480.0, 360.0))),
        time: Some(*t),
        ..Default::default()
      };
      let mut out = ctx.run_ui(input, |ui| p.show(ui));
      out.textures_delta.clear();
    }
  }

  #[test]
  fn options_from_args_and_lookup() {
    let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(PlayerOptions::from_args(args(&[])), PlayerOptions::default());
    let o = PlayerOptions::from_args(args(&["--paused", "--speed", "30", "--no-controls", "a.png"]));
    assert_eq!(o, PlayerOptions { src: Some("a.png".into()), autoplay: false, speed: 30.0, controls: false, ..Default::default() });
    let o = PlayerOptions::from_args(args(&["--theme", "dark"]));
    assert_eq!(o.theme, egui::ThemePreference::Dark);
    let o = PlayerOptions::from_lookup(|k| match k {
      "autoplay" => Some("1".into()),
      "speed" => Some("nope".into()),
      "controls" => Some("off".into()),
      _ => None,
    });
    assert!(o.autoplay && !o.controls && o.speed == 8.0 && o.src.is_none());
  }

  #[test]
  fn open_in_editor_links() {
    let small = doc::blank(8, 8);
    let opts = |src: Option<&str>, png: Option<&str>, name: Option<&str>| PlayerOptions { src: src.map(Into::into), png: png.map(Into::into), name: name.map(Into::into), ..Default::default() };
    let site = |o: &PlayerOptions| editor_link("https://resolang.dev/player/", o, &small).unwrap();
    assert_eq!(site(&opts(Some("../circuits/a b.png"), None, None)), "../editor/?src=..%2Fcircuits%2Fa%20b.png");
    assert_eq!(site(&opts(None, Some("AbC_-"), Some("a&b"))), "../editor/#png=AbC_-&name=a%26b");
    assert!(site(&opts(None, None, None)).starts_with("../editor/#png="), "the bundled demo");
    let disk = editor_link("file:///x/site/player/index.html", &opts(None, Some("AbC"), None), &small);
    assert_eq!(disk.as_deref(), Some("../editor/index.html#png=AbC"));
    // Embedded elsewhere: the board itself, if it fits
    let away = |img: &RgbaImage| editor_link("https://example.com/reso-player/", &opts(Some("a.png"), None, None), img);
    assert!(away(&small).unwrap().starts_with("https://resolang.dev/editor/#png="));
    let noise = RgbaImage::from_fn(200, 200, |x, y| image::Rgba([(x * y * 7 % 251) as u8, (x * 31 + y * y) as u8, (x * x + y) as u8, 255]));
    assert_eq!(away(&noise), None);
  }

  #[test]
  fn the_editor_button_is_there_when_wide_and_when_narrow() {
    for width in [260.0, 290.0, 320.0, 900.0] {
      let ctx = egui::Context::default();
      let mut p = Player::for_tests();
      let mut t = 0.0;
      frames(&ctx, &mut p, 2, &mut t);
      p.editor_link = Some("../editor/?src=a.png".into());
      let mut opened = None;
      // Sweep a click along the bar until something opens
      for x in (0..width as i32).step_by(6) {
        for pressed in [true, false] {
          t += 1.0 / 60.0;
          let pos = Pos2::new(x as f32, 338.0);
          let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 360.0))),
            time: Some(t),
            events: vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }],
            ..Default::default()
          };
          let mut out = ctx.run_ui(input, |ui| p.show(ui));
          out.textures_delta.clear();
          for c in out.platform_output.commands {
            if let egui::OutputCommand::OpenUrl(u) = c {
              opened = Some(u);
            }
          }
        }
      }
      let u = opened.unwrap_or_else(|| panic!("no button at width {width}"));
      assert!(u.url == "../editor/?src=a.png" && u.new_tab);
    }
  }

  #[test]
  fn plays_bundled_demo_and_resets() {
    let ctx = egui::Context::default();
    let mut p = Player::with_options(PlayerOptions::default());
    let mut t = 0.0;
    frames(&ctx, &mut p, 60, &mut t);
    assert!(matches!(p.status, Status::Ready));
    assert!(p.running);
    assert!(p.steps >= 4, "steps = {}", p.steps);
    assert_ne!(p.img, p.start);
    p.reset();
    assert_eq!(p.img, p.start);
    assert_eq!(p.steps, 0);
  }

  #[test]
  fn paused_without_controls_and_errors_are_shown() {
    let ctx = egui::Context::default();
    let opts = PlayerOptions { autoplay: false, controls: false, ..Default::default() };
    let mut p = Player::with_options(opts);
    let mut t = 0.0;
    frames(&ctx, &mut p, 10, &mut t);
    assert!(!p.running);
    assert_eq!(p.steps, 0);
    p.inbox.lock().unwrap().push(("bad.png".into(), Ok(vec![1, 2, 3])));
    frames(&ctx, &mut p, 1, &mut t);
    assert!(matches!(p.status, Status::Error(_)));
  }

  #[test]
  fn loads_local_path_natively() {
    let ctx = egui::Context::default();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../reso/src/testing/test_half_adder.png");
    let mut p = Player::with_options(PlayerOptions { src: Some(path.into()), ..Default::default() });
    let mut t = 0.0;
    frames(&ctx, &mut p, 3, &mut t);
    assert!(matches!(p.status, Status::Ready), "status should be ready");
    assert_eq!(p.name, "test_half_adder.png");
  }

  #[test]
  fn loads_a_board_from_a_share_link() {
    let bytes = include_bytes!("../../reso/src/testing/test_half_adder.png");
    let png = crate::io::share_fragment(bytes, "").unwrap().trim_start_matches("png=").to_string();
    let opts = PlayerOptions::from_lookup(|k| (k == "png").then(|| png.clone()));
    let ctx = egui::Context::default();
    let mut p = Player::with_options(opts);
    let mut t = 0.0;
    frames(&ctx, &mut p, 3, &mut t);
    assert!(matches!(p.status, Status::Ready), "status should be ready");
    assert_eq!(p.img.dimensions(), crate::doc::decode_png(bytes).unwrap().dimensions());
  }

  #[test]
  fn a_speed_that_is_no_number_is_the_default() {
    let speed = |v: &'static str| PlayerOptions::from_lookup(|k| (k == "speed").then(|| v.to_string())).speed;
    assert_eq!((speed("nan"), speed("x"), speed("inf")), (8.0, 8.0, *sim::SPEED_TYPED.end()));
  }

  #[test]
  fn space_on_the_focused_play_key_toggles_once() {
    let ctx = egui::Context::default();
    let mut p = Player::for_tests();
    let mut t = 0.0;
    frames(&ctx, &mut p, 2, &mut t);
    let mut press = |p: &mut Player, key| {
      t += 1.0 / 60.0;
      let key = |pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
      let input = RawInput {
        events: vec![key(true), key(false)],
        time: Some(t),
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(480.0, 360.0))),
        ..Default::default()
      };
      let mut out = ctx.run_ui(input, |ui| p.show(ui));
      out.textures_delta.clear();
    };
    let was = p.running;
    press(&mut p, egui::Key::Space);
    assert_ne!(p.running, was, "nothing focused");
    press(&mut p, egui::Key::Tab);
    press(&mut p, egui::Key::A);
    assert!(ctx.memory(|m| m.focused().is_some()), "Tab focused a key");
    press(&mut p, egui::Key::Space);
    assert_eq!(p.running, was, "Play focused");
  }

  /// The player with its editor button, at three widths, to look at:
  /// RESO_SCREENSHOT=/tmp/player.png cargo test -p reso-editor player_screenshot -- --ignored
  #[test]
  #[ignore = "needs a GPU adapter; writes PNGs beside $RESO_SCREENSHOT"]
  fn player_screenshot() {
    let path = std::env::var("RESO_SCREENSHOT").expect("set RESO_SCREENSHOT");
    for width in [262.0, 288.0, 330.0, 460.0, 520.0, 900.0] {
      let mut h = egui_kittest::Harness::builder().with_size(Vec2::new(width, 300.0)).build_ui_state(|ui, p: &mut Player| p.show(ui), Player::for_tests());
      h.run_steps(2);
      h.state_mut().editor_link = Some("../editor/".into());
      h.run_steps(10);
      h.render().expect("render").save(path.replace(".png", &format!("-{width}.png"))).expect("save");
    }
  }
}
