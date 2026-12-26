//! Layout editor. Its live preview uses exactly the same renderer as Custom.
use super::*;
use crate::frame::{
    Board, CELL_X, CELL_Y, Cell, Edge, Editor, GAP_X, GAP_Y, MAX_AXIS, MAX_MODULES, Module,
    RAIL_WIDTH, Tile,
};

/// One geometry for drawing, hit testing and insertion markers. Large grids
/// use labelled cells to keep every row and column accessible without scrolling.
#[derive(Clone, Copy)]
struct Grid {
    step: Vec2,
    gap: Vec2,
    compact: bool,
}
impl Grid {
    fn new(board: &Board, editing: bool) -> Self {
        if editing && (board.cols > 8 || board.rows > 4) {
            let available = if board.rows > 4 && board.cols <= 6 {
                615.
            } else {
                1048.
            };
            Self {
                step: vec2(
                    (available / board.cols as f32).min(178.),
                    (284. / board.rows as f32).min(40.),
                ),
                gap: vec2(4., 3.),
                compact: true,
            }
        } else {
            Self {
                step: vec2(CELL_X, CELL_Y),
                gap: vec2(GAP_X, GAP_Y),
                compact: false,
            }
        }
    }

    fn rect(self, c: &Canvas<'_>, pos: Cell, span: Cell) -> Rect {
        c.rect(
            pos.0 as f32 * self.step.x,
            pos.1 as f32 * self.step.y,
            span.0 as f32 * self.step.x - self.gap.x,
            span.1 as f32 * self.step.y - self.gap.y,
        )
    }

    fn radius(self) -> f32 {
        if self.compact { 5. } else { 17. }
    }
}

impl Canvas<'_> {
    pub(super) fn grid_icon(&self, x: f32, y: f32, ink: Color) {
        for (dx, dy, w, h) in [(-9., -9., 7., 18.), (1., -9., 8., 8.), (1., 2., 8., 7.)] {
            self.fill(self.rect(x + dx, y + dy, w, h), 2., ink);
        }
    }

    pub(super) fn edit_icon(&self, x: f32) -> bool {
        let r = self.rect(x - 18., 13., 36., 33.);
        let button = self.button(r, tr("Layout bearbeiten (E)", "Edit layout (E)"), false);
        self.grid_icon(x, 29.5, self.accents[0]);
        button.clicked()
    }

    #[allow(clippy::too_many_arguments)]
    fn control(
        &self,
        id: &str,
        x: f32,
        y: f32,
        w: f32,
        label: &str,
        selected: bool,
        enabled: bool,
    ) -> bool {
        let r = self.rect(x, y - 16., w, 32.);
        let hit = self.control_frame((id, x.to_bits(), y.to_bits()), r, selected, enabled);
        self.text(
            (x + w / 2., y - 0.8),
            MIDDLE,
            if w < 36. { 21. } else { 15. },
            Self::control_ink(enabled, selected || hit.hovered()),
            label,
        );
        enabled && hit.clicked()
    }

    fn control_ink(enabled: bool, active: bool) -> Color {
        if !enabled {
            SOFT.gamma_multiply(0.36)
        } else if active {
            TEXT
        } else {
            SOFT
        }
    }

    fn control_frame(
        &self,
        id: impl egui::AsIdSalt,
        r: Rect,
        selected: bool,
        enabled: bool,
    ) -> egui::Response {
        let hit = self.ui.interact(
            r,
            self.ui.scope_id().with(id),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let hovered = hit.hovered() && enabled;
        let tint = if selected {
            self.theme.main.gamma_multiply(0.90)
        } else if hovered {
            Color::from_white_alpha(48)
        } else {
            Color::from_white_alpha(if enabled { 17 } else { 6 })
        };
        self.fill(r, 9., tint);
        self.p.rect_stroke(
            r,
            9. * self.scale,
            Stroke::new(
                self.scale,
                if selected {
                    self.accents[0]
                } else {
                    Color::from_white_alpha(if enabled { 53 } else { 19 })
                },
            ),
            StrokeKind::Inside,
        );
        if enabled {
            hit.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            hit
        }
    }

    pub(super) fn custom(
        &self,
        panel: &Panel,
        sample: &Sample,
        now: DateTime<Local>,
    ) -> Option<Action> {
        let board = &panel.settings.board;
        let edge = board.toolbar();
        let size = panel.settings.design_size(Layout::Custom);
        let factor = panel.settings.toolbar_factor();
        let rail = RAIL_WIDTH * factor;
        let side = edge.vertical();
        let right = edge == Edge::Right;
        let bottom = edge == Edge::Bottom;
        let header = Canvas {
            origin: self.at(
                if right { size.x - rail } else { 0. },
                if bottom { size.y - 60. * factor } else { 0. },
            ),
            scale: self.scale * factor,
            p: self.p.clone(),
            ..*self
        };
        if side {
            let rule = if right { size.x - rail } else { rail };
            self.line(
                &[(rule, 16.), (rule, size.y - 16.)],
                1.,
                Color::from_white_alpha(43),
            );
        }
        let action = header.header(panel, sample);
        let canvas = Canvas {
            origin: self.at(
                if edge == Edge::Left { rail + 16. } else { 16. },
                if side {
                    (size.y - board.height()) / 2.
                } else if bottom {
                    14.
                } else {
                    60. * factor + 2.
                },
            ),
            p: self.p.clone(),
            ..*self
        };
        canvas.paint_board(board, panel, sample, now, None);
        action
    }

    fn paint_board(
        &self,
        b: &Board,
        panel: &Panel,
        sample: &Sample,
        now: DateTime<Local>,
        editor: Option<&Editor>,
    ) {
        let grid = Grid::new(b, editor.is_some());
        for &t in &b.tiles {
            let mut r = grid.rect(self, t.pos, t.span);
            if let Some(e) = editor {
                let id = self.ui.scope_id().with(("preview", t.module as u8));
                let duration = if e.drag.is_some_and(|(source, _)| source.module != t.module) {
                    0.12
                } else {
                    0.
                };
                let x = self
                    .ui
                    .ctx()
                    .animate_value_with_time(id, r.left(), duration);
                let y = self
                    .ui
                    .ctx()
                    .animate_value_with_time(id.with("y"), r.top(), duration);
                r = Rect::from_min_size(pos2(x, y), r.size());
            }
            self.glass(
                r,
                grid.radius(),
                Color::from_rgba_unmultiplied(12, 18, 29, 116),
                false,
            );
            let tile = Canvas {
                origin: r.min,
                p: self.p.with_clip_rect(r.intersect(self.p.clip_rect())),
                ..*self
            };
            if grid.compact {
                let name = if t.module == Module::Temperatures {
                    "Temp."
                } else {
                    t.label()
                };
                tile.tile_caption(
                    (r.width() / self.scale / 2., r.height() / self.scale / 2.),
                    r.width() / self.scale - 5.,
                    if b.cols > 13 || b.rows > 12 {
                        11.5
                    } else {
                        14.
                    },
                    TEXT,
                    name.to_owned(),
                );
                continue;
            }
            tile.tile(
                t,
                panel,
                sample,
                now,
                r.width() / self.scale,
                r.height() / self.scale,
            );
        }
    }

    fn edit_bar(&self, e: &mut Editor) -> Option<Action> {
        self.grid_icon(28., 28., self.accents[0]);
        self.text((49., 27.), LEFT, 21., TEXT, Layout::Editor.label());
        for (n, title) in [
            tr("System", "System"),
            tr("Leiste", "Strip"),
            tr("Zeit & Datum", "Time & date"),
            tr("Netzwerk", "Network"),
        ]
        .iter()
        .enumerate()
        {
            let preset = Board::preset(n);
            if self.control(
                "preset",
                204. + n as f32 * 110.,
                28.,
                104.,
                title,
                e.draft == preset,
                true,
            ) {
                e.change(preset, None);
            }
        }
        if self.control(
            "undo",
            676.,
            28.,
            124.,
            tr("Rückgängig", "Undo"),
            false,
            !e.undo.is_empty(),
        ) {
            e.undo()
        }
        if self.control(
            "cancel",
            821.,
            28.,
            114.,
            tr("Abbrechen", "Cancel"),
            false,
            true,
        ) {
            return Some(Action::Close);
        }
        if self.control(
            "apply",
            944.,
            28.,
            119.,
            tr("Speichern", "Save"),
            !e.draft.tiles.is_empty(),
            !e.draft.tiles.is_empty(),
        ) {
            return Some(Action::SaveBoard);
        }
        self.line(&[(18., 54.), (1061., 54.)], 1., RULE);
        self.text((21., 80.), LEFT, 15., self.accents[0], tr("Raster", "Grid"));
        for (i, (cols, rows)) in [
            (3, 1),
            (4, 1),
            (5, 1),
            (8, 1),
            (MAX_AXIS, 1),
            (4, 2),
            (1, MAX_AXIS),
            (MAX_AXIS, MAX_AXIS),
        ]
        .into_iter()
        .enumerate()
        {
            if self.control(
                "preset-size",
                75. + 52. * i as f32,
                80.,
                48.,
                &format!("{cols}×{rows}"),
                (e.draft.cols, e.draft.rows) == (cols, rows),
                true,
            ) {
                e.grid(cols, rows);
            }
        }
        for (i, label, n, max) in [
            (0, tr("Spalten", "Columns"), e.draft.cols, MAX_AXIS),
            (1, tr("Zeilen", "Rows"), e.draft.rows, MAX_AXIS),
        ] {
            let x = 572. + 219. * i as f32;
            self.text((x - 14., 80.), RIGHT, 15., SOFT, label);
            self.text((x + 58., 80.), MIDDLE, 19., TEXT, n);
            let delta = if self.control("minus", x, 80., 34., "−", false, n > 1) {
                -1
            } else if self.control("plus", x + 82., 80., 34., "+", false, n < max) {
                1
            } else {
                0
            };
            if delta != 0 {
                let v = (n as i32 + delta) as u8;
                if i == 0 {
                    e.grid(v, e.draft.rows)
                } else {
                    e.grid(e.draft.cols, v)
                }
            }
        }
        if self.control(
            "clear",
            938.,
            80.,
            125.,
            tr("Raster leeren", "Clear grid"),
            false,
            !e.draft.tiles.is_empty(),
        ) {
            e.change(
                Board {
                    tiles: Vec::new(),
                    ..e.draft.clone()
                },
                None,
            );
        }
        None
    }

    fn edit_controls(&self, e: &mut Editor) {
        let current = e.current();
        let title = if let Some(tile) = current {
            tile.label()
        } else if e.selected.is_some() {
            tr("Leeres Feld", "Empty cell")
        } else {
            tr("Modul wählen", "Select a module")
        };
        self.text((21., 424.), LEFT, 19., self.accents[0], title);
        self.text((287., 424.), RIGHT, 14.5, SOFT, tr("Größe", "Size"));
        for (i, span) in [(1, 1), (2, 1), (1, 2), (2, 2)].into_iter().enumerate() {
            let proposal = current.and_then(|tile| {
                let pos = (
                    tile.pos.0.min(e.draft.cols.saturating_sub(span.0)),
                    tile.pos.1.min(e.draft.rows.saturating_sub(span.1)),
                );
                Some((e.draft.place(tile, pos, span)?, pos))
            });
            if self.control(
                "span",
                303. + 65. * i as f32,
                424.,
                58.,
                &format!("{}×{}", span.0, span.1),
                current.is_some_and(|t| t.span == span),
                proposal.is_some(),
            ) && let Some((b, pos)) = proposal
            {
                e.change(b, Some(pos));
            }
        }
        if self.control(
            "remove",
            582.,
            424.,
            131.,
            tr("Feld leeren", "Clear cell"),
            false,
            current.is_some(),
        ) {
            e.remove();
        }

        self.text((754., 424.), MIDDLE, 14., SOFT, tr("Ecke", "Corner"));
        for i in 0..4 {
            let right = i % 2 == 1;
            let bottom = i >= 2;
            let x = 779. + 39. * i as f32;
            let enabled = !e.draft.tiles.is_empty();
            if self.control("corner", x, 424., 34., "", false, enabled) {
                let next = e.draft.triangle(right, bottom);
                e.change(next, None);
            }
            for row in 0..3 {
                for col in 0..(3 - row) {
                    let dx = if right { 2 - col } else { col };
                    let dy = if bottom { 2 - row } else { row };
                    self.fill(
                        self.rect(x + 8. + 6.5 * dx as f32, 415. + 6.5 * dy as f32, 5., 5.),
                        1.,
                        if enabled { self.accents[0] } else { RULE },
                    );
                }
            }
        }

        let count = e.draft.tiles.len();
        self.text(
            (1058., 424.),
            RIGHT,
            15.,
            SOFT,
            format!("{count} / {MAX_MODULES} {}", tr("Module", "modules")),
        );
        self.line(&[(18., 450.), (1061., 450.)], 1., RULE);
    }

    fn module_picker(
        &self,
        e: &mut Editor,
        panel: &Panel,
        sample: &Sample,
        now: DateTime<Local>,
    ) -> Option<&'static str> {
        // Two full-height live previews, then the original two rows of modules.
        let step = (1046. + 6.) / 10.;
        let width = step - 6.;
        let mut hint = None;
        for (index, module) in [Module::Cpu, Module::Gpu].into_iter().enumerate() {
            let x = 17. + step * index as f32;
            let mid = x + width / 2.;
            let tile = Tile::gauge(module, (0, 0));
            let placed = e.draft.find(module).is_some_and(Tile::is_gauge);
            let selected = placed && e.current().is_some_and(|t| t.module == module);
            let hit = self.control_frame(
                ("gauge", index),
                self.rect(x, 466., width, 73.),
                selected,
                true,
            );
            let value = sample.load[index];
            self.gauge_ring(self.at(mid, 492.), 17.5, index, value);
            let text = value.map_or_else(|| "—".to_owned(), |v| format!("{v:.0}%"));
            self.tile_caption((mid, 492.), 28., 12.5, TEXT, text);
            self.text((mid, 523.), MIDDLE, 15.5, TEXT, tile.label());
            if placed {
                self.p.circle_filled(
                    self.at(x + 10., 477.),
                    3.4 * self.scale,
                    self.accents[index],
                );
            } else {
                self.text((x + 10., 476.), MIDDLE, 17., SOFT, "+");
            }
            if hit.clicked() {
                e.pick_gauge(module);
            }
            if hit.hovered() {
                hint = Some(tr(
                    "Rundanzeige 1×2   ·   Das Raster wächst bei Bedarf. Andere Module bleiben an ihrem Platz.",
                    "Gauge 1×2   ·   The grid expands as needed. Other modules stay in place.",
                ));
            }
            hit.on_hover_ui(|ui| {
                let scale = self.scale * 0.65;
                let size = vec2(CELL_X - GAP_X, 2. * CELL_Y - GAP_Y);
                let (r, _) = ui.allocate_exact_size(size * scale, Sense::hover());
                let preview = Canvas {
                    ui,
                    origin: r.min,
                    p: ui.painter().with_clip_rect(r),
                    scale,
                    ..*self
                };
                preview.fill(r, 10., INK);
                preview.tile(tile, panel, sample, now, size.x, size.y);
            });
        }

        let no_space = e.draft.empty().is_none() && e.selected.is_none();
        for (i, m) in Module::ALL.into_iter().enumerate() {
            let x = 17. + step * (2 + i % 8) as f32;
            let y = 482. + 41. * (i / 8) as f32;
            let placed = e.draft.find(m);
            let to_chart = placed.is_some_and(Tile::is_gauge);
            let selected = e.current().is_some_and(|t| t.module == m && !t.is_gauge());
            let enabled = placed.is_some() || !no_space;
            let hit = self.control_frame(
                ("module", i),
                self.rect(x, y - 16., width, 32.),
                selected,
                enabled,
            );
            if enabled && hit.clicked() {
                e.pick(m);
            }
            if to_chart {
                self.text(
                    (x + width / 2., y - 0.8),
                    MIDDLE,
                    15.,
                    Self::control_ink(true, hit.hovered()),
                    format!("{} 1×1", m.label()),
                );
                if hit.hovered() {
                    hint = Some(tr(
                        "Zurück zur kompakten Anzeige mit Verlauf. Das zweite Feld wird frei.",
                        "Switch back to the compact chart and free the second cell.",
                    ));
                }
                continue;
            }
            self.tile_caption(
                (x + width / 2. + 5.5, y - 0.8),
                width - 25.,
                15.,
                Self::control_ink(enabled, selected || hit.hovered()),
                m.label().to_owned(),
            );
            if placed.is_some() {
                self.p
                    .circle_filled(self.at(x + 10., y), 3.4 * self.scale, self.accents[0]);
            } else {
                self.text(
                    (x + 10., y - 1.),
                    MIDDLE,
                    17.,
                    if no_space { RULE } else { SOFT },
                    "+",
                );
            }
        }
        hint
    }

    fn pointer_cell(&self, b: &Board, p: Pos2) -> Option<(Cell, Vec2)> {
        let g = Grid::new(b, true);
        if !g.rect(self, (0, 0), (b.cols, b.rows)).contains(p) {
            return None;
        }
        let delta = (p - self.origin) / self.scale;
        let f = (delta + g.gap / 2.) / g.step;
        Some(((f.x as u8, f.y as u8), f))
    }

    /// The centre swaps, the edge shared by two modules opens a gap.
    fn proposal(
        &self,
        b: &Board,
        source: Tile,
        offset: Cell,
        p: Pos2,
    ) -> Option<(Board, Option<Rect>)> {
        let (cell, f) = self.pointer_cell(b, p)?;
        let dx = (f.x - f.x.round()).abs();
        let dy = (f.y - f.y.round()).abs();
        for vertical in [dy < dx, dy >= dx] {
            let (a, z, dist) = if vertical {
                let k = f.y.round() as u8;
                if k == 0 || k >= b.rows {
                    continue;
                }
                ((cell.0, k - 1), (cell.0, k), dy)
            } else {
                let k = f.x.round() as u8;
                if k == 0 || k >= b.cols {
                    continue;
                }
                ((k - 1, cell.1), (k, cell.1), dx)
            };
            if dist > 0.22 {
                continue;
            }
            let (Some(first), Some(second)) = (b.at(a), b.at(z)) else {
                continue;
            };
            if first == second || first == source || second == source {
                continue;
            }
            let g = Grid::new(b, true);
            let (x, y) = (z.0 as f32 * g.step.x, z.1 as f32 * g.step.y);
            let (anchor, bar) = if vertical {
                (
                    (
                        z.0.saturating_sub(offset.0).min(b.cols - source.span.0),
                        z.1,
                    ),
                    self.rect(x, y - g.gap.y / 2. - 2., g.step.x - g.gap.x, 4.),
                )
            } else {
                (
                    (
                        z.0,
                        z.1.saturating_sub(offset.1).min(b.rows - source.span.1),
                    ),
                    self.rect(x - g.gap.x / 2. - 2., y, 4., g.step.y - g.gap.y),
                )
            };
            return Some((b.insert(source, anchor, vertical)?, Some(bar)));
        }
        let pos = (
            cell.0.saturating_sub(offset.0).min(b.cols - source.span.0),
            cell.1.saturating_sub(offset.1).min(b.rows - source.span.1),
        );
        Some((b.place(source, pos, source.span)?, None))
    }

    fn preview(
        &self,
        e: &mut Editor,
        panel: &Panel,
        sample: &Sample,
        now: DateTime<Local>,
    ) -> Option<&'static str> {
        // Use the coordinates carried by each event. A later pointer move
        // in the same frame must not change the release destination.
        let p = self.ui.input(|i| {
            use egui::{Event, PointerButton::Primary};
            if !i.focused || i.key_pressed(egui::Key::Escape) {
                e.cancel_drag();
                return None;
            }
            for event in &i.events {
                match *event {
                    Event::PointerGone | Event::WindowFocused(false) => e.cancel_drag(),
                    Event::PointerButton {
                        pos,
                        button: Primary,
                        pressed: true,
                        ..
                    } => {
                        e.cancel_drag();
                        if let Some((c, _)) = self.pointer_cell(&e.draft, pos) {
                            e.press_cell(c, pos);
                        }
                    }
                    Event::PointerMoved(pos) => e.move_pointer(pos),
                    Event::PointerButton {
                        pos,
                        button: Primary,
                        pressed: false,
                        ..
                    } => {
                        if let Some((tile, offset)) = e.drag
                            && let Some((next, _)) = self.proposal(&e.draft, tile, offset, pos)
                        {
                            let selected = next.find(tile.module).map(|t| t.pos);
                            e.change(next, selected);
                        }
                        e.cancel_drag();
                    }
                    _ => {}
                }
            }
            i.pointer.hover_pos()
        });
        let cell = p
            .and_then(|p| self.pointer_cell(&e.draft, p))
            .map(|(c, _)| c);
        let candidate = e
            .drag
            .and_then(|(tile, offset)| self.proposal(&e.draft, tile, offset, p?));
        let b = candidate.as_ref().map_or(&e.draft, |(next, _)| next);
        let grid = Grid::new(b, true);
        let highlight = self.accents[0];
        let invalid = Color::from_rgb(255, 123, 128);
        for y in 0..b.rows {
            for x in 0..b.cols {
                let pos = (x, y);
                if b.at(pos).is_some() {
                    continue;
                }
                let r = grid.rect(self, pos, (1, 1));
                let selected = e.selected == Some(pos) && e.drag.is_none();
                let color = if selected {
                    highlight
                } else {
                    Color::from_white_alpha(if cell == Some(pos) { 168 } else { 68 })
                };
                self.fill(
                    r,
                    grid.radius(),
                    if selected {
                        highlight.gamma_multiply(0.13)
                    } else {
                        Color::from_white_alpha(7)
                    },
                );
                self.p.rect_stroke(
                    r,
                    grid.radius() * self.scale,
                    Stroke::new(1.7 * self.scale, color),
                    StrokeKind::Inside,
                );
                self.p.text(
                    r.center(),
                    MIDDLE,
                    "+",
                    FontId::proportional((if grid.compact { 13. } else { 32. }) * self.scale),
                    color,
                );
            }
        }
        self.paint_board(b, panel, sample, now, Some(e));
        let active = e.current().and_then(|t| b.find(t.module));
        if let Some(tile) = active {
            let r = grid.rect(self, tile.pos, tile.span);
            let warning = e.drag.is_some() && candidate.is_none();
            self.p.rect_stroke(
                r,
                grid.radius() * self.scale,
                Stroke::new(3. * self.scale, if warning { invalid } else { highlight }),
                StrokeKind::Inside,
            );
        }
        if let Some((source, _)) = e.drag {
            if let Some((_, Some(bar))) = candidate {
                self.fill(bar, 2., highlight);
            }
            self.ui.ctx().set_cursor_icon(if candidate.is_some() {
                egui::CursorIcon::Grabbing
            } else {
                egui::CursorIcon::NotAllowed
            });
            if let Some(p) = p {
                let badge =
                    Rect::from_center_size(p + vec2(0., -27.), vec2(144., 32.) * self.scale);
                self.fill(badge, 10., INK);
                self.p.text(
                    badge.center(),
                    MIDDLE,
                    source.label(),
                    FontId::proportional(17. * self.scale),
                    if candidate.is_some() {
                        highlight
                    } else {
                        invalid
                    },
                );
            }
            return Some(if candidate.is_none() {
                tr(
                    "Hier ist kein Platz. Loslassen bricht ab.",
                    "No room here. Release to cancel.",
                )
            } else if matches!(candidate, Some((_, Some(_)))) {
                tr(
                    "Dazwischen einfügen   ·   Esc bricht ab",
                    "Insert between modules   ·   Esc cancels",
                )
            } else if cell
                .and_then(|c| e.draft.at(c))
                .is_some_and(|t| t != source)
            {
                tr(
                    "Plätze tauschen   ·   Esc bricht ab",
                    "Swap places   ·   Esc cancels",
                )
            } else {
                tr("Verschieben   ·   Esc bricht ab", "Move   ·   Esc cancels")
            });
        }
        if let Some(cell) = cell {
            self.ui.ctx().set_cursor_icon(if b.at(cell).is_some() {
                egui::CursorIcon::Grab
            } else {
                egui::CursorIcon::PointingHand
            });
        }
        None
    }

    pub(super) fn edit_view(
        &self,
        panel: &Panel,
        sample: &Sample,
        now: DateTime<Local>,
        e: &mut Editor,
    ) -> Option<Action> {
        if !self.ui.input(|i| e.handling_pointer(i)) {
            // Use the modifiers recorded with Z even if Ctrl/Cmd was already released.
            if self
                .ui
                .input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z))
            {
                e.undo()
            }
            if self
                .ui
                .input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace))
            {
                e.remove()
            }
        }
        let action = self.edit_bar(e);
        let b = &e.draft;
        let grid = Grid::new(b, true);
        let dims = grid.step * vec2(b.cols as f32, b.rows as f32) - grid.gap;
        let fit = if grid.compact {
            1.
        } else {
            (1048. / dims.x).min(284. / dims.y)
        };
        let side = grid.compact && b.cols <= 6;
        let above = grid.compact && b.rows <= 4;
        let x = if side { 16. } else { 540. - dims.x * fit / 2. };
        let y = if above {
            112.
        } else {
            250. - dims.y * fit / 2.
        };
        let inner = Canvas {
            origin: self.at(x, y),
            scale: self.scale * fit,
            p: self.p.clone(),
            ..*self
        };
        self.fill(
            self.rect(9., 101., 1062., 298.),
            18.,
            Color::from_black_alpha(62),
        );
        let hint = inner.preview(e, panel, sample, now);
        if above || side {
            let b = &e.draft;
            let top = y + dims.y;
            if above {
                for col in 0..b.cols {
                    self.text(
                        (
                            x + (grid.step.x * col as f32 + (grid.step.x - grid.gap.x) * 0.5),
                            top + 14.,
                        ),
                        MIDDLE,
                        13.,
                        SOFT,
                        col + 1,
                    );
                }
            }
            if let Some(t) = self
                .ui
                .input(|i| i.pointer.hover_pos())
                .and_then(|p| inner.pointer_cell(b, p))
                .and_then(|(cell, _)| b.at(cell))
                .or_else(|| e.current())
                .or_else(|| b.tiles.first().copied())
            {
                let w = CELL_X * t.span.0 as f32 - GAP_X;
                let h = CELL_Y * t.span.1 as f32 - GAP_Y;
                let (left, upper) = if side {
                    (x + dims.x + 22., 112.)
                } else {
                    (16., top + 28.)
                };
                let factor = ((388. - upper) / h).min((1056. - left) / w).min(1.4);
                let detail = Canvas {
                    origin: self.at(
                        (left + 1056. - factor * w) / 2.,
                        (upper + 388. - factor * h) / 2.,
                    ),
                    scale: self.scale * factor,
                    p: self.p.clone(),
                    ..*self
                };
                detail.glass(
                    detail.rect(0., 0., w, h),
                    17.,
                    Color::from_black_alpha(85),
                    true,
                );
                detail.tile(t, panel, sample, now, w, h);
            }
        }
        self.edit_controls(e);
        let hint = hint.or(self.module_picker(e, panel, sample, now));
        self.line(&[(18., 552.), (1061., 552.)], 1., RULE);
        self.text(
            (21., 573.),
            LEFT,
            15.5,
            TEXT,
            tr(
                "Linksklick zum Auswählen   ·   Links halten und ziehen   ·   Loslassen zum Platzieren",
                "Click to select   ·   Hold the left button and drag   ·   Release to place",
            ),
        );
        self.text((722., 573.), RIGHT, 15., SOFT, tr("Leiste", "Toolbar"));
        for (i, edge) in Edge::ALL.into_iter().enumerate() {
            let allowed = edge == Edge::Auto || edge.vertical() || e.draft.cols >= 4;
            if self.control(
                "edge",
                735. + 66. * i as f32,
                573.,
                62.,
                edge.label(),
                e.draft.edge == edge,
                allowed,
            ) {
                let mut next = e.draft.clone();
                next.edge = edge;
                e.change(next, e.selected);
            }
        }
        let info = if let Some(hint) = hint {
            hint.to_owned()
        } else if e.removed > 0 {
            format!(
                "{} {}   ·   {}",
                e.removed,
                tr("zurück in der Modulauswahl", "returned to the module list"),
                tr(
                    "Rückgängig stellt das Raster wieder her.",
                    "Undo restores the grid."
                )
            )
        } else if e.current().is_some() {
            tr("Zwischen zwei Module ziehen zum Einfügen. Ein neues Modul unten ersetzt die Auswahl.","Drag between modules to insert. Choose a new module below to replace the selection.").to_owned()
        } else if e.draft.empty().is_none() {
            tr(
                "Raster voll. Mit + erweitern oder ein Modul zum Ersetzen auswählen.",
                "Grid full. Use + to expand or select a module to replace.",
            )
            .to_owned()
        } else {
            tr(
                "Freies Feld anklicken und unten ein Modul wählen. Leere Felder bleiben frei.",
                "Click an empty cell and choose a module below. Empty cells stay blank.",
            )
            .to_owned()
        };
        self.text((21., 598.), LEFT, 15., self.accents[0], info);
        self.text(
            (1058., 598.),
            RIGHT,
            14.,
            SOFT,
            tr("Entf   Feld leeren", "Del   Clear cell"),
        );
        action
    }
}
