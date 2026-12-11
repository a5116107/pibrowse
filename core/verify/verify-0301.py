#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright 2026 Bogdan Shapovalov and the Fury authors

"""Does V8 Inspector avoid running a page's Error.prepareStackTrace?

Both console serialization and Runtime.evaluate object preview must leave the
page formatter untouched, preserve captured frames, and leave explicit page
stack access unchanged. This is a regression gate: it fails against a core
that still reads Error.stack through V8's built-in getter or caches a preview.

Usage: core/verify/verify-0301.py <core binary>
See core/verify/README.md.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from cdp import WS  # noqa: E402

CORE = sys.argv[1]
results = []


def check(ok, text):
    results.append((bool(ok), text))
    print(f"  {'OK  ' if ok else 'FAIL'} {text}", flush=True)


def launch():
    directory = tempfile.mkdtemp(prefix="fury-0301-")
    proc = None
    socket = None
    try:
        proc = subprocess.Popen(
            [
                CORE,
                f"--user-data-dir={directory}",
                "--remote-debugging-port=0",
                "--no-first-run",
                "--no-default-browser-check",
                "--use-mock-keychain",
                "--window-position=-4000,-4000",
                "--window-size=700,500",
            ],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        marker = os.path.join(directory, "DevToolsActivePort")
        port = None
        for _ in range(300):
            try:
                with open(marker, encoding="utf-8") as stream:
                    port = int(stream.readline().strip())
                if port:
                    break
            except (OSError, ValueError):
                pass
            if proc.poll() is not None:
                raise RuntimeError(f"core exited {proc.returncode}")
            time.sleep(0.2)
        if not port:
            raise RuntimeError("core did not write DevToolsActivePort")
        with urllib.request.urlopen(
            f"http://127.0.0.1:{port}/json/version", timeout=15
        ) as response:
            socket = WS(json.load(response)["webSocketDebuggerUrl"])
        return proc, directory, socket
    except Exception:
        if socket:
            socket.close()
        if proc is None:
            shutil.rmtree(directory)
        else:
            stop(proc, directory)
        raise


def stop(proc, directory, socket=None):
    if socket:
        try:
            socket.call("Browser.close")
        except Exception:
            socket.close()
    try:
        proc.wait(timeout=10)
    except subprocess.TimeoutExpired:
        if os.name == "nt":
            # This PID is the core process created above; /T only closes its
            # descendants, never another Fury/browser process on the machine.
            result = subprocess.run(
                ["taskkill", "/PID", str(proc.pid), "/T", "/F"],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                check=False,
            )
            if result.returncode != 0 and proc.poll() is None:
                raise RuntimeError(
                    f"could not stop task-owned browser tree (taskkill exit "
                    f"{result.returncode}, pid {proc.pid})"
                )
        else:
            proc.terminate()
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=5)
    if proc.poll() is None:
        raise RuntimeError(f"task-owned browser process {proc.pid} is still running")
    # Do not hide a locked profile or a leaked child process. Cleanup is part
    # of this verifier's result, not best-effort housekeeping after a pass.
    shutil.rmtree(directory)
    if os.path.exists(directory):
        raise RuntimeError(f"temporary browser profile remains: {directory}")


def attach_page(socket, label):
    target = socket.call(
        "Target.createTarget",
        {"url": f"data:text/html,<title>0301-{label}</title>"},
    )["targetId"]
    session = socket.call(
        "Target.attachToTarget", {"targetId": target, "flatten": True}
    )["sessionId"]
    socket.call("Runtime.enable", session=session)
    time.sleep(0.2)
    return session


def evaluate(socket, session, expression, **options):
    return socket.call(
        "Runtime.evaluate",
        {"expression": expression, **options},
        session=session,
    )


def main():
    proc, directory, socket = launch()
    try:
        print(f"verify 0301 — against {CORE}")

        console_session = attach_page(socket, "console")
        evaluate(
            socket,
            console_session,
            "globalThis.prepareCalls=0; "
            "Error.prepareStackTrace=()=>{prepareCalls++;return 'custom'}",
            returnByValue=True,
        )
        console = evaluate(
            socket,
            console_session,
            "globalThis.consoleError=new Error('0301-console'); "
            "console.log(consoleError); prepareCalls",
            returnByValue=True,
        )
        console_calls = console.get("result", {}).get("value")
        check(
            console_calls == 0,
            "Runtime.enable console serialization does not invoke Error.prepareStackTrace "
            f"(calls={console_calls!r})",
        )
        explicit = evaluate(
            socket,
            console_session,
            "({stackIsCustom:consoleError.stack==='custom',calls:prepareCalls})",
            returnByValue=True,
        ).get("result", {}).get("value")
        check(
            explicit == {"stackIsCustom": True, "calls": 1},
            "explicit page stack access after console serialization still invokes "
            f"the formatter exactly once ({explicit!r})",
        )

        preview_session = attach_page(socket, "preview")
        evaluate(
            socket,
            preview_session,
            "globalThis.prepareCalls=0; "
            "Error.prepareStackTrace=()=>{prepareCalls++;return 'custom'}; "
            "globalThis.loggedError=new Error('0301-preview')",
            returnByValue=True,
        )
        preview = evaluate(
            socket,
            preview_session,
            "loggedError",
            returnByValue=False,
            generatePreview=True,
        )
        count = evaluate(
            socket, preview_session, "prepareCalls", returnByValue=True
        ).get("result", {}).get("value")
        has_preview = bool(preview.get("result", {}).get("preview"))
        check(has_preview, "Runtime.evaluate still returns an Error object preview")
        description = preview.get("result", {}).get("description", "")
        check(
            "\n    at " in description,
            "Runtime.evaluate Error description preserves captured stack frames",
        )
        check(
            count == 0,
            "Runtime.evaluate Error preview does not invoke Error.prepareStackTrace "
            f"(calls={count!r})",
        )
        explicit = evaluate(
            socket,
            preview_session,
            "({stackIsCustom:loggedError.stack==='custom',calls:prepareCalls})",
            returnByValue=True,
        ).get("result", {}).get("value")
        check(
            explicit == {"stackIsCustom": True, "calls": 1},
            "explicit page stack access after object preview still invokes "
            f"the formatter exactly once ({explicit!r})",
        )
    finally:
        stop(proc, directory, socket)

    failed = [description for passed, description in results if not passed]
    print(f"\n{len(results) - len(failed)}/{len(results)} checks passed")
    return 1 if failed else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as error:
        print(f"verify 0301 could not complete: {error}", file=sys.stderr)
        sys.exit(2)
