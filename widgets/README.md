# Desktop widgets

Seventeen widgets on the desktop, drawn as glass cards by the engine ([eww](https://github.com/elkowar/eww), in `../engine`): clock, analog clock, calendar, weather, sun
and moon, quick controls with the tray, music player, wallpaper videos, system monitor, network speed, drives, shortcuts, recent games,
timer, note, pictures, crates. The Mesmerize compositor draws the glass behind them; on other desktops they are dark and see-through.

Right-click the desktop, **Edit widgets**: drag a widget to move it, drag an edge or corner to resize it (everything in it grows along),
its gear for its settings, its cross to take it off. **Add widgets**, **Undo**, **Done** at the bottom. No file has to be edited.

| File | |
|---|---|
| `eww.yuck` | one window per kind, without a place: `mesmer-widgets` says where and how large |
| `eww.scss` | the looks, all in `em`, so that a widget can be any size |
| `catalog.json` | what can be added, its usual and least size, its settings, and the desktop a new user starts with |
| `mesmer-widgets.service` | starts it all with the session |

The program is in `../frontend`; the package for Mesmerize is `packaging/mesmer-widgets` in its repository. The weather and the place search ask open-meteo.com (no
account; a place is sent rounded to about a kilometre). `~/.config/mesmerize/weather-location` ("40.71 -74.01") is the place for weather
widgets without one of their own; it stays on your computer.
