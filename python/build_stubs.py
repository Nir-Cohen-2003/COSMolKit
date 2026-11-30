"""Compile the extension and generate stubs and package files; no tests or wheel build."""
import argparse
import json
import os
import shutil
from pathlib import Path
import subprocess
import sys

from generate import generate

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--extractor", default="pyo3-introspection")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--update-package", action="store_true",
                       help="refresh the durable distribution sources")
    modes.add_argument("--check-package", action="store_true",
                       help="check the durable distribution sources for drift")
    options = parser.parse_args()
    output = HERE / "artifacts/smoke"
    output.mkdir(parents=True, exist_ok=True)

    print("Build Rust extension", flush=True)
    try:
        result = subprocess.run([
            "cargo", "build", "--locked", "--manifest-path", str(HERE / "Cargo.toml"),
            "--target-dir", str(ROOT / "target/typed_facade_projection"),
            "--features", "extension", "--message-format=json",
        ], cwd=ROOT, env={**os.environ, "PYO3_PYTHON": sys.executable},
            text=True, stdout=subprocess.PIPE, check=True)
    except subprocess.CalledProcessError as error:
        for line in (error.stdout or "").splitlines():
            item = json.loads(line)
            if item.get("reason") == "compiler-message":
                rendered = item.get("message", {}).get("rendered")
                if rendered:
                    print(rendered, file=sys.stderr, end="")
        raise
    artifacts = [json.loads(line) for line in result.stdout.splitlines()]
    extension = next(item for item in artifacts if item.get("reason") == "compiler-artifact"
                     and item["target"]["name"] == "_native")
    library = next(Path(name) for name in extension["filenames"]
                   if Path(name).suffix in {".so", ".dll", ".dylib"})

    print("Extract official stub", flush=True)
    official = output / "official"
    subprocess.run([options.extractor, str(library), "_native", str(official)], check=True)
    print("Generate public package", flush=True)
    package = generate(library, official / "__init__.pyi", output / "package")

    print(f"Generated package: {package}")
    durable = HERE / "package/cosmolkit"
    names = ("__init__.py", "__init__.pyi", "py.typed")
    if options.update_package:
        durable.mkdir(parents=True, exist_ok=True)
        for name in names:
            shutil.copyfile(package / name, durable / name)
        print(f"Updated distribution sources: {durable}")
    elif options.check_package:
        mismatches = [durable / name for name in names
                      if not (durable / name).is_file()
                      or (durable / name).read_bytes() != (package / name).read_bytes()]
        if mismatches:
            for path in mismatches:
                print(f"Missing or stale distribution source: {path}", file=sys.stderr)
            print("Run python/build_stubs.py --update-package to refresh them.", file=sys.stderr)
            sys.exit(1)
        print(f"Distribution sources are current: {durable}")


if __name__ == "__main__":
    main()
