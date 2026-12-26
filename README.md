# <img src="widget.png" width="48" height="48" alt=""> Libre Panel 1.0 Widget Version

We extended the code of [**Libre Panel 1.0**](https://github.com/syntensa/libre-panel/tree/v1.0.0) with a desktop widget. We have no other connection to the Libre Panel team and claim no ownership of the original project.

**Thank you to [syntensa and all Libre Panel contributors](https://github.com/syntensa/libre-panel).**

Keep CPU and GPU load, temperatures and network traffic in view while a game, a render or a large download runs. This unofficial add-on works without a USB display.

**[Widget 0.40](https://github.com/WaveboSF/libre_panel_widget/releases/tag/v0.40)** · [Installation](INSTALL.md) · [Changes](CHANGELOG.md) · [Credits and licenses](CREDITS.md)

![Monitor with two temperature gauges, download and upload histories in Sapphire](docs/monitor.png)

## Choose a view

**Monitor** shows the last minute of CPU and GPU activity alongside separate download and upload charts. Read temperatures below the gauges and memory use in the header. Each graph scales independently.

**Panorama** adds a clock, the local date and a Monday-first calendar. The current day is highlighted. Here it is with the Aurora theme.

![Panorama with a clock, calendar and four live charts over an aurora](docs/panorama.png)

**Compact** keeps the two loads, two temperatures and both transfer rates on one line. Click the arrow to expand it or press **M**.

![Compact view in Gold Nebula](docs/compact.png)

Screenshots use simulated readings. A dash in the widget means the sensor has no usable reading. Zero is a measured value.

## Appearance

Click the theme name or press **T**. Choose from 16 glass themes adapted from **8K_control** or select **Aurora**. The gallery previews the backgrounds. A selection updates both the wallpaper and the chart colors.

![The theme gallery with Sapphire selected and Aurora in the toolbar](docs/themes.png)

**Space photography** · Earth and Milky Way use NASA photographs from Artemis II. Red Nebula and Gold Nebula use two crops of a Spitzer image credited to NASA/JPL-Caltech/University of Wisconsin. See the [original photographs and credits](CREDITS.md#space-photography). NASA does not endorse this app.

Drag a free area to move the widget. Drag the percentage left or right, or pull the lower-right corner to resize the entire widget. Click the percentage to reset to 100%. The **+** and **−** controls change the size by ten percentage points. Monitor and Panorama share one size (25–300%). Compact remembers its own size (50–300%).

The half-circle changes background opacity and the pin keeps the panel above other windows where supported. The desktop controls window placement. German and English follow your system language.

## Downloads

| Platform | Install for your account | Portable |
| --- | --- | --- |
| Linux x86-64 | [Setup](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.40/Libre-Panel-1.0-Widget-Version-0.40-Linux-Setup-amd64.run) | [tar.gz](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.40/Libre-Panel-1.0-Widget-Version-0.40-Linux-amd64.tar.gz) |
| macOS 12+ · Apple silicon and Intel | [Setup](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.40/Libre-Panel-1.0-Widget-Version-0.40-macOS-universal-Setup.zip) | [App](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.40/Libre-Panel-1.0-Widget-Version-0.40-macOS-universal.zip) |
| Windows 11 x64 | [Setup](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.40/Libre-Panel-1.0-Widget-Version-0.40-Windows-Setup-x64.exe) | [ZIP](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.40/Libre-Panel-1.0-Widget-Version-0.40-Windows-x64.zip) |

[SHA-256 checksums](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.40/SHA256SUMS) · [Corresponding source for all six downloads](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.40/Libre-Panel-1.0-Widget-Version-0.40-source.tar.gz)

This repository contains the Linux Rust edition. The separate source archive includes the widget source, platform readers, upstream modules and packaging scripts. Start with the archive’s top-level `README.md`. It explains how to build the updated Windows version and recover the exact sources for the unchanged Linux and macOS packages.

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
