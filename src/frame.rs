//! Cell coordinates stay independent of screen scaling, language and theme.
use crate::tr;
use eframe::egui::{InputState, Pos2};
use serde_json::{Value, json};

pub const MAX_AXIS: u8 = 16;
pub const MAX_MODULES: usize = 16;
pub const CELL_X: f32 = 264.5;
pub const CELL_Y: f32 = 148.;
pub const GAP_X: f32 = 10.;
pub const GAP_Y: f32 = 12.;
pub type Cell = (u8, u8);
const GAUGE_SPAN: Cell = (1, 2);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Module {
    Cpu,
    Gpu,
    Memory,
    Storage,
    Download,
    Upload,
    Temperatures,
    Clock,
    Analog,
    Calendar,
    Uptime,
    CpuTemp,
    GpuTemp,
    Network,
    Loads,
    Date,
}

impl Module {
    pub const ALL: [Self; MAX_MODULES] = [
        Self::Cpu,
        Self::Gpu,
        Self::Memory,
        Self::Storage,
        Self::Download,
        Self::Upload,
        Self::Temperatures,
        Self::Clock,
        Self::Analog,
        Self::Calendar,
        Self::Uptime,
        Self::CpuTemp,
        Self::GpuTemp,
        Self::Network,
        Self::Loads,
        Self::Date,
    ];
    fn key(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
            Self::Memory => "ram",
            Self::Storage => "disk",
            Self::Download => "download",
            Self::Upload => "upload",
            Self::Temperatures => "temperatures",
            Self::Clock => "clock",
            Self::Analog => "analog",
            Self::Calendar => "calendar",
            Self::Uptime => "uptime",
            Self::CpuTemp => "cpu_temp",
            Self::GpuTemp => "gpu_temp",
            Self::Network => "network",
            Self::Loads => "loads",
            Self::Date => "date",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Gpu => "GPU",
            Self::Memory => "RAM",
            Self::Storage => tr("Laufwerk", "Storage"),
            Self::Download => "Download",
            Self::Upload => "Upload",
            Self::Temperatures => tr("Temperaturen", "Temperatures"),
            Self::Clock => tr("Digitaluhr", "Digital clock"),
            Self::Analog => tr("Analoguhr", "Analog clock"),
            Self::Calendar => tr("Kalender", "Calendar"),
            Self::Uptime => tr("Laufzeit", "Uptime"),
            Self::CpuTemp => "CPU °C",
            Self::GpuTemp => "GPU °C",
            Self::Network => tr("Netzwerk", "Network"),
            Self::Loads => "CPU + GPU",
            Self::Date => tr("Datum", "Date"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub module: Module,
    pub pos: Cell,
    pub span: Cell,
}

impl Tile {
    fn new(module: Module, x: u8, y: u8, w: u8, h: u8) -> Self {
        Self {
            module,
            pos: (x, y),
            span: (w, h),
        }
    }
    pub fn gauge(module: Module, pos: Cell) -> Self {
        Self {
            module,
            pos,
            span: GAUGE_SPAN,
        }
    }

    pub fn is_gauge(self) -> bool {
        self.span == GAUGE_SPAN && matches!(self.module, Module::Cpu | Module::Gpu)
    }

    pub fn label(self) -> &'static str {
        match (self.module, self.span) {
            (Module::Cpu, GAUGE_SPAN) => tr("CPU rund", "CPU gauge"),
            (Module::Gpu, GAUGE_SPAN) => tr("GPU rund", "GPU gauge"),
            _ => self.module.label(),
        }
    }
    pub fn contains(self, (x, y): Cell) -> bool {
        let ((a, b), (w, h)) = (self.pos, self.span);
        (a..a + w).contains(&x) && (b..b + h).contains(&y)
    }
    fn overlaps(self, other: Self) -> bool {
        let ((x, y), (w, h)) = (self.pos, self.span);
        let ((a, b), (c, d)) = (other.pos, other.span);
        x < a + c && a < x + w && y < b + d && b < y + h
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Auto,
    Top,
    Right,
    Bottom,
    Left,
}
impl Edge {
    pub const ALL: [Self; 5] = [Self::Auto, Self::Top, Self::Right, Self::Bottom, Self::Left];
    pub fn vertical(self) -> bool {
        matches!(self, Self::Right | Self::Left)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Top => tr("Oben", "Top"),
            Self::Right => tr("Rechts", "Right"),
            Self::Bottom => tr("Unten", "Bottom"),
            Self::Left => tr("Links", "Left"),
        }
    }
}
pub const RAIL_WIDTH: f32 = 120.;
pub const RAIL_MIN_HEIGHT: f32 = 456.;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    pub edge: Edge,
    pub cols: u8,
    pub rows: u8,
    pub tiles: Vec<Tile>,
}

impl Default for Board {
    fn default() -> Self {
        Self::preset(0)
    }
}

impl Board {
    pub fn toolbar(&self) -> Edge {
        match self.edge {
            Edge::Auto if self.rows > self.cols || self.cols < 4 => Edge::Left,
            Edge::Auto => Edge::Top,
            Edge::Top | Edge::Bottom if self.cols < 4 => Edge::Left,
            edge => edge,
        }
    }
    pub fn preset(n: usize) -> Self {
        use Module::*;
        let t = Tile::new;
        match n {
            0 => Self {
                edge: Edge::Auto,
                cols: 4,
                rows: 2,
                tiles: vec![
                    Tile::gauge(Cpu, (0, 0)),
                    Tile::gauge(Gpu, (1, 0)),
                    t(Memory, 2, 0, 1, 1),
                    t(Storage, 3, 0, 1, 1),
                    t(Download, 2, 1, 1, 1),
                    t(Upload, 3, 1, 1, 1),
                ],
            },
            1 => Self {
                edge: Edge::Auto,
                cols: 4,
                rows: 1,
                tiles: vec![
                    t(Cpu, 0, 0, 1, 1),
                    t(Gpu, 1, 0, 1, 1),
                    t(Download, 2, 0, 1, 1),
                    t(Upload, 3, 0, 1, 1),
                ],
            },
            2 => Self {
                edge: Edge::Auto,
                cols: 5,
                rows: 2,
                tiles: vec![
                    t(Analog, 0, 0, 1, 2),
                    t(Calendar, 1, 0, 1, 2),
                    t(Cpu, 2, 0, 1, 1),
                    t(Gpu, 2, 1, 1, 1),
                    t(Download, 3, 0, 2, 1),
                    t(Upload, 3, 1, 2, 1),
                ],
            },
            _ => Self {
                edge: Edge::Auto,
                cols: 4,
                rows: 2,
                tiles: vec![
                    t(Download, 0, 0, 2, 1),
                    t(Upload, 2, 0, 2, 1),
                    t(Clock, 0, 1, 1, 1),
                    t(Uptime, 1, 1, 1, 1),
                    t(Temperatures, 2, 1, 1, 1),
                    t(Memory, 3, 1, 1, 1),
                ],
            },
        }
    }
    pub fn width(&self) -> f32 {
        CELL_X * self.cols as f32 - GAP_X
    }
    pub fn height(&self) -> f32 {
        CELL_Y * self.rows as f32 - GAP_Y
    }
    pub fn at(&self, cell: Cell) -> Option<Tile> {
        self.tiles.iter().copied().find(|t| t.contains(cell))
    }
    pub fn find(&self, module: Module) -> Option<Tile> {
        self.tiles.iter().copied().find(|t| t.module == module)
    }
    fn fits(&self, t: Tile) -> bool {
        let ((x, y), (w, h)) = (t.pos, t.span);
        (1..=2).contains(&w)
            && (1..=2).contains(&h)
            && x < self.cols
            && y < self.rows
            && x + w <= self.cols
            && y + h <= self.rows
    }
    fn vacant(&self, t: Tile) -> bool {
        self.fits(t) && self.tiles.iter().all(|other| !t.overlaps(*other))
    }
    fn space(&self, t: Tile) -> Option<Tile> {
        if self.vacant(t) {
            return Some(t);
        }
        (0..self.rows)
            .flat_map(|y| (0..self.cols).map(move |x| Tile { pos: (x, y), ..t }))
            .filter(|&tile| self.vacant(tile))
            .min_by_key(|tile| tile.pos.0.abs_diff(t.pos.0) + tile.pos.1.abs_diff(t.pos.1))
    }
    pub fn empty(&self) -> Option<Cell> {
        self.space(Tile::new(Module::Cpu, 0, 0, 1, 1))
            .map(|t| t.pos)
    }
    /// Preserve all unaffected modules. Try the vacated position first when swapping.
    pub fn place(&self, original: Tile, pos: Cell, span: Cell) -> Option<Self> {
        if original.pos == pos && original.span == span {
            return Some(self.clone());
        }
        let target = Tile {
            pos,
            span,
            ..original
        };
        if !self.fits(target) {
            return None;
        }
        let mut next = self.clone();
        let mut displaced = Vec::new();
        next.tiles.retain(|&t| {
            if t.module == original.module {
                return false;
            }
            if t.overlaps(target) {
                displaced.push(t);
                return false;
            }
            true
        });
        next.tiles.push(target);
        displaced.sort_by_key(|t| std::cmp::Reverse(t.span.0 * t.span.1));
        for mut t in displaced {
            t.pos = (
                original.pos.0 + t.pos.0.saturating_sub(pos.0),
                original.pos.1 + t.pos.1.saturating_sub(pos.1),
            );
            let spot = next.space(t)?;
            next.tiles.push(spot);
        }
        next.tiles.sort_by_key(|t| (t.pos.1, t.pos.0));
        Some(next)
    }
    /// Open a seam by shifting toward the closest usable gap. Prefer the
    /// same line, then allow carry into the next line in reading order.
    /// Always base the proposal on the drag-start board.
    pub fn insert(&self, t: Tile, anchor: Cell, vertical: bool) -> Option<Self> {
        let axis = |(x, y): Cell| if vertical { (y, x) } else { (x, y) };
        let (limit, lines) = axis((self.cols, self.rows));
        let (edge, line) = axis(anchor);
        let (width, height) = axis(t.span);
        if edge == 0 || edge >= limit || line + height > lines {
            return None;
        }
        let mut best = None;
        let mut cost = usize::MAX;
        for left in 0..=width {
            let Some(start) = edge.checked_sub(left) else {
                continue;
            };
            let moved = Tile {
                pos: axis((start, line)),
                ..t
            };
            if !self.fits(moved) {
                continue;
            }
            let mut next = Self {
                edge: self.edge,
                cols: self.cols,
                rows: self.rows,
                tiles: vec![moved],
            };
            let mut pending = Vec::new();
            for &tile in &self.tiles {
                if tile.module == t.module {
                    continue;
                }
                let (x, y) = axis(tile.pos);
                let (w, h) = axis(tile.span);
                if x < edge && x + w > edge && tile.overlaps(moved) {
                    pending.clear();
                    break;
                }
                // Place tiles closest to the seam first, on either side.
                let front = (y * limit + x) as i32;
                let pivot = (line * limit + edge) as i32;
                let (distance, backwards) = if y < line + height && line < y + h {
                    (
                        u32::from(if x < edge {
                            edge.saturating_sub(x + w)
                        } else {
                            x - edge
                        }),
                        x < edge,
                    )
                } else {
                    (
                        u32::from(limit) + (front - pivot).unsigned_abs(),
                        front < pivot,
                    )
                };
                pending.push((distance, backwards, tile));
            }
            pending.sort_by_key(|v| v.0);
            let mut score = 0;
            for (_, backwards, mut tile) in pending {
                let (x, y) = axis(tile.pos);
                // A tall neighbour can also move into another row. Use the
                // space it freed there before pushing an unrelated row.
                if (y >= line + height || y + axis(tile.span).1 <= line) && !next.vacant(tile) {
                    if let Some(alternate) = next.space(tile) {
                        let (a, b) = axis(alternate.pos);
                        score += usize::from(x.abs_diff(a)) + 64 * usize::from(y.abs_diff(b));
                        next.tiles.push(alternate);
                        continue;
                    }
                    break;
                }
                let limit = usize::from(limit);
                let mut idx = usize::from(x) + usize::from(y) * limit;
                while !next.vacant(tile) {
                    let Some(k) = (if backwards {
                        idx.checked_sub(1)
                    } else {
                        Some(idx + 1)
                    }) else {
                        break;
                    };
                    if k >= limit * usize::from(lines) {
                        break;
                    }
                    idx = k;
                    tile.pos = axis(((idx % limit) as u8, (idx / limit) as u8));
                    score += if idx / limit == usize::from(y) { 1 } else { 64 };
                }
                if !next.vacant(tile) {
                    break;
                }
                next.tiles.push(tile);
            }
            if next.tiles.len() == self.tiles.len() && score < cost {
                cost = score;
                next.tiles.sort_by_key(|t| (t.pos.1, t.pos.0));
                best = Some(next);
            }
        }
        best
    }
    /// Fill diagonals outward from the chosen corner, keeping all modules.
    /// This is a one-time arrangement. The result remains a normal free grid.
    pub fn triangle(&self, right: bool, bottom: bool) -> Self {
        let mut next = self.clone();
        let mut positions = (0u8..MAX_AXIS).flat_map(|d| (0..=d).map(move |y| (d - y, y)));
        let mut side = 1;
        for tile in &mut next.tiles {
            let (x, y) = positions.next().expect("at most 16 modules");
            side = side.max(x + y + 1);
            tile.pos = (x, y);
            tile.span = (1, 1);
        }
        next.edge = if right { Edge::Right } else { Edge::Left };
        next.cols = next.cols.max(side);
        next.rows = next.rows.max(side);
        for tile in &mut next.tiles {
            if right {
                tile.pos.0 = next.cols - 1 - tile.pos.0;
            }
            if bottom {
                tile.pos.1 = next.rows - 1 - tile.pos.1;
            }
        }
        next
    }

    /// When shrinking, reserve one cell per module before retaining larger spans.
    pub fn resized(&self, cols: u8, rows: u8) -> Self {
        let cols = cols.clamp(1, MAX_AXIS);
        let rows = rows.clamp(1, MAX_AXIS);
        if cols >= self.cols && rows >= self.rows {
            return Self {
                edge: self.edge,
                cols,
                rows,
                tiles: self.tiles.clone(),
            };
        }
        let mut next = Self {
            edge: self.edge,
            cols,
            rows,
            tiles: Vec::new(),
        };
        let mut ordered = self.tiles.clone();
        ordered.sort_by_key(|t| (t.pos.0 >= cols || t.pos.1 >= rows, t.pos.1, t.pos.0));
        let capacity = usize::from(cols) * usize::from(rows);
        ordered.truncate(capacity);
        let mut spare = capacity - ordered.len();
        for t in ordered {
            let sizes = [t.span, (t.span.0, 1), (1, t.span.1), (1, 1)];
            for span in sizes {
                let extra = (span.0 * span.1 - 1) as usize;
                let sized = Tile { span, ..t };
                if extra <= spare
                    && let Some(slot) = (if t.pos.0 < cols && t.pos.1 < rows {
                        next.vacant(sized).then_some(sized)
                    } else {
                        next.space(sized)
                    })
                {
                    next.tiles.push(slot);
                    spare -= extra;
                    break;
                }
            }
        }
        next
    }
    pub fn to_json(&self) -> Value {
        let tiles: Vec<_> = self
            .tiles
            .iter()
            .map(|t| json!([t.module.key(), t.pos.0, t.pos.1, t.span.0, t.span.1]))
            .collect();
        json!({"edge":self.edge as u8,"cols":self.cols,"rows":self.rows,"tiles":tiles})
    }
    pub fn from_json(v: &Value) -> Option<Self> {
        let num = |n: &Value| u8::try_from(n.as_u64()?).ok();
        let (cols, rows) = (num(&v["cols"])?, num(&v["rows"])?);
        if !(1..=MAX_AXIS).contains(&cols) || !(1..=MAX_AXIS).contains(&rows) {
            return None;
        }
        let mut board = Self {
            edge: v["edge"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .and_then(|i| Edge::ALL.get(i).copied())
                .unwrap_or(Edge::Auto),
            cols,
            rows,
            tiles: vec![],
        };
        let list = v["tiles"].as_array()?;
        if list.is_empty() || list.len() > MAX_MODULES {
            return None;
        }
        for v in list {
            let name = v[0].as_str()?;
            let module = Module::ALL.into_iter().find(|m| m.key() == name)?;
            let t = Tile::new(module, num(&v[1])?, num(&v[2])?, num(&v[3])?, num(&v[4])?);
            if board.find(module).is_some() || !board.vacant(t) {
                return None;
            }
            board.tiles.push(t);
        }
        Some(board)
    }
}

pub struct Editor {
    pub draft: Board,
    pub selected: Option<Cell>,
    pub drag: Option<(Tile, Cell)>,
    pressed: Option<(Cell, Pos2)>,
    pub undo: Vec<Board>,
    pub removed: usize,
}

impl Editor {
    pub fn new(board: &Board) -> Self {
        Self {
            draft: board.clone(),
            selected: None,
            pressed: None,
            drag: None,
            undo: Vec::new(),
            removed: 0,
        }
    }
    pub fn current(&self) -> Option<Tile> {
        self.selected.and_then(|cell| self.draft.at(cell))
    }
    pub fn press_cell(&mut self, cell: Cell, pos: Pos2) {
        self.selected = Some(self.draft.at(cell).map_or(cell, |tile| tile.pos));
        self.pressed = Some((cell, pos));
        self.removed = 0;
    }
    pub fn move_pointer(&mut self, pos: Pos2) {
        // A click selects immediately. Allow small movements before lifting the tile.
        if self.drag.is_none()
            && let Some((cell, origin)) = self.pressed
            && pos.distance(origin) > 6.
            && let Some(tile) = self.draft.at(cell)
        {
            self.drag = Some((tile, (cell.0 - tile.pos.0, cell.1 - tile.pos.1)));
        }
    }
    pub fn handling_pointer(&self, input: &InputState) -> bool {
        // Keyboard shortcuts run before the grid processes this frame's press.
        self.pressed.is_some() || input.pointer.primary_pressed()
    }
    pub fn cancel_drag(&mut self) {
        self.pressed = None;
        self.drag = None;
    }
    pub fn change(&mut self, board: Board, selection: Option<Cell>) {
        if board != self.draft {
            if self.undo.len() == 48 {
                self.undo.remove(0);
            }
            self.undo.push(std::mem::replace(&mut self.draft, board));
        }
        self.selected = selection;
        self.cancel_drag();
        self.removed = 0;
    }
    pub fn undo(&mut self) {
        if let Some(prev) = self.undo.pop() {
            self.draft = prev;
        }
        self.selected = None;
        self.cancel_drag();
        self.removed = 0;
    }
    pub fn grid(&mut self, cols: u8, rows: u8) {
        let count = self.draft.tiles.len();
        self.change(self.draft.resized(cols, rows), None);
        self.removed = count - self.draft.tiles.len();
    }
    pub fn remove(&mut self) {
        if let Some(t) = self.current() {
            let mut board = self.draft.clone();
            board.tiles.retain(|v| v.module != t.module);
            self.change(board, Some(t.pos));
        }
    }
    /// Round instruments are shortcuts for the existing CPU/GPU tiles. Keep
    /// the other modules in place, even when adding both gauges in succession.
    pub fn pick_gauge(&mut self, module: Module) {
        let index = self.draft.tiles.iter().position(|t| t.module == module);
        if !matches!(module, Module::Cpu | Module::Gpu)
            || (index.is_none() && self.draft.tiles.len() >= MAX_MODULES)
        {
            return;
        }
        let mut next = self.draft.clone();
        let preferred = index
            .map(|i| next.tiles.remove(i).pos)
            .or(self.selected)
            .unwrap_or_default();
        let gauge = Tile::gauge(module, preferred);
        next.rows = next.rows.max(GAUGE_SPAN.1);
        // Prefer a free vertical pair. A full grid grows to the right, or
        // down when already at the column limit. Undo restores the whole edit.
        let placed = loop {
            if let Some(tile) = next.space(gauge) {
                break tile;
            }
            if next.cols < MAX_AXIS {
                next.cols += 1;
            } else if next.rows < MAX_AXIS {
                next.rows += 1;
            } else {
                return;
            }
        };
        next.tiles.insert(index.unwrap_or(next.tiles.len()), placed);
        self.change(next, Some(placed.pos));
    }

    pub fn pick(&mut self, m: Module) {
        if let Some(t) = self.draft.find(m) {
            if t.is_gauge() {
                // The regular button is labelled "CPU 1×1" or "GPU 1×1" here.
                if let Some(board) = self.draft.place(t, t.pos, (1, 1)) {
                    self.change(board, Some(t.pos));
                }
                return;
            }
            self.selected = Some(t.pos);
            self.removed = 0;
            return;
        }
        let Some(pos) = self.selected.or_else(|| self.draft.empty()) else {
            return;
        };
        let mut board = self.draft.clone();
        if let Some(t) = board.tiles.iter_mut().find(|t| t.contains(pos)) {
            t.module = m
        } else {
            if board.tiles.len() >= MAX_MODULES {
                return;
            }
            board.tiles.push(Tile {
                module: m,
                pos,
                span: (1, 1),
            });
        }
        self.change(board, Some(pos));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_shortcuts_keep_the_full_network_layout_and_undo_each_addition() {
        let network = Board::preset(3);
        let mut editor = Editor::new(&network);
        editor.selected = Some((0, 0));
        editor.pick_gauge(Module::Cpu);
        let first = editor.draft.clone();
        editor.pick_gauge(Module::Gpu);
        let both = &editor.draft;
        assert_eq!((both.cols, both.rows, both.tiles.len()), (6, 2, 8));
        assert!(network.tiles.iter().all(|t| both.tiles.contains(t)));
        for (x, module) in [(4, Module::Cpu), (5, Module::Gpu)] {
            let tile = both.find(module).unwrap();
            assert!(tile.is_gauge());
            assert_eq!(tile.pos, (x, 0));
            assert_eq!(both.at((x, 1)), Some(tile));
        }
        assert_eq!(Board::from_json(&both.to_json()).as_ref(), Some(both));
        editor.undo();
        assert_eq!(editor.draft, first);
        editor.undo();
        assert_eq!(editor.draft, network);
    }

    #[test]
    fn round_shortcut_converts_an_existing_tile_once_and_keeps_its_identity() {
        let strip = Board::preset(1);
        let mut editor = Editor::new(&strip);
        editor.selected = Some((2, 0));
        editor.pick_gauge(Module::Gpu);
        assert_eq!(editor.draft.rows, 2);
        assert_eq!(editor.draft.tiles.len(), strip.tiles.len());
        assert_eq!(editor.current(), Some(Tile::new(Module::Gpu, 1, 0, 1, 2)));
        assert_eq!(
            editor.current().unwrap().label(),
            tr("GPU rund", "GPU gauge")
        );
        editor.pick_gauge(Module::Gpu);
        assert_eq!(editor.undo.len(), 1);
        editor.undo();
        assert_eq!(editor.draft, strip);
    }

    #[test]
    fn round_shortcut_uses_selected_gap_and_respects_both_limits() {
        let mut editor = Editor::new(&Board::preset(3).resized(8, 3));
        editor.selected = Some((7, 2));
        editor.pick_gauge(Module::Cpu);
        assert_eq!(editor.selected, Some((7, 1)));
        assert_eq!((editor.draft.cols, editor.draft.rows), (8, 3));
        assert!(editor.draft.at((4, 0)).is_none());

        let mut full = Board::preset(1).resized(MAX_AXIS, 1);
        full.tiles = Module::ALL
            .into_iter()
            .enumerate()
            .map(|(i, m)| Tile::new(m, i as u8, 0, 1, 1))
            .collect();
        let mut editor = Editor::new(&full);
        editor.pick_gauge(Module::Cpu);
        editor.pick_gauge(Module::Gpu);
        assert_eq!(editor.draft.tiles.len(), MAX_MODULES);
        assert_eq!((editor.draft.cols, editor.draft.rows), (MAX_AXIS, 2));
        assert_eq!(
            Board::from_json(&editor.draft.to_json()),
            Some(editor.draft)
        );
    }

    #[test]
    fn regular_button_returns_to_small_chart_in_place_and_undo_restores_gauge() {
        let system = Board::preset(0);
        let mut editor = Editor::new(&system);
        editor.pick(Module::Gpu);
        assert_eq!(editor.current(), Some(Tile::new(Module::Gpu, 1, 0, 1, 1)));
        assert!(editor.draft.at((1, 1)).is_none());
        assert!(editor.draft.at((0, 0)).unwrap().is_gauge());
        editor.undo();
        assert_eq!(editor.draft, system);
    }

    #[test]
    fn full_width_grid_makes_room_below_without_losing_any_tile() {
        let full = Board {
            edge: Edge::Top,
            cols: 16,
            rows: 2,
            tiles: Module::ALL
                .into_iter()
                .enumerate()
                .map(|(i, m)| Tile::new(m, (i % 8 * 2) as u8, (i / 8) as u8, 2, 1))
                .collect(),
        };
        let mut editor = Editor::new(&full);
        editor.pick_gauge(Module::Cpu);
        assert_eq!((editor.draft.cols, editor.draft.rows), (16, 4));
        assert!(
            full.tiles[1..]
                .iter()
                .all(|t| editor.draft.tiles.contains(t))
        );
        assert_eq!(editor.current(), Some(Tile::gauge(Module::Cpu, (0, 2))));
        editor.undo();
        assert_eq!(editor.draft, full);
    }

    #[test]
    fn gauges_fit_every_grid_without_moving_another_module() {
        for cols in 1..=MAX_AXIS {
            for rows in 1..=MAX_AXIS {
                let original = Board::preset(3).resized(cols, rows);
                let mut editor = Editor::new(&original);
                for module in [Module::Cpu, Module::Gpu] {
                    editor.pick_gauge(module);
                    assert!(editor.current().is_some_and(Tile::is_gauge));
                    assert!(
                        original
                            .tiles
                            .iter()
                            .all(|t| editor.draft.tiles.contains(t))
                    );
                    assert_eq!(
                        Board::from_json(&editor.draft.to_json()).as_ref(),
                        Some(&editor.draft)
                    );
                }
            }
        }
    }

    #[test]
    fn click_then_drag_keeps_the_grabbed_cell_and_draft() {
        let board = Board::preset(0);
        let mut editor = Editor::new(&board);
        let origin = Pos2::new(340., 300.);
        editor.press_cell((1, 1), origin);
        editor.move_pointer(Pos2::new(346., 300.));
        assert_eq!(editor.selected, Some((1, 0)));
        assert!(editor.drag.is_none());
        editor.cancel_drag();
        assert_eq!(editor.current().unwrap().module, Module::Gpu);

        editor.press_cell((1, 1), origin);
        editor.move_pointer(Pos2::new(347., 300.));
        assert_eq!(editor.drag, Some((board.at((1, 1)).unwrap(), (0, 1))));
        editor.cancel_drag();
        editor.move_pointer(Pos2::new(530., 120.));
        assert!(editor.drag.is_none());
        assert_eq!(editor.draft, board);
        assert!(editor.undo.is_empty());
    }

    #[test]
    fn dragging_from_a_blank_cell_cannot_pick_up_a_neighbor() {
        let mut editor = Editor::new(&Board::preset(1).resized(5, 1));
        editor.press_cell((4, 0), Pos2::new(950., 200.));
        editor.move_pointer(Pos2::new(120., 200.));
        assert_eq!(editor.selected, Some((4, 0)));
        assert!(editor.drag.is_none());
    }

    #[test]
    fn presets_and_every_grid_size_round_trip() {
        for n in 0..4 {
            let b = Board::preset(n);
            for cols in 1..=MAX_AXIS {
                for rows in 1..=MAX_AXIS {
                    let s = b.resized(cols, rows);
                    assert_eq!(
                        s.tiles.len(),
                        b.tiles.len().min(usize::from(cols) * usize::from(rows))
                    );
                    assert_eq!(Board::from_json(&s.to_json()), Some(s));
                }
            }
        }
    }
    #[test]
    fn triangle_fits_each_corner_and_is_just_an_editable_board() {
        let b = Board::preset(0).resized(16, 16);
        for right in [true, false] {
            for bottom in [true, false] {
                let corner = b.triangle(right, bottom);
                for x in 0..16 {
                    for y in 0..16 {
                        let c = (
                            if right { 15 - x } else { x },
                            if bottom { 15 - y } else { y },
                        );
                        assert_eq!(corner.at(c).is_some(), x + y < 3);
                    }
                }
                assert_eq!(Board::from_json(&corner.to_json()), Some(corner.clone()));
                let mut editor = Editor::new(&b);
                editor.change(corner, None);
                editor.undo();
                assert_eq!(editor.draft, b);
            }
        }
        let small = Board::preset(1).triangle(false, true);
        assert_eq!((small.cols, small.rows), (4, 3));
    }
    #[test]
    fn full_size_sparse_board_and_last_cell_do_not_overflow() {
        let mut b = Board {
            edge: Edge::Auto,
            cols: 16,
            rows: 16,
            tiles: vec![],
        };
        for (i, m) in Module::ALL.into_iter().enumerate() {
            b.tiles.push(Tile::new(m, i as u8, 15, 1, 1));
        }
        let moved = b.insert(b.tiles[0], (15, 15), false).unwrap();
        assert_eq!(moved.tiles.len(), 16);
        assert_eq!(moved.find(Module::Cpu).unwrap().pos, (14, 15));
        let v = moved.to_json();
        assert_eq!(Board::from_json(&v), Some(moved));
        let mut invalid = v.clone();
        invalid["tiles"]
            .as_array_mut()
            .unwrap()
            .push(json!(["cpu", 0, 0, 1, 1]));
        assert!(Board::from_json(&invalid).is_none());
        for key in ["cols", "rows"] {
            let mut large = v.clone();
            large[key] = json!(17);
            assert!(Board::from_json(&large).is_none());
        }
        let column = b.resized(1, 16);
        let shifted = column
            .insert(column.at((0, 0)).unwrap(), (0, 15), true)
            .unwrap();
        assert_eq!(shifted.tiles.len(), 16);
        assert_eq!(Board::from_json(&shifted.to_json()), Some(shifted));
    }
    #[test]
    fn strip_change_and_undo() {
        let mut e = Editor::new(&Board::preset(1));
        e.grid(5, 1);
        assert_eq!(e.draft.empty(), Some((4, 0)));
        e.pick(Module::Storage);
        assert_eq!(e.draft.tiles.len(), 5);
        e.grid(3, 1);
        assert_eq!(e.removed, 2);
        e.undo();
        assert_eq!(e.draft.find(Module::Storage).unwrap().pos, (4, 0));
    }
    #[test]
    fn move_swap_resize_and_remove() {
        let mut e = Editor::new(&Board::preset(1));
        let cpu = e.draft.at((0, 0)).unwrap();
        let swapped = e.draft.place(cpu, (1, 0), (1, 1)).unwrap();
        assert_eq!(swapped.at((0, 0)).unwrap().module, Module::Gpu);
        assert!(swapped.place(cpu, (3, 0), (2, 1)).is_none());
        e.selected = Some((1, 0));
        e.remove();
        assert!(e.draft.place(cpu, (0, 0), (2, 1)).is_some());
        e.pick(Module::Calendar);
        assert_eq!(e.current().unwrap().module, Module::Calendar);
    }
    #[test]
    fn opening_seams_uses_local_holes_and_does_not_close_other_gaps() {
        use Module::*;
        let strip = Board::preset(1);
        let order = |b: &Board| {
            (0..b.cols)
                .map(|x| b.at((x, 0)).map(|t| t.module))
                .collect::<Vec<_>>()
        };
        let shifted = strip
            .insert(strip.at((3, 0)).unwrap(), (1, 0), false)
            .unwrap();
        assert_eq!(
            order(&shifted),
            [Some(Cpu), Some(Upload), Some(Gpu), Some(Download)]
        );
        let shifted = strip
            .insert(strip.at((0, 0)).unwrap(), (3, 0), false)
            .unwrap();
        assert_eq!(
            order(&shifted),
            [Some(Gpu), Some(Download), Some(Cpu), Some(Upload)]
        );
        let b = strip.resized(6, 1);
        let b = b.place(b.find(Upload).unwrap(), (5, 0), (1, 1)).unwrap();
        let b = b.place(b.find(Download).unwrap(), (4, 0), (1, 1)).unwrap();
        assert_eq!(Board::from_json(&b.to_json()), Some(b.clone()));
        let shifted = b.insert(b.find(Upload).unwrap(), (1, 0), false).unwrap();
        assert_eq!(
            order(&shifted),
            [
                Some(Cpu),
                Some(Upload),
                Some(Gpu),
                None,
                Some(Download),
                None
            ]
        );
    }

    #[test]
    fn carry_to_next_row_and_vertical_insert() {
        use Module::*;
        let t = Tile::new;
        let b = Board {
            edge: Edge::Auto,
            cols: 4,
            rows: 2,
            tiles: vec![
                t(Cpu, 0, 0, 2, 1),
                t(Gpu, 2, 0, 1, 1),
                t(Clock, 3, 0, 1, 1),
                t(Calendar, 0, 1, 1, 1),
                t(Uptime, 1, 1, 1, 1),
            ],
        };
        let moved = b.insert(b.find(Uptime).unwrap(), (2, 0), false).unwrap();
        assert_eq!(moved.at((2, 0)).unwrap().module, Uptime);
        assert_eq!(moved.at((0, 1)).unwrap().module, Clock);
        assert_eq!(moved.at((1, 1)).unwrap().module, Calendar);
        let b = Board {
            edge: Edge::Auto,
            cols: 1,
            rows: 4,
            tiles: vec![
                t(Cpu, 0, 0, 1, 1),
                t(Gpu, 0, 1, 1, 1),
                t(Clock, 0, 2, 1, 1),
                t(Uptime, 0, 3, 1, 1),
            ],
        };
        let moved = b.insert(b.find(Cpu).unwrap(), (0, 3), true).unwrap();
        assert_eq!(moved.at((0, 2)).unwrap().module, Cpu);
        assert_eq!(moved.at((0, 1)).unwrap().module, Clock);
    }

    #[test]
    fn adjacent_row_and_partial_swaps_use_the_local_vacancy() {
        use Module::*;
        let b = Board::preset(0);
        let moved = b.insert(b.find(Storage).unwrap(), (1, 0), false).unwrap();
        assert_eq!(moved.find(Download).unwrap().pos, (1, 1));
        assert_eq!(moved.find(Upload).unwrap().pos, (3, 1));
        let a = Tile::new(Cpu, 3, 0, 2, 1);
        let b = Board {
            edge: Edge::Auto,
            cols: 6,
            rows: 1,
            tiles: vec![a, Tile::new(Gpu, 5, 0, 1, 1)],
        };
        let moved = b.place(a, (4, 0), a.span).unwrap();
        assert_eq!(moved.find(Gpu).unwrap().pos, (3, 0));
    }
    #[test]
    fn lower_edge_of_tall_neighbours_keeps_order() {
        use Module::*;
        let t = Tile::new;
        let b = Board {
            edge: Edge::Auto,
            cols: 4,
            rows: 2,
            tiles: vec![
                t(Cpu, 0, 0, 1, 2),
                t(Gpu, 1, 0, 1, 2),
                t(Clock, 2, 0, 1, 2),
                t(Uptime, 3, 1, 1, 1),
            ],
        };
        let moved = b.insert(b.find(Uptime).unwrap(), (1, 1), false).unwrap();
        assert_eq!(moved.at((2, 1)).unwrap().module, Gpu);
        assert_eq!(moved.at((3, 1)).unwrap().module, Clock);
        let smaller = Board::preset(3).resized(3, 2);
        let narrow = smaller.resized(2, 2);
        for tile in &smaller.tiles {
            if tile.pos.0 < 2 {
                assert_eq!(narrow.at(tile.pos).unwrap().module, tile.module)
            }
        }
    }

    #[test]
    fn insertions_never_drop_or_resize_a_module() {
        for n in 0..4 {
            let b = Board::preset(n);
            for &source in &b.tiles {
                for x in 0..b.cols {
                    for y in 0..b.rows {
                        for vertical in [true, false] {
                            if let Some(next) = b.insert(source, (x, y), vertical) {
                                assert_eq!(Board::from_json(&next.to_json()), Some(next.clone()));
                                for t in &b.tiles {
                                    assert_eq!(next.find(t.module).unwrap().span, t.span)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn malformed_grids_are_never_loaded() {
        for tiles in [
            json!([]),
            json!([["cpu", 0, 0, 1, 2], ["gpu", 0, 1, 1, 1]]),
            json!([["cpu", 255, 0, 1, 1]]),
            json!([["cpu", 0, 0, 3, 1]]),
            json!([["cpu", 0, 0, 1, 1], ["cpu", 1, 0, 1, 1]]),
        ] {
            assert!(Board::from_json(&json!({"cols":4,"rows":2,"tiles":tiles})).is_none());
        }
    }
}
