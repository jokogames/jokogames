# Logos

One drawing per project in `svg/`, all alike: a rounded tile of 512 x 512 in the project's colour,
a simple shape in cream (`#f4f1ea`) and ink (`#17181b`). Drawn for Joko Games, dedicated to the
public domain (CC0 1.0).

The tool renders a drawing to every file a project ships. Run it by hand when a logo changes:

```
cargo run --release -j 1 -- svg/factory.svg ../../games/factory/logo
```

| File | Read by |
|---|---|
| `logo.svg` | The README, and the page's favicon |
| `icon.ico` | The Windows executable and its installer |
| `icon.icns` | The macOS application |
| `icon-512.png`, `icon-192.png`, `icon-180.png`, `icon-32.png` | Linux, phones' home screens, browsers without SVG icons |
| `icon-64.rgba` | The window's own icon, raw pixels the games embed |
| `foreground.png` | Android's adaptive icon |
| `icon.tga` | The World of Warcraft addons |

After a change, copy the new files over the project's own (`logo/`, `art/` and `Media/` for an
addon), and the drawing to `public/logos/<repository>.svg` of `jokogames-com`.
