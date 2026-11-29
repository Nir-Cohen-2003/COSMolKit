"""The built extension and distribution share the authorized release identity."""
from importlib.metadata import version

import cosmolkit


def test_distribution_and_runtime_versions_agree():
    assert version("cosmolkit") == "0.6.1"
    assert cosmolkit.__version__ == "0.6.1"
