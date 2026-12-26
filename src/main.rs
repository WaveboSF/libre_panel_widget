mod frame;
mod instruments;
mod position;
mod sensors;
mod themes;

use chrono::Local;
use eframe::egui::{
    self, Context, FontData, FontDefinitions, FontFamily, Key, ViewportCommand as View, WindowLevel,
};
use position::Position;
use sensors::{Sample, Sampler};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{LazyLock, mpsc};
use std::time::{Duration, Instant};

const TITLE: &str = "Libre Panel 1.0 Widget Version";
const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION_MAJOR"),
    ".",
    env!("CARGO_PKG_VERSION_MINOR")
);
const ICON: &[u8] = include_bytes!("../widget.png");

static GERMAN: LazyLock<bool> = LazyLock::new(german);

fn tr<'a>(de: &'a str, en: &'a str) -> &'a str {
    if *GERMAN { de } else { en }
}

fn german() -> bool {
    let locale = ["LC_ALL", "LANGUAGE", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|v| !v.is_empty());
    locale
        .as_deref()
        .and_then(|v| v.split(['_', '-', '.', ':', '@']).next())
        .is_some_and(|lang| lang.eq_ignore_ascii_case("de"))
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
enum Layout {
    #[default]
    Monitor,
    Panorama,
    Compact,
    Custom,
    Editor,
}

impl Layout {
    // Keep the 0.40 indices stable. The editor is transient.
    const ALL: [Self; 4] = [Self::Monitor, Self::Panorama, Self::Compact, Self::Custom];

    fn size(self, board: &frame::Board) -> egui::Vec2 {
        match self {
            Self::Monitor => egui::vec2(1080., 360.),
            Self::Panorama => egui::vec2(1410., 360.),
            Self::Compact => egui::vec2(876., 80.),
            Self::Custom if board.toolbar().vertical() => egui::vec2(
                board.width() + 32. + frame::RAIL_WIDTH,
                (board.height() + 28.).max(frame::RAIL_MIN_HEIGHT),
            ),
            Self::Custom => egui::vec2(board.width() + 32., board.height() + 76.),
            Self::Editor => egui::vec2(1080., 618.),
        }
    }

    fn limit_zoom(self, percent: i64) -> i32 {
        percent.clamp(
            match self {
                Self::Compact => 50,
                Self::Editor => 80,
                _ => 25,
            },
            300,
        ) as i32
    }

    fn label(self) -> &'static str {
        match self {
            Self::Monitor => "Monitor",
            Self::Panorama => "Panorama",
            Self::Compact => tr("Kompakt", "Compact"),
            Self::Custom => tr("Eigenes", "Custom"),
            Self::Editor => tr("Layout-Editor", "Layout editor"),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Layout(Layout),
    SwitchSide,
    Edit,
    SaveBoard,
    Zoom(i32),
    SetZoom(i32),
    Opacity,
    Pin,
    About,
    Themes,
    Choose(&'static str),
    Close,
}

#[derive(Clone, PartialEq)]
struct Settings {
    layout: Layout,
    expanded: Layout,
    calendar_right: bool,
    board: frame::Board,
    theme: &'static str,
    zoom: i32,
    compact_zoom: i32,
    custom_zoom: i32,
    editor_zoom: i32,
    opacity: u8,
    pinned: bool,
    position: Option<Position>,
}

impl Settings {
    fn file() -> Option<PathBuf> {
        let home = || std::env::var_os("HOME").map(PathBuf::from);
        #[cfg(target_os = "linux")]
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| home().map(|h| h.join(".config")))?;
        config
            .is_absolute()
            .then(|| config.join("libre-panel-widget/settings.json"))
    }

    fn load() -> Self {
        let json: serde_json::Value = Self::file()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Self::from_json(&json)
    }

    fn from_json(json: &serde_json::Value) -> Self {
        let zoom = json["zoom"].as_i64().unwrap_or(100);
        let position = Position::from_json(json);
        let layout = Layout::ALL
            .get(json["layout"].as_u64().unwrap_or(0) as usize)
            .copied()
            .unwrap_or_default();
        let expanded = if layout == Layout::Compact {
            Layout::ALL
                .get(json["expanded"].as_u64().unwrap_or(0) as usize)
                .copied()
                .filter(|&v| v != Layout::Compact)
                .unwrap_or_default()
        } else {
            layout
        };
        Self {
            layout,
            expanded,
            calendar_right: json["calendar_right"].as_bool().unwrap_or(false),
            board: frame::Board::from_json(&json["board"]).unwrap_or_default(),
            zoom: Layout::Monitor.limit_zoom(zoom),
            compact_zoom: Layout::Compact.limit_zoom(json["compact_zoom"].as_i64().unwrap_or(zoom)),
            editor_zoom: Layout::Editor
                .limit_zoom(json["editor_zoom"].as_i64().unwrap_or(zoom.max(100))),
            custom_zoom: Layout::Custom.limit_zoom(json["custom_zoom"].as_i64().unwrap_or(zoom)),
            theme: themes::get(json["theme"].as_str().unwrap_or_default()).key,
            opacity: json["opacity"].as_u64().unwrap_or(100).clamp(55, 100) as u8,
            pinned: json["pinned"].as_bool().unwrap_or_default(),
            position,
        }
    }

    fn zoom_for(&self, layout: Layout) -> i32 {
        if layout == Layout::Editor {
            self.editor_zoom
        } else if layout == Layout::Compact {
            self.compact_zoom
        } else if layout == Layout::Custom {
            self.custom_zoom
        } else {
            self.zoom
        }
    }

    fn set_zoom(&mut self, layout: Layout, percent: i32) {
        let value = layout.limit_zoom(i64::from(percent));
        if layout == Layout::Editor {
            self.editor_zoom = value;
        } else if layout == Layout::Compact {
            self.compact_zoom = value;
        } else if layout == Layout::Custom {
            self.custom_zoom = value;
        } else {
            self.zoom = value;
        }
    }

    // Spend spare length on readable controls before shrinking them along
    // with an unusually wide or tall grid.
    fn toolbar_factor(&self) -> f32 {
        let size = Layout::Custom.size(&self.board);
        let room = if self.board.toolbar().vertical() {
            size.y / frame::RAIL_MIN_HEIGHT
        } else {
            size.x / 1080.
        };
        if room < 1.1 {
            1.
        } else {
            (85. / self.custom_zoom as f32).clamp(1., room)
        }
    }

    fn design_size(&self, layout: Layout) -> egui::Vec2 {
        let mut size = layout.size(&self.board);
        if layout == Layout::Custom {
            let extra = self.toolbar_factor() - 1.;
            if self.board.toolbar().vertical() {
                size.x += frame::RAIL_WIDTH * extra
            } else {
                size.y += 60. * extra
            }
        }
        size
    }

    fn size_for(&self, layout: Layout) -> egui::Vec2 {
        (self.design_size(layout) * (self.zoom_for(layout) as f32 / 100.)).round()
    }

    fn fit_screen(&mut self, layout: Layout, screen: Option<egui::Vec2>) {
        if let Some(s) = screen.filter(|s| s.is_finite() && s.x > 0. && s.y > 0.) {
            let size = layout.size(&self.board);
            let available = (s.x / size.x).min((s.y - 40.).max(1.) / size.y);
            let fit = (available * 98.).floor() as i32;
            if self.zoom_for(layout) > fit {
                self.set_zoom(layout, fit);
            }
            if layout == Layout::Custom {
                let min = layout.limit_zoom(0);
                while self.custom_zoom > min {
                    let size = self.size_for(layout);
                    if size.x <= s.x && size.y <= s.y - 40. {
                        break;
                    }
                    self.custom_zoom -= 1;
                }
            }
        }
    }

    fn set_board(&mut self, board: frame::Board) {
        if Layout::Custom.size(&board) != Layout::Custom.size(&self.board) {
            self.custom_zoom = self.custom_zoom.max(self.zoom);
        }
        self.board = board;
        self.layout = Layout::Custom;
        self.expanded = Layout::Custom;
    }

    fn save(&self) -> std::io::Result<()> {
        let Some(file) = Self::file() else {
            return Ok(());
        };
        let json = serde_json::json!({
            "theme":self.theme, "layout": self.layout as u8, "zoom": self.zoom,
            "position": self.position.map(|p| p.points), "position_scale": self.position.and_then(|p| p.scale),
            "compact_zoom": self.compact_zoom, "opacity": self.opacity, "pinned": self.pinned,
            "custom_zoom": self.custom_zoom, "editor_zoom": self.editor_zoom,
            "expanded":self.expanded as u8,"calendar_right":self.calendar_right,"board":self.board.to_json()
        });
        std::fs::create_dir_all(file.parent().unwrap())?;
        let temp = file.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&temp, json.to_string())?;
        std::fs::rename(temp, file)
    }
}

struct Panel {
    settings: Settings,
    editor: Option<frame::Editor>,
    about: bool,
    choosing: bool,
    sheet: egui::TextureHandle,
    art: egui::TextureHandle,
    samples: VecDeque<Sample>,
    feed: mpsc::Receiver<Sample>,
    updated: Instant,
    mapped: bool,
    opened: Instant,
    dirty_since: Option<Instant>,
}

impl Panel {
    fn new(ctx: &Context, settings: Settings) -> Self {
        let mut fonts = FontDefinitions::default();
        for (name, family, bytes) in [
            (
                "Barlow",
                FontFamily::Proportional,
                include_bytes!("../data/fonts/Barlow-SemiBold.ttf").as_slice(),
            ),
            (
                "JetBrains",
                FontFamily::Monospace,
                include_bytes!("../data/fonts/JetBrainsMono-Medium.ttf").as_slice(),
            ),
        ] {
            fonts
                .font_data
                .insert(name.into(), FontData::from_static(bytes).into());
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, name.into());
        }
        ctx.set_fonts(fonts);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let art = themes::get(settings.theme).load(ctx);
        let (sender, feed) = mpsc::sync_channel(2);
        let repaint = ctx.clone();
        std::thread::spawn(move || {
            let mut reader = Sampler::new();
            std::thread::sleep(Duration::from_millis(300));
            loop {
                let next = Instant::now() + sensors::PERIOD;
                if sender.send(reader.read()).is_err() {
                    break;
                }
                repaint.request_repaint();
                std::thread::sleep(next.saturating_duration_since(Instant::now()));
            }
        });
        Self {
            settings,
            editor: None,
            art,
            about: false,
            choosing: false,
            sheet: themes::sheet(ctx),
            feed,
            samples: VecDeque::new(),
            updated: Instant::now(),
            mapped: false,
            opened: Instant::now(),
            dirty_since: None,
        }
    }

    fn layout(&self) -> Layout {
        if self.editor.is_some() {
            Layout::Editor
        } else if self.about || self.choosing {
            Layout::Monitor
        } else {
            self.settings.layout
        }
    }

    fn apply_level(&self, ctx: &Context) {
        ctx.send_viewport_cmd(View::WindowLevel(if self.settings.pinned {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        }));
    }

    fn action(&mut self, ctx: &Context, action: Action, frame: &eframe::Frame) {
        let before = self.layout();
        let zoom = self.settings.zoom_for(before);
        match action {
            Action::Layout(layout) => {
                self.settings.layout = layout;
                if layout != Layout::Compact {
                    self.settings.expanded = layout;
                }
                self.choosing = false;
                self.about = false;
            }
            Action::SwitchSide => self.settings.calendar_right = !self.settings.calendar_right,
            Action::Edit => self.editor = Some(frame::Editor::new(&self.settings.board)),
            Action::Close if self.editor.is_some() => self.editor = None,
            Action::SaveBoard => {
                if let Some(editor) = self.editor.take() {
                    if editor.draft.tiles.is_empty() {
                        self.editor = Some(editor);
                        return;
                    }
                    self.settings.set_board(editor.draft);
                }
            }
            Action::Zoom(delta) => self.settings.set_zoom(before, zoom + delta),
            Action::SetZoom(percent) => self.settings.set_zoom(before, percent),
            Action::Pin => {
                self.settings.pinned = !self.settings.pinned;
                self.apply_level(ctx);
            }
            Action::Opacity => {
                self.settings.opacity = match self.settings.opacity {
                    100 => 85,
                    85 => 70,
                    70 => 55,
                    _ => 100,
                };
            }
            Action::About => {
                self.choosing = false;
                self.about = !self.about;
            }
            Action::Themes => {
                self.about = false;
                self.choosing = !self.choosing;
            }
            Action::Choose(key) => {
                if self.settings.theme != key {
                    self.art = themes::get(key).load(ctx);
                    self.settings.theme = key;
                }
                self.choosing = false;
            }
            Action::Close if self.choosing => self.choosing = false,
            Action::Close if self.about => self.about = false,
            Action::Close => ctx.send_viewport_cmd(View::Close),
        }
        let layout = self.layout();
        if before != layout || zoom != self.settings.zoom_for(layout) {
            if before != layout {
                self.settings
                    .fit_screen(layout, ctx.input(|i| i.viewport().monitor_size));
            }
            let size = self.settings.size_for(layout);
            if before != layout
                && let Some(window) = frame.winit_window()
            {
                position::fit_layout(window, size);
            }
            ctx.send_viewport_cmd(View::InnerSize(size));
        }
        self.dirty_since = Some(Instant::now());
        ctx.request_repaint();
    }

    fn persist(&mut self) {
        if self.dirty_since.take().is_some()
            && let Err(err) = self.settings.save()
        {
            eprintln!("Widget settings: {err}");
        }
    }
}

impl eframe::App for Panel {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }

    fn logic(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        while let Ok(sample) = self.feed.try_recv() {
            if self.samples.len() >= 60 {
                self.samples.pop_front();
            }
            self.samples.push_back(sample);
            self.updated = Instant::now();
        }
        if self.updated.elapsed() > Duration::from_secs(4) {
            self.samples.clear();
        }
        if !self.mapped {
            let wait = Duration::from_millis(200).saturating_sub(self.opened.elapsed());
            if wait.is_zero() {
                self.apply_level(ctx);
                self.mapped = true;
                let layout = self.layout();
                let initial = self.settings.size_for(layout);
                self.settings
                    .fit_screen(layout, ctx.input(|i| i.viewport().monitor_size));
                let size = self.settings.size_for(layout);
                if size != initial {
                    if let Some(window) = frame.winit_window() {
                        position::fit_layout(window, size);
                    }
                    ctx.send_viewport_cmd(View::InnerSize(size));
                    self.dirty_since = Some(Instant::now());
                }
                // Some X11 window managers override the position on first show.
                if size == initial
                    && let (Some(pos), Some(window)) =
                        (self.settings.position, frame.winit_window())
                    && ctx.input(Position::capture).is_some_and(|p| p != pos)
                    && !ctx.input(|i| i.pointer.any_down())
                {
                    pos.restore(window, self.settings.size_for(self.layout()));
                }
                ctx.request_repaint();
            } else {
                ctx.request_repaint_after(wait);
            }
        } else if let Some(pos) = ctx.input(Position::capture)
            && self.settings.position != Some(pos)
        {
            self.settings.position = Some(pos);
            self.dirty_since = Some(Instant::now());
        }
        if let Some(since) = self.dirty_since {
            let cpu = self.samples.back().and_then(|sample| sample.load[0]);
            let wait = position::save_delay(cpu).saturating_sub(since.elapsed());
            if wait.is_zero() {
                self.persist();
            } else {
                ctx.request_repaint_after(wait);
            }
        }
        ctx.request_repaint_after(sensors::PERIOD);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let key = ui.input(|i| {
            if let Some(editor) = &self.editor {
                if editor.handling_pointer(i) {
                    None
                } else if i.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::Key {
                            key: Key::Escape,
                            pressed: true,
                            repeat: false,
                            ..
                        }
                    )
                }) {
                    Some(Action::Close)
                } else if i.key_pressed(Key::Enter) {
                    Some(Action::SaveBoard)
                } else {
                    None
                }
            } else if i.key_pressed(Key::E) && !self.about && !self.choosing {
                Some(Action::Edit)
            } else if i.key_pressed(Key::K) && self.layout() == Layout::Panorama {
                Some(Action::SwitchSide)
            } else if i.key_pressed(Key::T) {
                Some(Action::Themes)
            } else if i.key_pressed(Key::Escape) && (self.about || self.choosing) {
                Some(Action::Close)
            } else if i.key_pressed(Key::M) {
                Some(Action::Layout(if self.layout() == Layout::Compact {
                    self.settings.expanded
                } else {
                    Layout::Compact
                }))
            } else if i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals) {
                Some(Action::Zoom(10))
            } else if i.key_pressed(Key::Minus) {
                Some(Action::Zoom(-10))
            } else if i.key_pressed(Key::Num0) {
                Some(Action::SetZoom(100))
            } else {
                None
            }
        });
        let action = instruments::draw(ui, self, Local::now());
        if let Some(action) = key.or(action) {
            self.action(ui.ctx(), action, frame);
        }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.persist();
    }
}

fn main() -> eframe::Result {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("{TITLE} {VERSION}");
        return Ok(());
    }
    if std::env::args().nth(1).as_deref() == Some("--sample") {
        // Opt-in diagnostics with no device, user or network identifiers.
        let mut sampler = Sampler::new();
        sampler.read();
        std::thread::sleep(sensors::PERIOD * 2);
        let data = sampler.read();
        let report = serde_json::json!({
            "version": VERSION, "language":tr("de","en"),
            "cpu_percent":data.load[0], "gpu_percent":data.load[1],
            "cpu_c":data.temp[0], "gpu_c":data.temp[1],
            "rx_bytes_per_s":data.network[0], "tx_bytes_per_s":data.network[1],
        });
        println!("{report}");
        return Ok(());
    }
    let settings = Settings::load();
    let viewport = egui::ViewportBuilder::default()
        .with_title(TITLE)
        .with_app_id("libre-panel-widget")
        .with_decorations(false)
        .with_resizable(false)
        .with_transparent(true)
        .with_icon(eframe::icon_data::from_png_bytes(ICON).expect("embedded icon"))
        .with_inner_size(settings.size_for(settings.layout));
    let options = eframe::NativeOptions {
        viewport,
        persist_window: false,
        #[cfg(target_os = "linux")]
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::x11::EventLoopBuilderExtX11;
            if std::env::var_os("DISPLAY").is_some() {
                builder.with_x11();
            }
        })),
        ..Default::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(move |cc| {
            if let (Some(pos), Some(window)) = (settings.position, cc.winit_window()) {
                pos.restore(window, settings.size_for(settings.layout));
            }
            Ok(Box::new(Panel::new(&cc.egui_ctx, settings)))
        }),
    )
}

#[cfg(test)]
mod zoom_tests {
    use super::*;
    #[test]
    fn old_preferences_and_independent_sizes() {
        let mut settings = Settings::from_json(&serde_json::json!({"zoom": 130}));
        assert_eq!(settings.zoom_for(Layout::Compact), 130);
        settings.set_zoom(Layout::Compact, 75);
        assert_eq!(settings.size_for(Layout::Compact), egui::vec2(657., 60.));
        assert_eq!(settings.zoom_for(Layout::Panorama), 130);
        settings.set_zoom(Layout::Panorama, 110);
        assert_eq!(settings.size_for(Layout::Monitor), egui::vec2(1188., 396.));
        assert_eq!(settings.zoom_for(Layout::Compact), 75);
    }

    #[test]
    fn full_toolbar_and_readable_editor_at_small_zoom() {
        let mut settings = Settings::from_json(&serde_json::json!({"zoom":57,"layout":1}));
        assert_eq!(settings.zoom_for(Layout::Editor), 100);
        settings.set_zoom(Layout::Editor, 115);
        assert_eq!(settings.zoom_for(Layout::Panorama), 57);
        for cols in 1..=16 {
            for rows in 1..=16 {
                let mut b = frame::Board::default().resized(cols, rows);
                for edge in frame::Edge::ALL {
                    b.edge = edge;
                    let size = Layout::Custom.size(&b);
                    if b.toolbar().vertical() {
                        assert!(
                            size.y >= frame::RAIL_MIN_HEIGHT
                                && size.x >= b.width() + frame::RAIL_WIDTH
                        );
                    } else {
                        assert!(size.x >= 1080.);
                    }
                    assert_eq!(frame::Board::from_json(&b.to_json()), Some(b.clone()));
                }
            }
        }
    }
    #[test]
    fn sixteen_columns_fit_the_monitor_without_shrinking_the_editor() {
        let mut settings = Settings::from_json(&serde_json::json!({"zoom":110}));
        let board = frame::Board::preset(1).resized(16, 1);
        settings.set_board(board);
        settings.fit_screen(Layout::Custom, Some(egui::vec2(3840., 2160.)));
        assert_eq!(settings.board.cols, 16);
        assert!(settings.size_for(Layout::Custom).x <= 3840.);
        assert_eq!(settings.zoom_for(Layout::Editor), 110);
        assert_eq!(settings.zoom_for(Layout::Monitor), 110);
    }

    #[test]
    fn layouts_fit_standard_desktops() {
        for screen in [
            egui::vec2(1280., 720.),
            egui::vec2(1366., 768.),
            egui::vec2(1920., 1080.),
        ] {
            for layout in [Layout::Editor, Layout::Panorama, Layout::Custom] {
                let mut s = Settings::from_json(&serde_json::json!({"zoom":175}));
                s.set_board(frame::Board::default().resized(16, 16));
                s.fit_screen(layout, Some(screen));
                let size = s.size_for(layout);
                assert!(size.x <= screen.x && size.y <= screen.y - 40.);
            }
        }
    }
    #[test]
    fn clamp_stored_and_interactive_zoom() {
        let mut settings =
            Settings::from_json(&serde_json::json!({"zoom": -10, "compact_zoom": 850}));
        assert_eq!(settings.zoom, 25);
        assert_eq!(settings.compact_zoom, 300);
        settings.set_zoom(Layout::Compact, 1);
        settings.set_zoom(Layout::Monitor, 400);
        assert_eq!(settings.compact_zoom, 50);
        assert_eq!(settings.zoom, 300);
    }
}
