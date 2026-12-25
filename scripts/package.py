"""Build the Windows portable distribution. Requires Python 3.11+ and Cargo."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-pc-windows-msvc"
EXES = {
    "glass-playground.exe": "glass-playground.exe",
    "files.exe": "examples/files.exe",
    "quick_start.exe": "examples/quick_start.exe",
    "receipt_scanner.exe": "examples/receipt_scanner.exe",
    "ranked_bars.exe": "examples/ranked_bars.exe",
}
LICENSE = re.compile(r"^(licen[sc]e|copying|copyright|notice|unlicense)", re.I)


def output(*args: str) -> str:
    return subprocess.check_output(args, cwd=ROOT, encoding="utf-8").strip()


def build(target: Path) -> None:
    """Keep local filesystem prefixes out of embedded Rust source locations."""
    cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    rustup = Path(os.environ.get("RUSTUP_HOME", Path.home() / ".rustup"))
    substitutions = [(ROOT, "gpui-liquid-glass"), (cargo, "/cargo"),
                     (rustup, "/rustup"), (target, "/build")]
    flags = [f"--remap-path-prefix={src}={dest}" for src, dest in substitutions]
    flags += [f"--remap-path-prefix={src.as_posix()}={dest}"
              for src, dest in substitutions if src != rustup]
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_INCREMENTAL="0",
               CARGO_ENCODED_RUSTFLAGS="\x1f".join(flags))
    subprocess.run(["cargo", "build", "--release", "--locked", "--bins", "--examples"],
                   cwd=ROOT, env=env, check=True)


def packages() -> list[dict]:
    """Match the normal dependency graph of this target, including macros."""
    meta = json.loads(output("cargo", "metadata", "--format-version", "1", "--locked",
                             "--filter-platform", TARGET))
    tree = output("cargo", "tree", "--locked", "--target", TARGET, "-e", "normal",
                  "--prefix", "none", "--format", "{p}")
    names = {tuple(line.split()[:2]) for line in tree.splitlines()}
    result = [p for p in meta["packages"] if (p["name"], "v" + p["version"]) in names]
    if len(result) != len(names):
        raise ValueError("Dependency inventory mismatch")
    return sorted(result, key=lambda p: (p["name"], p["version"]))


def notices(entries: list[dict]) -> str:
    """Collect crate notices once per distinct text, retaining all attributions."""
    files: dict[str, list[str]] = {}
    index = []
    i18n = next(p for p in entries if p["name"] == "rust-i18n")
    i18n_text = Path(i18n["manifest_path"]).with_name("LICENSE").read_text(encoding="utf-8")
    apache = (ROOT / "LICENSE").read_text(encoding="utf-8")
    for pkg in entries:
        base = Path(pkg["manifest_path"]).parent
        name, version, license_id = pkg["name"], pkg["version"], pkg["license"]
        key = f"{name} {version}"
        source = (f"https://crates.io/crates/{name}/{version}" if pkg["source"]
                  else "https://github.com/tylevnovik/gpui-liquid-glass")
        index.append(f"{key}  |  {license_id}  |  {source}")
        texts = {f.name: f.read_text(encoding="utf-8-sig")
                 for f in sorted(base.iterdir()) if f.is_file() and LICENSE.match(f.name)}
        if name in ("rust-i18n-macro", "rust-i18n-support"):
            if version != i18n["version"]:
                raise ValueError(f"Check workspace license for {key}")
            texts["rust-i18n workspace LICENSE"] = i18n_text
        if name == "taffy" and version == "0.16.1":
            texts["upstream LICENSE"] = (ROOT / "docs/licenses/taffy-MIT.txt").read_text(encoding="utf-8")
        if name in {"webview2-com", "webview2-com-macros", "webview2-com-sys"}:
            if license_id != "MIT" or version not in {"0.39.1", "0.8.1"}:
                raise ValueError(f"Review WebView2 binding and loader notices for {key}")
            texts["webview2-rs workspace LICENSE"] = (
                ROOT / "docs/licenses/webview2-rs-MIT.txt"
            ).read_text(encoding="utf-8")
        if name == "seahash" and version == "4.1.0":
            # The crate declares MIT and does not include a separate notice.
            authors = ", ".join(pkg["authors"])
            terms = i18n_text[i18n_text.index("Permission is hereby granted"):]
            texts["MIT terms with Cargo manifest credits"] = f"Authors: {authors}\n\n{terms}"
        if not texts:
            if "Apache-2.0" not in (license_id or ""):
                raise ValueError(f"Review missing license text for {key}")
            texts["Apache-2.0 per Cargo manifest"] = apache
        for title, text in texts.items():
            files.setdefault(text.strip(), []).append(f"{key} / {title}")
    parts = ["GPUI Liquid Glass | Windows dependency inventory", "",
             "Source packages and license expressions", *index,
             "", "The bundled source archive for option-ext is an unmodified crates.io package.",
             "The GPUI renderer is modified. See NOTICE and RENDERER.md.",
             "Rust library notices are in COPYRIGHT-library.html.", ""]
    for text, refs in files.items():
        parts.extend(["=" * 76, *refs, "", text, ""])
    return "\n".join(parts)


def option_ext_source(entries: list[dict]) -> tuple[str, bytes]:
    package = next(p for p in entries if p["name"] == "option-ext")
    base = Path(package["manifest_path"]).parent
    filename = base.name + ".crate"
    archive = base.parents[2] / "cache" / base.parent.name / filename
    data = archive.read_bytes()
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    expected = next(p["checksum"] for p in lock["package"]
                    if p["name"] == package["name"] and p["version"] == package["version"])
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f"Unexpected checksum for {filename}")
    return "licenses/source/" + base.name + ".tar.gz", data


def verify_executable(path: Path) -> bytes:
    data = path.read_bytes()
    header = int.from_bytes(data[60:64], "little")
    if data[header:header + 6] != b"PE\0\0\x64\x86" or data[header + 92:header + 94] != b"\x02\x00":
        raise ValueError(f"Expected an x64 Windows GUI application: {path.name}")
    if b"glass_optics\0" not in data:
        raise ValueError(f"Missing Liquid Glass optical buffer in {path.name}")
    folded = data.lower()
    for needle in [str(ROOT), str(Path.home()), os.environ.get("CARGO_HOME"), "GLASS_SNAPSHOT"]:
        if not needle:
            continue
        for value in (needle.lower(), needle.lower().replace("\\", "/")):
            if value.encode() in folded or value.encode("utf-16-le") in folded:
                raise ValueError(f"Local path or capture code in {path.name}")
    return data


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "dist")
    args = parser.parse_args()
    if sys.platform != "win32" or f"host: {TARGET}" not in output("rustc", "-vV"):
        raise SystemExit("Use the Windows x64 MSVC host toolchain.")
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    build(target)
    entries = packages()
    sysroot = Path(output("rustc", "--print", "sysroot"))
    bundle = f"gpui-liquid-glass-v{version}-windows-x86_64"
    args.output.mkdir(parents=True, exist_ok=True)
    dest = args.output / (bundle + ".zip")
    temp = dest.with_suffix(".zip.tmp")
    with zipfile.ZipFile(temp, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for name, path in EXES.items():
            z.writestr(name, verify_executable(target / "release" / path))
        z.write(ROOT / "docs/portable.txt", "START-HERE.txt")
        z.write(ROOT / "LICENSE", "LICENSE")
        z.write(ROOT / "NOTICE", "NOTICE")
        z.write(ROOT / "docs/LICENSE-LUCIDE", "licenses/LICENSE-LUCIDE")
        z.write(ROOT / "examples/receipt_scanner/assets/LICENSE", "licenses/LICENSE-ILLUSTRATIONS")
        for note in ("webview2-LICENSE.txt", "webview2-NOTICE.txt"):
            z.write(ROOT / "docs/licenses" / note, "licenses/" + note)
        z.write(ROOT / "vendor/gpui_renderer_d3d11/LICENSE-APACHE", "licenses/LICENSE-GPUI")
        z.write(ROOT / "vendor/gpui_renderer_d3d11/README.md", "licenses/RENDERER.md")
        z.write(sysroot / "share/doc/rust/COPYRIGHT-library.html", "licenses/COPYRIGHT-library.html")
        z.writestr("licenses/THIRD-PARTY.txt", notices(entries))
        z.writestr(*option_ext_source(entries))
    with zipfile.ZipFile(temp) as z:
        if z.testzip() is not None:
            raise ValueError("Zip checksum check failed")
    temp.replace(dest)
    checksum = hashlib.sha256(dest.read_bytes()).hexdigest()
    dest.with_suffix(".zip.sha256").write_text(
        f"{checksum}  {dest.name}\n", encoding="ascii", newline="\n")
    print(f"{dest.name} | {len(entries)} packages | SHA-256 {checksum}")


if __name__ == "__main__":
    main()
