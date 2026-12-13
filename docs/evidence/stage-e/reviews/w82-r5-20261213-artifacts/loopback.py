"""Run PR 63's existing live client with a loopback-only synthetic provider.

Pass the prepared archive directory (including target/debug and node_modules).
No real provider, credential or user configuration is needed.
"""
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading

EXPECTED = ("local-qwen", ["ping"])


class Endpoint(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_POST(self):
        self.server.calls.append(None)
        size = int(self.headers.get("Content-Length", "-1"))
        if not (0 < size <= 65536) or self.path != "/v1/chat/completions":
            self.send_error(400)
            return
        request = json.loads(self.rfile.read(size))
        shape = (request.get("model"), [m.get("content") for m in request.get("messages", [])])
        if shape != EXPECTED:
            self.send_error(400)
            return
        self.server.calls[-1] = shape
        payload = json.dumps({
            "model": "local-qwen",
            "choices": [{"message": {"role": "assistant", "content": "local-probe-ok"}}],
            "usage": {"prompt_tokens": 2, "completion_tokens": 1, "total_tokens": 3},
        }).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)


def run(root):
    client = root / "tests/conformance/ipc/w82_r5_eight_channel_live.ts"
    tsx = root / "node_modules/.bin/tsx"
    for path in [client, tsx, root / "target/debug/system-control-daemon",
                 root / "target/debug/nlos-wasm-sandbox-host"]:
        if not path.is_file():
            raise SystemExit(f"missing prepared input: {path}")
    with tempfile.TemporaryDirectory(prefix="r5-") as home, HTTPServer(("127.0.0.1", 0), Endpoint) as server:
        server.calls = []
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            env = {
                "PATH": os.environ["PATH"], "HOME": home, "TMPDIR": home,
                "CARGO_TARGET_DIR": str(root / "target"),
                "LLMOS_LLM_BASE_URL": f"http://127.0.0.1:{server.server_port}/v1",
                "LLMOS_LLM_MODEL": EXPECTED[0],
            }
            result = subprocess.run(
                [str(tsx), str(client)], cwd=root, env=env, capture_output=True,
                text=True, timeout=90, check=False,
            )
        finally:
            server.shutdown()
            thread.join()
    print(result.stdout.strip())
    print(f"provider requests={len(server.calls)} expected={server.calls == [EXPECTED]}")
    if result.returncode or 'llm_chat="ok:api=1"' not in result.stdout or server.calls != [EXPECTED]:
        raise SystemExit("candidate loopback check failed")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: loopback.py <prepared-candidate-directory>")
    run(Path(sys.argv[1]).resolve())
