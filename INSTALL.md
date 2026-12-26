# Installing Libre Panel 1.0 Widget Version 0.50

This unofficial desktop add-on requires a display resolution of at least **1920×1080 (Full HD)**. It uses a separate settings directory, so the original Libre Panel application may remain installed. Choose the [download for your system](README.md#downloads).

**Updating from 0.40** · Quit the running widget first. Install the new package under the same account to keep your preferences. For a portable copy, extract the 0.50 archive into a fresh directory. Both editions use the same settings.

## Verify your copy

Keep the matching `.sha256` file next to the download. Compare against the digest on the [release page](https://github.com/WaveboSF/libre_panel_widget/releases/tag/v0.50). A checksum helps detect a damaged or mismatched file. Verify the publisher and use your usual malware scanner before opening it.

- Linux — `sha256sum -c Libre-Panel-1.0-Widget-Version-0.50-Linux-Setup-amd64.run.sha256`
- macOS — `shasum -a 256 -c Libre-Panel-1.0-Widget-Version-0.50-macOS-universal-Setup.zip.sha256`
- Windows PowerShell — `Get-FileHash .\Libre-Panel-1.0-Widget-Version-0.50-Windows-Setup-x64.exe -Algorithm SHA256` and compare the result with the downloaded checksum.

For a portable package, substitute its filename. Do not run a file if verification fails.

## Linux x86-64

Use a regular desktop account with an OpenGL-capable session. The installer uses the system Python 3 interpreter.

```sh
chmod u+x Libre-Panel-1.0-Widget-Version-0.50-Linux-Setup-amd64.run
./Libre-Panel-1.0-Widget-Version-0.50-Linux-Setup-amd64.run
```

Open **Libre Panel 1.0 Widget Version** from the applications menu. The installer uses `~/.local/opt/libre-panel-widget`. Run the same setup with `--remove` to remove its files. The portable tarball can be extracted in a dedicated directory and started with `./libre-panel-widget`.

## macOS 12 or later

The universal packages contain Apple silicon and Intel executables. Extract the ZIP and open the setup app to install in your account’s Applications folder. Alternatively, extract the app ZIP. The bundles have local ad-hoc signatures and are not notarized by Apple. Follow your Mac’s security policy if the app is blocked. To remove the widget, quit it and move its app to the Trash.

## Windows 11 x64

Run the setup executable under your normal account and open **Libre Panel 1.0 Widget Version** from the Start menu. Remove it in **Settings → Apps → Installed apps**. Alternatively, extract the portable ZIP to a dedicated directory and open `libre-panel-widget.exe`. The binaries do not carry a commercial publisher signature. Keep Windows security checks enabled.

## Settings and sensors

The widget saves display settings in `libre-panel-widget/settings.json` in your user configuration folder. On Linux this is normally `~/.config`, on macOS `~/Library/Application Support` and on Windows `%APPDATA%`. Portable builds use the same settings. The widget adds no startup item.

Press **E** to [arrange modules](README.md#build-your-own-layout) and **Enter** to save your layout. Press **K** in Panorama to switch calendar sides. The widget fits new layouts to the current display and accounts for desktop scaling.

After you move the window, the widget waits 300–700 ms before saving its position, depending on CPU load. Closing the window saves pending changes immediately. If the saved position is off screen, the desktop chooses the initial position. On native Wayland, the compositor controls placement.

A dash means no valid sample was available. Some sleeping GPUs and virtual machines do not report all readings. No USB setup is needed.

On Windows, a valid HWiNFO CPU temperature takes priority. Otherwise the widget checks for a read-only temperature sensor exposed by the existing ASUS driver. On the ROG Flow Z13 GZ301VU with ASUS System Control Interface v3, this worked without HWiNFO or administrator rights. Hover over the CPU temperature to identify the ASUS reading. It is the value used for fan control and may differ from the Intel package temperature.
