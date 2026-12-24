//! This library gets and sets the desktop wallpaper/background.
//!
//! The supported desktops are:
//! * Windows
//! * macOS
//! * GNOME
//! * KDE
//! * Cinnamon
//! * Unity
//! * Budgie
//! * XFCE
//! * LXDE
//! * MATE
//! * Deepin
//! * Most Wayland compositors (set only, requires swaybg)
//! * i3 (set only, requires feh)
//!
//! On KDE, [`get`] returns [`Error::NoImage`] if the wallpaper has never been
//! changed or if the active wallpaper type has no image (e.g. a plain colour).
//! [`Mode::Tile`] has no effect on Plasma 6, which no longer supports it.
//!
//! # Example
//! ```no_run
//!println!("{:?}", wallpaper_ng::get());
//!wallpaper_ng::set_from_path("/usr/share/backgrounds/gnome/adwaita-day.png").unwrap();
//!wallpaper_ng::set_mode(wallpaper_ng::Mode::Crop).unwrap();
//!println!("{:?}", wallpaper_ng::get());
//! ```

mod error;
pub use error::Error;

#[cfg(all(unix, not(target_os = "macos")))]
mod linux;

#[cfg(all(unix, not(target_os = "macos")))]
pub use crate::linux::*;

// macos
#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::*;

// unsupported
#[cfg(not(any(unix, windows)))]
mod unsupported;

#[cfg(not(any(unix, windows)))]
pub use unsupported::*;

// from_url feature
#[cfg(feature = "from_url")]
mod from_url;

#[cfg(feature = "from_url")]
pub(crate) use from_url::download_image;

type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Clone, Debug)]
pub enum Mode {
    Center,
    Crop,
    Fit,
    Span,
    Stretch,
    Tile,
}

#[cfg(unix)]
fn get_stdout(command: &str, args: &[&str]) -> Result<String> {
    use std::process::Command;

    let output = Command::new(command)
        .args(args)
        .output()
        .map_err(|err| match err.kind() {
            std::io::ErrorKind::NotFound => Error::CommandNotFound {
                command: command.to_string(),
            },
            _ => err.into(),
        })?;
    if output.status.success() {
        Ok(String::from_utf8(output.stdout)?.trim().into())
    } else {
        Err(Error::CommandFailed {
            command: command.to_string(),
            code: output.status.code().unwrap_or(-1),
        })
    }
}

#[cfg(unix)]
#[inline]
fn run(command: &str, args: &[&str]) -> Result<()> {
    get_stdout(command, args).map(|_| ())
}

/// Runs the first installed command of `commands`, for tools whose name depends
/// on the distribution. A command that is installed but fails is not skipped.
#[cfg(all(unix, any(test, not(target_os = "macos"))))]
fn run_first_available(commands: &[&str], args: &[&str]) -> Result<()> {
    for command in commands {
        match run(command, args) {
            Err(Error::CommandNotFound { .. }) => continue,
            result => return result,
        }
    }

    Err(Error::CommandNotFound {
        command: commands.join(" / "),
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    const MISSING: &str = "wallpaper-ng-missing-command";
    const MISSING_2: &str = "wallpaper-ng-missing-command-2";

    #[test]
    fn missing_command_is_named_in_the_error() {
        let err = run(MISSING, &[]).unwrap_err();
        assert!(matches!(&err, Error::CommandNotFound { command } if command == MISSING));
        assert!(err.to_string().contains(MISSING));
    }

    #[test]
    fn run_first_available_skips_missing_commands() {
        assert!(run_first_available(&[MISSING, "true"], &[]).is_ok());
    }

    #[test]
    fn run_first_available_stops_at_a_failing_command() {
        let err = run_first_available(&["false", "true"], &[]).unwrap_err();
        assert!(matches!(err, Error::CommandFailed { command, .. } if command == "false"));
    }

    #[test]
    fn run_first_available_lists_all_missing_commands() {
        let err = run_first_available(&[MISSING, MISSING_2], &[]).unwrap_err();
        let expected = format!("{} / {}", MISSING, MISSING_2);
        assert!(matches!(err, Error::CommandNotFound { command } if command == expected));
    }
}
