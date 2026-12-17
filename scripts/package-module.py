#!/usr/bin/env python3
"""Validate and package the ZRAM Module archive."""
import argparse
import os
import shutil
import struct
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MODULE = ROOT / "module"


def require(path: Path) -> None:
    if not path.is_file() or not path.stat().st_size:
        relative = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
        raise ValueError(f"Missing required payload: {relative}")


def elf(path: Path, width: int, machine: int) -> None:
    require(path)
    header = path.read_bytes()[:20]
    if (
        header[:4] != b"\x7fELF"
        or header[4] != width
        or header[5] != 1
        or struct.unpack_from("<H", header, 18)[0] != machine
    ):
        raise ValueError(f"Incorrect ELF ABI: {path}")


def write_module_archive(module: Path, archive: Path) -> None:
    archive = Path(archive)
    if archive.resolve().is_relative_to(module.resolve()):
        raise ValueError("Archive output must be outside the module source directory")
    archive.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=archive.parent, suffix=".zip", delete=False) as tmp:
        candidate = Path(tmp.name)
    try:
        with zipfile.ZipFile(
            candidate, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6, strict_timestamps=False
        ) as output:
            for path in sorted(module.rglob("*")):
                if path.is_file():
                    output.write(path, path.relative_to(module))
        with zipfile.ZipFile(candidate) as output:
            if output.testzip() is not None:
                raise ValueError("Module archive CRC validation failed")
        os.replace(candidate, archive)
    finally:
        candidate.unlink(missing_ok=True)


def validate() -> None:
    require(MODULE / "module.prop")
    require(MODULE / "webroot/index.html")
    elf(MODULE / "bin/skyd", 2, 183)
    if any(path != MODULE / "module.prop" for path in MODULE.rglob("module.prop")):
        raise ValueError("The installable module must not contain a second root-manager module")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", default="target/aarch64-linux-android/release/skyd")
    outputs = parser.add_mutually_exclusive_group()
    outputs.add_argument("--output")
    outputs.add_argument("--output-dir", default="dist")
    parser.add_argument("--validate-only", action="store_true")
    args = parser.parse_args()

    props = dict(
        line.split("=", 1)
        for line in (MODULE / "module.prop").read_text().splitlines()
        if "=" in line
    )
    version = props["version"].strip()
    archive = ROOT / (args.output or Path(args.output_dir) / f"zram-module-{version}.zip")

    binary = ROOT / args.binary
    require(binary)
    destination = MODULE / "bin/skyd"
    if binary.resolve() != destination.resolve():
        shutil.copy2(binary, destination)
    destination.chmod(0o755)
    shutil.copy2(ROOT / "README.md", MODULE / "README.md")

    validate()
    if not args.validate_only:
        write_module_archive(MODULE, archive)
        print(archive)


if __name__ == "__main__":
    main()
