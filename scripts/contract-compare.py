#!/usr/bin/env python3
"""Compare design-contract conditions without calling a model.

A is the reference image.
B is the same image plus the existing design prompt.
C is the same image plus the design contract.

This harness records the comparison plan. It does not start Codex or an API.
A live A/B/C run needs a new approval and is not carried over from 0.2.1.
"""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "logs" / "0.3.0" / "contract-compare.json"
CRITERIA = [
    "color fidelity",
    "typography fidelity",
    "layout fidelity",
    "unwanted decoration",
    "locked rule compliance",
    "responsive behavior",
    "generation latency",
    "token usage",
]

def main():
    OUT.parent.mkdir(parents=True, exist_ok=True)
    record = {
        "status": "NOT RUN",
        "reason": "No new live-model approval for 0.3.0.",
        "conditions": ["A image", "B image plus existing prompt", "C image plus design contract"],
        "criteria": CRITERIA,
        "preserved_experiment": "logs/0.2.1",
        "human_review": "Score each criterion from the saved images. One pair is not a general quality claim.",
    }
    OUT.write_text(json.dumps(record, indent=2) + "\n")
    print(json.dumps(record))

if __name__ == "__main__":
    main()
