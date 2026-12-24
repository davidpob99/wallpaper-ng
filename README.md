# wallpaper-ng
[![GitHub Release](https://img.shields.io/github/v/release/davidpob99/wallpaper-ng)](https://github.com/davidpob99/wallpaper-ng/releases)
[![Crates.io Version](https://img.shields.io/crates/v/wallpaper-ng)](https://crates.io/crates/wallpaper-ng)
[![Crates.io Downloads](https://img.shields.io/crates/d/wallpaper-ng)](https://crates.io/crates/wallpaper-ng)
[![docs.rs](https://img.shields.io/docsrs/wallpaper-ng)](https://docs.rs/wallpaper-ng)
[![CI](https://img.shields.io/github/actions/workflow/status/davidpob99/wallpaper-ng/ci.yml?branch=master)](https://github.com/davidpob99/wallpaper-ng/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/davidpob99/wallpaper-ng)](LICENSE)

This Rust library gets and sets the desktop wallpaper/background.

The supported desktops are:

- Windows
- macOS
- GNOME
- KDE
- Cinnamon
- Unity
- Pantheon
- Budgie
- XFCE
- LXDE
- MATE
- Deepin
- Most Wayland compositors (set only, requires swaybg)
- i3 (set only, requires feh)

`set_mode` is not supported on macOS, i3 or the Wayland compositors that use swaybg: it returns `Error::UnsupportedDesktop`.

On KDE:

- `get` returns `Error::NoImage` if the wallpaper has never been changed, even though Plasma shows its default one, or if the active wallpaper type has no image (e.g. a plain colour).
- `Mode::Tile` has no effect on Plasma 6, which no longer supports it, but `set_mode` returns `Ok`.

On Linux, the library calls the tools of each desktop, which must be available in your `PATH`:

| Desktop | Tool |
|---------|------|
| GNOME, Unity, Budgie, Pantheon, Cinnamon | `gsettings` |
| MATE, Deepin | `dconf` |
| KDE | `qdbus` (also named `qdbus6`, `qdbus-qt6` or `qdbus-qt5`) |
| XFCE | `xfconf-query` |
| LXDE | `pcmanfm` |
| Other Wayland compositors | `swaybg` |
| i3 | `feh` |

## Installation

```bash
cargo add wallpaper-ng
```

The full API documentation is available on [docs.rs](https://docs.rs/wallpaper-ng).

## Credits

This project is a maintained fork of the [wallpaper](https://github.com/reujab/wallpaper.rs) crate. We would like to acknowledge the work of the original authors, who dedicated their code to the public domain via The Unlicense.

## Examples

```rust
fn main() {
    // Returns the wallpaper of the current desktop.
    println!("{:?}", wallpaper_ng::get());
    // Sets the wallpaper for the current desktop from a file path.
    wallpaper_ng::set_from_path("/usr/share/backgrounds/gnome/adwaita-day.png").unwrap();
    // Sets the wallpaper style (returns an error on macOS, i3 and swaybg).
    wallpaper_ng::set_mode(wallpaper_ng::Mode::Crop).unwrap();
    // Returns the wallpaper of the current desktop.
    println!("{:?}", wallpaper_ng::get());
}
```

If you want to set an image as background via an URL, make sure you activated the `from_url` feature of the wallpaper-ng crate on Cargo.toml:

```toml
[dependencies]
wallpaper-ng = { version = "0.1", features = ["from_url"] }
```

Then, on your main.rs:

```rust
fn main() {
    // Returns the wallpaper of the current desktop.
    println!("{:?}", wallpaper_ng::get());
    // Sets the wallpaper for the current desktop from a URL.
    wallpaper_ng::set_from_url("https://images-assets.nasa.gov/image/iss040e008244/iss040e008244~small.jpg").unwrap();
    // Returns the wallpaper of the current desktop.
    println!("{:?}", wallpaper_ng::get());
}
```

## Contributing

Contributions are welcome! Please read the [contributing guidelines](CONTRIBUTING.md) before opening a pull request.

## Licence

This project is licensed under the [Apache License 2.0](LICENSE).
