# Session log

## 2026-12-31 08:32 EST · 0.8.0: one application, with its engine
- eww 0.6.0 came in as engine/ with its history; the program is called mesmer-widgets; make builds everything, make install installs it.
- Installed on the maintainer's Mesmerize desktop (package recipe: packaging/mesmer-widgets there, pins a commit of this repository).
- Next: the test "a drag moves the widget" expects a place 3 pixels off; the engine's window thread can hang after a restart (watch.py restarts it, cause unknown).
