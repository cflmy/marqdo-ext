#!/usr/bin/env python3
"""Independent acceptance for marqdo-ext-foreign.

Explicit inputs only:

  MARQDO_BIN          verified marqdo executable (required)
  MARQDO_STDLIB_DIR   installed Bundle (required; the CLI verifies its manifest)
  MARQDO_FOREIGN_OUT  optional evidence directory

The runner copies the package into a throwaway consumer project, locks the path
dependency exactly like a real consumer, runs real `marqdo call` invocations and
asserts the typed Observation terminal value. It never imports the CLI as a
library and never starts an interpreter except through the CLI.
"""
from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
WORKLOADS = REPO / "tests" / "workloads"


class CaseError(Exception):
    pass


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess:
    return subprocess.run(command, cwd=cwd, env=env, capture_output=True, text=True, timeout=180)


def terminal_value(stdout: str) -> dict:
    try:
        report = json.loads(stdout)
    except json.JSONDecodeError as error:
        raise CaseError(f"CLI did not emit JSON ({error}): {stdout[:400]}") from error
    events = report.get("events") or []
    terminal = [event for event in events if event.get("kind") in ("run.completed", "run.failed", "run.rejected")]
    if not terminal:
        raise CaseError(f"no terminal event: {stdout[:400]}")
    last = terminal[-1]
    if last["kind"] != "run.completed":
        raise CaseError(f"run did not complete: {last}")
    return last["payload"]["value"]


def wire(value: dict):
    """Decode just enough of the type-tagged wire value for the assertions."""
    kind = value.get("type")
    if kind == "int":
        return int(value["decimal"])
    if kind == "text":
        return value["value"]
    if kind == "bool":
        return value["value"]
    if kind == "float":
        return value["value"]
    if kind == "list":
        return [wire(item) for item in value.get("items", [])]
    if kind == "map":
        return {key: wire(item) for key, item in value.get("entries", {}).items()}
    if kind == "unit":
        return None
    raise CaseError(f"unsupported wire type {kind}")


def main() -> int:
    binary = os.environ.get("MARQDO_BIN")
    bundle = os.environ.get("MARQDO_STDLIB_DIR")
    if not binary or not bundle:
        print("set MARQDO_BIN and MARQDO_STDLIB_DIR", file=sys.stderr)
        return 2
    base_env = os.environ.copy()
    base_env["MARQDO_STDLIB_DIR"] = bundle
    base_env.pop("MARQDO_FOREIGN_OUT", None)

    with tempfile.TemporaryDirectory(prefix="marqdo-ext-foreign-") as temp:
        consumer = Path(temp)
        shutil.copytree(
            REPO,
            consumer / "deps" / "foreign",
            ignore=shutil.ignore_patterns(".git", ".marqdo", "__pycache__", "*.pyc"),
        )
        (consumer / "marqdo.yaml").write_text(
            "project:\n"
            "  name: foreign-acceptance\n"
            "  version: 0.0.0\n"
            '  marqdo: ">=3.1.1-beta.2,<4.0.0"\n'
            "dependencies:\n"
            "  foreign:\n"
            "    path: ./deps/foreign\n",
            encoding="utf-8",
        )
        shutil.copytree(WORKLOADS, consumer / "workloads")
        marker = consumer / "spawned.marker"
        invalid = consumer / "workloads" / "invalid-task.mq.md"
        invalid.write_text(
            invalid.read_text(encoding="utf-8").replace("__MARKER__", str(marker).replace("\\", "\\\\").replace('"', '\\"')),
            encoding="utf-8",
        )

        locked = run([binary, "lock"], consumer, base_env)
        if locked.returncode != 0:
            raise CaseError(f"lock failed:\n{locked.stderr}")

        for workload in sorted((consumer / "workloads").glob("*.mq.md")):
            checked = run([binary, "check", str(workload)], consumer, base_env)
            if checked.returncode != 0:
                raise CaseError(f"check failed for {workload.name}:\n{checked.stderr}")
        if marker.exists():
            raise CaseError("static check started an external process")

        def call(workload: str, grants: list[str]) -> subprocess.CompletedProcess:
            return run(
                [binary, "call", f"workloads/{workload}", "main", *grants, "--output", "json"],
                consumer,
                base_env,
            )

        typed = call("typed-call.mq.md", ["--allow-foreign"])
        if typed.returncode != 0:
            raise CaseError(f"typed call failed:\n{typed.stderr}")
        if wire(terminal_value(typed.stdout)) != {"doubled": 42}:
            raise CaseError(f"typed call value mismatch: {typed.stdout[-800:]}")

        batch = call("raw-and-batch.mq.md", ["--allow-foreign"])
        if batch.returncode != 0:
            raise CaseError(f"batch failed:\n{batch.stderr}")
        value = wire(terminal_value(batch.stdout))
        expect = {
            "batch_ok": True,
            "count": 3,
            "succeeded": 2,
            "failed": 1,
            "order": ["success", "failed", "success"],
            "failed_exit": 3,
            "failed_stderr": "expected failure\n",
            "node_stdout": "node-ok",
        }
        if value != expect:
            raise CaseError(f"batch value mismatch:\nexpected {expect}\nactual   {value}")

        invalid_result = call("invalid-task.mq.md", ["--allow-foreign"])
        if invalid_result.returncode != 0:
            raise CaseError(f"invalid-task failed:\n{invalid_result.stderr}")
        value = wire(terminal_value(invalid_result.stdout))
        if value != {
            "validate_code": "foreign.invalid_task",
            "validate_index": 0,
            "batch_code": "foreign.invalid_task",
            "batch_index": 0,
        }:
            raise CaseError(f"invalid-task mismatch: {value}")
        if marker.exists():
            raise CaseError("invalid task started an external process")

        guidance = call("guidance.mq.md", ["--allow-foreign"])
        if guidance.returncode != 0:
            raise CaseError(f"guidance failed:\n{guidance.stderr}")
        value = wire(terminal_value(guidance.stdout))
        if value != {
            "known_ok": True,
            "known_code": "kernel.unavailable",
            "has_next": True,
            "unknown_ok": False,
            "unknown_code": "foreign.unknown_error",
        }:
            raise CaseError(f"guidance mismatch: {value}")

        denied = call("typed-call.mq.md", [])
        if denied.returncode == 0:
            raise CaseError("un-granted foreign execution must fail")
        if "permission.denied" not in denied.stderr:
            raise CaseError(f"missing permission.denied diagnostic:\n{denied.stderr}")

    print("PASS marqdo-ext-foreign (typed call, raw/batch order, invalid task, guidance, un-granted, static check)")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except CaseError as error:
        print(f"FAIL: {error}", file=sys.stderr)
        raise SystemExit(1)
