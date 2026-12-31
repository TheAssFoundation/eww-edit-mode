CFLAGS ?= -O2 -g
B ?= build
all: $(B)/libmesmerize-eww-place.so $(B)/mesmer-widgets-feed
$(B)/libmesmerize-eww-place.so: eww-place.c
	mkdir -p $(B) && $(CC) $(CFLAGS) -Wall -Wextra -Wno-deprecated-declarations -shared -fPIC -o $@ $< $$(pkg-config --cflags gtk+-3.0 gtk-layer-shell-0) $(LDFLAGS) $$(pkg-config --libs gtk+-3.0 gtk-layer-shell-0)
$(B)/mesmer-widgets-feed: feed.c
	mkdir -p $(B) && $(CC) $(CFLAGS) -Wall -Wextra -o $@ $< $(LDFLAGS)
