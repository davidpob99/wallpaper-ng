use crate::{run_first_available, Error, Mode, Result};
use std::{collections::HashMap, fs, os::unix::ffi::OsStrExt, path::Path};

/// Names of the Qt D-Bus tool. Distributions rename it so that several Qt
/// versions can be installed together: `qdbus6` (Arch, Debian, openSUSE) or
/// `qdbus-qt6` (Fedora) on Plasma 6.
const QDBUS_COMMANDS: [&str; 4] = ["qdbus6", "qdbus-qt6", "qdbus", "qdbus-qt5"];

/// Wallpaper type that Plasma uses when a desktop does not specify one.
const DEFAULT_PLUGIN: &str = "org.kde.image";

/// Returns the wallpaper of KDE.
///
/// Only the active wallpaper type of each desktop is taken into account, as
/// Plasma keeps the settings of the types that were used before.
pub fn get() -> Result<String> {
    let path = dirs::config_dir()
        .ok_or(Error::NoConfigDir)?
        .join("plasma-org.kde.plasma.desktop-appletsrc");
    let config = fs::read_to_string(path)?;
    let image = find_image(&config).ok_or(Error::NoImage("KDE"))?;

    match image.strip_prefix("file://") {
        Some(path) => percent_decode(path),
        None => Ok(image.into()),
    }
}

/// Sets the wallpaper for KDE.
pub fn set<P>(path: P) -> Result<()>
where
    P: AsRef<Path> + std::fmt::Display,
{
    eval(&format!(
        r#"
for (const desktop of desktops()) {{
    desktop.wallpaperPlugin = "org.kde.image"
    desktop.currentConfigGroup = ["Wallpaper", "org.kde.image", "General"]
    desktop.writeConfig("Image", {})
}}"#,
        enquote::enquote('"', &file_uri(path.as_ref())?),
    ))
}

pub fn set_mode(mode: Mode) -> Result<()> {
    eval(&format!(
        r#"
for (const desktop of desktops()) {{
    desktop.currentConfigGroup = ["Wallpaper", "org.kde.image", "General"]
    desktop.writeConfig("FillMode", {})
}}"#,
        match mode {
            Mode::Center => 6,
            Mode::Crop => 2,
            Mode::Fit => 1,
            Mode::Span => 2,
            Mode::Stretch => 0,
            Mode::Tile => 3,
        }
    ))
}

fn eval(script: &str) -> Result<()> {
    run_first_available(
        &QDBUS_COMMANDS,
        &[
            "org.kde.plasmashell",
            "/PlasmaShell",
            "org.kde.PlasmaShell.evaluateScript",
            script,
        ],
    )
}

/// Finds the image of the first desktop whose active wallpaper type has one.
///
/// The groups are parsed here because `rust-ini` does not support nested groups
/// such as `[Containments][1][Wallpaper][org.kde.image][General]`.
fn find_image(config: &str) -> Option<&str> {
    let mut plugins = HashMap::new();
    let mut images = Vec::new();
    let mut group = Vec::new();

    for line in config.lines().map(str::trim) {
        if let Some(header) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            group = header.split("][").collect();
        } else if let Some((key, value)) = line.split_once('=') {
            match (group.as_slice(), key.trim_end()) {
                (["Containments", id], "wallpaperplugin") => {
                    plugins.insert(*id, value.trim_start());
                }
                (["Containments", id, "Wallpaper", plugin, "General"], "Image") => {
                    images.push((*id, *plugin, value.trim_start()));
                }
                _ => {}
            }
        }
    }

    images
        .into_iter()
        .find(|(id, plugin, image)| {
            !image.is_empty() && plugins.get(id).unwrap_or(&DEFAULT_PLUGIN) == plugin
        })
        .map(|(_, _, image)| image)
}

/// Returns the `file://` URI of an existing file. Symbolic links are kept.
fn file_uri(path: &Path) -> Result<String> {
    // Plasma does not report missing files
    fs::metadata(path)?;
    let path = std::path::absolute(path)?;

    let mut uri = String::from("file://");
    for &byte in path.as_os_str().as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'.' | b'_' | b'~' => {
                uri.push(byte.into())
            }
            _ => uri.push_str(&format!("%{:02X}", byte)),
        }
    }
    Ok(uri)
}

/// Decodes the `%XX` sequences of a URI. Invalid sequences are left unchanged.
fn percent_decode(text: &str) -> Result<String> {
    let hex = |byte: Option<&u8>| byte.and_then(|b| char::from(*b).to_digit(16));
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match (bytes[i], hex(bytes.get(i + 1)), hex(bytes.get(i + 2))) {
            (b'%', Some(high), Some(low)) => {
                decoded.push((high * 16 + low) as u8);
                i += 3;
            }
            (byte, _, _) => {
                decoded.push(byte);
                i += 1;
            }
        }
    }
    Ok(String::from_utf8(decoded)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = "\
[Containments][1]
wallpaperplugin=org.kde.color

[Containments][1][Wallpaper][org.kde.image][General]
Image=file:///inactive.png

[Containments][2][Wallpaper][org.kde.slideshow][General]
Image=file:///slide.png

[Containments][2]
wallpaperplugin=org.kde.slideshow
";

    #[test]
    fn find_image_uses_the_active_wallpaper_type() {
        assert_eq!(find_image(CONFIG), Some("file:///slide.png"));
    }

    #[test]
    fn find_image_ignores_inactive_wallpaper_types() {
        let config = CONFIG.split("[Containments][2]").next().unwrap();
        assert_eq!(find_image(config), None);
    }

    #[test]
    fn find_image_defaults_to_the_image_type() {
        let config = "[Containments][1][Wallpaper][org.kde.image][General]\nImage=/a.png";
        assert_eq!(find_image(config), Some("/a.png"));
    }

    #[test]
    fn file_uri_round_trips_special_characters() {
        let name = format!("wallpaper-ng {} #1 100%25 \"ñ\".png", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::write(&path, "").unwrap();
        let uri = file_uri(&path);
        fs::remove_file(&path).unwrap();

        let uri = uri.unwrap();
        assert!(uri.ends_with("%20%231%20100%2525%20%22%C3%B1%22.png"));
        let decoded = percent_decode(uri.strip_prefix("file://").unwrap()).unwrap();
        assert_eq!(Path::new(&decoded), path);
    }

    #[test]
    fn file_uri_makes_relative_paths_absolute() {
        // Tests run in the root of the package
        let uri = file_uri(Path::new("Cargo.toml")).unwrap();
        assert!(uri.starts_with("file:///"));
        assert!(uri.ends_with("/Cargo.toml"));
    }

    #[test]
    fn file_uri_rejects_missing_files() {
        let err = file_uri(Path::new("/wallpaper-ng-missing.png")).unwrap_err();
        assert!(matches!(err, Error::IOError(err) if err.kind() == std::io::ErrorKind::NotFound));
    }

    #[test]
    fn percent_decode_keeps_invalid_sequences() {
        assert_eq!(percent_decode("/100%.png%2").unwrap(), "/100%.png%2");
    }
}
