<h1 align="center">
  <img src="https://raw.githubusercontent.com/a5os-project/.github/main/profile/assets/banners/a5os-ui.webp" width="100%" alt="Horizon for GTK">
</h1>

<p align="center">
  <a href="#use-in-an-app">Use in an app</a> ·
  <a href="#palette-and-geometry">Palette and geometry</a> ·
  <a href="#menus-and-dialogs">Menus and dialogs</a> ·
  <a href="#app-icons">App icons</a> ·
  <a href="#verification">Verification</a>
</p>

The GTK-only [a5os-accent](accent/) crate supplies the color palette and folder icon switching to Files, Lumen and a5snap.

`a5os-ui` provides the shared controls and visual defaults for A5OS apps.
The [gallery](examples/gallery.rs) is a Cargo example. Its note, appearance
switch and icon size are local to the window. Nothing is saved.

## Use in an app

Add `a5os-ui.workspace = true` to the app's dependencies. Call
`a5os_ui::init()` on the GTK thread at startup, then
`a5os_ui::style_window(&window)` for each GTK or libadwaita window.
The page styles are scoped to `window.a5os`. The embedded
[window styles](src/windows.css)
also cover native menus, shadows and dialogs. Both load just below GTK's
application priority so app styles and user overrides take precedence.
See the [example in the API docs](src/lib.rs).

| Helper | Use |
| --- | --- |
| `header(title)` | A native title bar with a centered title that ellipsizes in the middle. Pack actions at either end. |
| `button(icon, tooltip)` | An icon-only action. A short verb phrase supplies both the tooltip and accessible name. |
| `menu_button(icon, tooltip)` | Attach a menu model with `set_menu_model` or custom content with `set_popover`. Give the latter the `a5os-popover` class. |
| `primary_button(label)` | A single prominent action for the page. For an existing button, pair `a5os-primary` with `suggested-action`. |
| `error_dialog(heading, detail)` | Present a plain-text error with a single Close action. Enter and Escape both dismiss it. |
| `confirm_discard(heading, body)` | Present the native libadwaita dialog with its parent. Discard only on the `discard` response. The default action, Escape and close all cancel. |
| `empty_state(icon, title, detail)` | A decorative icon, accessible heading and wrapping description. An empty detail is hidden. Append a centered action if useful. |

Use `a5os-page` around page content, `a5os-card` for a related group,
`a5os-toolbar` for controls below the title and `a5os-status` for the
status strip. Keep the desktop font. Use `a5os-heading` (1.55 em, weight 700) for
a page heading, `a5os-section` (1.1 em, weight 600) for group headings and
`a5os-caption` (0.9 em) for short secondary labels. Apply `a5os-muted`
to supporting text. Assign heading roles separately from visual styles.

## Palette and geometry

Use CSS variables from [layout.css](src/layout.css),
[horizon.css](src/horizon.css) and [dark.css](src/dark.css).
For example, use `padding: var(--a5os-space-md)` for 12 px of inset.
The spacing suffixes `xs`, `sm`, `md`, `lg` and `xl` correspond to 4, 8, 12,
16 and 24 px. The `--a5os-radius-` suffixes `control`, `card` and `large`
give 8, 12 and 16 px corners. Headers use a 42 px minimum height plus
1 px of padding above and below. Let the header grow with the desktop text
size. Native window buttons retain at least 30 × 32 px click areas. Horizon
renders their symbols at 12 px with a 22 px hover highlight. Close turns red
on hover. High contrast keeps the toolkit's own symbols and highlights.

| Variable | Day | Dusk | Role |
| --- | --- | --- | --- |
| `--window-bg-color` | `#f7f7fa` | `#17171f` | Page |
| `--window-fg-color` | `#24242e` | `#f7f7fa` | Text |
| `--a5os-secondary` | `#595963` | `#bdbdc8` | Supporting text |
| `--a5os-surface` | `#ffffff` | `#24242e` | Cards, popovers and dialogs |
| `--a5os-outline` | `#dfdfe5` | `#373741` | Separators |
| `--a5os-focus` | `#a23e0c` | `#ff9566` | Keyboard focus |
| `--a5os-tint` | `#ff9566` | `#ff9566` | Primary fill with `#241a16` text |
| `--a5os-sunset` | `#a23e0c` | `#ff9566` | Symbolic illustration |

Ordinary selection, switches and destructive actions keep native colors.
High contrast keeps the geometry and uses the desktop palette and focus
indicators. The gallery hides its decorative landscape in that mode.
The [120 ms transitions](src/motion.css) follow live changes to GTK's
`gtk-enable-animations`. Use GTK's own transitions for navigation so
they also honor reduced motion.

## Menus and dialogs

Use GTK menu models for [application menus](https://raw.githubusercontent.com/a5os-project/a5os/main/artwork/previews/actions.png)
and [context menus](https://raw.githubusercontent.com/a5os-project/a5os/main/artwork/previews/context.png). Register shortcuts on
the action so GTK can show the hint and handle keyboard input. Menus use
6 px insets, 34 px rows and 8 px row corners.

The [active window](https://raw.githubusercontent.com/a5os-project/a5os/main/artwork/previews/windows.png) uses a deeper shadow
than the window behind it. Leave tiled and maximized edges to the compositor.
Keep [confirmation actions](https://raw.githubusercontent.com/a5os-project/a5os/main/artwork/previews/confirm.png) explicit and
give [errors](https://raw.githubusercontent.com/a5os-project/a5os/main/artwork/previews/error.png) one way to dismiss the message.
The [Open](https://raw.githubusercontent.com/a5os-project/a5os/main/artwork/previews/chooser.png) and
[Save](https://raw.githubusercontent.com/a5os-project/a5os/main/artwork/previews/save.png) dialogs use the desktop portal.
Run `bash tests/file-portal.sh` from the project root and repeat with
`--dark` to check both themes with native and sandboxed clients.
The desktop handles permission requests. The [permission test](https://raw.githubusercontent.com/a5os-project/a5os/main/artwork/previews/permission.png)
uses a Shell dialog with simulated actions and never shares the screen.

## App icons

The [nine original SVGs](examples/icons/) use a 128 × 128 view box. Use flat
colors, simple silhouettes and a single identifying mark for each app.
Keep the large identifying shapes readable at 24 px. Use symbolic icons
for toolbar actions. The gallery embeds the SVGs directly so it can test
the source artwork independently of the installed icon theme.

Settings, Preview, Player, Editor, Calculator and Disks use their desktop IDs.
The source names `org.a5os.Files.svg`, `org.a5os.Lumen.svg` and
`org.a5os.ScreenCapture.svg` are relative links to the artwork in their
respective app packages. Edit the linked originals and preserve each app's
installed icon name when staging it.

The [desktop theme](https://github.com/a5os-project/a5os/tree/main/packages/a5os-desktop/usr/share/icons/A5OS/) supplies
the other launcher icons. [The generator](https://github.com/a5os-project/a5os/tree/main/packages/a5os-desktop/icons/build.py)
expands [16 px paths](https://github.com/a5os-project/a5os/tree/main/packages/a5os-desktop/icons/paths) into symbolic
actions, status variants, folders and MIME icons during packaging. Each row
lists space-separated names, a stroke path and an optional solid path,
separated by vertical bars. [Aliases](https://github.com/a5os-project/a5os/tree/main/packages/a5os-desktop/icons/aliases) map
additional desktop and toolkit names to those glyphs. Run
`/usr/bin/python3 -I tests/icons.py` from the project root to verify GTK
lookups and render the whole set. The generator expands strokes into filled
paths with GSK so GTK 4 can recolor them. After building, run
`bash tests/apps-wayland.sh` for a pixel check of the packaged symbols.

### Folders and file types

The [folder family](https://github.com/a5os-project/harbor/blob/main/docs/grid.png) and the [Files launcher](examples/icons/org.a5os.Files.svg)
share a dark tab, a cream paper edge and a pastel pocket. Sunset orange uses
the original terracotta and apricot artwork. The other nine colors use the
[Settings palette](accent/src/palette.rs). Run `/usr/bin/python3 -I artwork/boot.py`
from the project root after changing it. The icon builder generates a folder
set for each color. [GTK clients](accent/src/folder_icons.rs) switch
the search path when the accent changes, preserving personal icon overrides.
Reserve the sunrise for the launcher. Reuse the sidebar symbol on each
special folder. For actions such as New Folder, put only the plus sign on
the pocket.

[File icons](https://github.com/a5os-project/harbor/blob/main/docs/file-types.png) use light paper with a
colored fold and a matching symbol. Keep the shape recognizable at 16 px.
For instance, PDFs have a red ribbon, archives have a zipper and spreadsheets
have four cells. Empty and unknown files use a blank sheet. The icon tests
compare the shapes below the fold at 16, 20, 24, 32, 48 and 80 px.

## Verification

Run from the a5os-ui root with the workspace toolchain, GTK development
libraries, Xvfb, xauth, dbus-run-session, xdotool, ImageMagick, Python Pillow
and the GTK 3 and 4 PyGObject bindings.

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
bash tests/gallery.sh
```

From the A5OS checkout, after building the desktop packages, run `bash tests/accents.sh dist/accents`
to switch swatches in Settings and check Files and Lumen in both modes.

The [gallery check](tests/gallery.sh) uses private X11 and D-Bus sessions,
temporary XDG directories and memory-backed preferences. It exercises
the gallery. Within the A5OS checkout it also tests the [GTK 3 and 4 title buttons](tests/window-controls.py), a5snap’s
high-contrast hover colors, typing, cancellation, discard, error dismissal with Escape and Enter,
keyboard focus, the menu, empty state,
palette popover, icon sizes, live appearance changes and narrow scrolling.
The high-contrast run disables animations through a private GTK settings file.
GTK 4.24 can report a frame timing warning for the first X11 popover.
The check logs that warning and rejects other GTK warnings.

Inspect `dist/gallery/` for the 24, 32, 44 and 64 px icons, focus rings,
dialog, light and dark high contrast, and both ends of the 360 × 480 view.
Repeat the [application checks](https://github.com/a5os-project/a5os/blob/main/docs/development.md#desktop-application-checks)
when shared behavior changes. Verify Wayland and screen readers separately.

---

Part of [A5OS](https://github.com/a5os-project/a5os), a keyboard-first GNOME desktop on Debian 14. [Report a bug](https://github.com/a5os-project/a5os/issues/new/choose) or read [how to contribute](https://github.com/a5os-project/.github/blob/main/CONTRIBUTING.md).
