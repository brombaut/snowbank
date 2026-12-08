The sheet is the core table: hairline grid, grouped rows, subtotal and double-ruled total.

- Use `.cfp-sheet` with one `tr.hdr` header row. No column letters or row numbers: the header names each column, and flags name the account, not a cell.
- Row classes: `grp` (group heading), `sub` (single rule above), `total` (double rule below), `sel`, `flag`, `err`. Cell classes: `r` (right-aligned), `edit` (active cell), `proj` (projected column).
- Amount cells are `.cfp-num` and right-aligned.
