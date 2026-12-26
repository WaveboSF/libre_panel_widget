//! All tile coordinates are relative to the clipped, zoomed canvas.
use super::*;
use crate::frame::{CELL_X, CELL_Y, Module, Tile};
use chrono::Timelike;

fn day_month(now: DateTime<Local>) -> String {
    let month = month_name(now);
    if *GERMAN {
        format!("{}. {month}", now.day())
    } else {
        format!("{month} {}", now.day())
    }
}

fn week_label(date: NaiveDate) -> String {
    let week = date.iso_week();
    let label = format!("{} {:02}", tr("KW", "Week"), week.week());
    if week.year() == date.year() {
        label
    } else {
        format!("{label} / {}", week.year())
    }
}

#[test]
fn week_label_distinguishes_the_iso_year_at_new_year() {
    let label = |year, month, day| week_label(NaiveDate::from_ymd_opt(year, month, day).unwrap());
    assert!(label(2021, 1, 1).ends_with("53 / 2020"));
    assert!(label(2024, 12, 30).ends_with("01 / 2025"));
    assert_eq!(label(2024, 2, 29), tr("KW 09", "Week 09"));
}

fn capacity(s: &Sample, disk: bool) -> Option<(f64, f64)> {
    let pair = if disk {
        s.disk_gib
    } else {
        s.ram_used.zip(s.ram_total)
    };
    pair.filter(|&(used, total)| total.is_finite() && total > 0. && (0.0..=total).contains(&used))
}

fn temperature_ink(value: Option<f64>) -> Color {
    if value.is_some_and(|t| t >= 85.) {
        Color::from_rgb(255, 172, 99)
    } else {
        TEXT
    }
}

impl Canvas<'_> {
    pub(super) fn tile(
        &self,
        tile: Tile,
        panel: &Panel,
        sample: &Sample,
        now: DateTime<Local>,
        w: f32,
        h: f32,
    ) {
        let module = tile.module;
        let size = vec2(w, h);
        match module {
            _ if tile.is_gauge() => {
                let gauge = Canvas {
                    origin: self.at(0., -62.),
                    p: self.p.clone(),
                    ..*self
                };
                gauge.gauge(
                    panel,
                    sample,
                    usize::from(matches!(module, Module::Gpu)),
                    w / 2.,
                );
            }
            Module::Cpu | Module::Gpu | Module::Download | Module::Upload => {
                self.activity_tile(module, panel, sample, size)
            }
            Module::Memory | Module::Storage => self.capacity_tile(module, panel, sample, size),
            Module::CpuTemp | Module::GpuTemp => self.temperature_tile(module, panel, sample, size),
            Module::Temperatures | Module::Network | Module::Loads => {
                self.comparison_tile(module, panel, sample, size);
            }
            Module::Calendar => self.month_tile(now, size),
            Module::Date => self.date_tile(now, size),
            Module::Analog => self.analog_tile(now, size),
            Module::Clock => self.clock_tile(now, size),
            Module::Uptime => self.uptime_tile(module.label(), sample.uptime_secs, size),
        }
    }

    // Keep localized dates and large capacities inside their allotted column.
    pub(super) fn tile_caption(
        &self,
        at: (f32, f32),
        width: f32,
        size: f32,
        color: Color,
        text: String,
    ) -> Rect {
        let measured =
            self.p
                .layout_no_wrap(text.clone(), FontId::proportional(size * self.scale), color);
        let fit = (width * self.scale / measured.size().x.max(1.)).min(1.);
        self.text(at, MIDDLE, size * fit, color, text)
    }

    fn date_tile(&self, now: DateTime<Local>, size: Vec2) {
        let (w, h) = (size.x, size.y);
        let tall = h > CELL_Y;
        let wide = w > CELL_X;
        let split = wide && !tall;
        let compact = !wide && !tall;
        let days = weekdays();
        let today = now.date_naive();
        let weekday = today.weekday().num_days_from_monday() as usize;
        let accent = self.accents[0];
        let week_label = week_label(today);

        let width = if split { w / 2. } else { w };
        let x = width / 2.;
        let title_size = if tall && wide { 59. } else { 36. };
        self.text(
            (x, if tall { 28. } else { 24. }),
            MIDDLE,
            if tall { 22. } else { 18. },
            accent,
            days[weekday],
        );
        self.tile_caption(
            (x, if tall { 78. } else { 63. }),
            width - 32.,
            title_size,
            TEXT,
            day_month(now),
        );
        if compact {
            self.tile_caption(
                (x, 106.),
                w - 30.,
                17.,
                SOFT,
                format!("{}  ·  {week_label}", today.year()),
            );
            return;
        }
        self.text(
            (x, if tall { 130. } else { 106. }),
            MIDDLE,
            if tall { 20. } else { 17. },
            SOFT,
            today.year(),
        );

        let (left, top) = if split {
            self.line(&[(width, 18.), (width, h - 18.)], 1., RULE);
            (width, 0.)
        } else {
            self.line(&[(18., 156.), (w - 18., 156.)], 1., RULE);
            (0., 156.)
        };
        let stride = (w - left - 30.) / 7.;
        self.text(
            ((left + w) / 2., top + 24.),
            MIDDLE,
            17.,
            accent,
            week_label,
        );
        for (i, d) in days.into_iter().enumerate() {
            let x = left + 15. + (i as f32 + 0.5) * stride;
            let offset = chrono::Duration::days(i as i64 - weekday as i64);
            let Some(date) = today.checked_add_signed(offset) else {
                continue;
            };
            self.text((x, top + 57.), MIDDLE, 14., SOFT, &d[..2]);
            let y = top + 88.;
            let ink = if i == weekday {
                self.p
                    .circle_filled(self.at(x, y), 14. * self.scale, accent);
                INK
            } else if date.month() != today.month() {
                SOFT.gamma_multiply(0.65)
            } else {
                TEXT
            };
            self.text((x, y), MIDDLE, 17., ink, date.day());
        }
    }

    fn month_tile(&self, now: DateTime<Local>, size: Vec2) {
        let (w, h) = (size.x, size.y);
        let date = now.date_naive();
        let offset = month_start(date);
        let count = i32::from(date.num_days_in_month());
        let rows = (offset + count + 6) / 7;
        let days = weekdays();
        let accent = self.accents[0];
        let wide = w > CELL_X;
        let compact = h < CELL_Y;
        let left = if wide { 194. } else { 0. };
        if wide {
            let x = left / 2.;
            self.line(&[(left, 17.), (left, h - 17.)], 1., RULE);
            self.text(
                (x, if compact { 23. } else { 63. }),
                MIDDLE,
                if compact { 17. } else { 20. },
                accent,
                days[date.weekday().num_days_from_monday() as usize],
            );
            self.text(
                (x, h / 2. - 3.),
                MIDDLE,
                if compact { 57. } else { 96. },
                TEXT,
                date.day(),
            );
            let caption = if compact {
                format!("{} {}", month_name(now), date.year())
            } else {
                week_label(date)
            };
            self.tile_caption(
                (x, if compact { 111. } else { 212. }),
                left - 20.,
                17.,
                SOFT,
                caption,
            );
        }
        if !compact || !wide {
            let y = if compact { 14. } else { 30. };
            self.text(
                (left + 18., y),
                LEFT,
                if compact { 15. } else { 21. },
                accent,
                month_name(now),
            );
            self.text(
                (w - 18., y),
                RIGHT,
                if compact { 14. } else { 18. },
                SOFT,
                date.year(),
            );
        }
        // A complete month still fits in one row of tiles, including six-week months.
        let (top, pad) = match (compact, wide) {
            (true, true) => (27., 8.),
            (true, false) => (39., 6.),
            _ => (80., 16.),
        };
        let step = (h - top - pad) / rows as f32;
        let font = (step * 0.82).min(if wide { 17. } else { 16. });
        let stride = (w - left - 30.) / 7.;
        for (i, d) in days.into_iter().enumerate() {
            let x = left + 15. + (i as f32 + 0.5) * stride;
            let (y, label_size) = if compact { (top - 9., 12.) } else { (65., 14.) };
            self.text((x, y), MIDDLE, label_size, SOFT, &d[..2]);
            for row in 0..rows {
                let day = i as i32 + 1 + row * 7 - offset;
                if !(1..=count).contains(&day) {
                    continue;
                }
                let y = top + (row as f32 + 0.5) * step;
                let ink = if day as u32 == date.day() {
                    let r = (step * 0.46).min(13.5);
                    self.fill(self.rect(x - 13.5, y - r, 27., 2. * r), r, accent);
                    INK
                } else if i > 4 {
                    self.accents[1]
                } else {
                    TEXT
                };
                self.text((x, y), MIDDLE, font, ink, day);
            }
        }
    }

    // Keep the theme's proportional face while giving changing digits fixed slots.
    fn time_digits(&self, center: (f32, f32), size: f32, ink: Color, value: &str) -> f32 {
        let advance = |c: char| if c == ':' { size * 0.35 } else { size * 0.60 };
        let mut x = center.0 - value.chars().map(advance).sum::<f32>() / 2.;
        for ch in value.chars() {
            let width = advance(ch);
            self.text((x + width / 2., center.1), MIDDLE, size, ink, ch);
            x += width;
        }
        x
    }

    fn clock_tile(&self, now: DateTime<Local>, size: Vec2) {
        let (w, h) = (size.x, size.y);
        let x = w / 2.;
        let tall = h > CELL_Y;
        let wide = w > CELL_X;
        let (y, font) = match (wide, tall) {
            (false, false) => (46., 55.),
            (true, false) => (46., 71.),
            (false, true) => (112., 64.),
            (true, true) => (115., 107.),
        };
        let accent = self.accents[0];
        let day = weekdays()[now.weekday().num_days_from_monday() as usize];
        if tall {
            self.text((x, 36.), MIDDLE, 21., accent, day);
        }
        let right = self.time_digits(
            (x - font * 0.28, y),
            font,
            TEXT,
            &now.format("%H:%M").to_string(),
        );
        self.time_digits(
            (right + font * 0.32, y - font * 0.20),
            font * 0.4,
            accent,
            &now.format("%S").to_string(),
        );
        let date = if tall {
            if *GERMAN {
                format!("{} {}", day_month(now), now.year())
            } else {
                format!("{}, {}", day_month(now), now.year())
            }
        } else {
            format!("{day}, {}", day_month(now))
        };
        self.tile_caption(
            (x, if tall { 199. } else { 94. }),
            w - 28.,
            if tall {
                22.
            } else if wide {
                19.
            } else {
                16.
            },
            SOFT,
            date,
        );
        let start = w * 0.14;
        let end = w - start;
        let tick = start + (end - start) * now.second() as f32 / 60.;
        let track = h - if tall { 38. } else { 18. };
        self.line(&[(start, track), (end, track)], 1.5, RULE);
        self.line(&[(start, track), (tick, track)], 1.5, accent);
        let point = self.at(tick, track);
        self.p
            .circle_filled(point, 6. * self.scale, accent.gamma_multiply(0.16));
        self.p.circle_filled(point, 2.6 * self.scale, accent);
    }

    fn analog_tile(&self, now: DateTime<Local>, size: Vec2) {
        let (w, h) = (size.x, size.y);
        let tall = h > CELL_Y;
        let wide = w > CELL_X;
        let stacked = tall && !wide;
        let (cx, cy, radius) = match (wide, tall) {
            (false, false) => (67., 68., 54.),
            (true, false) => (84., 68., 56.),
            (false, true) => (w / 2., 112., 97.),
            (true, true) => (136., h / 2., 111.),
        };
        let center = self.at(cx, cy);
        let radius = radius * self.scale;
        let accent = self.accents[0];
        let at = |minute: f32, fraction: f32| {
            center + Vec2::angled((minute * 6. - 90.).to_radians()) * (fraction * radius)
        };
        self.p
            .circle_filled(center, radius, Color::from_black_alpha(65));
        self.p.circle_stroke(
            center,
            radius,
            Stroke::new(self.scale, Color::from_white_alpha(55)),
        );
        for i in 0..60 {
            let (inner, weight, color) = if i % 15 == 0 {
                (0.77, 0.036, accent)
            } else if i % 5 == 0 {
                (0.82, 0.024, TEXT)
            } else {
                (0.89, 0.012, SOFT.gamma_multiply(0.52))
            };
            self.p.line_segment(
                [at(i as f32, inner), at(i as f32, 0.94)],
                Stroke::new(weight * radius, color),
            );
        }
        let second = now.second() as f32;
        let minute = now.minute() as f32 + second / 60.;
        let hour = (now.hour() % 12) as f32 * 5. + minute / 12.;
        for (value, length, width) in [(hour, 0.51, 0.067), (minute, 0.74, 0.043)] {
            self.p.line_segment(
                [center, at(value, length)],
                Stroke::new(width * radius, TEXT),
            );
        }
        self.p.line_segment(
            [at(second, -0.18), at(second, 0.84)],
            Stroke::new(0.017 * radius, accent),
        );
        self.p.circle_filled(center, 0.065 * radius, accent);
        self.p.circle_filled(center, 0.025 * radius, INK);

        let x = if stacked {
            w / 2.
        } else {
            (cx + radius / self.scale + w) / 2.
        };
        let day = weekdays()[now.weekday().num_days_from_monday() as usize];
        if stacked {
            self.text((x, 233.), MIDDLE, 18., accent, day);
            self.text((x, 258.), MIDDLE, 19., TEXT, day_month(now));
        } else {
            let (font, spacing) = if tall {
                (65., 50.)
            } else if wide {
                (49., 34.)
            } else {
                (32., 29.)
            };
            self.text(
                (x, cy - spacing * 1.1),
                MIDDLE,
                if tall { 21. } else { 16. },
                accent,
                day,
            );
            self.time_digits((x, cy), font, TEXT, &now.format("%H:%M").to_string());
            self.tile_caption(
                (x, cy + spacing * 1.1),
                2. * (w - x) - 14.,
                if tall { 21. } else { 16. },
                SOFT,
                day_month(now),
            );
        }
    }

    fn uptime_tile(&self, label: &str, seconds: Option<u64>, size: Vec2) {
        let (x, y) = (size.x / 2., size.y / 2.);
        let tall = size.y > CELL_Y;
        let spacing = if tall { 79. } else { 41. };
        let font = match (size.x > CELL_X, tall) {
            (false, false) => 41.,
            (false, true) => 49.,
            (true, false) => 54.,
            (true, true) => 90.,
        };
        self.text(
            (x, y - spacing),
            MIDDLE,
            if tall { 23. } else { 17. },
            self.accents[0],
            label,
        );
        if let Some(s) = seconds {
            let value = format!("{:02}:{:02}:{:02}", s / 3600 % 24, s / 60 % 60, s % 60);
            self.time_digits((x, y), font, TEXT, &value);
            let days = s / 86400;
            let unit = if days == 1 {
                tr("Tag", "day")
            } else {
                tr("Tage", "days")
            };
            self.tile_caption(
                (x, y + spacing),
                size.x - 28.,
                if tall { 24. } else { 17. },
                SOFT,
                format!("{days} {unit}"),
            );
        } else {
            self.text((x, y), MIDDLE, font, TEXT, "—");
        }
    }

    fn activity_tile(&self, module: Module, panel: &Panel, sample: &Sample, size: Vec2) {
        let (w, h) = (size.x, size.y);
        let wide = w > CELL_X;
        let tall = h > CELL_Y;
        let i = usize::from(matches!(module, Module::Gpu | Module::Upload));
        let network = matches!(module, Module::Download | Module::Upload);
        let color = self.accents[i];
        let value = |s: &Sample| if network { s.network[i] } else { s.load[i] };
        let (reading, unit) = if network {
            rate(value(sample))
        } else {
            (number(value(sample)), "%")
        };
        if !wide && !tall && self.scale < 0.6 {
            if network {
                self.tile_caption(
                    (w / 2., 24.),
                    w - 12.,
                    31.,
                    color,
                    module.label().to_owned(),
                );
            } else {
                self.text((11., 24.), LEFT, 32., color, module.label());
                let r = self.text(
                    (w - 10., 24.),
                    RIGHT,
                    32.,
                    SOFT,
                    format!("{} °C", number(sample.temp[i])),
                );
                self.temperature_hint(sample, i, r);
            }
            self.tile_caption(
                (w / 2., 66.),
                w - 16.,
                45.,
                TEXT,
                format!("{reading} {unit}"),
            );
            self.graph(
                self.rect(10., 98., w - 20., 28.),
                panel.samples.iter().map(value),
                color,
                if network { 1. } else { 25. },
            );
            return;
        }
        let pad = if wide { 26. } else { 18. };
        let y = if tall { 31. } else { 24. };
        let mut x = pad;
        if network {
            let dir = if i == 0 { 1. } else { -1. };
            x += 11.;
            self.p
                .circle_filled(self.at(x, y), 12. * self.scale, color.gamma_multiply(0.14));
            self.line(&[(x, y - 6. * dir), (x, y + 6. * dir)], 1.8, color);
            self.line(
                &[(x - 5., y + dir), (x, y + 6. * dir), (x + 5., y + dir)],
                1.8,
                color,
            );
            x += 20.;
        } else {
            let rect = self.text(
                (w - pad, y),
                RIGHT,
                if wide { 23. } else { 18. },
                SOFT,
                format!("{} °C", number(sample.temp[i])),
            );
            self.temperature_hint(sample, i, rect);
        }
        self.text(
            (x, y),
            LEFT,
            if wide { 21. } else { 17. },
            color,
            module.label(),
        );
        let (baseline, font, graph_y) = match (wide, tall) {
            (false, false) => (58., 32., 83.),
            (true, false) => (27., 36., 61.),
            (false, true) => (88., 45., 137.),
            (true, true) => (94., 61., 153.),
        };
        self.tile_caption(
            (w / 2., baseline),
            if wide && !tall { 216. } else { w - 2. * pad },
            font,
            TEXT,
            format!("{reading} {unit}"),
        );
        self.graph(
            self.rect(pad, graph_y, w - 2. * pad, h - graph_y - pad + 3.),
            panel.samples.iter().map(value),
            color,
            if network { 1. } else { 25. },
        );
    }

    fn capacity_tile(&self, module: Module, panel: &Panel, sample: &Sample, size: Vec2) {
        let (w, h) = (size.x, size.y);
        let tall = h > CELL_Y;
        let wide = w > CELL_X;
        let disk = matches!(module, Module::Storage);
        let color = self.accents[usize::from(disk)];
        let ratio = |s: &Sample| capacity(s, disk).map(|(used, total)| used / total);
        let pad = if wide { 26. } else { 18. };
        let width = w - 2. * pad;
        let y = if tall { 34. } else { 28. };
        self.text(
            (pad, y),
            LEFT,
            if wide { 22. } else { 16. },
            color,
            module.label(),
        );
        self.text(
            (w - pad, y),
            RIGHT,
            if wide { 36. } else { 24. },
            TEXT,
            format!("{} %", number(ratio(sample).map(|f| f * 100.))),
        );
        let detail = capacity(sample, disk).map_or_else(
            || "—".into(),
            |(used, total)| {
                let (div, unit) = if total >= 1024. {
                    (1024., "TiB")
                } else {
                    (1., "GiB")
                };
                format!("{} / {} {unit}", decimal(used / div), decimal(total / div))
            },
        );
        self.tile_caption(
            (w / 2., if tall { 90. } else { 69. }),
            width,
            if wide { 28. } else { 22. },
            TEXT,
            detail,
        );
        let bar_y = if tall { 125. } else { 100. };
        let bar = self.rect(pad, bar_y, width, 12.);
        self.fill(bar, 4., RULE);
        if let Some(f) = ratio(sample) {
            self.fill(self.rect(pad, bar_y, width * f as f32, 12.), 4., color);
        }
        let segments = if wide { 50 } else { 25 };
        for i in 1..segments {
            let x = pad + width * i as f32 / segments as f32;
            self.line(&[(x, bar_y), (x, bar_y + 12.)], 2., INK);
        }
        if tall {
            self.graph(
                self.rect(pad, 165., width, h - 186.),
                panel.samples.iter().map(ratio),
                color,
                1.,
            );
        }
    }

    fn temperature_tile(&self, module: Module, panel: &Panel, sample: &Sample, size: Vec2) {
        let (w, h) = (size.x, size.y);
        let i = usize::from(module == Module::GpuTemp);
        let color = self.accents[i];
        let temp = sample.temp[i];
        let tall = h > CELL_Y;
        let wide = w > CELL_X;
        let split = wide && !tall;
        let (label_y, value_y, font) = match (wide, tall) {
            (false, false) => (20., 55., 43.),
            (true, false) => (30., 79., 53.),
            (false, true) => (30., 91., 66.),
            (true, true) => (29., 91., 79.),
        };
        let width = if split { 194. } else { w };
        let chip = [Module::Cpu, Module::Gpu][i].label();
        self.tile_caption(
            (width / 2., label_y),
            width - 24.,
            if tall { 22. } else { 17. },
            color,
            format!("{chip}{}", tr("-Temperatur", " temperature")),
        );
        let reading = self.tile_caption(
            (width / 2., value_y),
            width - 24.,
            font,
            temperature_ink(temp),
            format!("{} °C", number(temp)),
        );
        self.temperature_hint(sample, i, reading);
        let history = if split {
            self.rect(width + 6., 23., w - width - 30., h - 46.)
        } else {
            let top = if tall { 150. } else { 86. };
            self.rect(18., top, w - 36., h - top - 16.)
        };
        self.graph(
            history,
            panel.samples.iter().map(|s| s.temp[i]),
            color,
            100.,
        );
    }

    fn comparison_tile(&self, module: Module, panel: &Panel, sample: &Sample, size: Vec2) {
        let (w, h) = (size.x, size.y);
        let wide = w > CELL_X;
        let tall = h > CELL_Y;
        let stacked = tall && !wide;
        let width = if stacked { w } else { w / 2. };
        let height = if stacked { h / 2. } else { h };
        let network = module == Module::Network;
        let thermal = module == Module::Temperatures;
        let values = |s: &Sample| {
            if network {
                s.network
            } else if thermal {
                s.temp
            } else {
                s.load
            }
        };
        // Both traces use the same vertical scale even when their peaks differ.
        let peak = panel
            .samples
            .iter()
            .flat_map(values)
            .flatten()
            .fold(if network { 1. } else { 100. }, f64::max);
        if stacked {
            self.line(&[(18., height), (w - 18., height)], 1., RULE);
        } else {
            self.line(&[(width, 18.), (width, h - 18.)], 1., RULE);
        }
        for (i, color) in self.accents.into_iter().enumerate() {
            let x = width * if stacked { 0.5 } else { i as f32 + 0.5 };
            let y = if stacked { i as f32 * height } else { 0. };
            let large = wide && tall;
            let label = if network {
                [Module::Download, Module::Upload][i]
            } else {
                [Module::Cpu, Module::Gpu][i]
            };
            self.text(
                (x, y + if large { 37. } else { 23. }),
                MIDDLE,
                if large { 24. } else { 17. },
                color,
                label.label(),
            );
            let value = values(sample)[i];
            let (reading, ink) = if network {
                let (n, unit) = rate(value);
                (format!("{n} {unit}"), TEXT)
            } else if thermal {
                (format!("{} °C", number(value)), temperature_ink(value))
            } else {
                (format!("{} %", number(value)), TEXT)
            };
            let r = self.tile_caption(
                (x, y + if large { 96. } else { 57. }),
                width - 24.,
                if large {
                    48.
                } else if wide || stacked {
                    34.
                } else {
                    26.
                },
                ink,
                reading,
            );
            if thermal {
                self.temperature_hint(sample, i, r);
            }
            let top = if large { 150. } else { 85. };
            self.graph(
                self.rect(
                    x - width / 2. + 17.,
                    y + top,
                    width - 34.,
                    height - top - 18.,
                ),
                panel.samples.iter().map(|s| values(s)[i]),
                color,
                peak,
            );
        }
    }
}
