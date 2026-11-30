#!/usr/bin/env python3
"""Build and validate exact local Python artifacts through isolated Pixi workspaces."""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[2]
STORE = ROOT / ".pixi" / "package-workflow"
PIXI = shutil.which("pixi") or "pixi"


def run(args, *, cwd=ROOT, env=None, input=None):
    print("+", json.dumps([str(a) for a in args]), flush=True)
    return subprocess.run([str(a) for a in args], cwd=cwd, env=env, input=input, check=True)


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def manifest():
    return tomllib.loads((ROOT / "pixi.toml").read_text())


def expected_version(kind):
    if kind == "conda":
        return manifest()["package"]["version"]
    return tomllib.loads((ROOT / "python/pyproject.toml").read_text())["project"]["version"]


def metadata(path, kind):
    if kind == "conda":
        with zipfile.ZipFile(path) as archive:
            matches = [n for n in archive.namelist() if n.startswith("info-") and n.endswith(".tar.zst")]
            if len(matches) != 1:
                raise ValueError("Conda archive must contain exactly one info archive")
            payload = subprocess.run(["zstd", "-d", "-c", "-q"], input=archive.read(matches[0]),
                                     stdout=subprocess.PIPE, check=True).stdout
        with tarfile.open(fileobj=io.BytesIO(payload), mode="r:") as tar:
            member = tar.extractfile("info/index.json")
            if member is None:
                raise ValueError("Conda archive lacks info/index.json")
            return json.load(member)
    with zipfile.ZipFile(path) as archive:
        matches = [n for n in archive.namelist() if n.endswith(".dist-info/METADATA")]
        if len(matches) != 1:
            raise ValueError("wheel must contain exactly one METADATA")
        from email.parser import BytesParser
        data = BytesParser().parsebytes(archive.read(matches[0]))
        return {"name": data["Name"], "version": data["Version"]}


def select_artifact(directory, kind, version):
    from packaging.version import Version
    candidates = list(directory.rglob("*.conda" if kind == "conda" else "*.whl"))
    if len(candidates) != 1:
        raise ValueError(f"expected exactly one fresh {kind} artifact, found {len(candidates)}")
    path = candidates[0].resolve()
    info = metadata(path, kind)
    if info.get("name", "").lower().replace("_", "-") != "cosmolkit":
        raise ValueError(f"unexpected artifact name: {info}")
    if Version(info["version"]) != Version(version):
        raise ValueError(f"unexpected artifact version: {info}; expected {version}")
    if kind == "conda" and info.get("subdir") != "linux-64":
        raise ValueError(f"unexpected artifact platform: {info}")
    if kind == "wheel":
        from packaging.utils import parse_wheel_filename
        _, _, _, tags = parse_wheel_filename(path.name)
        if not any(tag.abi == "abi3" and "linux" in tag.platform and tag.platform.endswith("x86_64") for tag in tags):
            raise ValueError(f"unexpected wheel platform or ABI: {path.name}")
        wheel_glibc(path)
    return path


def generate_stubs(update=False):
    run([sys.executable, ROOT / "python/build_stubs.py", "--extractor",
         ROOT / "target/pyo3-tools/bin/pyo3-introspection",
         "--update-package" if update else "--check-package"])
    run([sys.executable, ROOT / "python/check_stubs.py"])
    run([sys.executable, ROOT / "python/registry_check.py"])


def build(kind):
    stage = Path(tempfile.mkdtemp(prefix=f"{kind}-", dir=STORE / "builds"))
    if kind == "conda":
        # A local target directory is intentionally the only publication destination.
        run([PIXI, "publish", "--path", ROOT / "pixi.toml", "--target-dir", stage])
    else:
        env = os.environ.copy()
        env["PYO3_PYTHON"] = sys.executable
        run(["maturin", "build", "--release", "--manifest-path", ROOT / "python/Cargo.toml",
             "--features", "release-abi3-py39", "--out", stage], env=env)
    artifact = select_artifact(stage, kind, expected_version(kind))
    sha = digest(artifact)
    destination = STORE / "artifacts" / kind / sha
    destination.mkdir(parents=True, exist_ok=True)
    output = destination / artifact.name
    shutil.copy2(artifact, output)
    if digest(output) != sha:
        raise ValueError("artifact changed while copying")
    receipt = {"format": kind, "path": str(output), "sha256": sha, "metadata": metadata(output, kind)}
    (destination / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print("Local artifact receipt:", json.dumps(receipt), flush=True)
    return output


def wheel_glibc(path):
    """Read the lowest supported glibc version from the validated wheel tags."""
    from packaging.utils import parse_wheel_filename
    from email.parser import BytesParser
    from packaging.tags import parse_tag
    _, _, _, filename_tags = parse_wheel_filename(path.name)
    with zipfile.ZipFile(path) as archive:
        wheel_files = [name for name in archive.namelist() if name.endswith(".dist-info/WHEEL")]
        if len(wheel_files) != 1:
            raise ValueError("wheel must contain exactly one WHEEL metadata file")
        metadata = BytesParser().parsebytes(archive.read(wheel_files[0]))
    tags = set().union(*(parse_tag(value) for value in metadata.get_all("Tag", [])))
    if not tags or tags != filename_tags:
        raise ValueError("wheel filename and WHEEL metadata tags differ")
    versions = []
    legacy = {"manylinux1": (2, 5), "manylinux2010": (2, 12), "manylinux2014": (2, 17)}
    for tag in tags:
        match = re.fullmatch(r"manylinux_(\d+)_(\d+)_x86_64", tag.platform)
        if match:
            versions.append((int(match.group(1)), int(match.group(2))))
        else:
            for prefix, version in legacy.items():
                if tag.platform == f"{prefix}_x86_64":
                    versions.append(version)
    if not versions:
        raise ValueError(f"wheel has no supported manylinux glibc tag: {path.name}")
    major, minor = min(versions)
    return f"{major}.{minor}"


def artifact_manifest(glibc=None):
    requirements = manifest()["feature"]["dev"]["pypi-dependencies"]
    lines = ['[workspace]', 'name = "cosmolkit-artifact-tests"',
             'channels = ["conda-forge"]', 'platforms = ["linux-64"]',
             '[dependencies]', 'python = "3.12.*"', 'numpy = ">=2.1,<3"', 'pip = "*"',
             '[pypi-dependencies]']
    for name, requirement in requirements.items():
        if name not in {"numpy", "maturin"}:
            lines.append(f'{json.dumps(name)} = {json.dumps(requirement)}')
    if glibc is not None:
        lines.extend(['[system-requirements]',
                      f'libc = {{ family = "glibc", version = {json.dumps(glibc)} }}'])
    return "\n".join(lines) + "\n"


def artifact_native_digest(path, kind):
    with zipfile.ZipFile(path) as archive:
        if kind == "wheel":
            names = [name for name in archive.namelist() if name.endswith("/_native.abi3.so")]
            if len(names) != 1:
                raise ValueError("wheel must contain exactly one native extension")
            return hashlib.sha256(archive.read(names[0])).hexdigest()
        names = [name for name in archive.namelist() if name.startswith("pkg-") and name.endswith(".tar.zst")]
        if len(names) != 1:
            raise ValueError("Conda archive must contain exactly one package payload")
        payload = subprocess.run(["zstd", "-d", "-c", "-q"], input=archive.read(names[0]), stdout=subprocess.PIPE, check=True).stdout
    with tarfile.open(fileobj=io.BytesIO(payload), mode="r:") as tar:
        names = [member for member in tar.getmembers() if member.name.endswith("/cosmolkit/_native.abi3.so")]
        if len(names) != 1:
            raise ValueError("Conda archive must contain exactly one native extension")
        stream = tar.extractfile(names[0])
        if stream is None:
            raise ValueError("native extension is not a regular file")
        return hashlib.sha256(stream.read()).hexdigest()


def artifact_env(workspace):
    env = os.environ.copy()
    env.pop("PYTHONPATH", None)
    # Rattler's default package cache keys packages by name/version/build. Two
    # local archives with the same identity can otherwise reuse stale contents.
    env["RATTLER_CACHE_DIR"] = str(workspace / "rattler-cache")
    return env


def artifact_environment(path, kind):
    sha = digest(path)
    select_artifact(path.parent, kind, expected_version(kind))
    native_sha = artifact_native_digest(path, kind)
    test_manifest = artifact_manifest(wheel_glibc(path) if kind == "wheel" else None)
    manifest_sha = hashlib.sha256(test_manifest.encode("utf-8")).hexdigest()
    workspace = ROOT / ".pixi" / "artifact-tests" / kind / sha / manifest_sha / "verified-v1"
    workspace.mkdir(parents=True, exist_ok=True)
    file = workspace / "pixi.toml"
    receipt_path = workspace / "artifact.json"
    receipt = {"sha256": sha, "path": str(path.resolve()), "native_sha256": native_sha,
               "test_manifest_sha256": manifest_sha}
    if receipt_path.exists():
        if json.loads(receipt_path.read_text()) != receipt:
            raise ValueError("artifact workspace receipt mismatch")
    else:
        file.write_text(test_manifest)
        env = artifact_env(workspace)
        if kind == "conda":
            run([PIXI, "add", "--manifest-path", file, path.resolve()], cwd=workspace, env=env)
        else:
            requirement = f"cosmolkit @ {path.resolve().as_uri()}"
            try:
                run([PIXI, "add", "--manifest-path", file, "--pypi", requirement], cwd=workspace, env=env)
            except subprocess.CalledProcessError:
                # Supported fallback is confined to this disposable Pixi workspace.
                file.write_text(test_manifest)
                run([PIXI, "run", "--manifest-path", file, "python", "-m", "pip", "install", "--no-deps", path.resolve()], cwd=workspace, env=env)
        receipt_path.write_text(json.dumps(receipt) + "\n")
    if digest(path) != sha:
        raise ValueError("artifact hash changed during installation")
    artifact_run(workspace, ["python", "-c", IMPORT_GUARD, str(ROOT), native_sha])
    return workspace


IMPORT_GUARD = '''import hashlib, pathlib, sys, importlib.metadata as m
from packaging.version import Version
import cosmolkit, cosmolkit._native as native, numpy
p = pathlib.Path(cosmolkit.__file__).resolve()
native_path = pathlib.Path(native.__file__).resolve()
prefix = pathlib.Path(sys.prefix).resolve()
root = pathlib.Path(sys.argv[1]).resolve()
assert p.is_relative_to(prefix) and native_path.is_relative_to(prefix), (p, native_path, prefix)
assert not p.is_relative_to(root / "python"), p
assert hashlib.sha256(native_path.read_bytes()).hexdigest() == sys.argv[2], "installed native extension does not match exact artifact"
assert Version(m.version("cosmolkit")) == Version(cosmolkit.__version__)
print("artifact import:", p, "native sha256:", sys.argv[2], "version:", cosmolkit.__version__, "python:", sys.version, "numpy:", numpy.__version__)
'''


def artifact_run(workspace, args):
    run([PIXI, "run", "--manifest-path", workspace / "pixi.toml", "--locked", *args], cwd=workspace, env=artifact_env(workspace))


def pytest_args(args):
    if not args:
        return [str(ROOT / "python/tests")]
    result = []
    for arg in args:
        path, marker, node = arg.partition("::")
        if not path.startswith("-") and (ROOT / path).exists():
            arg = str((ROOT / path).resolve()) + (marker + node if marker else "")
        result.append(arg)
    return result


def python_tests(workspace, args):
    artifact_run(workspace, ["python", "-m", "pytest", *pytest_args(args)])


def docs(workspace):
    artifact_run(workspace, ["python", "-m", "sphinx", "-W", "--keep-going", "-E", "-b", "html",
                             ROOT / "docs/source", ROOT / "docs/build/html"])


def typecheck(workspace):
    artifact_run(workspace, ["basedpyright", ROOT / "python/tests", ROOT / "python/examples"])


def examples(workspace):
    for name in ("msready.py", "bulk_similarity.py"):
        artifact_run(workspace, ["python", ROOT / "python/examples" / name])


def rust_checks():
    commands = [
        ["cargo", "fmt", "--all", "--check"],
        ["cargo", "test", "-p", "cosmolkit-batch", "--release", "scheduler"],
        ["cargo", "test", "-p", "cosmolkit-fingerprints", "--release"],
        ["cargo", "check", "-p", "cosmolkit", "--features", "cap-msready,op-contracts-strict"],
        ["cargo", "test", "-p", "cosmolkit", "--release", "--features", "cap-msready,op-contracts-strict"],
        ["cargo", "test", "-p", "cosmolkit", "--release", "--no-default-features", "--features", "cap-msready,cap-batch,cap-fingerprints,cap-smiles,op-contracts-strict", "--test", "bulk_similarity"],
        ["cargo", "test", "--workspace", "--release", "--features", "cosmolkit/op-contracts-strict,cosmolkit/cap-msready"],
        ["cargo", "test", "--workspace", "--locked", "--no-fail-fast", "--exclude", "cosmolkit-parity-tests", "--features", "cosmolkit/op-contracts-strict,cosmolkit/cap-msready"],
    ]
    for command in commands:
        run(command)
    # Execute the authoritative workflow steps directly, including its feature loop.
    import yaml
    workflow = yaml.safe_load((ROOT / ".github/workflows/features.yml").read_text())
    steps = workflow["jobs"]["feature-matrix"]["steps"]
    for step in steps:
        if "run" in step:
            run(["bash", "-euo", "pipefail", "-c", step["run"]])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("command", choices=("build-conda", "build-wheel", "test-python", "test-wheel", "stubs", "docs", "typecheck", "examples", "check"))
    parser.add_argument("pytest_args", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    (STORE / "builds").mkdir(parents=True, exist_ok=True)
    generate_stubs(update=args.command == "stubs")
    if args.command == "stubs":
        return
    if args.command == "check":
        rust_checks()
    kind = "wheel" if args.command in ("build-wheel", "test-wheel") else "conda"
    artifact = build(kind)
    if args.command.startswith("build-"):
        return
    workspace = artifact_environment(artifact, kind)
    if args.command in ("test-python", "test-wheel", "check"):
        python_tests(workspace, args.pytest_args)
    if args.command in ("docs", "check"):
        docs(workspace)
    if args.command in ("typecheck", "check"):
        typecheck(workspace)
    if args.command in ("examples", "check"):
        examples(workspace)
    if args.command == "check":
        wheel = artifact_environment(build("wheel"), "wheel")
        python_tests(wheel, [])
        examples(wheel)


if __name__ == "__main__":
    main()
