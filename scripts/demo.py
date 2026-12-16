"""Generate a real DESIGN.md without touching the user's library."""
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def main():
    subprocess.run(["cargo", "build", "-p", "oyd-tools", "--bin", "oyd"], cwd=ROOT, check=True)
    with tempfile.TemporaryDirectory(prefix="oyd-demo-") as tmp:
        def run(*args):
            return subprocess.check_output(
                [ROOT / "target/debug/oyd", "--library", Path(tmp) / "library", *args],
                cwd=ROOT, text=True,
            )

        asset = json.loads(run("import", "fixtures/forma.png"))
        run("analyze", asset["id"], "--provider", "manual",
            "--summary", "A layout study for a product page.",
            "--prompt", "Start with one product image and a short headline. "
            "Use the sampled palette as a starting point. Check text contrast "
            "and stack the content on narrow screens.")
        output = Path(tmp) / "DESIGN.md"
        run("export", asset["id"], "--format", "design-md", "--out", output)
        print(output.read_text(encoding="utf-8"), end="")


if __name__ == "__main__":
    main()
