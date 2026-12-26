# Credits and license

We extended the code of [**Libre Panel 1.0**](https://github.com/syntensa/libre-panel/tree/v1.0.0) with a desktop widget. We have no other connection to the Libre Panel team and claim no ownership of the original project.

**Thank you to [syntensa and all Libre Panel contributors](https://github.com/syntensa/libre-panel).**

![About the widget and the space photographs](docs/about.png)

## Original project

- [Libre Panel](https://github.com/syntensa/libre-panel) by syntensa and the Libre Panel contributors, version [1.0.0](https://github.com/syntensa/libre-panel/tree/fc8c08555b5a3312f7492027707815b0bd99769d), GPL-3.0-or-later.
- The [vendor directory](vendor/libre-panel) contains a selection of its Rust crates, including the original Linux sensors. We restricted the workspace member list to those dependencies and retained the upstream version metadata used by its build script.
- [Linux counters](src/system.rs) are excerpted from [the original system reader](https://github.com/syntensa/libre-panel/blob/fc8c08555b5a3312f7492027707815b0bd99769d/rust/app/src/system.rs).
- The complete [original notices](NOTICE.md) are preserved for attribution. They also cover parts of the upstream application that the widget does not ship.

## Desktop add-on

The software was adapted on 26 December 2026. Changes include a desktop window with three built-in views, local preferences, platform sensor integrations, a separate app icon, a theme gallery and per-user installers. Widget 0.50 adds a [layout editor](README.md#build-your-own-layout), a Custom view and a movable toolbar.

The Linux edition in this repository was extracted from the cross-platform widget. Platform-specific readers and installers are included in the [complete source distribution](https://github.com/WaveboSF/libre_panel_widget/releases/download/v0.50/Libre-Panel-1.0-Widget-Version-0.50-source.tar.gz).

Names and trademarks belong to their respective owners.

## Space photography

| Theme | Original photograph | Credit |
| --- | --- | --- |
| Earth | [Artemis II · art002e009288](https://images.nasa.gov/details/art002e009288) | NASA |
| Milky Way | [Artemis II · art002e012588](https://images.nasa.gov/details/art002e012588) | NASA |
| Red Nebula and Gold Nebula | [Spitzer · Celestial Sea of Stars · PIA12071](https://science.nasa.gov/photojournal/celestial-sea-of-stars/) | NASA/JPL-Caltech/University of Wisconsin |

The backgrounds use cropped, darkened and partly recolored photographs from 8K_control. The two nebula themes show different parts of the same photograph. The photographs are outside the MIT license. NASA does not endorse this app.

## Themes, fonts and other software

- The 16 glass themes use images and color palettes from **8K_control** (a2b25c5). See the [MIT license for those assets](themes/LICENSE) and the [separate photo credits](themes/PHOTOS.txt).
- The Aurora background was generated for this widget with OpenAI image generation. The [widget symbol](widget.svg) was designed separately for this desktop add-on.
- Barlow SemiBold by Jeremy Tribby and JetBrains Mono Medium by JetBrains are bundled under the [Barlow](data/fonts/OFL-Barlow.txt) and [JetBrains Mono](data/fonts/OFL-JetBrainsMono.txt) SIL Open Font Licenses.
- Each download includes its own THIRD-PARTY.txt with dependency and font notices. The Linux list is also [available here](docs/THIRD-PARTY.txt).

## Distribution

Original work © Libre Panel contributors. The combined program is free software under the [GNU General Public License, version 3 or later](LICENSE). You may redistribute and modify it under those terms. It is distributed without warranty. Individual components retain their own copyright notices and licenses.
