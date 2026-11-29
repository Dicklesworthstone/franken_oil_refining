#!/usr/bin/env python3
"""Print the '## Acceptance Criteria' section body of a bead description file (for br's acceptance field)."""
import re, sys, pathlib

t = pathlib.Path(sys.argv[1]).read_text()
m = re.search(r"^## Acceptance Criteria\s*$(.*?)(?=^## |\Z)", t, re.M | re.S)
if not m:
    sys.exit("no '## Acceptance Criteria' section")
print(m.group(1).strip())
