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

## Round 2: interaction bugs, tldraw behavior, 1M rows

| Area | Problem found | Fix | Proof |
| --- | --- | --- | --- |
| Text fields | Backspace, Delete, Ctrl+Z, Ctrl+D and Ctrl+0 were window-wide bindings, so Backspace in a field deleted the selected node. | Bound to the `Canvas` key context only. | `input-backspace.png` |
| Stuck drag | Selecting a chart switched to the Chart tab during the click; the release was lost and the card kept following the pointer. | No tab switch on select (double-click opens the Chart tab). `on_mouse_up_out` ends a drag; a move with no button held cancels a lost one. | `delete-selectall-dragout.png` |
| Selection | Selected cards used `theme.primary`, nearly black, so selection was hard to see. | tldraw blue ring and marquee; one box with corner handles for a multi-selection. | same |
| Keys | Copy, paste, group and align checked the Super key, so Ctrl did nothing on Linux. | Ctrl or Cmd. Added Ctrl+A, Shift+1, Shift+2, Shift+0, Ctrl+= and Ctrl+-, and Escape. | window check |
| Camera | Every pan or zoom marked the file changed and cancelled a running preview. | The camera is view state: quiet, no edit event. | window check |
| FPS | None. | Frames drawn in the last second, top right; "idle" when still. | screenshots |
| Legend | Drag only. | Presets in the Chart tab: top right, top, bottom, left, right, hidden. Saved as `Placed.hidden` (old files load). | 2 graph tests, `legend-presets.png` |
| Large data | A chart drew the table window (500 rows in full mode) and refused large inputs. | The worker reduces chart input: histogram bins over the 0.5–99.5 percentile range with outlier end bins; sums per x for bar, line, area, pie. | 5 worker tests, `taxi-*-1m.png` |

### 1M-row check

`scripts/taxi-1m.sh` runs `examples/taxi.pp` over 1,000,000 NYC yellow taxi trips (January 2024). Full-mode times on this machine:

| Sink | What it does | Rows out | Time |
| --- | --- | --- | --- |
| n6 | query, assign, group by, sort, bar chart | 4 | 0.30 s |
| n9 | hour of pickup, group by, line chart | 24 | 0.42 s |
| n10 | histogram of trip distance | 22 bins | 0.34 s (was 3.2 s and 973,573 rows) |
| n11 | value counts | 4 | 0.27 s |
| n12 | describe | 8 | 0.47 s |
| n16 | select, rename, cast, write CSV | 1,000,000 | 1.70 s |
| n18 | Parquet reader, group by | 2 | 0.26 s |

Results match plain pandas: 973,573 paid trips, and the same count per payment type.

## Left for the next round

- `merge` and `concat` have `can_add_input`, but no button calls `Document::add_input`.
- `set_wired` has no UI, so a wireable setting becomes a port only through the wire search.
- Escape and a release outside the canvas do not cancel a wire drag.
- The code node's inspector edits (rename, type) do not rewrite the code.
- A pie with more than five slices repeats colors. Fold extra slices into "Other".
- `CanvasEvent::FocusInspector` is still a no-op.
- Scatter still sends raw points and stops at 20,000. A sample option would let it draw large data.
- Equal-width bins only; no log scale yet.
- Legend click to hide a series is not built.

## Build on a machine without the dev packages

The GPUI crates need fontconfig, freetype, xkbcommon, vulkan and xcb headers. Without root, unpack the Ubuntu `-dev` packages into a local folder, point `pkg-config` there, and link the `.so` names to the system runtime libraries.
