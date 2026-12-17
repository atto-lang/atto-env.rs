"""Replay the exact abstract model and mutate its actual production formulas."""
from pathlib import Path
import subprocess

model = Path(__file__).with_name("env-observation-v2.smt2").read_text()
expected = ["unsat"] * 4 + ["sat"] * 3

def solve(source):
    r = subprocess.run(["z3", "-in", "-smt2"], input=source, text=True,
                       capture_output=True, check=True, timeout=60)
    out = r.stdout.splitlines()
    if r.stderr or len(out) != 7 or any(x not in ("sat", "unsat") for x in out):
        raise RuntimeError("invalid solver result")
    return out

if solve(model) != expected:
    raise RuntimeError("baseline mismatch")
mutants = [
    ("list-payload", "(ite (emits p s) v 0)",
     "(ite (or (emits p s) (and allowed (= cmd 0))) v 0)", 0),
    ("missing-payload", "(and allowed (= cmd 1) p (or json-mode s))",
     "(and allowed (= cmd 1) (or json-mode s))", 2),
    ("ambient-mode", "(define-fun mode ((ambient Bool)) Bool json-mode)",
     "(define-fun mode ((ambient Bool)) Bool (or json-mode ambient))", 3),
]
for name, old, new, index in mutants:
    if model.count(old) != 1 or expected[index] != "unsat":
        raise RuntimeError("invalid mutation " + name)
    out = solve(model.replace(old, new, 1))
    if out[index] != "sat":
        raise RuntimeError("mutation not detected " + name)
    print("DETECTED", name)
print("MODEL_ONLY: 7 baseline outcomes, 3 mutations detected")
