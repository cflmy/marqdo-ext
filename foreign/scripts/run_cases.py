#!/usr/bin/env python3
"""Independent acceptance for marqdo-ext-foreign.

Explicit inputs only:

  MARQDO_BIN          verified marqdo executable (required)
  MARQDO_STDLIB_DIR   installed Bundle (required; the CLI verifies its manifest)

The runner copies the package into a throwaway consumer project, locks the path
dependency exactly like a real consumer, runs real `marqdo call` invocations and
asserts the typed Observation terminal value. It never imports the CLI as a
library and never starts an interpreter except through the CLI.

The default suite requires a built-in Python Provider (python3 or python on
PATH). Node, Bash, PowerShell 7 and Windows PowerShell 5.1 are selected by the
actual host installation. Missing optional providers are reported explicitly as
UNVERIFIED with the required environment; they are never silently skipped.
"""
from __future__ import annotations

import hashlib
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
WORKLOADS = REPO / "tests" / "workloads"
PROVIDER_TESTS = REPO / "tests" / "providers"


class CaseError(Exception):
    pass


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess:
    return subprocess.run(
        command,
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="strict",
        timeout=240,
    )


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
    if kind == "none":
        return None
    raise CaseError(f"unsupported wire type {kind}")


def source_path(path: Path) -> str:
    """Escape a real path for placement inside a generated .mq.md string literal."""
    return str(path).replace("\\", "\\\\").replace('"', '\\"')


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(errors="backslashreplace")
    binary = os.environ.get("MARQDO_BIN")
    bundle = os.environ.get("MARQDO_STDLIB_DIR")
    if not binary or not bundle:
        print("set MARQDO_BIN and MARQDO_STDLIB_DIR", file=sys.stderr)
        return 2
    python_provider = shutil.which("python3") or shutil.which("python")
    if not python_provider:
        print(
            "missing prerequisite: built-in Python Provider requires python3 or python on PATH; "
            "install Python 3, expose it on PATH, and rerun",
            file=sys.stderr,
        )
        return 2
    python_exe = Path(sys.executable).resolve()
    node_provider = shutil.which("node")
    bash_provider = shutil.which("bash")
    pwsh_provider = shutil.which("pwsh")
    powershell_provider = (
        (shutil.which("powershell") or shutil.which("powershell.exe"))
        if os.name == "nt"
        else None
    )
    unverified: list[str] = []
    tested_providers = ["python"]
    if not node_provider:
        unverified.append("Node.js built-in Provider: install Node and put `node` on PATH")
    else:
        tested_providers.append("node")
    if not bash_provider:
        unverified.append("Bash built-in Provider: install Bash and put `bash` on PATH")
    else:
        tested_providers.append("bash")
    if not pwsh_provider:
        unverified.append("PowerShell 7 Provider: install `pwsh` and put it on PATH")
    else:
        tested_providers.append("pwsh")
    if not powershell_provider:
        unverified.append("Windows PowerShell 5.1 Provider: run on Windows with `powershell.exe` on PATH")
    else:
        tested_providers.append("powershell")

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
        shutil.copytree(REPO / "examples", consumer / "examples")
        shutil.copytree(PROVIDER_TESTS, consumer / "provider-tests")

        tasks = consumer / "tasks"
        tasks.mkdir()
        (tasks / "coord.py").write_text(
            "import pathlib, sys, time\n"
            "mine = pathlib.Path(sys.argv[1])\n"
            "other = pathlib.Path(sys.argv[2])\n"
            'mine.write_text("ready", encoding="utf-8")\n'
            "deadline = time.monotonic() + 15\n"
            "while not other.exists():\n"
            "    if time.monotonic() > deadline:\n"
            '        sys.stdout.buffer.write(b"coordination-timeout\\n")\n'
            "        sys.exit(9)\n"
            "    time.sleep(0.02)\n"
            'sys.stdout.buffer.write(("ok:" + mine.name + "\\n").encode("utf-8"))\n',
            encoding="utf-8",
        )
        (tasks / "sleep.py").write_text(
            "import sys, time\n"
            "time.sleep(float(sys.argv[1]))\n"
            'sys.stdout.buffer.write(b"finished\\n")\n',
            encoding="utf-8",
        )

        invalid_marker = consumer / "invalid.marker"
        later_marker = consumer / "later.marker"
        custom_marker = consumer / "custom.marker"
        batch_markers = consumer / "batch-markers"
        batch_markers.mkdir()
        infra_a = consumer / "infra-a.marker"
        infra_b = consumer / "infra-b.marker"
        process_a = consumer / "process-a.marker"
        process_b = consumer / "process-b.marker"
        many_a = consumer / "many-a.marker"
        many_b = consumer / "many-b.marker"

        replacements = {
            "invalid-task.mq.md": [("__MARKER__", source_path(invalid_marker))],
            "invalid-later.mq.md": [("__MARKER__", source_path(later_marker))],
            "typed-batch-failure.mq.md": [("__MARKER_DIR__", source_path(batch_markers))],
            "infrastructure-failure.mq.md": [
                ("__MARKER_A__", source_path(infra_a)),
                ("__MARKER_B__", source_path(infra_b)),
            ],
            "custom-provider-marker.mq.md": [("__MARKER__", source_path(custom_marker))],
            "process-parallel.mq.md": [("__PYTHON__", source_path(python_exe))],
            "process-wait-cancel.mq.md": [("__PYTHON__", source_path(python_exe))],
            "process-close-closed.mq.md": [("__PYTHON__", source_path(python_exe))],
            "many-limitation.mq.md": [
                ("__MANY_A__", source_path(many_a)),
                ("__MANY_B__", source_path(many_b)),
            ],
        }
        for name, pairs in replacements.items():
            doc = consumer / "workloads" / name
            text = doc.read_text(encoding="utf-8")
            for token, replacement in pairs:
                text = text.replace(token, replacement)
            doc.write_text(text, encoding="utf-8")

        locked = run([binary, "lock"], consumer, base_env)
        if locked.returncode != 0:
            raise CaseError(f"lock failed:\n{locked.stderr}")

        for workload in sorted((consumer / "workloads").glob("*.mq.md")):
            checked = run([binary, "check", str(workload)], consumer, base_env)
            if checked.returncode != 0:
                raise CaseError(f"check failed for {workload.name}:\n{checked.stderr}")
        for doc in sorted((consumer / "examples").glob("*.mq.md")):
            checked = run([binary, "check", str(doc)], consumer, base_env)
            if checked.returncode != 0:
                raise CaseError(f"check failed for {doc.name}:\n{checked.stderr}")
        for doc in sorted((consumer / "provider-tests").glob("*.mq.md")):
            checked = run([binary, "check", str(doc)], consumer, base_env)
            if checked.returncode != 0:
                raise CaseError(f"check failed for {doc.name}:\n{checked.stderr}")
        for doc in sorted((consumer / "deps" / "foreign" / "providers").glob("*.mq.md")):
            checked = run([binary, "check", str(doc)], consumer, base_env)
            if checked.returncode != 0:
                raise CaseError(f"check failed for {doc.name}:\n{checked.stderr}")
        markers = [
            invalid_marker,
            later_marker,
            custom_marker,
            infra_a,
            infra_b,
            process_a,
            process_b,
            many_a,
            many_b,
        ]
        if any(marker.exists() for marker in markers) or any(batch_markers.iterdir()):
            raise CaseError("static check started an external process")

        def call_path(doc: str, grants: list[str], extra: list[str] | None = None) -> subprocess.CompletedProcess:
            return run(
                [binary, "call", doc, "main", *grants, *(extra or []), "--output", "json"],
                consumer,
                base_env,
            )

        def success(doc: str, grants: list[str], extra: list[str] | None = None, label: str | None = None):
            proc = call_path(doc, grants, extra)
            if proc.returncode != 0:
                raise CaseError(f"{label or doc} failed:\n{proc.stderr}")
            return wire(terminal_value(proc.stdout))

        def expect_value(actual, expected, label: str):
            if actual != expected:
                raise CaseError(f"{label} mismatch:\nexpected {expected}\nactual   {actual}")

        def expect_failure(doc: str, grants: list[str], code: str, extra: list[str] | None = None):
            proc = call_path(doc, grants, extra)
            if proc.returncode == 0:
                raise CaseError(f"{doc} unexpectedly succeeded")
            haystack = proc.stderr + "\n" + proc.stdout
            if code not in haystack:
                raise CaseError(f"{doc} missing {code} diagnostic:\n{proc.stderr}")
            return proc

        def python_case(doc: str, label: str, extra: list[str] | None = None):
            return success(doc, ["--allow-foreign"], extra, label)

        process_grant = ["--allow-process", str(python_exe)]

        # Pure package behavior and independent-process tasks: no Foreign grant.
        expect_value(
            success("workloads/guidance.mq.md", [], label="guidance"),
            {
                "known_ok": True,
                "known_code": "kernel.unavailable",
                "has_next": True,
                "invalid_ok": True,
                "invalid_code": "foreign.invalid_task",
                "host_ok": True,
                "host_code": "host.error",
                "comparison_ok": True,
                "comparison_code": "foreign.invalid_comparison",
                "unknown_ok": False,
                "unknown_code": "foreign.unknown_error",
            },
            "guidance",
        )
        expect_value(
            success("workloads/empty-batch.mq.md", ["--allow-foreign"], label="empty batch"),
            {
                "validate_ok": True,
                "validate_count": 0,
                "batch_ok": True,
                "batch_count": 0,
                "summary": {"count": 0, "succeeded": 0, "failed": 0, "timed_out": 0, "results": []},
                "call_ok": True,
                "call_count": 0,
                "bad_list_ok": False,
                "bad_list_code": "foreign.invalid_task",
                "bad_list_index": -1,
                "bad_code_ok": False,
                "bad_code_index": -1,
            },
            "empty batch",
        )
        expect_value(
            success("workloads/invalid-task.mq.md", ["--allow-foreign"], label="invalid task"),
            {
                "validate_code": "foreign.invalid_task",
                "validate_index": 0,
                "batch_code": "foreign.invalid_task",
                "batch_index": 0,
            },
            "invalid task",
        )
        if invalid_marker.exists():
            raise CaseError("invalid task started an external process")
        expect_value(
            success("workloads/invalid-later.mq.md", ["--allow-foreign"], label="invalid later task"),
            {
                "validate_ok": False,
                "validate_code": "foreign.invalid_task",
                "validate_index": 1,
                "batch_ok": False,
                "batch_code": "foreign.invalid_task",
                "batch_index": 1,
            },
            "invalid later task",
        )
        if later_marker.exists():
            raise CaseError("later invalid task started an external process")
        expect_value(
            success("workloads/newline.mq.md", [], label="newline helpers"),
            {
                "raw": "a\nb\r\n",
                "stripped": "a\nb",
                "lf": "a",
                "twice": "a\n",
                "crlf": "a",
                "lone_cr": "a\r",
                "lines": ["a", "b"],
                "blanks": ["a", ""],
                "no_final": ["a", "b"],
                "empty": [],
                "lone": ["a\r"],
            },
            "newline helpers",
        )
        expect_value(
            success("workloads/replay-compare.mq.md", [], label="replay compare"),
            {
                "same_ok": True,
                "same_index": None,
                "changed_ok": False,
                "changed_index": 1,
                "changed_expected": {"channel": "get", "value": 2},
                "changed_observed": {"channel": "get", "value": 9},
                "missing_ok": False,
                "missing_index": 1,
                "missing_expected": {"channel": "get", "value": 2},
                "missing_observed": None,
                "first_ok": False,
                "first_index": 0,
                "first_expected": {"value": 1},
                "first_observed": {"value": 2},
                "empty_ok": True,
                "empty_index": None,
            },
            "replay compare",
        )
        replay_invalid = success("workloads/replay-invalid.mq.md", [], label="replay invalid inputs")
        if not isinstance(replay_invalid, list) or len(replay_invalid) != 9:
            raise CaseError(f"replay invalid result shape mismatch: {replay_invalid}")
        invalid_expectations = [
            ("Map", "List"),
            ("Text", "List"),
            ("Text", "Text"),
            ("Text", "Text"),
            ("List", "Map"),
            ("List", "Text"),
            ("List", "Text"),
            ("Map", "Map"),
        ]
        for index, (actual, (expected_type, observed_type)) in enumerate(
            zip(replay_invalid[:8], invalid_expectations)
        ):
            if (
                not isinstance(actual, dict)
                or actual.get("ok") is not False
                or actual.get("code") != "foreign.invalid_comparison"
                or actual.get("index") != -1
                or "List" not in str(actual.get("message", ""))
            ):
                raise CaseError(f"invalid comparison {index} was not rejected: {actual}")
            details = actual.get("details") or {}
            if details.get("expected_type") != expected_type or details.get("observed_type") != observed_type:
                raise CaseError(f"invalid comparison {index} types mismatch: {actual}")
        valid_empty = replay_invalid[8]
        if not isinstance(valid_empty, dict) or valid_empty.get("ok") is not True or valid_empty.get("index") is not None:
            raise CaseError(f"two empty lists must compare equal: {valid_empty}")

        expect_value(
            success("workloads/process-parallel.mq.md", [], process_grant, label="process parallel"),
            {
                "start1": True,
                "start2": True,
                "wait1": True,
                "wait2": True,
                "out1": "ok:process-a.marker\n",
                "out2": "ok:process-b.marker\n",
                "close1": True,
                "close2": True,
            },
            "process parallel",
        )
        expect_value(
            success("workloads/process-wait-cancel.mq.md", [], process_grant, label="process wait/cancel"),
            {
                "started": True,
                "wait_ok": False,
                "wait_code": "process.wait_timeout",
                "running_state": "running",
                "canceled_ok": True,
                "canceled": True,
                "final_state": "canceled",
                "closed": True,
            },
            "process wait/cancel",
        )
        expect_failure(
            "workloads/process-close-closed.mq.md",
            [],
            "resource.closed",
            process_grant,
        )

        # Built-in Python Provider is the required baseline for this package.
        expect_value(
            python_case("workloads/typed-call.mq.md", "typed call"),
            {"doubled": 42},
            "typed call",
        )
        value = python_case("workloads/raw-and-batch.mq.md", "raw batch")
        expect_value(
            value,
            {
                "batch_ok": True,
                "count": 3,
                "succeeded": 2,
                "failed": 1,
                "order": ["success", "failed", "success"],
                "failed_exit": 3,
                "failed_stderr": "expected failure\n",
                "raw_stdout": "python-ok",
            },
            "raw batch",
        )
        expect_value(
            python_case("workloads/many-limitation.mq.md", "many limitation"),
            {
                "batch_ok": True,
                "statuses": ["failed", "success"],
                "first_exit": 9,
                "second_stdout": "overlap\n",
            },
            "many limitation",
        )
        expect_value(
            python_case("workloads/default-input.mq.md", "default input"),
            {
                "validate_ok": True,
                "all_have_input": True,
                "default_none": True,
                "batch_ok": True,
                "statuses": ["success", "success"],
                "outputs": ["none\n", "none\n"],
            },
            "default input",
        )
        expect_value(
            python_case("workloads/empty-output.mq.md", "empty output"),
            {"status": "success", "stdout": "", "stderr": "", "none_type": "None"},
            "empty output",
        )
        expect_value(
            python_case("workloads/typed-batch.mq.md", "typed batch"),
            {"ok": True, "doubled": [2, 4, 6, 8], "big": 18014398509481986},
            "typed batch",
        )
        expect_value(
            python_case("workloads/json-stats.mq.md", "json stats"),
            {"status": "success", "ok": True, "n": 4, "sum": 10},
            "json stats",
        )
        expect_value(
            python_case("workloads/logs.mq.md", "stderr logs"),
            {"value": 42, "status": "success", "stderr": "log line\n"},
            "stderr logs",
        )
        expect_value(
            python_case("workloads/session-dataflow.mq.md", "session data flow"),
            {"first": 42, "second": 6, "independent": 42},
            "session data flow",
        )
        expect_failure("workloads/empty-call.mq.md", ["--allow-foreign"], "foreign.failure")
        expect_failure("workloads/polluted-call.mq.md", ["--allow-foreign"], "foreign.failure")
        timeout_run = python_case("workloads/timeout-run.mq.md", "run timeout")
        if timeout_run.get("status") != "timed_out" or timeout_run.get("exit_code") is not None:
            raise CaseError(f"run timeout mismatch: {timeout_run}")
        if timeout_run.get("stdout") != "" or timeout_run.get("stderr") != "":
            raise CaseError(f"run timeout leaked output: {timeout_run}")
        if not isinstance(timeout_run.get("duration_ms"), int) or timeout_run["duration_ms"] < 10000:
            raise CaseError(f"run timeout duration mismatch: {timeout_run}")
        expect_failure("workloads/timeout-call.mq.md", ["--allow-foreign"], "resource.exhausted")
        expect_failure("workloads/typed-batch-failure.mq.md", ["--allow-foreign"], "foreign.failure")
        expect_value(
            sorted(path.name for path in batch_markers.iterdir()),
            ["ran-1", "ran-2"],
            "typed batch side effects",
        )
        expect_failure("workloads/infrastructure-failure.mq.md", ["--allow-foreign"], "kernel.unavailable")
        if not infra_a.exists() or infra_b.exists():
            raise CaseError("infrastructure failure did not preserve the known side effects")

        # Explicit custom provider: the interpreter itself is the provider program,
        # so this path has no shell, chmod, or source rewriting requirements.
        provider_entry = python_exe
        digest = hashlib.sha256(provider_entry.read_bytes()).hexdigest()
        descriptor = consumer / "mocklang.kernel.json"
        descriptor.write_text(
            json.dumps(
                {
                    "provider_id": "mocklang",
                    "languages": ["mocklang"],
                    "wire_version": 1,
                    "entrypoint": str(provider_entry),
                    "digest": digest,
                    "builtin": False,
                }
            ),
            encoding="utf-8",
        )
        tampered = consumer / "mocklang-tampered.kernel.json"
        tampered.write_text(
            json.dumps(
                {
                    "provider_id": "mocklang",
                    "languages": ["mocklang"],
                    "wire_version": 1,
                    "entrypoint": str(provider_entry),
                    "digest": "0" * 64,
                    "builtin": False,
                }
            ),
            encoding="utf-8",
        )
        duplicate = consumer / "mocklang-duplicate.kernel.json"
        duplicate.write_text(
            json.dumps(
                {
                    "provider_id": "duplicate",
                    "languages": ["python"],
                    "wire_version": 1,
                    "entrypoint": str(provider_entry),
                    "digest": digest,
                    "builtin": False,
                }
            ),
            encoding="utf-8",
        )
        expect_failure(
            "workloads/custom-provider-marker.mq.md",
            [],
            "permission.denied",
            ["--kernel", str(descriptor)],
        )
        if custom_marker.exists():
            raise CaseError("un-granted custom provider executed")
        expect_failure(
            "workloads/custom-provider-marker.mq.md",
            ["--allow-foreign"],
            "kernel.unavailable",
        )
        if custom_marker.exists():
            raise CaseError("missing --kernel custom provider guess executed")
        expect_failure(
            "workloads/custom-provider-marker.mq.md",
            ["--allow-foreign"],
            "integrity",
            ["--kernel", str(tampered)],
        )
        if custom_marker.exists():
            raise CaseError("tampered custom provider executed")
        duplicate_proc = expect_failure(
            "workloads/custom-provider-marker.mq.md",
            ["--allow-foreign"],
            "ext.kernel_load_failed",
            ["--kernel", str(duplicate)],
        )
        if "already registered" not in (duplicate_proc.stderr + duplicate_proc.stdout):
            raise CaseError(f"duplicate label rejection is not explicit:\n{duplicate_proc.stderr}")
        if custom_marker.exists():
            raise CaseError("duplicate-label custom provider executed")
        expect_value(
            python_case(
                "workloads/custom-provider-marker.mq.md",
                "custom provider marker",
                ["--kernel", str(descriptor)],
            ),
            "ran",
            "custom provider marker",
        )
        if not custom_marker.exists():
            raise CaseError("authorized custom provider did not execute")
        expect_value(
            python_case("workloads/custom-provider.mq.md", "custom provider", ["--kernel", str(descriptor)]),
            {"value": "custom-none"},
            "custom provider",
        )

        # Optional providers are chosen from actual host installation.
        if node_provider:
            expect_value(
                python_case("provider-tests/node.mq.md", "node provider"),
                {"status": "success", "stdout": "node-ok", "big": 18014398509481986},
                "node provider",
            )
        if bash_provider:
            expect_value(
                python_case("provider-tests/bash.mq.md", "bash provider"),
                {
                    "status": "success",
                    "raw": "a\nb\r\n",
                    "stripped": "a\nb",
                    "lines": ["a", "b"],
                },
                "bash provider",
            )
        if pwsh_provider:
            expect_value(
                python_case("provider-tests/pwsh.mq.md", "pwsh provider"),
                42,
                "pwsh provider",
            )
        if powershell_provider:
            expect_value(
                python_case("provider-tests/powershell.mq.md", "windows powershell provider"),
                42,
                "windows powershell provider",
            )

        # Examples: Python/pure examples always; Node/Bash examples follow actual providers.
        python_area = python_case("examples/python-call.mq.md", "python example")
        if not isinstance(python_area, float) or abs(python_area - math.pi * 9) > 1e-9:
            raise CaseError(f"python example mismatch: {python_area}")
        expect_value(
            python_case("examples/typed-batch.mq.md", "typed batch example"),
            {"ok": True, "value": [2, 4, 6, 8]},
            "typed batch example",
        )
        expect_value(
            python_case("examples/json-stats.mq.md", "json stats example"),
            {"status": "success", "ok": True, "n": 4, "sum": 10},
            "json stats example",
        )
        expect_value(
            python_case("examples/run-text.mq.md", "run text example"),
            {
                "status": "success",
                "raw": "第一行\n第二行\n",
                "text": "第一行\n第二行",
                "exit_code": 0,
            },
            "run text example",
        )
        expect_value(
            python_case("examples/session-dataflow.mq.md", "session data flow example"),
            {"first": 42, "second": 6},
            "session data flow example",
        )
        expect_value(
            success("examples/replay-compare.mq.md", [], label="replay compare example"),
            {
                "ok": False,
                "index": 1,
                "expected": {"channel": "get", "value": 2},
                "observed": {"channel": "get", "value": 9},
            },
            "replay compare example",
        )
        batch_example = python_case("examples/batch-call.mq.md", "batch example")
        if (
            batch_example.get("count") != 2
            or batch_example.get("succeeded") != 2
            or batch_example.get("failed") != 0
            or batch_example.get("timed_out") != 0
        ):
            raise CaseError(f"batch example summary mismatch: {batch_example}")
        results = batch_example.get("results") or []
        decoded = [wire(json.loads(item["stdout"])) for item in results if item.get("status") == "success"]
        if decoded != [4, 10]:
            raise CaseError(f"batch example values mismatch: {batch_example}")
        if node_provider:
            node_version = python_case("examples/node-call.mq.md", "node example")
            if node_version.get("status") != "success" or not str(node_version.get("stdout", "")).startswith("v"):
                raise CaseError(f"node example mismatch: {node_version}")
        if bash_provider:
            bash_result = python_case("examples/bash-run.mq.md", "bash example")
            if (
                bash_result.get("status") != "success"
                or bash_result.get("stdout") != "bash-ok\n"
                or bash_result.get("stderr") != ""
                or bash_result.get("exit_code") != 0
            ):
                raise CaseError(f"bash example mismatch: {bash_result}")

    if unverified:
        print("UNVERIFIED optional providers:")
        for item in unverified:
            print(f"- {item}")
    print(
        "PASS marqdo-ext-foreign "
        f"(tested providers: {', '.join(tested_providers)}; "
        "core validation/comparison/process tasks, Python fixtures, custom provider positives/negatives, examples, static check)"
    )
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except CaseError as error:
        print(f"FAIL: {error}", file=sys.stderr)
        raise SystemExit(1)
