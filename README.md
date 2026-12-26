# <img src="widget.png" width="48" height="48" alt=""> Libre Panel 1.0 Widget Version

We extended the code of [**Libre Panel 1.0**](https://github.com/syntensa/libre-panel/tree/v1.0.0) with a desktop widget. We have no other connection to the Libre Panel team and claim no ownership of the original project.

**Thank you to [syntensa and all Libre Panel contributors](https://github.com/syntensa/libre-panel).**

Keep CPU and GPU load, temperatures and network traffic in view while a game, a render or a large download runs. This unofficial add-on works without a USB display.

**[Widget 0.50](https://github.com/WaveboSF/libre_panel_widget/releases/tag/v0.50)** · [Downloads](#downloads) · [Installation](INSTALL.md) · [Changes](CHANGELOG.md) · [Credits and licenses](CREDITS.md)

**New in 0.50** · [Build your own layout](#build-your-own-layout) with up to 16 modules. Arrange a narrow strip along one edge of the desktop or tuck a clock and your favorite readings into a corner.

![Monitor with two temperature gauges, download and upload histories in Sapphire](docs/monitor.png)

## Choose a view

**Monitor** shows the last minute of CPU and GPU activity alongside separate download and upload charts. Read temperatures below the gauges and memory use in the header. Each graph scales independently.

**Panorama** adds a clock, the local date and a Monday-first calendar. Press **K** or click the side button to move the calendar between the left and right sides. Here it is with the Aurora theme.

![Panorama with a clock, calendar and four live charts over an aurora](docs/panorama.png)

**Compact** keeps the two loads, two temperatures and both transfer rates on one line. Click the arrow to expand it or press **M** to switch between Compact and your last full layout, including Custom.

![Compact view in Gold Nebula](docs/compact.png)

All screenshots use simulated sensor readings. A dash in the widget means the sensor has no usable reading. Zero is a measured value.

## Build your own layout

Press **E** or click the grid icon to open the editor. Start with a preset or choose 1–16 rows and 1–16 columns. The grid holds up to 16 distinct modules. Try a digital or analog clock alongside the calendar, uptime, system drive usage and live charts.

**CPU gauge** and **GPU gauge** are the two live dials on the left of the module list. Hover over either one to preview temperature and history. Click to add the dial or convert your existing CPU or GPU module. Each gauge uses two vertical cells and counts as one module. The grid grows if necessary and keeps other modules in place. Click **CPU 1×1** or **GPU 1×1** to switch back to a compact chart.

![Layout editor with two live gauge previews and a six-column network layout](docs/editor.png)

1. **Add a module.** Click a cell and choose a module below the grid. A dot marks a module already in use. Click its name to select it in the grid. A module can span one or two cells in each direction and still counts once.
2. **Move, swap or insert.** Left-click a module in the grid to select it. Hold the left mouse button and drag. You can also start dragging on the first press. Aim at an empty cell to move, the center of another module to swap or a shared edge to insert. Check the preview and release the button to place the module. Press **Esc** or release outside the grid to cancel the move.
3. **Choose a toolbar position.** Place it on either side or, for layouts at least four columns wide, along the top or bottom. **Auto** moves it to the left on narrow or tall grids.
4. **Save your layout.** Press **Enter** to save as **Custom** or **Esc** to discard the draft. Empty cells stay blank after a restart.

**Delete** removes the selected module. Shrinking the grid moves any excess modules back to the list. Use **Undo** or **Ctrl+Z** (**Command+Z** on Mac) to restore the previous arrangement.

The four corner buttons arrange the current modules in a triangle of single cells. You can still move or resize them afterward.

![Custom layout arranged in a corner of the desktop](docs/corner.png)

## Appearance

Click the theme name or press **T**. Choose from 16 glass themes adapted from **8K_control** or select **Aurora**. The gallery previews the backgrounds. A selection updates both the wallpaper and the chart colors.

![The theme gallery with Sapphire selected and Aurora in the toolbar](docs/themes.png)

**Space photography** · Earth and Milky Way use NASA photographs from Artemis II. Red Nebula and Gold Nebula use two crops of a Spitzer image credited to NASA/JPL-Caltech/University of Wisconsin. See the [original photographs and credits](CREDITS.md#space-photography). NASA does not endorse this app.

Drag a free area to move the widget. Drag the percentage left or right, or pull the lower-right corner to resize the entire widget. The **+** and **−** controls change the size by ten percentage points. Click the percentage or press **0** to reset to 100%. Monitor and Panorama share one size (25–300%). Compact, Custom and the editor each remember their own zoom.

The widget adjusts new layouts to the current screen and desktop scaling. It restores the last valid window position when the screen is available. On native Wayland, the compositor controls placement.

The half-circle changes background opacity and the pin keeps the panel above other windows where supported. German and English follow your system language.

## Downloads

The minimum supported display resolution is **1920×1080 (Full HD)**. See [installation and verification](INSTALL.md) before opening a download.

| Platform | Install for your account | Portable |
| --- | --- | --- |
| Linux x86-64 | [Setup](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.50/Libre-Panel-1.0-Widget-Version-0.50-Linux-Setup-amd64.run) | [tar.gz](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.50/Libre-Panel-1.0-Widget-Version-0.50-Linux-amd64.tar.gz) |
| macOS 12+ · Apple silicon and Intel | [Setup](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.50/Libre-Panel-1.0-Widget-Version-0.50-macOS-universal-Setup.zip) | [App](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.50/Libre-Panel-1.0-Widget-Version-0.50-macOS-universal.zip) |
| Windows 11 x64 | [Setup](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.50/Libre-Panel-1.0-Widget-Version-0.50-Windows-Setup-x64.exe) | [ZIP](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.50/Libre-Panel-1.0-Widget-Version-0.50-Windows-x64.zip) |

[SHA-256 checksums](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.50/SHA256SUMS) · [Corresponding source for all six downloads](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.50/Libre-Panel-1.0-Widget-Version-0.50-source.tar.gz)

This repository contains the Linux Rust edition. The separate source archive includes the widget source, platform readers, upstream modules and packaging scripts for all three platforms. Start with `rust/widget/README.md` in the archive.

## How readings work

The widget samples locally once a second. It keeps up to 60 readings in memory. It stores your display preferences in your account. No account, external monitoring service or telemetry is required.

- Network speeds use decimal bytes per second across non-loopback interfaces. Bridges and VPN tunnels may count traffic twice.
- Temperature and GPU support depend on hardware, drivers and permissions. On Windows, the widget uses a valid HWiNFO CPU reading first. Otherwise it can read the existing ASUS firmware sensor directly. This worked on the ROG Flow Z13 GZ301VU without HWiNFO or administrator rights. The widget installs no sensor driver.
- On a hybrid Windows laptop with one NVIDIA card, both GPU readings come from the NVIDIA driver when available. Other Windows GPUs use system performance counters and supported sensors.

## Build from source on Linux

With Rust 1.95 or newer and a native linker, run these commands at the repository root.

```sh
cargo test --release --locked
cargo run --release --locked
```

For one JSON reading, run `target/release/libre-panel-widget --sample`. There is no need to build the upstream application. The selected upstream crates are included in [vendor/libre-panel](vendor/libre-panel).

## Contributors

[**S.F. WaveboSF**](https://github.com/WaveboSF) designs and maintains the desktop widget, tests it on real machines and decides what ships. [**OpenAI Codex**](https://github.com/codex) helps with Rust development, debugging, tests and documentation. [**Claude**](https://claude.ai/) helps design how modules move in the layout editor and suggests test cases.

Our toucan has been running benchmarks.

> “I closed the widget to see how much CPU it was using. The graph disappeared. I’ve repeated the experiment six times. Very consistent.” 📉

## Credits and license

Please send widget issues to [this repository](https://github.com/WaveboSF/libre_panel_widget/issues).

The combined widget is distributed under [GPL-3.0-or-later](LICENSE), without warranty. The original code, fonts, themes and photographs retain their respective credits and terms. See [Credits](CREDITS.md) and the [original notices](NOTICE.md).
