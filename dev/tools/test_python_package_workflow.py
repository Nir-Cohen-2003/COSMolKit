"""Regressions for isolated package artifact workflow."""
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import zipfile

PATH = Path(__file__).with_name("python_package_workflow.py")
spec = importlib.util.spec_from_file_location("workflow", PATH)
workflow = importlib.util.module_from_spec(spec)
spec.loader.exec_module(workflow)


def wheel(path, name="cosmolkit", version="0.6.1"):
    with zipfile.ZipFile(path, "w") as archive:
        archive.writestr("cosmolkit-0.6.1.dist-info/METADATA", f"Name: {name}\nVersion: {version}\n")
        archive.writestr("cosmolkit/cosmolkit.abi3.so", b"test-native-extension")


class PythonPackageWorkflowTests(unittest.TestCase):
    def test_argument_vector_preserves_path_and_failure(self):
        with patch.object(workflow.subprocess, "run", side_effect=subprocess.CalledProcessError(1, ["pixi"])) as call:
            with self.assertRaises(subprocess.CalledProcessError):
                workflow.run(["pixi", "--target-dir", "/tmp/space in path"])
        self.assertEqual(call.call_args.args[0], ["pixi", "--target-dir", "/tmp/space in path"])
        self.assertTrue(call.call_args.kwargs["check"])

    def test_selection_rejects_stale_multiple_and_wrong_metadata(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            one = directory / "cosmolkit-0.6.1-cp39-abi3-manylinux_2_28_x86_64.whl"
            wheel(one)
            self.assertEqual(workflow.select_artifact(directory, "wheel", "0.6.1"), one)
            with self.assertRaises(ValueError):
                workflow.select_artifact(directory, "wheel", "0.6.0")
            two = directory / "cosmolkit-0.6.1-cp39-abi3-manylinux_2_17_x86_64.whl"
            wheel(two)
            with self.assertRaises(ValueError):
                workflow.select_artifact(directory, "wheel", "0.6.1")
            two.unlink()
            wheel(one, name="other")
            with self.assertRaises(ValueError):
                workflow.select_artifact(directory, "wheel", "0.6.1")

    def test_hash_and_receipt_mismatch_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            artifact = root / "artifacts" / "cosmolkit-0.6.1-cp39-abi3-manylinux_2_28_x86_64.whl"
            artifact.parent.mkdir()
            wheel(artifact)
            sha = workflow.digest(artifact)
            import hashlib
            manifest = "[workspace]\nname = 'test'\n"
            manifest_sha = hashlib.sha256(manifest.encode()).hexdigest()
            workspace = root / ".pixi/artifact-tests/wheel" / sha / manifest_sha / "verified-v1"
            workspace.mkdir(parents=True)
            (workspace / "artifact.json").write_text(json.dumps({"sha256": "wrong", "path": str(artifact)}))
            with patch.object(workflow, "ROOT", root), patch.object(workflow, "expected_version", return_value="0.6.1"), \
                 patch.object(workflow, "artifact_manifest", return_value=manifest):
                with self.assertRaisesRegex(ValueError, "receipt mismatch"):
                    workflow.artifact_environment(artifact, "wheel")

    def test_identical_artifact_uses_new_workspace_when_tool_manifest_changes(self):
        import hashlib
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            artifact = root / "cosmolkit-0.6.1-cp39-abi3-manylinux_2_28_x86_64.whl"
            wheel(artifact)
            first_manifest = '[pypi-dependencies]\npytest = ">=8"\n'
            second_manifest = '[pypi-dependencies]\npytest = ">=9"\n'
            with patch.object(workflow, "ROOT", root), patch.object(workflow, "expected_version", return_value="0.6.1"), \
                 patch.object(workflow, "artifact_manifest", return_value=first_manifest) as manifest, \
                 patch.object(workflow, "run") as install, patch.object(workflow, "artifact_run"):
                first = workflow.artifact_environment(artifact, "wheel")
                self.assertEqual(workflow.artifact_environment(artifact, "wheel"), first)
                self.assertEqual(install.call_count, 1)
                manifest.return_value = second_manifest
                second = workflow.artifact_environment(artifact, "wheel")
                self.assertNotEqual(first, second)
                self.assertEqual(install.call_count, 2)
                receipt = json.loads((second / "artifact.json").read_text())
                self.assertEqual(receipt["test_manifest_sha256"], hashlib.sha256(second_manifest.encode()).hexdigest())
                receipt["test_manifest_sha256"] = "wrong"
                (second / "artifact.json").write_text(json.dumps(receipt))
                with self.assertRaisesRegex(ValueError, "receipt mismatch"):
                    workflow.artifact_environment(artifact, "wheel")

    def test_build_uses_fresh_local_target_no_upload(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "builds").mkdir()
            calls = []
            def fake_run(args, **kwargs):
                calls.append(args)
                stage = Path(args[args.index("--target-dir") + 1])
                (stage / "sample.conda").write_bytes(b"artifact")
            def fake_metadata(path, kind):
                return {"name": "cosmolkit", "version": "0.6.1", "subdir": "linux-64"}
            with patch.object(workflow, "STORE", root), patch.object(workflow, "run", side_effect=fake_run), \
                 patch.object(workflow, "metadata", side_effect=fake_metadata), \
                 patch.object(workflow, "expected_version", return_value="0.6.1"):
                first = workflow.build("conda")
                second = workflow.build("conda")
            self.assertEqual(first, second)
            self.assertEqual(len(calls), 2)
            self.assertNotEqual(calls[0][-1], calls[1][-1])
            for command in calls:
                self.assertIn("--target-dir", command)
                self.assertNotIn("--target-channel", command)
                self.assertTrue(Path(command[-1]).is_absolute())

    def test_native_hash_and_rattler_cache_are_artifact_specific(self):
        import hashlib
        with tempfile.TemporaryDirectory() as tmp:
            artifact = Path(tmp) / "cosmolkit-0.6.1-cp39-abi3-manylinux_2_28_x86_64.whl"
            wheel(artifact)
            self.assertEqual(workflow.artifact_native_digest(artifact, "wheel"), hashlib.sha256(b"test-native-extension").hexdigest())
            first, second = Path(tmp) / "first", Path(tmp) / "second"
            self.assertNotEqual(workflow.artifact_env(first)["RATTLER_CACHE_DIR"], workflow.artifact_env(second)["RATTLER_CACHE_DIR"])
            self.assertNotIn("PYTHONPATH", workflow.artifact_env(first))
            self.assertIn("installed native extension does not match exact artifact", workflow.IMPORT_GUARD)

    def test_pytest_node_path_is_root_anchored(self):
        target = "python/tests/test_canonical_morgan_calls.py::test_generator_errors_keep_the_source_cause_and_input"
        self.assertEqual(workflow.pytest_args([target, "-x"]), [str(workflow.ROOT / target.split("::")[0]) + "::" + target.split("::")[1], "-x"])

    def test_feature_checks_use_authoritative_workflow(self):
        with patch.object(workflow, "run") as call:
            workflow.rust_checks()
        scripts = [args.args[0][-1] for args in call.call_args_list if args.args[0][0] == "bash"]
        self.assertTrue(any('for feature in' in script and 'cap-msready' in script for script in scripts))

    def test_artifact_manifest_excludes_source_package(self):
        text = workflow.artifact_manifest()
        self.assertNotIn("cosmolkit =", text.lower())
        self.assertNotIn("path =", text)
        self.assertIn('python = "3.12.*"', text)


if __name__ == "__main__":
    unittest.main()
