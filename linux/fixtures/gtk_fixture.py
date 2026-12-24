"""GTK 3 fixture app for the Linux end-to-end test (Xvfb, at-spi2-core).

    python3 gtk_fixture.py STATUS_FILE [--name NAME] [--color HEX] [--at X Y] [--more N]

One window filled with one colour, holding a "Name" entry, a password entry
prefilled with a secret, a "Press me" button, a counter label, a "Save" button
with a letter that is underlined, and N more buttons. Every change is written to
STATUS_FILE as JSON, so the test can check what the client did without reading
the screen, and so is where on the screen a hand finds the entries and the
buttons. The password is never written out. The file is there once the window is
on the screen.
"""

import argparse
import json
import os
import sys

import gi
from gi.repository import GLib

SECRET = "hunter2-not-for-the-model"


def main():
    p = argparse.ArgumentParser()
    p.add_argument("status")
    p.add_argument("--name", default="dardo-fixture")
    p.add_argument("--color", default="#2050c0")
    p.add_argument("--at", nargs=2, type=int, default=[100, 100])
    p.add_argument("--more", type=int, default=0)
    a = p.parse_args()

    # Before GTK starts: WM_CLASS and the AT-SPI application name come from it.
    GLib.set_prgname(a.name)
    gi.require_version("Gtk", "3.0")
    gi.require_version("Gdk", "3.0")
    from gi.repository import Gdk, Gtk

    css = Gtk.CssProvider()
    css.load_from_data(f"window, box {{ background-color: {a.color}; }}".encode())
    Gtk.StyleContext.add_provider_for_screen(Gdk.Screen.get_default(), css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)

    state = {"pid": os.getpid(), "pressed": 0, "saved": 0, "name": "", "focus": "", "places": {}}

    def save():
        tmp = a.status + ".tmp"
        with open(tmp, "w") as f:
            json.dump(state, f)
        os.replace(tmp, a.status)

    win = Gtk.Window(title=f"Dardo Fixture {a.name}")
    win.set_default_size(400, 300)
    win.move(*a.at)
    box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
    box.set_border_width(16)
    win.add(box)

    name = Gtk.Entry()
    name.get_accessible().set_name("Name")
    password = Gtk.Entry()
    password.set_visibility(False)
    password.set_text(SECRET)
    password.get_accessible().set_name("Password")
    button = Gtk.Button(label="Press me")
    counter = Gtk.Label(label="Pressed 0")
    # The S is underlined, and its name is "Save". The other app lies right of it.
    keep = Gtk.Button.new_with_mnemonic("_Save")
    keep.set_halign(Gtk.Align.START)
    more = Gtk.Grid()
    for n in range(a.more):
        more.attach(Gtk.Button(label=str(n + 1)), n % 24, n // 24, 1, 1)

    def pressed(_):
        state["pressed"] += 1
        counter.set_text(f"Pressed {state['pressed']}")
        save()

    def saved(_):
        state["saved"] += 1
        save()

    def changed(entry):
        state["name"] = entry.get_text()
        save()

    def focused(widget, _event, label):
        state["focus"] = label
        save()
        return False

    def look_where():
        """A window manager can move the window."""
        _, left, top = win.get_window().get_origin()
        places = {}
        for label, widget in (("Name", name), ("Password", password), ("Press me", button), ("Save", keep)):
            # Near the left edge: the other app lies on the rest.
            x, y = widget.translate_coordinates(win, 20, widget.get_allocated_height() // 2)
            places[label] = [left + x, top + y]
        if places != state["places"]:
            state["places"] = places
            save()
        return True

    def mapped(*_):
        look_where()
        GLib.timeout_add(100, look_where)

    button.connect("clicked", pressed)
    keep.connect("clicked", saved)
    name.connect("changed", changed)
    name.connect("focus-in-event", focused, "Name")
    button.connect("focus-in-event", focused, "Press me")
    for w in (name, password, button, counter, keep, more):
        box.pack_start(w, False, False, 0)
    win.connect("destroy", Gtk.main_quit)
    win.connect("map-event", mapped)
    win.show_all()
    Gtk.main()
    return 0


if __name__ == "__main__":
    sys.exit(main())
