"""Compare every numeric status and byte classification with the pinned Rust http crate."""
from pathlib import Path
import subprocess
import sys

here = Path(__file__).resolve().parent
compiler = Path(sys.argv[1]).resolve(strict=True)
subprocess.run(["cargo", "build", "--locked", "--offline"], cwd=here, check=True)
subprocess.run([compiler, "build"], cwd=here, check=True)
expected = subprocess.check_output([here / "target/debug/http-types-reference"], cwd=here).splitlines()
assert len(expected) == 65536 + 3 * 256 + 256 + 8
for label, command in [("checked native", [here / "target/debug/http_types_probe"]),
                       ("interpreter", [compiler, "run"])]:
    # Only native execution exposes scratch above Makoto's fixed 65,535-element array limit.
    actual = subprocess.check_output(command, cwd=here, input=b"N" if label == "checked native" else b"I").splitlines()
    if actual != expected:
        mismatch = next((i for i, (a, b) in enumerate(zip(actual, expected)) if a != b),
                        min(len(actual), len(expected)))
        raise ValueError((label, mismatch, actual[mismatch:mismatch+1], expected[mismatch:mismatch+1]))
    print(f"{label} matched {len(actual)} Rust http 1.5.0 observations.", flush=True)
