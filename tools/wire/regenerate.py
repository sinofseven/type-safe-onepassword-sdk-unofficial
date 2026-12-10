#!/usr/bin/env python3
"""Regenerate or check wire fixtures with the pinned official SDKs."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

TOOLS = Path(__file__).resolve().parent
ROOT = TOOLS.parents[1]
FIXTURES = ROOT / "crates/type-safe-onepassword-sdk-unofficial-types/tests/fixtures"
GO_TAG = "v0.5.0"
GO_COMMIT = "1908ee1d1b4f9ccc30a44efde7f3f5ba1d3bb410"


def run(*args, cwd):
    subprocess.run(args, cwd=cwd, env={
        key: value for key, value in os.environ.items()
        if not key.startswith(("OP_", "ONEPASSWORD_"))
    }, check=True)


def go_input(value):
    if isinstance(value, list):
        return [go_input(entry) for entry in value]
    if isinstance(value, dict):
        if "$bytes" in value:
            return value["$bytes"]
        if "$date" in value:
            return value["$date"]
        return {key: go_input(entry) for key, entry in value.items()}
    return value


def rows(directory, scenarios):
    requests = json.loads((directory / "requests.json").read_text())
    fixtures = []
    for scenario, request in zip(scenarios, requests, strict=True):
        invocation = request["invocation"]
        payload = invocation["parameters"]
        method = scenario["method"]
        if invocation["clientId"] != 1 or payload["name"] != method:
            raise ValueError(f"Unexpected invocation for {method}/{scenario['case']}")
        fixtures.append({
            "method": method,
            "case": scenario["case"],
            "request": payload["parameters"],
            "response": scenario["response"],
        })
    return fixtures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare JSON values without writing")
    options = parser.parse_args()
    scenarios = json.loads((TOOLS / "scenarios.json").read_text())
    keys = {(case["method"], case["case"]) for case in scenarios}
    if not keys or len(keys) != len(scenarios):
        raise ValueError("Expected unique, nonempty fixture scenarios")

    with tempfile.TemporaryDirectory(prefix="op-wire-") as directory:
        work = Path(directory)
        go = work / "go"
        js = work / "js"
        js.mkdir()
        run("git", "clone", "--quiet", "--depth", "1", "--branch", GO_TAG,
            "https://github.com/1Password/onepassword-sdk-go", str(go), cwd=work)
        actual = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=go, text=True)
        if actual.strip() != GO_COMMIT:
            raise ValueError(f"{GO_TAG} differs from pinned commit")
        shutil.copyfile(TOOLS / "probe_test.go", go / "wire_fixture_test.go")
        (go / "scenarios.json").write_text(json.dumps(go_input(scenarios)))
        run("go", "test", "-run", "^TestWireFixtures$", "-count=1", ".", cwd=go)

        for name in ("package.json", "package-lock.json", "probe.cjs", "scenarios.json"):
            shutil.copyfile(TOOLS / name, js / name)
        run("npm", "ci", "--ignore-scripts", "--no-audit", "--no-fund", cwd=js)
        run("node", "probe.cjs", cwd=js)
        generated = {name: rows(path, scenarios) for name, path in (("go", go), ("js", js))}

    drift = []
    for name, data in generated.items():
        path = FIXTURES / f"{name}.json"
        if path.exists() and json.loads(path.read_text()) == data:
            continue
        if options.check:
            drift.append(str(path.relative_to(ROOT)))
        else:
            path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n")
    if drift:
        parser.exit(1, "Fixture drift: " + ", ".join(drift) + "\n")


if __name__ == "__main__":
    main()
