"""Repack the Windows wheel with its BSD-licensed code and without model weights."""

import argparse
import base64
import csv
import hashlib
import io
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile


def repack(source: Path, license_file: Path, destination: Path) -> None:
    record = "madmom-0.16.1.dist-info/RECORD"
    code_license = "madmom-0.16.1.dist-info/LICENSE"
    destination.parent.mkdir(parents=True, exist_ok=True)
    rows = []
    with ZipFile(source) as original, ZipFile(destination, "w", ZIP_DEFLATED) as wheel:
        for name in original.namelist():
            if name in (record, code_license) or name.endswith("/"):
                continue
            if name.startswith("madmom/models/") and name != "madmom/models/__init__.py":
                continue
            data = original.read(name)
            wheel.writestr(name, data)
            rows.append((name, digest(data), len(data)))
        license_data = license_file.read_bytes()
        wheel.writestr(code_license, license_data)
        rows.append((code_license, digest(license_data), len(license_data)))
        rows.append((record, "", ""))
        index = io.StringIO()
        csv.writer(index, lineterminator="\n").writerows(rows)
        wheel.writestr(record, index.getvalue())


def digest(data: bytes) -> str:
    return "sha256=" + base64.urlsafe_b64encode(hashlib.sha256(data).digest()).decode().rstrip("=")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("wheel", type=Path)
    parser.add_argument("license", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    if args.wheel.name != "madmom-0.16.1-cp312-cp312-win_amd64.whl":
        parser.error("Use a Windows x64 CPython 3.12 wheel built from madmom 0.16.1.")
    if args.wheel.resolve() == args.output.resolve():
        parser.error("Write the repacked wheel to a separate directory.")
    repack(args.wheel, args.license, args.output)
