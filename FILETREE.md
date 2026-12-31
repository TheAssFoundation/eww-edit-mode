# Files

- `engine/`: eww 0.6.0 (ElKowar and contributors, MIT) with three small changes; draws the widgets
- `widgets/`: `eww.yuck`, `eww.scss`, `catalog.json` (sizes, settings, first desktop), `mesmer-widgets.service`
- `frontend/mesmer-widgets`: the program; `frontend/mesmer_widgets/`: `cli.py`, `model.py`, `desk.py`, `edit.py`, `feeds.py`, `controls.py`, `panel.py`, `reminders.py`, `watch.py`
- `frontend/native/`: `eww-place.c` (moves open widgets), `feed.c` (feed client)
- `frontend/tests/`: unit tests; `desktop/`: tests with a real pointer on an invisible desktop (`glass.py`: the glass clock in edit mode)
- `BACKLOG.md`: the task list (GCLK-1: the Clock widget as the glass clock)
- `dist-local/glass36/`: pictures of the glass clock in edit mode (31 Dec 2026, nested desktop 1280x720)
- `frontend/man/`: man page
- `docs/`: pictures of the README
- `Makefile`: all, engine, native, test, install, clean
