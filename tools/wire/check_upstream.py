#!/usr/bin/env python3
"""Exercise the public Rust wrapper with the locked upstream SDK and a mock transport."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

from regenerate import FIXTURES, ROOT, TOOLS


def cargo(*args, cwd=ROOT):
    return subprocess.check_output(["cargo", *args], cwd=cwd, text=True)


def main():
    metadata = json.loads(cargo("metadata", "--locked", "--format-version=1"))
    wrapper = "type-safe-onepassword-sdk-unofficial"
    wrapper_path = ROOT / "crates" / wrapper
    package = next(pkg for pkg in metadata["packages"] if pkg["name"] == wrapper)
    resolved = next(node for node in metadata["resolve"]["nodes"] if node["id"] == package["id"])
    upstream_id = next(dep["pkg"] for dep in resolved["deps"]
                       if dep["name"] == "onepassword_sdk_unofficial")
    upstream = next(pkg for pkg in metadata["packages"] if pkg["id"] == upstream_id)
    upstream_path = Path(upstream["manifest_path"]).parent

    with tempfile.TemporaryDirectory(prefix="op-rust-wire-") as directory:
        work = Path(directory)
        patched = work / "upstream"
        shutil.copytree(upstream_path, patched)
        shutil.copyfile(TOOLS / "mock_transport.rs", patched / "src/transport/mod.rs")
        shutil.copyfile(FIXTURES / "go.json", patched / "src/transport/go.json")
        tests = work / "tests"
        tests.mkdir()
        shutil.copyfile(TOOLS / "upstream_test.rs", tests / "upstream.rs")
        shutil.copyfile(FIXTURES / "go.json", tests / "go.json")
        shutil.copyfile(ROOT / "Cargo.lock", work / "Cargo.lock")
        (work / "Cargo.toml").write_text(f"""[package]
name = "wire-compatibility-check"
version = "0.0.0"
edition = "2024"

[dev-dependencies]
{wrapper} = {{ path = {json.dumps(str(wrapper_path))} }}
serde_json = "1"

[patch.crates-io]
onepassword-sdk-unofficial = {{ path = "upstream" }}
""")
        subprocess.run(["cargo", "test", "--offline", "--test", "upstream"],
                       cwd=work, check=True)


if __name__ == "__main__":
    main()
