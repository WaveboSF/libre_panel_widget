#!/usr/bin/env python3
"""Build a self-contained, per-user Linux setup using only Python's standard library."""

import argparse
import os
from pathlib import Path
import runpy
import tempfile
import zipfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    stage, output = args.stage, args.output
    if not stage.is_absolute() or not stage.is_dir() or stage.is_symlink():
        parser.error("Provide an absolute staging directory.")
    if not output.is_absolute() or output.suffix != ".run" or output.is_symlink():
        parser.error("Provide an absolute .run output path.")
    installer = Path(__file__).with_name("install.py")
    sources = {"__main__.py": installer}
    for name in runpy.run_path(str(installer))["FILES"]:
        path = stage / name
        if path.is_symlink() or not path.is_file() or not path.stat().st_size:
            parser.error(f"Missing, empty or linked input: {name}")
        sources[name] = path
    with sources["libre-panel-widget"].open("rb") as program:
        header = program.read(20)
    if not header.startswith(b"\x7fELF\x02\x01") or header[18:20] != b"\x3e\x00":
        parser.error("Expected a Linux x86-64 executable.")

    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as work:
        pending = Path(work) / "setup.run"
        with pending.open("wb") as stream:
            stream.write(b"#!/usr/bin/python3 -I\n")
            with zipfile.ZipFile(stream, "w") as archive:
                for name, path in sources.items():
                    info = zipfile.ZipInfo(name)
                    archive.writestr(info, path.read_bytes(), compress_type=zipfile.ZIP_DEFLATED)
        pending.chmod(0o755)
        os.replace(pending, output)


if __name__ == "__main__":
    main()
