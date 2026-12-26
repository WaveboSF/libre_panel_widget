# Widget 0.50 · 26 December 2026

**Updated download** · If your editor has no **CPU gauge** or **GPU gauge** buttons, [download the refreshed 0.50 package](README.md#downloads) and its matching checksum. Existing layouts remain compatible.

- Preview both gauges in the module list. One click adds or converts a gauge without moving other modules. Undo restores the previous grid size as well.
- Select and drag with the left mouse button alone. Undo also recognizes a quick Ctrl+Z or Command+Z.
- Press **E** to [build a custom layout](README.md#build-your-own-layout) with up to 16 modules. New choices include system drive usage, uptime and an analog clock.
- Move, swap and insert modules with a live preview. Resize individual modules, undo changes and leave cells empty. Four corner buttons arrange modules in a triangle.
- Place the toolbar on either side, or at the top or bottom of a wide grid. Custom and the editor each remember their own zoom.
- Press **K** to switch calendar sides in Panorama. **M** returns from Compact to the last full layout.
- New layouts adapt to screen size and desktop scaling. The minimum supported display resolution is 1920×1080 (Full HD).
- The widget saves the last valid position 300–700 ms after a move, depending on CPU load, and saves pending changes on close. It checks for a visible screen before restoring the window. Native Wayland leaves placement to the compositor.

# Widget 0.40 · 26 December 2026

First public release of the independent desktop add-on based on Libre Panel 1.0.0.

The Windows installer, portable ZIP and corresponding source archive were updated under the same 0.40 version. The widget can now read the ASUS CPU temperature on the ROG Flow Z13 GZ301VU without HWiNFO. Linux and macOS packages are unchanged.

- Monitor, Panorama and Compact show CPU, GPU, temperatures and both network directions.
- Choose one of 16 **8K_control** glass themes or the new Aurora artwork.
- Drag the percentage or the lower-right corner to resize the entire widget. Compact remembers its own zoom level.
- Adjust background opacity and window stacking. The widget remembers the view and theme.
- English and German follow the system language.
- Windows retries an unavailable NVIDIA reading once after reconnecting to the driver. Apple silicon can read available CPU and GPU temperature sensors through AppleSMC.
- Separate desktop icon and attribution distinguish this add-on from the original application.

# Widget 0.10

Initial local builds and desktop tests. Version 1.0 in the product name identifies the upstream Libre Panel release.
