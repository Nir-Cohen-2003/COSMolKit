"""The installed artifact, runtime and independently maintained manifests agree."""
from importlib.metadata import version
from pathlib import Path
import tomllib

import cosmolkit

ROOT = Path(__file__).resolve().parents[2]


def test_distribution_and_runtime_versions_agree():
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    wheel = tomllib.loads((ROOT / "python/pyproject.toml").read_text())["project"]["version"]
    conda = tomllib.loads((ROOT / "pixi.toml").read_text())["package"]["version"]
    assert workspace == wheel == conda == "0.6.4"
    assert version("cosmolkit") == cosmolkit.__version__ == workspace
