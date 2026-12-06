"""Build a self-contained local Windows release from a provisioned worker."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parent
WORKER = ROOT / "worker"
MEDIA_TOOLS = ("ffmpeg", "ffprobe", "yt-dlp", "deno")


def capture(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True, encoding="utf-8").strip()


def file_sha256(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def main():
    if sys.platform != "win32" or Path(sys.prefix).resolve() != (WORKER / ".venv").resolve():
        raise SystemExit("Run this script with worker/.venv/Scripts/python.exe after worker setup.")
    if capture("git", "status", "--porcelain"):
        raise SystemExit("Commit the source changes before packaging a release.")
    commit = capture("git", "rev-parse", "HEAD")
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    compiler = capture("rustc", "-vV")
    if "host: x86_64-pc-windows-msvc" not in compiler.splitlines():
        raise SystemExit("Build this release with the Windows x64 MSVC Rust toolchain.")

    tools = {}
    for name in MEDIA_TOOLS:
        executable = shutil.which(f"{name}.exe")
        if not executable:
            raise SystemExit(f"Install {name} and add it to PATH before building.")
        tools[name] = Path(executable).resolve(strict=True)

    releases = ROOT / "releases"
    releases.mkdir(exist_ok=True)
    if releases.resolve() != releases:
        raise SystemExit("The releases directory must be inside the checkout.")
    destination = releases / f"Drumless-IEM-Studio-v{version}-{commit[:8]}-win-x64"
    if destination.exists():
        raise SystemExit(f"Release already exists at {destination}")

    subprocess.run(["cargo", "build", "--release", "--locked", "--target-dir", "target"], cwd=ROOT, check=True)
    with tempfile.TemporaryDirectory(prefix=".build-", dir=releases) as temporary:
        package = Path(temporary) / destination.name
        worker = package / "worker"
        python = worker / "python"
        tools_folder = package / "tools"
        tools_folder.mkdir(parents=True)
        executable = package / "Drumless IEM Studio.exe"
        shutil.copy2(ROOT / "target/release/drumless-iem-studio.exe", executable)
        shutil.copy2(ROOT / "README.md", package / "README.md")

        print("Copying the Python runtime, packages and models", flush=True)
        base = Path(sys.base_prefix)
        for source in base.iterdir():
            if source.is_file() and (source.suffix in {".exe", ".dll"} or source.name == "LICENSE.txt"):
                python.mkdir(parents=True, exist_ok=True)
                shutil.copy2(source, python)
        python_sources = shutil.ignore_patterns("__pycache__", "*.pyc", "site-packages")
        for directory in ("DLLs", "Lib", "tcl"):
            shutil.copytree(base / directory, python / directory, ignore=python_sources)
        shutil.copytree(
            Path(sys.prefix) / "Lib/site-packages",
            python / "Lib/site-packages",
            ignore=shutil.ignore_patterns("__pycache__", "*.pyc"),
        )
        for name in ("worker.py", "attention.py", "requirements.txt"):
            shutil.copy2(WORKER / name, worker / name)
        section_models = (
            "allinone" if (WORKER / "models/allinone").is_dir()
            else "huggingface/hub/models--taejunkim--allinone"
        )
        for name in ("torch/hub/checkpoints", section_models, "piper"):
            # Copy the files behind the model cache's symlinks so the release can move.
            shutil.copytree(WORKER / "models" / name, worker / "models" / name)

        for name, source in tools.items():
            shutil.copy2(source, tools_folder / f"{name}.exe")
        ffmpeg_license = tools["ffmpeg"].parents[1] / "LICENSE.txt"
        if ffmpeg_license.is_file():
            shutil.copy2(ffmpeg_license, tools_folder / "FFmpeg-LICENSE.txt")

        env = os.environ.copy()
        for name in ("PYTHONHOME", "PYTHONPATH"):
            env.pop(name, None)
        env.update(
            PATH=str(tools_folder) + os.pathsep + env.get("PATH", ""),
            PYTHONNOUSERSITE="1",
            HF_HUB_OFFLINE="1",
            HF_HOME=str(worker / "models/huggingface"),
            TORCH_HOME=str(worker / "models/torch"),
        )
        print("Checking the bundled CUDA worker and models", flush=True)
        subprocess.run([str(python / "python.exe"), "-u", str(worker / "worker.py"), "setup"], env=env, check=True)
        bundled_packages = subprocess.check_output(
            [str(python / "python.exe"), "-c", "from importlib.metadata import distributions; "
             "print('\\n'.join(sorted(d.metadata['Name'] + '==' + d.version for d in distributions())))"],
            text=True, env=env, encoding="utf-8",
        )
        (package / "python-packages.txt").write_text(bundled_packages, encoding="utf-8")
        manifest = {
            "version": version,
            "commit": commit,
            "rustc": compiler.splitlines()[0],
            "python": sys.version.split()[0],
            "sha256": {
                str(path.relative_to(package)).replace("\\", "/"): file_sha256(path)
                for path in [executable, *sorted(tools_folder.glob("*.exe"))]
            },
        }
        (package / "release.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
        package.rename(destination)
    print(destination, flush=True)


if __name__ == "__main__":
    main()
