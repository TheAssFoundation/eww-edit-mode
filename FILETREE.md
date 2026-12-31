# Files

- `engine/`: eww 0.6.0 (ElKowar and contributors, MIT) with three small changes; draws the widgets
- `widgets/`: `eww.yuck`, `eww.scss`, `catalog.json` (sizes, settings, first desktop), `mesmer-widgets.service`
- `frontend/mesmer-widgets`: the program; `frontend/mesmer_widgets/`: `cli.py`, `model.py`, `desk.py`, `edit.py`, `feeds.py`, `controls.py`, `panel.py`, `reminders.py`, `watch.py`
- `frontend/native/`: `eww-place.c` (moves open widgets), `feed.c` (feed client)
- `frontend/tests/`: unit tests; `desktop/`: tests with a real pointer on an invisible desktop
- `frontend/man/`: man page
- `docs/`: pictures of the README
- `Makefile`: all, engine, native, test, install, clean
