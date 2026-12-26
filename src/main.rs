mod instruments;
mod sensors;
mod themes;
use chrono::Local;
use eframe::egui::{
    self, Context, FontData, FontDefinitions, FontFamily, Key, ViewportCommand as View, WindowLevel,
};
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
}

impl Layout {
    const ALL: [Self; 3] = [Self::Monitor, Self::Panorama, Self::Compact];

    fn size(self) -> egui::Vec2 {
        match self {
            Self::Monitor => egui::vec2(1080., 360.),
            Self::Panorama => egui::vec2(1410., 360.),
            Self::Compact => egui::vec2(876., 80.),
        }
    }

    fn limit_zoom(self, percent: i64) -> i32 {
        percent.clamp(if self == Self::Compact { 50 } else { 25 }, 300) as i32
    }

    fn label(self) -> &'static str {
        match self {
            Self::Monitor => "Monitor",
            Self::Panorama => "Panorama",
            Self::Compact => tr("Kompakt", "Compact"),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Layout(Layout),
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
    theme: &'static str,
    zoom: i32,
    compact_zoom: i32,
    opacity: u8,
    pinned: bool,
    position: Option<[f32; 2]>,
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
        let position = serde_json::from_value::<[f32; 2]>(json["position"].clone())
            .ok()
            .filter(|xy| xy.iter().all(|n| n.is_finite() && n.abs() < 32000.));
        Self {
            layout: Layout::ALL
                .get(json["layout"].as_u64().unwrap_or(0) as usize)
                .copied()
                .unwrap_or_default(),
            zoom: Layout::Monitor.limit_zoom(zoom),
            compact_zoom: Layout::Compact.limit_zoom(json["compact_zoom"].as_i64().unwrap_or(zoom)),
            theme: themes::get(json["theme"].as_str().unwrap_or_default()).key,
            opacity: json["opacity"].as_u64().unwrap_or(100).clamp(55, 100) as u8,
            pinned: json["pinned"].as_bool().unwrap_or_default(),
            position,
        }
    }

    fn zoom_for(&self, layout: Layout) -> i32 {
        if layout == Layout::Compact {
            self.compact_zoom
        } else {
            self.zoom
        }
    }

    fn set_zoom(&mut self, layout: Layout, percent: i32) {
        let value = layout.limit_zoom(i64::from(percent));
        if layout == Layout::Compact {
            self.compact_zoom = value;
        } else {
            self.zoom = value;
        }
    }

    fn size_for(&self, layout: Layout) -> egui::Vec2 {
        (layout.size() * (self.zoom_for(layout) as f32 / 100.)).round()
    }

    fn save(&self) -> std::io::Result<()> {
        let Some(file) = Self::file() else {
            return Ok(());
        };
        let json = serde_json::json!({
            "theme":self.theme, "layout": self.layout as u8, "position": self.position, "zoom": self.zoom,
            "compact_zoom": self.compact_zoom, "opacity": self.opacity, "pinned": self.pinned
        });
        std::fs::create_dir_all(file.parent().unwrap())?;
        let temp = file.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&temp, json.to_string())?;
        std::fs::rename(temp, file)
    }
}

struct Panel {
    settings: Settings,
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
        if self.about || self.choosing {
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

    fn action(&mut self, ctx: &Context, action: Action) {
        let before = self.layout();
        let zoom = self.settings.zoom_for(before);
        match action {
            Action::Layout(layout) => {
                self.settings.layout = layout;
                self.choosing = false;
                self.about = false;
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
            ctx.send_viewport_cmd(View::InnerSize(self.settings.size_for(layout)));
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

    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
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
        if !self.mapped && self.opened.elapsed() > Duration::from_millis(200) {
            self.apply_level(ctx);
            self.mapped = true;
        }
        if self.mapped
            && let Some(pos) = ctx.input(|i| i.viewport().outer_rect.map(|r| r.min))
            && self.settings.position != Some([pos.x, pos.y])
            && pos.is_finite()
        {
            self.settings.position = Some([pos.x, pos.y]);
            self.dirty_since = Some(Instant::now());
        }
        if self
            .dirty_since
            .is_some_and(|t| t.elapsed() >= Duration::from_millis(400))
        {
            self.persist();
        }
        ctx.request_repaint_after(sensors::PERIOD);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let key = ui.input(|i| {
            if i.key_pressed(Key::T) {
                Some(Action::Themes)
            } else if i.key_pressed(Key::Escape) && (self.about || self.choosing) {
                Some(Action::Close)
            } else if i.key_pressed(Key::M) {
                Some(Action::Layout(if self.layout() == Layout::Compact {
                    Layout::Monitor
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
            self.action(ui.ctx(), action);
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
        println!(
            "{}",
            serde_json::json!({
                "version": VERSION, "language":tr("de","en"),
                "cpu_percent":data.load[0], "gpu_percent":data.load[1],
                "cpu_c":data.temp[0], "gpu_c":data.temp[1],
                "rx_bytes_per_s":data.network[0], "tx_bytes_per_s":data.network[1],
            })
        );
        return Ok(());
    }
    let settings = Settings::load();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(TITLE)
        .with_app_id("libre-panel-widget")
        .with_decorations(false)
        .with_resizable(false)
        .with_transparent(true)
        .with_icon(eframe::icon_data::from_png_bytes(ICON).expect("embedded icon"))
        .with_inner_size(settings.size_for(settings.layout));
    if let Some(pos) = settings.position {
        viewport = viewport.with_position(pos);
    }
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
        Box::new(move |cc| Ok(Box::new(Panel::new(&cc.egui_ctx, settings)))),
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
