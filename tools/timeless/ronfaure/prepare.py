"""Prepare the Ronfaure HD client in a new worktree without touching the current checkout."""

import argparse
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
BASE = "0da7452243513dc5d524542c384c98cb27171416"
SOURCE_TREE = "00a89de02386c8f4ef988a02026a897d49467605"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path, help="New directory outside this checkout")
    args = parser.parse_args()
    dest = args.destination.resolve()
    if dest.exists() or HERE.parents[2] in dest.parents:
        parser.error("Choose a new directory outside this checkout")

    def git(*args, cwd=HERE):
        subprocess.run(["git", *args], cwd=cwd, check=True)

    if subprocess.run(["git", "cat-file", "-e", BASE + "^{commit}"], cwd=HERE).returncode:
        git("fetch", "--no-tags", "origin", BASE)
    git("worktree", "add", "--detach", str(dest), BASE)
    git("apply", "--index", "--whitespace=error", str(HERE / "ronfaure.patch"), cwd=dest)
    tree = subprocess.check_output(["git", "write-tree", "--prefix=source/"], cwd=dest, text=True).strip()
    if tree != SOURCE_TREE:
        raise SystemExit("Source differs from the tested Ronfaure build. Check the base and patch.")
    print(f"Verified Ronfaure HD source in {dest / 'source'}")


if __name__ == "__main__":
    main()
