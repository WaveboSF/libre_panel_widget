"""Produce per-platform widget notices from the locked, offline Rust dependency graph."""

import argparse
from collections import defaultdict
import json
from pathlib import Path
import subprocess
import tempfile
import textwrap
import xml.etree.ElementTree as ET


WIDGET = Path(__file__).resolve().parents[1]
FONTS = WIDGET / "data/fonts"
TARGETS = {
    "linux": ("x86_64-unknown-linux-gnu",),
}
NOTICE_NAMES = ("license", "licence", "copyright", "copying", "notice", "unlicense", "authors")

# AccessKit refers to LICENSE.chromium in src/lib.rs but omits it from the crate.
CHROMIUM = """Copyright 2021 The AccessKit Authors. All rights reserved.
Derived from Chromium's accessibility abstraction.
Copyright 2018 The Chromium Authors. All rights reserved.

Copyright 2015 The Chromium Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE."""


def cargo(command, *args):
    return subprocess.check_output(
        ["cargo", command, "--locked", "--offline", *args], cwd=WIDGET, encoding="utf-8"
    )


def dependencies(targets):
    """Metadata supplies filenames. Restrict its optional dependencies to the normal build tree."""
    packages = {}
    font_features = set()
    for target in targets:
        metadata = json.loads(cargo("metadata", "--format-version", "1", "--filter-platform", target))
        catalog = {(p["name"], p["version"]): p for p in metadata["packages"]}
        tree = cargo("tree", "--target", target, "--edges", "normal,no-proc-macro",
                     "--prefix", "none", "--format", "{p}\t{f}")
        for line in tree.splitlines():
            label, _, features = line.partition("\t")
            name, version, *_ = label.split()
            key = name, version.removeprefix("v")
            package = catalog[key]
            if package["source"]:
                packages[key] = package
            if name == "epaint_default_fonts":
                font_features.update(features.removesuffix(" (*)").split(","))
    return packages, font_features


def read(path):
    text = path.read_text(encoding="utf-8-sig").strip()
    if not text:
        raise ValueError(f"Empty notice: {path.name}")
    return text


def crate_notices(root):
    for path in sorted(root.rglob("*")):
        if path.name.lower().startswith(NOTICE_NAMES) and path.suffix != ".rs" and path.is_file():
            if path.is_symlink():
                raise ValueError(f"Linked notice: {path.name}")
            yield path.relative_to(root).as_posix(), read(path)


def document(targets):
    packages, features = dependencies(targets)
    roots = {name: Path(p["manifest_path"]).parent for (name, _), p in packages.items()}
    texts = defaultdict(list)

    def add(label, text):
        texts[text.strip()].append(label)

    for font, notice in [("Barlow SemiBold", "OFL-Barlow.txt"),
                         ("JetBrains Mono Medium", "OFL-JetBrainsMono.txt")]:
        add(f"{font} ({notice})", read(FONTS / notice))

    fonts = roots["epaint_default_fonts"] / "fonts"
    add("Hack Regular", read(fonts / "Hack-Regular.txt"))
    add("Ubuntu Light · Copyright 2011 Canonical Ltd.", read(fonts / "UFL.txt"))
    add("egui icon subset", read(fonts / "egui-icons.txt"))
    icons = read(fonts / "emoji-icon-font-mit-license.txt")
    add("egui icons · Emoji Icon Font", icons)
    if "monochrome_emoji_fonts" in features:
        add("Noto Emoji Regular · Copyright 2013 Google Inc.", read(fonts / "OFL.txt"))

    # Standard texts for crates published without their repository's license files.
    apache = read(roots["cfg-if"] / "LICENSE-APACHE")
    mit = icons[icons.index("Permission is hereby"):]
    add("Rust standard library · Copyright The Rust Project Contributors · https://github.com/rust-lang/rust",
        apache)

    index = []
    for (name, version), package in sorted(packages.items()):
        title = f"{name} {version}"
        root = Path(package["manifest_path"]).parent
        license_id = package["license"] or Path(package["license_file"]).name
        index.append(f"{title} · {license_id} · https://crates.io/crates/{name}/{version}")
        files = dict(crate_notices(root))
        if package["license_file"]:
            path = (root / package["license_file"]).resolve()
            files[path.relative_to(root).as_posix()] = read(path)
        if not files:
            if "Apache-2.0" in license_id:
                add(title, apache)
            elif license_id == "MIT" and package["repository"].endswith(("/objc2", "/rust-dispatch")):
                author = "Steven Sheldon" if name == "dispatch" else "Mads Marquart and the objc2 contributors"
                add(title, f"Copyright (c) {author}\n\n{mit}")
            else:
                raise ValueError(f"Missing license for {title}")
        for filename, body in files.items():
            add(f"{title} ({filename})", body)
        if name == "accesskit":
            add(f"{title} (LICENSE.chromium)", CHROMIUM)
        if name == "wayland-client":
            notice = ET.parse(root / "wayland.xml").findtext("copyright")
            add(f"{title} (wayland.xml)", textwrap.dedent(notice))

    lines = ["Libre Panel 1.0 Widget Version · Third-party software and fonts",
             "Build targets: " + ", ".join(targets), "", "Rust dependencies", *index,
             "", "Fonts, copyright notices and license texts"]
    for body, labels in texts.items():
        lines.extend(["", "=" * 76, *labels, "", body])
    print(f"{', '.join(targets)} · {len(index)} packages, {len(texts)} distinct notices")
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", type=Path)
    args = parser.parse_args()
    if not args.stage.is_absolute():
        parser.error("Provide an absolute staging root.")
    documents = {platform: document(targets) for platform, targets in TARGETS.items()}
    for platform, contents in documents.items():
        directory = args.stage / platform
        directory.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=directory) as work:
            pending = Path(work) / "THIRD-PARTY.txt"
            pending.write_text(contents, encoding="utf-8")
            pending.replace(directory / pending.name)


if __name__ == "__main__":
    main()
