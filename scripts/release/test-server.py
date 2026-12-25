#!/usr/bin/env python3
"""Run the standalone executable with no checkout or external site."""
import json
import os
import socket
import subprocess
import sys
import tempfile
from contextlib import contextmanager
from pathlib import Path
from urllib.request import Request, urlopen

origin = "https://studio.example"
with socket.socket() as sock:
    sock.bind(("127.0.0.1", 0))
    port = sock.getsockname()[1]
url = f"http://127.0.0.1:{port}"
binary = Path(sys.argv[1]).resolve(strict=True)


@contextmanager
def serve(data):
    with tempfile.TemporaryDirectory() as cwd:
        process = subprocess.Popen(
            [binary], cwd=cwd, stdout=subprocess.PIPE,
            env=dict(os.environ, BL_STUDIO_BIND="127.0.0.1", BL_STUDIO_PORT=str(port),
                     BL_STUDIO_WORKSPACES=data, BL_STUDIO_ORIGIN=origin))
        try:
            assert process.stdout.readline(), "Server exited before listening"
            yield
        finally:
            process.terminate()
            process.wait(timeout=10)


def git(action, workspace="", account="alice"):
    request = Request(url + "/git", json.dumps(dict(action=action, workspace=workspace)).encode(),
                      {"Content-Type": "application/json", "X-BL-User": account,
                       "Host": "studio.example", "Origin": origin, "X-BL-Studio": "1"})
    with urlopen(request, timeout=10) as result:
        return json.load(result)


with tempfile.TemporaryDirectory() as data:
    with serve(data):
        for path, prefix in [("/", b"<!doctype"), ("/studio.js", b""),
                             ("/studio_bg.wasm", b"\0asm"), ("/healthz", b"ok")]:
            with urlopen(url + path, timeout=10) as response:
                content = response.read()
                assert content and content.startswith(prefix)
                if path.endswith(".wasm"):
                    assert response.headers.get_content_type() == "application/wasm"
        project = git({"Open": ""})
        path, original = project["files"][0]
        draft = original + "\n// restart test\n"
        git({"Save": dict(path=path, original=original, text=draft)}, project["workspace"])
        repo = Path(data, "users", "alice", "projects", project["name"])
        head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo)
    with serve(data):
        assert dict(git({"Open": ""})["files"])[path] == draft
        assert dict(git({"Open": ""}, account="bob")["files"])[path] == original
        assert subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo) == head
print("Embedded frontend, restart, Git history and account separation passed")
