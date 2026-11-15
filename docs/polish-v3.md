# Polish v3: connection, search, output, columns, charts

Branch `feat/polish-v3`, on top of `main` at `7f0122d`. Each fix has a unit test where the rule is pure, and a check in the running window (Xvfb `:99`, lavapipe). Screenshots are in `docs/screenshots/v3/`.

Every commit passes `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and `python -m unittest worker.tests.test_pipeline`.

## What changed

| Area | Problem found | Fix | Proof |
| --- | --- | --- | --- |
| Rewire | Ctrl-drag detached the wires, then looked them up by id and found none, so the wires were deleted. A mixed batch also deleted the rejected wires. | `Document::rewire_detached`; `rewire_sources` removes only moved wires. | 2 graph tests, `rewire.png` |
| Input-end drag | It snapped to any output with no type check. The reject was silent. | Typed snap through `try_connect`, with the reject reason before release. | window check |
| Detach | A detached end dropped on empty canvas opened the wrong popover. A click on a connected input made a new edge. | Drop on empty deletes the wire (undo restores it). Drop back on its own port restores it with no undo entry. | window check |
| Next-node search | Fixed y offset of 63 px, no overlap check, listed nodes that could not connect, and arrow keys and Enter never fired. | `canvas::placement`: the connected port lands on the drop point, the card moves below any card it covers, and the camera reveals it. A wireable setting or a code argument takes the wire. Keys use `capture_key_down`. Ranked results. | 4 placement tests, 1 ranking test, `search-*.png` |
| Palette | Click only, at a fixed spot, stacking. | Drag to canvas, or onto a wire to insert. A click adds in free space. | `palette-drag-onto-wire.png` |
| Click | A plain click snapped the card to the grid and dirtied the file. | A release under 3 px is not a move. | window check |
| Writers | Preview wrote the target file from capped input. | Writers write only in a Full run; the reply names the file; the CLI warns. | 2 worker tests |
| Table | Text sort ("10" < "9"); index labels drifted after sort or search; no copy; no export. | `table_view`: row-order list, numeric sort, nulls last. Copy (TSV), Export (.csv .tsv .xlsx .parquet .json), Keep matching rows, Add sort node. | 5 unit tests, 1 worker test, `table-*.png`, `export-prompt.png` |
| Columns | Picker edits did not save (`set_value` sends no event). Choices ignored renames. Rename had no add or remove. | Picker writes the setting; chips per column; choices from the upstream result; rename rows. Select columns keeps order. As type: datetime, category, nullable int. | worker tests, `select-columns.png`, `rename-rows.png` |
| Charts | Blank below zoom 0.55. Histogram not binned. Repeated x overdrawn. One blue for all series. Title on the marks. Card and tab disagreed. | Output bodies at the compact level. `shape_for_mark` bins and sums. Validated categorical palette. Top strip for labels. One function for card and tab. | 2 shape tests, 2 domain tests, `charts-on-canvas.png` |
| Code node | One-line parser. Empty args kept old ports. A rename dropped the wire. | `python_signature` scans to the matching parenthesis. A rename keeps type and wire. | 4 graph tests |

## Left for the next round

- `merge` and `concat` have `can_add_input`, but no button calls `Document::add_input`.
- `set_wired` has no UI, so a wireable setting becomes a port only through the wire search.
- Escape and a release outside the canvas do not cancel a wire drag.
- The code node's inspector edits (rename, type) do not rewrite the code.
- A pie with more than five slices repeats colors. Fold extra slices into "Other".
- `CanvasEvent::FocusInspector` is still a no-op.
- Legend click to hide a series is not built.

## Build on a machine without the dev packages

The GPUI crates need fontconfig, freetype, xkbcommon, vulkan and xcb headers. Without root, unpack the Ubuntu `-dev` packages into a local folder, point `pkg-config` there, and link the `.so` names to the system runtime libraries.
