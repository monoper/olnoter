"""PreToolUse: block edits to committed migrations and the generated API client."""
import json
import os
import subprocess
import sys

ROOT = os.path.realpath(os.path.join(os.path.dirname(__file__), "..", ".."))

data = json.load(sys.stdin)
file_path = data.get("tool_input", {}).get("file_path")
if not file_path:
    sys.exit(0)

path = os.path.realpath(os.path.join(data.get("cwd") or ROOT, file_path))
rel = os.path.relpath(path, ROOT)


def block(message):
    print(message, file=sys.stderr)
    sys.exit(2)  # exit code 2 blocks the tool call and shows stderr to Claude


if rel == "frontend/src/api/Api.ts":
    block(
        f"{rel} is generated. Change the backend endpoint, then run "
        "`pnpm generate-api` in frontend/ with the backend running."
    )

if rel.startswith("backend/migrations/"):
    committed = subprocess.run(
        ["git", "cat-file", "-e", f"HEAD:{rel}"], cwd=ROOT, capture_output=True
    )
    if committed.returncode == 0:
        block(
            f"{rel} is already committed, and SQLx checksums applied migrations. "
            "Run `sqlx migrate add <description>` in backend/ and put the change there."
        )
