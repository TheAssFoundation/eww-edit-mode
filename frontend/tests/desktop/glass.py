#!/usr/bin/env python3
"""The Clock widget is the glass clock: edit mode draws its drag lines, moves it and resizes it, and the glass clock on the
screen follows the layout file. Run inside bench.sh: `tests/desktop/run.sh glass`, with CLOCK=the mesmer-login binary
(its `clock` program draws the glass). Every check reads what came of it: the layout file, or a picture to look at.
Pictures: glass-start, glass-edit (drag lines), glass-moved, glass-resized, glass-finished."""
import os
import subprocess
import sys
import threading
import time

import scenario as s

CLOCK = os.environ.get('CLOCK', '')


def write_layout():
    s.FILE.parent.mkdir(parents=True, exist_ok=True)
    s.FILE.write_text('{"version": 1, "widgets": [{"id": "clock-1", "kind": "clock", "screen": 0, "display": "", '
                      '"anchor": "top left", "x": 40, "y": 40, "w": 440, "h": 150, '
                      '"settings": {"hours": "12", "seconds": true, "date": true, "zone": "Asia/Tokyo", "city": true}, "text": 1.0}]}')


def main():
    if not CLOCK:
        print('CLOCK is not set: the mesmer-login binary, the glass clock', flush=True)
        return 2
    write_layout()
    watch = s.service()
    env = dict(os.environ)
    clock = subprocess.Popen([CLOCK, 'clock'], stdout=open(s.OUT / 'clock.log', 'a'), stderr=subprocess.STDOUT, env=env)
    time.sleep(6)
    s.shot('glass-start')
    editor = s.edit()
    s.check('edit mode is on', s.run('status'), 'editing')
    s.shot('glass-edit')
    # a slow drag: a picture half way shows whether the glass clock follows the pointer while it is dragged
    x, y, w, h = s.box('clock-1')
    threading.Timer(0.6, s.shot, args=('glass-dragging',)).start()
    s.do(f'at {x + 40} {y + h - 30}', 'down', f'glide {x + 40 + 260} {y + h - 30 + 160} 1.2', 'up')
    s.check('a drag moves the clock', s.box('clock-1')[:2], s.close_to(300, 200, by=3))
    s.shot('glass-moved')
    s.drag('clock-1', 'se', 120, 60)
    big = s.box('clock-1')
    s.check('the bottom right handle makes it larger', big[2:], s.close_to(560, 210, by=3))
    s.check('  ... and the layout file has the size', (s.layout()['clock-1']['w'], s.layout()['clock-1']['h']), big[2:])
    s.drag('clock-1', 'nw', -40, -20)
    s.check('the top left handle moves its edge too', s.box('clock-1')[:2], s.close_to(260, 180, by=3))
    s.shot('glass-resized')
    s.drag('clock-1', 'move', -2000, -900)
    s.check('it never leaves the screen', s.box('clock-1')[:2], (0, 0))
    s.run('finish')
    editor.wait(15) if editor.poll() is None else None
    time.sleep(2)
    s.shot('glass-finished')
    s.check('the clock is still there after edit mode', clock.poll(), None)
    clock.terminate()
    clock.wait(10)
    watch.terminate()
    watch.wait(10)
    print(f'{len(s.bad)} wrong' if s.bad else 'all good')
    return bool(s.bad)


if __name__ == '__main__':
    sys.exit(main())
