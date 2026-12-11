# Source and local validation tools

The source archive and the current workspace have separate validation records. See the [implementation report](../../reports/implementation-report.md) for current Cargo results. Run `cargo` from the workspace root.

Current static tools:

- `verify.py <extracted-upstream-root>` checks upstream file hashes and mapped source/test paths.
- `audit-test-cases.py [previous-source.zip]` rebuilds static Rust test inventory and case links; no runtime PASS is inferred. `inventory-test-cases.cjs` and `inventory.cjs` inventory upstream source with TypeScript available locally.
- `summarize-c4.py --ast inventory.json [--test-log cargo.log] --write-review-tables` generates `c4-file-review.csv` and `c4-function-review.csv` from the existing evidence ledger. Use `node tools/upstream-audit/inventory.cjs <NestJS-root>/packages/core` to generate the AST input. Each function groups its overloads under the same lexical owner. The CSVs link prior component evidence by ID.
- `compare-current.py <extracted-upstream-root>` is the historical CP46 inventory generator; read its arguments before using it; its results are not semantic proof.
- `test-full-workspace.py`, `test-local.ps1`, `check-macros.py` are local validation utilities, not executed in this delivery.

Legacy checkpoint-specific runners and `check-evidence.py` are retained as tool source for reproducibility, but require the original checkpoint ZIP/evidence/logs and should not be used to certify the current source. Historic log/snapshot data is intentionally omitted from this clean ZIP.
