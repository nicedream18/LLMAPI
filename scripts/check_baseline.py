"""Check the staged source tree against the published desktop baseline."""
import json
import subprocess
import tomllib
from pathlib import PurePosixPath

RELEASE = "0e2bc5b741a95a94e8a0e9c223157c52e5ca02a5"
LOCKS = {"pnpm-lock.yaml", "src-tauri/Cargo.lock"}


def git(*args):
    return subprocess.check_output(["git", *args])


def forbidden(path):
    file = PurePosixPath(path.lower())
    name = file.name
    return (
        bool({"node_modules", "dist", "target", ".venv"} & set(file.parts[:-1]))
        or name == ".env"
        or (name.startswith(".env.") and not name.endswith((".example", ".sample")))
        or name.endswith((".p12", ".pfx", ".key", ".db", ".db-wal", ".db-shm", ".sqlite", ".sqlite3"))
    )


def validate(files, versions, changed):
    if len(set(versions)) != 1 or not versions[0]:
        raise ValueError(f"Desktop version mismatch: {versions}")
    if missing := LOCKS - files:
        raise ValueError(f"Missing locks: {sorted(missing)}")
    if bad := sorted(path for path in files if forbidden(path)):
        raise ValueError(f"Local files in Git: {bad}")
    if changed:
        raise ValueError(f"Published migrations changed. Add a new migration: {changed}")


if __name__ == "__main__":
    files = set(git("ls-files", "-z").decode().split("\0")) - {""}
    versions = [
        json.loads(git("show", ":package.json"))["version"],
        json.loads(git("show", ":src-tauri/tauri.conf.json"))["version"],
        tomllib.loads(git("show", ":src-tauri/Cargo.toml").decode())["package"]["version"],
    ]
    changed = git("diff", "--cached", "--no-renames", "--diff-filter=MDT", "--name-only",
                  RELEASE, "--", "src-tauri/migrations").decode().splitlines()
    validate(files, versions, changed)
    print(f"Desktop {versions[0]}: locks, tracked paths and published migrations OK")
