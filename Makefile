# make: the engine (Rust) and the two small native parts (C), all put into frontend/native/build, where the program looks for them.
# make install [DESTDIR=] [PREFIX=/usr]: the finished program.
PREFIX ?= /usr
CARGO ?= cargo
B ?= $(CURDIR)/frontend/native/build
own = $(DESTDIR)$(PREFIX)/lib/mesmer-widgets
all: engine native
engine:
	$(CARGO) build --release --locked --manifest-path engine/Cargo.toml -p eww $(CARGOFLAGS)
	install -Dm755 $${CARGO_TARGET_DIR:-engine/target}/release/eww $(B)/mesmer-engine
native:
	$(MAKE) -C frontend/native B=$(B)
test:
	cd frontend && PYTHONDONTWRITEBYTECODE=1 python3 -W ignore -m unittest discover -s tests
install:
	install -Dm755 frontend/mesmer-widgets $(B)/mesmer-engine $(B)/mesmer-widgets-feed $(B)/libmesmerize-eww-place.so -t $(own)
	install -Dm644 frontend/mesmer_widgets/*.py -t $(own)/mesmer_widgets
	install -d $(DESTDIR)$(PREFIX)/bin
	ln -sfn ../lib/mesmer-widgets/mesmer-widgets $(DESTDIR)$(PREFIX)/bin/mesmer-widgets
	install -Dm644 widgets/eww.yuck widgets/eww.scss widgets/catalog.json -t $(DESTDIR)$(PREFIX)/share/mesmerize/widgets
	install -Dm644 widgets/mesmer-widgets.service -t $(DESTDIR)$(PREFIX)/lib/systemd/user
	install -Dm644 frontend/net.mesmerize.Widgets.desktop -t $(DESTDIR)$(PREFIX)/share/applications
	install -Dm644 frontend/man/mesmer-widgets.1 -t $(DESTDIR)$(PREFIX)/share/man/man1
	install -Dm644 LICENSE -t $(DESTDIR)$(PREFIX)/share/licenses/mesmer-widgets
	install -Dm644 engine/LICENSE $(DESTDIR)$(PREFIX)/share/licenses/mesmer-widgets/LICENSE.engine-eww-MIT
clean:
	rm -rf frontend/native/build engine/target
.PHONY: all engine native test install clean
