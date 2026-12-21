#!/usr/bin/env bash
# Exercise the installed package or put an extracted tarball's bin/ first on PATH.
# Use a private X server and temporary settings, never a running LayerShop session.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
export HOME="$work" XDG_CONFIG_HOME="$work/config" XDG_STATE_HOME="$work/state"
export XDG_DATA_HOME="$work/data" XDG_CACHE_HOME="$work/cache" XDG_RUNTIME_DIR="$work/runtime"
mkdir -m700 "$XDG_RUNTIME_DIR"
unset WAYLAND_DISPLAY WAYLAND_SOCKET PHOTOCRAFT_CONFIG_DIR PHOTOCRAFT_CONTROL_PORT
layershop --version
layershop-cli --version

timeout 60 python3 - "$work" <<'PY'
import json
from pathlib import Path
import subprocess
import sys

root = Path(sys.argv[1])
with subprocess.Popen(
    ["layershop-cli", "mcp", "--headless", "--automation-read-root", str(root),
     "--automation-write-root", str(root)],
    stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
) as server:
    def send(method, params, number=None):
        request = {"jsonrpc": "2.0", "method": method, "params": params}
        if number is not None:
            request["id"] = number
        print(json.dumps(request), file=server.stdin, flush=True)
        if number is not None:
            for line in server.stdout:
                reply = json.loads(line)
                if reply.get("id") == number:
                    if "error" in reply or reply["result"].get("isError"):
                        raise RuntimeError(reply)
                    return reply["result"]
            raise RuntimeError("MCP stopped before replying")

    send("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                        "clientInfo": {"name": "layershop-smoke", "version": "1"}}, 1)
    send("notifications/initialized", {})
    send("tools/call", {"name": "doc_new", "arguments": {"width": 64, "height": 48}}, 2)
    send("tools/call", {"name": "doc_save", "arguments": {"path": "smoke.pcraft"}}, 3)
    preview = send("tools/call", {"name": "render_preview", "arguments": {}}, 4)
    if not any(item["type"] == "image" and item.get("data") for item in preview["content"]):
        raise RuntimeError("Missing preview")
PY
test -s "$work/smoke.pcraft"

export LIBGL_ALWAYS_SOFTWARE=1
xvfb-run -a -s '-screen 0 1600x1000x24' bash -eu <<'BASH'
layershop --safe-gpu "$HOME/smoke.pcraft" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
window=$(timeout 60 xdotool search --sync --onlyvisible --limit 1 --name 'smoke.*LayerShop')
xdotool getwindowname "$window"
xprop -id "$window" WM_CLASS | grep -F '"net.aardvarkstudios.layershop"'
kill -0 "$pid"
BASH
echo "LayerShop MCP and X11 launch passed"
