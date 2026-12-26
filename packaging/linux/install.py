"""The executable .run archive installs only its own files in the current account."""

import argparse
import fcntl
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile

NAME = "Libre Panel 1.0 Widget Version"
PROGRAM = "libre-panel-widget"
FILES = (PROGRAM, "icon.png", "LICENSE", "NOTICE.txt", "THIRD-PARTY.txt")
MARKER = "X-Libre-Panel-Widget-Managed=true"


def tr(english, german):
    locale = next((os.environ[key] for key in ("LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG")
                   if os.getenv(key)), "en")
    return german if locale.lower().startswith("de") else english


def launcher(folder):
    return f"""[Desktop Entry]
Type=Application
Name={NAME}
Comment=System monitor desktop widget
Comment[de]=Systemmonitor für den Desktop
Exec="{folder}/{PROGRAM}"
Icon={folder}/icon.png
Terminal=false
Categories=System;Monitor;
{MARKER}
""".encode()


def install(archive, home, data, remove):
    folder = home / ".local/opt" / PROGRAM
    entry = data / "applications" / f"{PROGRAM}.desktop"
    if not home.is_absolute() or not data.is_absolute() or not str(home).isprintable():
        raise ValueError(tr("Invalid user directories.", "Ungültige Benutzerordner."))
    if any(c in str(home) for c in '\\"$`%'):
        raise ValueError(tr("Unsupported characters in the home path.",
                            "Der Pfad zum Benutzerordner enthält unzulässige Zeichen."))
    if folder.is_symlink() or entry.is_symlink():
        raise FileExistsError(tr("The installation path is already used by a link.",
                                 "Der Installationspfad ist bereits durch einen Link belegt."))
    folder.parent.mkdir(parents=True, exist_ok=True)
    lock = os.open(folder.parent, os.O_RDONLY | os.O_DIRECTORY)
    try:
        fcntl.flock(lock, fcntl.LOCK_EX)
        if entry.exists() and MARKER.encode() not in entry.read_bytes().splitlines():
            raise FileExistsError(tr("Another application owns the menu entry.",
                                     "Der Menüeintrag gehört einem anderen Programm."))
        marker = folder / ".installed"
        if folder.exists():
            if marker.is_symlink() or not marker.is_file() or marker.read_text() != PROGRAM:
                raise FileExistsError(tr("The installation folder is already in use.",
                                         "Der Installationsordner wird bereits verwendet."))
        if remove:
            for name in FILES:
                (folder / name).unlink(missing_ok=True)
            entry.unlink(missing_ok=True)
            marker.unlink(missing_ok=True)
            if folder.exists() and not any(folder.iterdir()):
                folder.rmdir()
            return

        entry.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=folder.parent) as staging:
            ready = Path(staging)
            for name in FILES:
                path = ready / name
                path.write_bytes(archive.read(name))
                path.chmod(0o755 if name == PROGRAM else 0o644)
            (ready / marker.name).write_text(PROGRAM)
            with tempfile.TemporaryDirectory(dir=entry.parent) as menus:
                menu = Path(menus) / entry.name
                menu.write_bytes(launcher(folder))
                if folder.exists():
                    for name in FILES:
                        os.replace(ready / name, folder / name)
                else:
                    os.rename(ready, folder)
                os.replace(menu, entry)
    finally:
        os.close(lock)


def feedback(text, error=False):
    print(text, file=sys.stderr if error else sys.stdout)
    if sys.stdout.isatty() or not (os.getenv("DISPLAY") or os.getenv("WAYLAND_DISPLAY")):
        return
    if Path("/usr/bin/kdialog").is_file():
        subprocess.run(["/usr/bin/kdialog", "--title", NAME,
                        "--error" if error else "--msgbox", text], check=False)
    elif Path("/usr/bin/zenity").is_file():
        subprocess.run(["/usr/bin/zenity", "--error" if error else "--info",
                        "--no-markup", "--title", NAME, "--text", text], check=False)


def main():
    parser = argparse.ArgumentParser(description=NAME)
    parser.add_argument("--remove", action="store_true",
                        help=tr("Remove this installation.", "Diese Installation entfernen."))
    parser.add_argument("--quiet", action="store_true",
                        help=tr("Skip notifications.", "Keine Benachrichtigungen anzeigen."))
    args = parser.parse_args()
    try:
        if os.geteuid() == 0:
            raise PermissionError(tr("Run setup as your regular user.",
                                     "Bitte die Installation als normaler Benutzer starten."))
        home = Path.home()
        data = Path(os.getenv("XDG_DATA_HOME", ""))
        if not data.is_absolute():
            data = home / ".local/share"
        with zipfile.ZipFile(sys.argv[0]) as archive:
            install(archive, home, data, args.remove)
    except (OSError, ValueError, KeyError, zipfile.BadZipFile) as exc:
        if args.quiet:
            print(exc, file=sys.stderr)
        else:
            feedback(str(exc), error=True)
        return 1
    if not args.quiet:
        if args.remove:
            feedback(tr(f"{NAME} removed.", f"{NAME} wurde entfernt."))
        else:
            feedback(tr(f"Open {NAME} in the applications menu.",
                        f"Du findest {NAME} jetzt im Anwendungsmenü."))
    return 0


if __name__ == "__main__":
    sys.exit(main())
