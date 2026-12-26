use crate::themes;
use crate::{Action, GERMAN, Layout, Panel, Sample, TITLE, VERSION, tr};
use chrono::{DateTime, Datelike, Local, NaiveDate};
use eframe::egui::{
    self, Align2, Color32 as Color, FontId, Mesh, Painter, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, ViewportCommand, pos2, vec2,
};

const INK: Color = Color::from_rgb(8, 15, 27);
const TEXT: Color = Color::from_rgb(239, 247, 255);
const SOFT: Color = Color::from_rgb(206, 214, 225);
const RULE: Color = Color::from_rgb(58, 68, 84);
const MIDDLE: Align2 = Align2::CENTER_CENTER;
const LEFT: Align2 = Align2::LEFT_CENTER;
const RIGHT: Align2 = Align2::RIGHT_CENTER;

fn decimal(value: f64) -> String {
    let v = format!("{value:.1}");
    if *GERMAN { v.replace('.', ",") } else { v }
}

fn rate(value: Option<f64>) -> (String, &'static str) {
    let Some(mut value) = value.filter(|v| v.is_finite() && *v >= 0.) else {
        return ("—".into(), "");
    };
    let units = ["B/s", "KB/s", "MB/s", "GB/s", "TB/s"];
    let mut n = 0;
    while value >= 1000. && n + 1 < units.len() {
        n += 1;
        value /= 1000.;
    }
    let text = if value >= 100. || n == 0 {
        format!("{value:.0}")
    } else {
        decimal(value)
    };
    (text, units[n])
}

fn number(value: Option<f64>) -> String {
    value.map_or_else(|| "—".into(), |v| format!("{v:.0}"))
}

fn drag_percent(layout: Layout, start: i32, delta: Vec2, corner: bool) -> i32 {
    let size = layout.size();
    // Project the corner motion onto the diagonal to preserve the aspect ratio.
    let fraction = if corner {
        delta.dot(size) / size.length_sq()
    } else {
        delta.x / size.x
    };
    layout.limit_zoom(i64::from(start) + (100. * fraction).round() as i64)
}

struct Canvas<'a> {
    ui: &'a Ui,
    p: Painter,
    origin: Pos2,
    scale: f32,
    theme: &'static themes::Theme,
    accents: [Color; 2],
}

impl Canvas<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.at(x, y), vec2(w, h) * self.scale)
    }
    fn line(&self, points: &[(f32, f32)], width: f32, color: Color) {
        self.p.add(Shape::line(
            points.iter().map(|&(x, y)| self.at(x, y)).collect(),
            Stroke::new(width * self.scale, color),
        ));
    }
    fn text(
        &self,
        pos: (f32, f32),
        align: Align2,
        size: f32,
        color: Color,
        text: impl ToString,
    ) -> Rect {
        self.p.text(
            self.at(pos.0, pos.1),
            align,
            text,
            FontId::proportional(size * self.scale),
            color,
        )
    }
    fn fill(&self, r: Rect, radius: f32, color: Color) {
        self.p.rect_filled(r, radius * self.scale, color);
    }
    fn wallpaper(&self, panel: &Panel, r: Rect, strength: f32) {
        let art = &panel.art;
        let extent = (art.aspect_ratio() / r.aspect_ratio()).min(1.);
        let top = (self.theme.focus - extent * 0.5).clamp(0., 1. - extent);
        let uv = Rect::from_min_size(pos2(0., top), vec2(1., extent));
        egui::Image::from_texture(art)
            .uv(uv)
            .corner_radius(17. * self.scale)
            .tint(Color::WHITE.gamma_multiply(strength))
            .paint_at(self.ui, r);
    }

    fn glass(&self, r: Rect, radius: f32, tint: Color, selected: bool) {
        let curve = radius * self.scale;
        // Dark base, a soft coloured reflection and a bright upper bevel.
        self.fill(
            r.translate(vec2(0., 2.5 * self.scale)),
            radius,
            Color::from_black_alpha(65),
        );
        self.fill(r, radius, tint);
        if selected {
            for n in 1..=4 {
                self.p.rect_stroke(
                    r.expand(n as f32 * self.scale),
                    curve,
                    Stroke::new(self.scale, self.accents[0].gamma_multiply(0.13 / n as f32)),
                    StrokeKind::Middle,
                );
            }
        }
        let rim = if selected {
            self.accents[0].gamma_multiply(0.74)
        } else {
            Color::from_white_alpha(49)
        };
        self.p.rect_stroke(
            r,
            curve,
            Stroke::new(1.0 * self.scale, rim),
            StrokeKind::Inside,
        );
        let top = self.p.with_clip_rect(Rect::from_min_max(
            r.min,
            pos2(r.right(), r.top() + 7. * self.scale),
        ));
        for i in 0..5 {
            let inner = r.shrink(i as f32 * self.scale);
            top.rect_stroke(
                inner,
                (curve - i as f32 * self.scale).max(0.),
                Stroke::new(self.scale, Color::from_white_alpha([63, 24, 14, 9, 5][i])),
                StrokeKind::Inside,
            );
        }
    }

    fn button(&self, r: Rect, label: &str, selected: bool) -> egui::Response {
        let response = self
            .ui
            .interact(r, self.ui.scope_id().with(label), Sense::click())
            .on_hover_text(label);
        let tint = if selected {
            self.theme.main.gamma_multiply(0.85)
        } else if response.hovered() {
            Color::from_white_alpha(47)
        } else {
            Color::from_white_alpha(12)
        };
        self.glass(
            r,
            if r.width() <= 34. * self.scale {
                16.
            } else {
                10.
            },
            tint,
            selected,
        );
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    fn zoom_control(&self, panel: &Panel, rect: Rect, corner: bool) -> Option<Action> {
        let layout = panel.layout();
        let zoom = panel.settings.zoom_for(layout);
        let (sense, cursor, tip) = if corner {
            (
                Sense::drag(),
                egui::CursorIcon::ResizeNwSe,
                tr("Zum Skalieren ziehen", "Drag to resize"),
            )
        } else {
            (
                Sense::click_and_drag(),
                egui::CursorIcon::ResizeHorizontal,
                tr(
                    "Zum Skalieren ziehen · Klick für 100 %",
                    "Drag to resize · Click for 100%",
                ),
            )
        };
        let id = self.ui.scope_id().with(("zoom", layout as u8, corner));
        let hit = self
            .ui
            .interact(rect, id, sense)
            .on_hover_cursor(cursor)
            .on_hover_text(tip);
        let active = hit.hovered() || hit.dragged();
        let color = if active { self.accents[0] } else { SOFT };
        if corner {
            let size = layout.size();
            for d in [13., 19.] {
                self.line(
                    &[(size.x - d, size.y - 6.), (size.x - 6., size.y - d)],
                    1.6,
                    color.gamma_multiply(if active { 1. } else { 0.72 }),
                );
            }
        } else {
            self.glass(
                rect,
                10.,
                Color::from_white_alpha(if active { 47 } else { 12 }),
                false,
            );
            self.p.text(
                rect.center(),
                MIDDLE,
                format!("{zoom} %"),
                FontId::proportional(15. * self.scale),
                color,
            );
            if hit.clicked() {
                return Some(Action::SetZoom(100));
            }
        }
        if hit.drag_started() {
            hit.ctx.data_mut(|d| d.insert_temp(id, zoom));
        }
        let delta = hit.total_drag_delta()?;
        let start = hit.ctx.data(|d| d.get_temp::<i32>(id))?;
        let target = drag_percent(layout, start, delta, corner);
        (target != zoom).then_some(Action::SetZoom(target))
    }

    fn gallery(&self, panel: &Panel) -> Option<Action> {
        self.text(
            (21., 29.),
            LEFT,
            23.,
            TEXT,
            tr("Thema wählen", "Choose a theme"),
        );
        self.text(
            (540., 29.),
            MIDDLE,
            17.,
            self.accents[0],
            format!("{} · {}", tr("Aktiv", "Active"), self.theme.name()),
        );
        let mut action = None;
        let extra = &themes::AURORA;
        let aurora = self.button(
            self.rect(815., 12., 126., 34.),
            extra.name(),
            self.theme.key == extra.key,
        );
        self.text((878., 29.), MIDDLE, 16., TEXT, extra.name());
        if aurora.clicked() {
            action = Some(Action::Choose(extra.key));
        }
        let label = tr("Zurück", "Back");
        if self
            .button(self.rect(954., 12., 106., 34.), label, false)
            .clicked()
        {
            action = Some(Action::Themes);
        }
        self.text((1007., 29.), MIDDLE, 16., TEXT, label);
        for (i, t) in themes::GLASS.iter().enumerate() {
            let col = (i % 4) as f32;
            let row = (i / 4) as f32;
            let x = 20. + 263. * col;
            let y = 58. + 73. * row;
            let r = self.rect(x, y, 251., 62.);
            let uv = Rect::from_min_size(pos2(col * 0.25, row * 0.25 + 0.048), vec2(0.25, 0.154));
            let hit = self
                .ui
                .interact(r, self.ui.scope_id().with(t.key), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            egui::Image::from_texture(&panel.sheet)
                .uv(uv)
                .corner_radius(14. * self.scale)
                .paint_at(self.ui, r);
            self.glass(
                r,
                14.,
                Color::from_white_alpha(if hit.hovered() { 33 } else { 5 }),
                false,
            );
            if t.key == self.theme.key {
                self.p.rect_stroke(
                    r,
                    14. * self.scale,
                    Stroke::new(2.5 * self.scale, TEXT),
                    StrokeKind::Inside,
                );
            }
            self.text(
                (x + 125.5, y + 31.5),
                MIDDLE,
                19.,
                Color::from_black_alpha(200),
                t.name(),
            );
            self.text((x + 125.5, y + 30.), MIDDLE, 19., TEXT, t.name());
            if hit.clicked() {
                action = Some(Action::Choose(t.key));
            }
        }
        action
    }

    fn header(&self, panel: &Panel, sample: &Sample) -> Option<Action> {
        self.line(
            &[
                (25., 30.),
                (31., 30.),
                (35., 21.),
                (40., 40.),
                (45., 26.),
                (48., 30.),
                (55., 30.),
            ],
            2.7,
            self.accents[0],
        );
        // Fit the painted glyphs, including their side bearings. Both lines
        // share exact edges at every zoom factor, in either language.
        for (text, y, size, color) in [
            ("Libre Panel", 19., 20.5, TEXT),
            (
                tr("Inoffizielles Widget", "Unofficial Widget"),
                40.,
                if *GERMAN { 12. } else { 13. },
                self.accents[0],
            ),
        ] {
            let galley =
                self.p
                    .layout_no_wrap(text.into(), FontId::proportional(size * self.scale), color);
            let bounds = galley.mesh_bounds;
            if bounds.width() > 0. {
                let ratio = 100. * self.scale / bounds.width();
                let mut shape = egui::epaint::TextShape::new(Pos2::ZERO, galley, color);
                shape.transform(egui::emath::TSTransform::from_scaling(ratio));
                shape.pos = self.at(63., y) - shape.galley.mesh_bounds.left_center().to_vec2();
                self.p.add(shape);
            }
        }
        let mut action = None;
        let theme_label = tr("Thema ändern (T)", "Change theme (T)");
        if self
            .button(self.rect(177., 13., 139., 33.), theme_label, false)
            .clicked()
        {
            action = Some(Action::Themes);
        }
        let label = format!("{} · {}", tr("Thema", "Theme"), self.theme.name());
        self.text(
            (246.5, 29.),
            MIDDLE,
            if label.chars().count() > 16 {
                13.5
            } else {
                15.
            },
            TEXT,
            label,
        );
        if let Some((used, total)) = sample.ram_used.zip(sample.ram_total) {
            let ratio = (used / total).clamp(0., 1.) as f32;
            self.text(
                (361., 23.),
                MIDDLE,
                13.,
                SOFT,
                format!("RAM  {:.0} %", ratio * 100.),
            );
            self.fill(self.rect(330., 38., 62., 4.), 2., RULE);
            self.fill(self.rect(330., 38., 62. * ratio, 4.), 2., self.accents[0]);
        }
        for (i, layout) in Layout::ALL.iter().enumerate() {
            let x = 447. + i as f32 * 95.;
            let active = panel.settings.layout == *layout;
            let response = self.button(self.rect(x - 45., 13., 90., 33.), layout.label(), active);
            self.text(
                (x, 29.),
                MIDDLE,
                15.5,
                if active { TEXT } else { SOFT },
                layout.label(),
            );
            if response.clicked() {
                action = Some(Action::Layout(*layout));
            }
        }
        let pin = panel.settings.pinned;
        action = self
            .zoom_control(panel, self.rect(791., 13., 66., 33.), false)
            .or(action);
        let items = [
            (772., 32., tr("Verkleinern", "Zoom out"), Action::Zoom(-10)),
            (876., 32., tr("Vergrößern", "Zoom in"), Action::Zoom(10)),
            (
                915.,
                32.,
                tr("Transparenz", "Transparency"),
                Action::Opacity,
            ),
            (
                953.,
                32.,
                tr("Im Vordergrund halten", "Always on top"),
                Action::Pin,
            ),
            (995., 32., tr("Über", "About"), Action::About),
            (1045., 32., tr("Schließen", "Close"), Action::Close),
        ];
        for (x, w, tip, command) in items {
            let color = if (command == Action::Pin && pin)
                || (command == Action::Opacity && panel.settings.opacity < 100)
            {
                self.accents[0]
            } else {
                SOFT
            };
            if self
                .button(self.rect(x - w / 2., 13., w, 33.), tip, false)
                .clicked()
            {
                action = Some(command);
            }
            let y = 30.;
            let center = self.at(x, y);
            match command {
                Action::Zoom(n) => {
                    self.line(&[(x - 5., y), (x + 5., y)], 1.8, color);
                    if n > 0 {
                        self.line(&[(x, y - 5.), (x, y + 5.)], 1.8, color);
                    }
                }
                Action::Pin => {
                    self.line(
                        &[
                            (x - 5., y - 7.),
                            (x + 5., y - 7.),
                            (x + 4., y - 2.),
                            (x + 7., y + 2.),
                            (x - 7., y + 2.),
                            (x - 4., y - 2.),
                            (x - 5., y - 7.),
                        ],
                        1.5,
                        color,
                    );
                    self.line(&[(x, y + 2.), (x, y + 8.)], 1.7, color);
                }
                Action::Opacity => {
                    self.p.circle_stroke(
                        center,
                        7. * self.scale,
                        Stroke::new(1.5 * self.scale, color),
                    );
                    self.p
                        .with_clip_rect(self.rect(x - 8., y - 8., 8., 16.))
                        .circle_filled(center, 7. * self.scale, color);
                }
                Action::About => {
                    self.p.circle_stroke(
                        center,
                        8. * self.scale,
                        Stroke::new(1.5 * self.scale, color),
                    );
                    self.text((x, y - 0.7), MIDDLE, 14., color, "i");
                }
                Action::Close => {
                    self.line(&[(x - 5., y - 5.), (x + 5., y + 5.)], 1.8, color);
                    self.line(&[(x - 5., y + 5.), (x + 5., y - 5.)], 1.8, color);
                }
                Action::Layout(_) | Action::Themes | Action::Choose(_) | Action::SetZoom(_) => {
                    unreachable!()
                }
            }
        }

        action
    }

    fn graph(&self, r: Rect, values: impl Iterator<Item = Option<f64>>, color: Color, floor: f64) {
        let values: Vec<_> = values.collect();
        let top = values.iter().flatten().copied().fold(floor, f64::max);
        let step = r.width() / (values.len().max(2) - 1) as f32;
        for i in 0..=3 {
            let y = r.bottom() - r.height() * i as f32 / 3.;
            self.p.line_segment(
                [pos2(r.left(), y), pos2(r.right(), y)],
                Stroke::new(self.scale, Color::from_white_alpha(17)),
            );
        }
        let mut mesh = Mesh::default();
        let mut line = Vec::new();
        let last = values.len().saturating_sub(1);
        for (i, value) in values.iter().enumerate() {
            let Some(v) = value else {
                if line.len() > 1 {
                    self.p.add(Shape::line(
                        std::mem::take(&mut line),
                        Stroke::new(2. * self.scale, color),
                    ));
                }
                line.clear();
                continue;
            };
            let x = r.right() - (last - i) as f32 * step;
            let y = r.bottom() - r.height() * (v / top).clamp(0., 1.) as f32;
            let n = mesh.vertices.len() as u32;
            mesh.colored_vertex(pos2(x, y), color.gamma_multiply(0.38));
            mesh.colored_vertex(
                pos2(x, r.bottom() + 2. * self.scale),
                color.gamma_multiply(0.01),
            );
            if !line.is_empty() {
                mesh.add_triangle(n - 2, n - 1, n);
                mesh.add_triangle(n, n - 1, n + 1);
            }
            line.push(pos2(x, y));
        }
        if !mesh.indices.is_empty() {
            self.p.add(Shape::mesh(mesh));
        }
        if let Some(&end) = line.last() {
            self.p
                .circle_filled(end, 6. * self.scale, color.gamma_multiply(0.20));
            self.p.circle_filled(end, 3. * self.scale, color);
        }
        if line.len() > 1 {
            self.p.add(Shape::line(
                line.clone(),
                Stroke::new(5. * self.scale, color.gamma_multiply(0.13)),
            ));
            self.p
                .add(Shape::line(line, Stroke::new(1.9 * self.scale, color)));
        }
    }

    fn gauge(&self, panel: &Panel, sample: &Sample, index: usize, x: f32) {
        let color = self.accents[index];
        let value = sample.load[index];
        let center = self.at(x, 177.);
        let at = |fraction: f32, radius: f32| {
            center + Vec2::angled((132. + 276. * fraction).to_radians()) * (radius * self.scale)
        };
        let arc = |fraction: f32, radius: f32, width: f32, shade: Color| {
            let n = (120. * fraction).ceil().max(2.) as u32;
            let points = (0..=n)
                .map(|i| at(fraction * i as f32 / n as f32, radius))
                .collect();
            self.p
                .add(Shape::line(points, Stroke::new(width * self.scale, shade)));
        };
        for radius in (4..=23).rev() {
            self.p.circle_filled(
                center,
                radius as f32 * 4. * self.scale,
                color.gamma_multiply(0.006),
            );
        }
        let fraction = value.unwrap_or(0.).clamp(0., 100.) as f32 / 100.;
        for tick in 0..=60 {
            let f = tick as f32 / 60.;
            let major = tick % 5 == 0;
            let ink = if f <= fraction && value.is_some() {
                color
            } else if major {
                SOFT
            } else {
                Color::from_rgb(65, 84, 108)
            };
            self.p.line_segment(
                [at(f, 94.), at(f, if major { 102. } else { 98. })],
                Stroke::new(self.scale * if major { 1.8 } else { 1. }, ink),
            );
        }
        arc(1., 82., 11., Color::from_rgb(32, 47, 66));
        arc(1., 70., 1., color.gamma_multiply(0.24));
        if value.is_some() {
            for (width, alpha) in [(25., 0.04), (18., 0.12), (14., 0.2), (10., 1.)] {
                arc(fraction, 82., width, color.gamma_multiply(alpha));
            }
            self.p.circle_filled(at(0., 82.), 5. * self.scale, color);
            let end = at(fraction, 82.);
            self.p.circle_filled(end, 6. * self.scale, color);
            self.p.circle_filled(end, 3. * self.scale, TEXT);
        }
        self.text((x, 140.), MIDDLE, 20., color, ["CPU", "GPU"][index]);
        let reading = number(value);
        let offset = if value.is_some() { 11. } else { 0. };
        let shown = self.text((x - offset, 180.), MIDDLE, 54., TEXT, reading);
        if value.is_some() {
            self.text(
                ((shown.right() - self.origin.x) / self.scale + 2., 188.),
                LEFT,
                22.,
                SOFT,
                "%",
            );
        }
        let temp = sample.temp[index];
        let ink = if temp.is_some_and(|t| t >= 85.) {
            Color::from_rgb(255, 172, 99)
        } else {
            color
        };
        if temp.is_none() {
            self.ui
                .interact(
                    self.rect(x - 48., 213., 96., 38.),
                    self.ui.scope_id().with(("temp", index)),
                    Sense::hover(),
                )
                .on_hover_text(tr(
                    "Kein Temperatursensor verfügbar",
                    "Temperature sensor unavailable",
                ));
        }
        let start = x - 38.;
        self.p
            .circle_filled(self.at(start, 237.), 3.8 * self.scale, ink);
        self.line(&[(start, 237.), (start, 223.)], 3.2, ink);
        self.line(&[(start + 4., 225.), (start + 7., 225.)], 1.3, ink);
        self.line(&[(start + 4., 230.), (start + 6., 230.)], 1.3, ink);
        self.text(
            (x + 9., 231.),
            MIDDLE,
            26.,
            TEXT,
            format!("{} °C", number(temp)),
        );
        self.graph(
            self.rect(x - 105., 286., 210., 48.),
            panel.samples.iter().map(|v| v.load[index]),
            color,
            25.,
        );
    }

    fn network(&self, panel: &Panel, sample: &Sample) {
        for (i, color) in self.accents.into_iter().enumerate() {
            let y = 104. + i as f32 * 140.;
            let sign = if i == 0 { 1. } else { -1. };
            let x = 600.;
            self.p
                .circle_filled(self.at(x, y), 16. * self.scale, color.gamma_multiply(0.12));
            self.line(&[(x, y - 7. * sign), (x, y + 7. * sign)], 2., color);
            self.line(
                &[(x - 6., y + sign), (x, y + 7. * sign), (x + 6., y + sign)],
                2.,
                color,
            );
            self.text((628., y - 1.), LEFT, 19., TEXT, ["Download", "Upload"][i]);
            let (n, unit) = rate(sample.network[i]);
            self.text((976., y - 3.), RIGHT, 36., TEXT, n);
            self.text((985., y + 2.), LEFT, 17., color, unit);
            self.graph(
                self.rect(588., y + 34., 454., 54.),
                panel.samples.iter().map(|v| v.network[i]),
                color,
                1.,
            );
        }
    }
}
fn month_start(date: NaiveDate) -> i32 {
    date.with_day(1).unwrap().weekday().num_days_from_monday() as i32
}

impl Canvas<'_> {
    fn calendar(&self, panel: &Panel, now: DateTime<Local>) {
        let photo = self.rect(0., 0., 328., 360.);
        self.wallpaper(panel, photo, 1.);
        self.fill(photo, 17., Color::from_black_alpha(32));
        self.fill(
            self.rect(12., 172., 304., 176.),
            12.,
            Color::from_rgba_unmultiplied(5, 14, 30, 202),
        );
        let months = if *GERMAN {
            [
                "Januar",
                "Februar",
                "März",
                "April",
                "Mai",
                "Juni",
                "Juli",
                "August",
                "September",
                "Oktober",
                "November",
                "Dezember",
            ]
        } else {
            [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
        };
        let weekdays = if *GERMAN {
            [
                "Montag",
                "Dienstag",
                "Mittwoch",
                "Donnerstag",
                "Freitag",
                "Samstag",
                "Sonntag",
            ]
        } else {
            [
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
                "Sunday",
            ]
        };
        let day = weekdays[now.weekday().num_days_from_monday() as usize];
        let month = months[now.month0() as usize];
        let date = if *GERMAN {
            format!("{day}, {}. {month} {}", now.day(), now.year())
        } else {
            format!("{day}, {month} {}, {}", now.day(), now.year())
        };
        self.text((164., 48.), MIDDLE, 64., TEXT, now.format("%H:%M"));
        self.text((164., 92.), MIDDLE, 18., TEXT, date);
        let offset = month_start(now.date_naive());
        for (i, d) in weekdays.iter().enumerate() {
            let col = 41. + 41. * i as f32;
            self.text((col, 189.), MIDDLE, 14., self.accents[0], &d[..2]);
            for row in 0..6 {
                let n = i as i32 + 1 + row * 7 - offset;
                if n < 1 || now.date_naive().with_day(n as u32).is_none() {
                    continue;
                }
                let y = 213. + 23.5 * row as f32;
                let active = n as u32 == now.day();
                if active {
                    self.p
                        .circle_filled(self.at(col, y), 11. * self.scale, self.accents[0]);
                }
                self.text(
                    (col, y),
                    MIDDLE,
                    15.5,
                    if active {
                        INK
                    } else if i > 4 {
                        SOFT
                    } else {
                        TEXT
                    },
                    n,
                );
            }
        }
    }

    fn compact(&self, panel: &Panel, sample: &Sample) -> Option<Action> {
        for (i, x) in [20., 205., 391., 568.].into_iter().enumerate() {
            if i > 0 {
                self.line(&[(x - 18., 15.), (x - 18., 65.)], 1., RULE);
            }
            let color = self.accents[i % 2];
            self.text(
                (x, 21.),
                LEFT,
                15.,
                color,
                ["CPU", "GPU", "Download", "Upload"][i],
            );
            if i < 2 {
                self.text(
                    (x, 50.),
                    LEFT,
                    27.,
                    TEXT,
                    format!("{} %", number(sample.load[i])),
                );
                self.text(
                    (x + 146., 51.),
                    RIGHT,
                    22.,
                    SOFT,
                    format!("{} °C", number(sample.temp[i])),
                );
            } else {
                let (v, unit) = rate(sample.network[i - 2]);
                self.text((x, 50.), LEFT, 27., TEXT, format!("{v} {unit}"));
            }
        }
        let expand = self.button(
            self.rect(818., 19., 42., 42.),
            tr("Ausklappen (M)", "Expand (M)"),
            true,
        );
        self.line(
            &[(830., 37.), (839., 46.), (848., 37.)],
            2.,
            self.accents[0],
        );
        let zoom = self.zoom_control(panel, self.rect(732., 19., 76., 42.), false);
        expand
            .clicked()
            .then_some(Action::Layout(Layout::Monitor))
            .or(zoom)
    }

    fn about(&self, panel: &Panel) -> Option<Action> {
        self.wallpaper(panel, self.rect(0., 0., 314., 360.), 1.);
        self.glass(
            self.rect(14., 178., 286., 168.),
            14.,
            Color::from_rgba_unmultiplied(5, 12, 24, 222),
            false,
        );
        self.text(
            (30., 199.),
            LEFT,
            17.,
            self.accents[0],
            tr("Bildnachweise · Weltraum", "Space photography"),
        );
        self.text(
            (30., 225.),
            LEFT,
            15.5,
            TEXT,
            tr("Erde und Milchstraße", "Earth and Milky Way"),
        );
        self.text((30., 245.), LEFT, 14.5, SOFT, "NASA  ·  Artemis II");
        self.line(&[(30., 263.), (284., 263.)], 1., RULE);
        self.text(
            (30., 281.),
            LEFT,
            15.5,
            TEXT,
            tr("Rotnebel und Goldnebel", "Red Nebula and Gold Nebula"),
        );
        self.text((30., 302.), LEFT, 14.5, SOFT, "NASA/JPL-Caltech");
        self.text(
            (30., 321.),
            LEFT,
            14.5,
            SOFT,
            "University of Wisconsin  ·  Spitzer",
        );
        self.text((348., 32.), LEFT, 28., TEXT, TITLE);
        self.text(
            (348., 67.),
            LEFT,
            19.,
            self.accents[0],
            format!(
                "{} {VERSION}",
                tr("Inoffizielles Desktop-Add-on", "Unofficial desktop add-on")
            ),
        );
        self.line(&[(348., 92.), (1046., 92.)], 1., RULE);
        self.text(
            (348., 114.),
            LEFT,
            18.,
            TEXT,
            tr(
                "Wir haben den Code von Libre Panel 1.0 um ein Desktop-Widget erweitert.",
                "We extended the code of Libre Panel 1.0 with a desktop widget.",
            ),
        );
        let link = "https://github.com/syntensa/libre-panel";
        let target = self.text((348., 140.), LEFT, 18., self.accents[0], link);
        if self
            .ui
            .interact(target, self.ui.scope_id().with(link), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            self.ui.ctx().open_url(egui::OpenUrl::new_tab(link));
        }
        self.text(
            (348., 165.),
            LEFT,
            15.5,
            SOFT,
            "v1.0.0  •  fc8c08555b5a3312f7492027707815b0bd99769d  •  GPL-3.0-or-later",
        );
        self.text(
            (348., 194.),
            LEFT,
            16.5,
            TEXT,
            tr(
                "Darüber hinaus besteht keine Verbindung zum Libre-Panel-Team.",
                "We have no other connection to the Libre Panel team.",
            ),
        );
        self.text(
            (348., 217.),
            LEFT,
            16.5,
            TEXT,
            tr(
                "Vielen Dank an syntensa und alle Mitwirkenden von Libre Panel.",
                "Thank you to syntensa and all Libre Panel contributors.",
            ),
        );
        self.text(
            (348., 241.),
            LEFT,
            15.5,
            SOFT,
            tr(
                "© Libre Panel contributors  ·  Geändert am 26.12.2026",
                "© Libre Panel contributors  ·  Modified on 26 December 2026",
            ),
        );
        self.text(
            (348., 263.),
            LEFT,
            15.5,
            SOFT,
            tr(
                "Weitergabe gemäß GPLv3 oder neuer erlaubt. Ohne Gewährleistung.",
                "Redistribution permitted under GPLv3 or later. Provided without warranty.",
            ),
        );
        self.text(
            (480., 311.),
            LEFT,
            15.,
            SOFT,
            "LICENSE  ·  NOTICE.txt  ·  THIRD-PARTY.txt",
        );
        let label = tr("Zurück", "Back");
        let back = self.button(self.rect(348., 292., 110., 40.), label, true);
        self.text((403., 311.), MIDDLE, 17., self.accents[0], label);
        back.clicked().then_some(Action::About)
    }
}

pub fn draw(ui: &mut Ui, panel: &Panel, now: DateTime<Local>) -> Option<Action> {
    let area = ui.max_rect();
    let size = panel.layout().size();
    let scale = (area.width() / size.x).min(area.height() / size.y);
    if scale <= 0. {
        return None;
    }
    let drag = ui.interact(area, ui.scope_id().with("drag"), Sense::drag());
    if drag.drag_started() {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
    let theme = themes::get(panel.settings.theme);
    let mut c = Canvas {
        theme,
        accents: theme.accents(),
        ui,
        p: ui.painter().clone(),
        origin: area.center() - size * scale * 0.5,
        scale,
    };
    let frame = c.rect(0., 0., size.x, size.y);
    let opacity = f32::from(panel.settings.opacity) / 100.;
    c.wallpaper(panel, frame, opacity);
    c.fill(
        frame,
        17.,
        Color::from_black_alpha(if theme.key == "aurora" { 150 } else { 50 })
            .gamma_multiply(opacity),
    );
    c.p.rect_stroke(
        frame,
        17. * scale,
        Stroke::new(1.2 * scale, Color::from_white_alpha(49)),
        StrokeKind::Inside,
    );
    let resize = c.zoom_control(panel, c.rect(size.x - 26., size.y - 26., 26., 26.), true);
    if panel.choosing {
        return c.gallery(panel).or(resize);
    }
    let empty = Sample::default();
    let sample = panel.samples.back().unwrap_or(&empty);
    if panel.about {
        return c.about(panel).or(resize);
    }
    if panel.layout() == Layout::Compact {
        return c.compact(panel, sample).or(resize);
    }
    if panel.layout() == Layout::Panorama {
        c.calendar(panel, now);
        c.origin.x += 330. * scale;
    }
    let choice = c.header(panel, sample);
    for (x, y, w, h) in [
        (16., 62., 257., 284.),
        (282., 62., 257., 284.),
        (551., 62., 513., 136.),
        (551., 210., 513., 136.),
    ] {
        c.glass(
            c.rect(x, y, w, h),
            17.,
            Color::from_rgba_unmultiplied(12, 18, 29, 100),
            false,
        );
    }
    c.gauge(panel, sample, 0, 145.);
    c.gauge(panel, sample, 1, 411.);
    c.network(panel, sample);
    choice.or(resize)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proportional_drag_at_any_starting_size() {
        for layout in Layout::ALL {
            let size = layout.size();
            assert_eq!(drag_percent(layout, 125, size * 0.1, true), 135);
            assert_eq!(drag_percent(layout, 295, size, true), 300);
            assert_eq!(
                drag_percent(layout, 100, -size, false),
                layout.limit_zoom(0)
            );
            assert_eq!(
                drag_percent(layout, 90, vec2(-size.x * 0.2, 30.), false),
                70
            );
        }
    }
    #[test]
    fn rates_and_missing_values() {
        assert_eq!(rate(None), ("—".into(), ""));
        assert_eq!(rate(Some(0.)), ("0".into(), "B/s"));
        assert_eq!(rate(Some(1_000_000.)).1, "MB/s");
        assert_eq!(rate(Some(f64::NAN)).1, "");
        assert_eq!(rate(Some(999.)).1, "B/s");
    }
    #[test]
    fn monday_first_calendar() {
        let leap = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
        assert_eq!(month_start(leap), 3);
        assert_eq!(
            month_start(NaiveDate::from_ymd_opt(2026, 3, 31).unwrap()),
            6
        );
    }
}
