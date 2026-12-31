# Session log

## 2026-12-31 08:32 EST · 0.8.0: one application, with its engine
- eww 0.6.0 came in as engine/ with its history; the program is called mesmer-widgets; make builds everything, make install installs it.
- Installed on the maintainer's Mesmerize desktop (package recipe: packaging/mesmer-widgets there, pins a commit of this repository).
- Next: the test "a drag moves the widget" expects a place 3 pixels off; the engine's window thread can hang after a restart (watch.py restarts it, cause unknown).

## 2026-12-31 16:32 EST · The Clock widget is the glass clock (GCLK-1, see BACKLOG.md)
- Right click desktop, Edit widgets: the Clock widget now shows the desktop's glass clock (`mesmer-login clock`), with drag lines like the other widgets. Move, resize from every handle, settings (12/24 h, seconds, date, Time in, City name) all work from the layout file.
- Changed: `widgets/catalog.json` (clock: `glass`, size 440x150, min 260x100, date and city default off, new City name switch), `widgets/eww.yuck` (no clock window), `frontend/mesmer_widgets/model.py` (`glass` kind flag), `desk.py` and `edit.py` (no eww window for a glass kind), `feeds.py` (clock feed for analog only), `tests/test_model.py` (skips glass kinds for the window check).
- Mesmerize side (separate repo, `mesmer-login`): `clock.rs` reads `mesmerize/widgets.json` and places the surface; `digits.rs` gets letters with their own width and a line under the digits; `root.rs` and `greeter.rs` pass the clock entry to the login screen; `serde_json` added to Cargo.
- Tests: 110 unit tests pass (`frontend/`); mesmer-login 11 tests pass; nested compositor clock run (`Mesmerize/dist-local/clock36/run.sh`) at 1280x720 at 100 % and 200 %; nested desktop edit mode (`tests/desktop/run.sh glass`, 7 of 7 checks): pictures in `dist-local/glass36/`.
- Not done: installed on the owner's desktop; not pushed (not yet seen on the owner's desktop); 1080p and 4K not testable on this rig (BACKLOG GCLK-1d); old desktop tests still expect the eww clock (GCLK-1e).
- Next: owner looks at the glass clock in edit mode on the real desktop; then install (desktop-local + pkexec) and push both repos.

## 2026-12-31 16:46 EST · The glass clock follows a drag at once (GCLK-1, round 4)
- Owner: the clock updated slowly and jumped on the drop instead of following the pointer. Now edit mode sends the dragged box to the clock over a socket (`mesmerize-widgets/mesmerize-clock.sock` in the runtime folder), and the clock draws it at once. Every change (drop, Escape, Done, a setting) sends `reload`, so the clock reads the layout file again. Commit bcbdca5 (widgets), 8e2f747f1 in Mesmerize (pushed as 56685bc80, cherry-picked onto origin/main; local main keeps the original commit, so it has the same change twice until merged).
- Tests: 110 frontend unit tests pass; mesmer-login 11 tests pass; nested `tests/desktop/run.sh glass` 7 of 7. A slow drag shows the clock with the same offset from the pointer half way (`dist-local/glass37/glass-dragging.png`). Not yet seen on the owner's desktop; the feel of the drag is judged by the owner, not measured.
- Not done: installed (the desktop 1.67 still runs the old clock). An install would also take the owner's 5 unpushed local Mesmerize commits (3293b17c3, 1ff66b6d4 among them), so it waits for the owner's word.
- Next: owner checks the drag on the desktop; then install (desktop-local + pkexec) after deciding about the owner's unpushed commits.

## 2026-12-31 17:05 EST · Finished: installed and checked
- Installed as desktop 1.68 (mesmer-widgets 0.8.0-3, pinned to 8cbc31f). Checked on the desktop: all 10 Python files and the catalog match this repo; the engine is the same commit built elsewhere.
- Owner tried the clock drag and the settings on the desktop: working.
- `make` and `make test` pass (110 tests). Nothing uncommitted.
