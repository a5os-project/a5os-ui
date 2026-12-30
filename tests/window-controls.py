"""Exercise the desktop theme, independently of the embedded libadwaita CSS."""
from pathlib import Path
import subprocess
import sys
import time

import gi
from PIL import Image

version = int(sys.argv[1])
gi.require_version('Gtk', f'{version}.0')
from gi.repository import GLib, Gtk

settings = Gtk.Settings.get_default()
settings.props.gtk_theme_name = 'HorizonTest'
settings.props.gtk_decoration_layout = ':minimize,maximize,close'
settings.props.gtk_enable_animations = False
window = Gtk.Window(title='Window controls')
window.set_default_size(520, 200)
bar = Gtk.HeaderBar()
window.set_titlebar(bar)
if version == 3:
    bar.set_show_close_button(True)
    window.show_all()
else:
    bar.add_css_class('default-decoration')
    window.present()


def settle():
    context = GLib.MainContext.default()
    end = time.monotonic() + .2
    while time.monotonic() < end:
        while context.pending():
            context.iteration(False)
        time.sleep(.005)


def buttons(widget):
    if isinstance(widget, Gtk.Button):
        yield widget
    elif version == 4:
        for child in widget:
            yield from buttons(child)
    elif isinstance(widget, Gtk.Container):
        children = []
        widget.forall(children.append)
        for child in children:
            yield from buttons(child)


settle()
controls = list(buttons(bar))
assert len(controls) == 3, controls
for control in controls:
    if version == 4:
        ok, bounds = control.compute_bounds(bar)
        assert ok
        width, height = bounds.get_width(), bounds.get_height()
    else:
        size = control.get_allocation()
        width, height = size.width, size.height
    assert min(width, height) >= 30, (version, width, height)

# Check the actual hover color. a5snap stays dark even when GTK
# switches to light high contrast, where the stock hover is pale gray.
close = controls[-1]
close.set_state_flags(Gtk.StateFlags.PRELIGHT, False)


def check_hover(name, color):
    settle()
    shot = Path(sys.argv[2]) / f'{name}.png'
    subprocess.run(['import', '-window', 'root', '-trim', '+repage', str(shot)], check=True)
    with Image.open(shot) as image:
        pixels = image.convert('RGB')
        counts = {rgb: n for n, rgb in pixels.getcolors(pixels.width * pixels.height)}
        assert counts.get(color, 0) > 250, (name, color)


check_hover(f'gtk{version}-close', (207, 72, 65))
if version == 4:
    bar.remove_css_class('default-decoration')
    window.add_css_class('snap')
    provider = Gtk.CssProvider()
    provider.load_from_path('../a5snap/src/editor.css')
    Gtk.StyleContext.add_provider_for_display(window.get_display(), provider,
                                             Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)
    check_hover('capture-close', (207, 72, 65))
    settings.props.gtk_interface_contrast = Gtk.InterfaceContrast.MORE
    check_hover('capture-contrast', (55, 55, 65))
window.destroy()
