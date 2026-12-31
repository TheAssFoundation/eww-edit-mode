# Backlog: Mesmer Widgets

Status words: Pending, In Progress, Blocked, Implemented but Unverified (built, not yet seen working on the owner's desktop), Verified, Owner Deferred, Owner Cancelled.

| Task | Requested (EST) | Status | What it is |
|---|---|---|---|
| GCLK-1 | 2026-12-31 16:06 | Implemented but Unverified | The Clock widget is the glass clock (the one `mesmer-login clock` draws on the desktop). Right click desktop, Edit widgets: it gets drag lines (move, resize from every edge and corner) like the other widgets. Seen working in a nested desktop (`dist-local/glass36/`), not yet on the owner's desktop. |
| GCLK-1a | 2026-12-31 16:06 | Implemented but Unverified | Settings kept: 12/24 hours, seconds, date line, "Time in" city, and a new "City name" switch. Date and city switches default to OFF, so the default clock is digits only. Seen in the nested desktop (12 h, seconds, date, Tokyo). |
| GCLK-1b | 2026-12-31 16:06 | Implemented but Unverified | The glass clock on the login screen follows the place and size saved on the desktop (owner's choice, 31 Dec). `prepare` (root, before each login) copies only the clock entry into the greeter's config folder; the greeter copies it on. Not tested on a real login screen (guest test not run). |
| GCLK-1c | 2026-12-31 16:06 | Implemented but Unverified | Test coverage: nested compositor 1280x720 at 100 % and 200 %, all five steps: place, bottom right, larger, off, no file (`dist-local/clock36/run.sh`, pictures in `s-1280-x1`, `s-1280-x2`). |
| GCLK-1d | 2026-12-31 16:06 | Blocked | 1080p and 4K at 100 % and 200 %, the owner's rule. The test rig's invisible host is 1280x720: at 1920x1080 or 3840x2160 the nested X server closed its connection after about 26 s (`clock36/s-*` runs, logs kept). Needs a bigger host output. |
| GCLK-1e | 2026-12-31 16:06 | Pending | Old desktop tests still expect the eww clock window: `tests/desktop/scenario.py`, `protect.sh`, `session.sh`, `apps.py`, `film.py`, `hint.py`, `update.py` and others. `glass.py` covers the clock; the old ones need their clock steps moved to it. |
| GCLK-1f | 2026-12-31 16:06 | Pending | Install on the owner's desktop (desktop package, `desktop-local.sh` and pkexec), then the owner looks at it. Not done: owner's word first. Not pushed: untested on the owner's desktop (git rule). |
| GCLK-1g | 2026-12-31 16:06 | Pending | Several screens: the clock names its screen by model (the widgets' `display`), falls back to its number. Not tested (one output in the rig). |

Decisions (owner, 31 Dec 2026, through ask_owner):
- Keep every old Clock setting, with date and city switches off by default.
- The login clock follows the saved place and size.

Where the code lives:
- Desktop clock program: Mesmerize repo, `mesmer-login/src/clock.rs` (layout reading, placement, date and city lines), `digits.rs` (layout of the lines, fitting), `root.rs` and `greeter.rs` (login copy). Committed locally, not pushed.
- This repo: catalog (`glass`), `desk.py` (no eww window for the glass clock), `edit.py` (no eww move for it), `feeds.py` (analog only), `tests/desktop/glass.py`.
- Place file: `~/.config/mesmerize/widgets.json` (written here, read by the clock program).

## GCLK-1 round 4 (2026-12-31 16:46 EST): the drag follows the pointer
- 1h (Implemented but Unverified, the owner has not yet seen it on the desktop): edit mode sends the dragged box to the glass clock over a socket; the clock draws it at once and reloads the layout file after each change. Evidence: unit tests 110 pass; nested glass.py 7 of 7; picture half way through a slow drag in dist-local/glass37/. Installed desktop still shows the old clock until the owner's word on the install (see SESSION.md).
