# P4 change requests (append-only)

The slice that owns the target bead applies each row, after checking it against the plan and the rulings. It then appends `APPLIED P4-<slice>` (or `REJECTED P4-<slice>: <reason>`) to the row, editing only that line. Requests for beads outside your slice are appended here.

| From | Ref | br id | Exact change | Reason |
|---|---|---|---|---|
