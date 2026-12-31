# Mesmer Widgets

Desktop widgets you set up with the mouse. Drag them around, pull an edge or a corner to resize them (everything inside grows along), snap
them to the screen's edges, its middle and each other, change their settings, add and remove them. No file to edit. For Wayland.

![Edit mode](docs/widgets-edit.gif)
![The widgets](docs/widgets.jpg)

Clock (the glass clock of the desktop: moved, resized and set in edit mode), analog clock, calendar with reminders, weather, sun and moon, quick controls with the tray, music player, wallpaper videos, system
monitor, network speed, drives, recent games, timer, note, pictures, and Crates (programs in a box, with
[crate](https://github.com/TheAssFoundation/Mesmerize/tree/main/packaging/mesmerize-crate)).

## Try it

```sh
# to build: rust, gcc, make, pkgconf      to run: gtk3, gtk-layer-shell, libdbusmenu-gtk3, python-gobject, python-cairo
make
./frontend/mesmer-widgets watch &      # the widgets
./frontend/mesmer-widgets edit         # edit mode; bind this to a key or a menu entry
```

`sudo make install` installs it. To have it at every login: `systemctl --user enable mesmer-widgets`, or start `mesmer-widgets watch` with
your session. The layout is `~/.config/mesmerize/widgets.json`; delete it to start again. An eww of your own is not touched.

## What works where

Any Wayland compositor with layer-shell. In use on COSMIC; earlier versions were tested on Sway, also with two screens. On the
[Mesmerize](https://github.com/TheAssFoundation/Mesmerize) desktop, which these widgets come from, the compositor draws glass behind the
cards; elsewhere they are dark and see-through (`MESMERIZE_WIDGETS_GLASS=1` leaves that away). The buttons for HDR, quiet, moving wallpaper
and settings are for COSMIC and Mesmerize, and hide where those programs are missing. Not for X11.

## How it is made

| | |
|---|---|
| [`engine/`](engine) | what draws the widgets: [eww](https://github.com/elkowar/eww) 0.6.0 with its history, and three small changes (below) |
| [`widgets/`](widgets) | the widgets: yuck and scss, all sizes in `em`, and `catalog.json` with each kind's settings |
| [`frontend/`](frontend) | the program: layout, edit mode, the data feeds (Python, GTK 3) |
| [`frontend/native/`](frontend/native) | a GTK module that moves and resizes widgets that are already open, and the feed client (C) |

A widget of your own can be edited the same way: see "A new widget" in [frontend/README.md](frontend/README.md).

## Credits

The engine is **[eww, ElKowar's wacky widgets](https://github.com/elkowar/eww)**, by [ElKowar](https://github.com/elkowar) and the more
than 80 people who wrote it with them. These widgets would not exist without their work. Their commits are part of this repository's
history (`git log d87c2fd`), and their licence is kept with their code. This is a project of its own: please bring problems with it
here, not to the eww team.

Changed in `engine/`: buttons and sliders have a name for screen readers; the values of `{}` also reach a command as `$1`, `$2`, ..., so a
file's name cannot run commands; one library is newer, so that it builds with today's Rust.

## Licence

`engine/` is eww's, under the [MIT licence](engine/LICENSE), and so are our changes to it. Everything else is [GPL-3.0](LICENSE), and eww may take any of
it under its own MIT licence. Written with the help of an AI (Claude).
