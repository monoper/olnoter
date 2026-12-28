"""Stop: format changed Rust files and lint changed frontend files."""
import json
import os
import subprocess
import sys

ROOT = os.path.realpath(os.path.join(os.path.dirname(__file__), "..", ".."))
FRONTEND = os.path.join(ROOT, "frontend")


def git_files(*args):
    out = subprocess.run(
        ["git", *args, "-z"], cwd=ROOT, capture_output=True, text=True, check=True
    ).stdout
    return {f for f in out.split("\0") if f}


data = json.load(sys.stdin)
changed = sorted(
    git_files("diff", "HEAD", "--name-only", "--diff-filter=d")
    | git_files("ls-files", "--others", "--exclude-standard")
)
problems = []

for rel in changed:
    if not (rel.startswith("backend/") and rel.endswith(".rs")):
        continue
    path = os.path.join(ROOT, rel)
    with open(path, "rb") as f:
        source = f.read()
    # Use stdin: given a path, rustfmt also reformats every module it declares.
    result = subprocess.run(
        ["rustfmt", "--edition", "2024"], input=source, capture_output=True, cwd=ROOT
    )
    if result.returncode != 0:
        problems.append(f"rustfmt failed on {rel}:\n{result.stderr.decode()}")
    elif result.stdout != source:
        with open(path, "wb") as f:
            f.write(result.stdout)

lint = [
    os.path.relpath(f, "frontend")
    for f in changed
    if f.startswith("frontend/")
    and f.endswith((".ts", ".tsx"))
    and f != "frontend/src/api/Api.ts"
]
oxlint = os.path.join(FRONTEND, "node_modules", ".bin", "oxlint")
if lint and os.path.exists(oxlint):
    result = subprocess.run(
        [oxlint, *lint], cwd=FRONTEND, capture_output=True, text=True
    )
    if result.returncode != 0:
        problems.append(f"oxlint found errors:\n{result.stdout}{result.stderr}")

if problems:
    print("\n\n".join(problems), file=sys.stderr)
    # Exit code 2 sends Claude back to fix the problems. Do that only once per
    # stop, so an error it can't fix doesn't loop forever.
    sys.exit(1 if data.get("stop_hook_active") else 2)
