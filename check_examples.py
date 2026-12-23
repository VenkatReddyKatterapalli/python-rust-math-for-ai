"""Compile and compare the paired examples against the notebooks' saved answers."""
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parent


def run(command):
    return list(map(float, subprocess.check_output(command, text=True).split()))


def compare(actual, expected):
    if len(actual) != len(expected) or not all(
        math.isclose(a, b, rel_tol=1e-8, abs_tol=1e-9) for a, b in zip(actual, expected)
    ):
        raise ValueError(f"Got {actual} but expected {expected}")


with tempfile.TemporaryDirectory() as directory:
    binary = Path(directory) / ("lesson.exe" if os.name == "nt" else "lesson")
    notebooks = sorted((root / "notebooks").glob("*.ipynb"))
    if len(notebooks) != 14:
        raise ValueError("Expected 14 notebooks")
    for path in notebooks:
        cells = json.loads(path.read_text(encoding="utf-8"))["cells"]
        check = next(c for c in cells if "check" in c["metadata"].get("tags", []))
        # Read the fixed numeric reference list without evaluating any notebook code.
        line = "".join(check["source"]).strip()
        expected = json.loads(line.removeprefix("compare(result, ").removesuffix(")"))
        python = root / "examples" / "python" / (path.stem + ".py")
        rust = root / "examples" / "rust" / (path.stem + ".rs")
        subprocess.run(["rustc", "--edition=2021", str(rust), "-o", str(binary)], check=True)
        compare(run([sys.executable, str(python)]), expected)
        compare(run([str(binary)]), expected)
        print(f"{path.stem} passed")
