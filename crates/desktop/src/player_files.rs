//! Where a player's campaigns and settings live, and how start-up problems reach them.
//!
//! Every path in the game stays relative to the working directory, as `saves/…`. Outside a
//! source checkout the game first moves there from wherever it was opened, so a double
//! click, a read-only disk and a macOS bundle all end up in the same per-user folder.
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The folder holding campaigns and settings, below the working directory.
pub const SAVES: &str = "saves";

#[derive(Default)]
struct Found {
    /// `saves` folders of earlier versions, which kept them wherever the game was started.
    earlier: Vec<PathBuf>,
    problem: Option<String>,
}
static FOUND: OnceLock<Found> = OnceLock::new();

/// Folder of the running program, remembered before the working directory changes.
pub fn program_folder() -> &'static Path {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        std::env::current_exe()
            .and_then(std::path::absolute)
            .ok()
            .and_then(|program| program.parent().map(Path::to_path_buf))
            .unwrap_or_default()
    })
}

/// Full path of the folder now in use.
pub fn save_folder() -> PathBuf {
    std::path::absolute(SAVES).unwrap_or_else(|_| SAVES.into())
}

/// Earlier folders whose campaigns can still be loaded. Nothing in them is moved.
pub fn earlier_folders() -> &'static [PathBuf] {
    FOUND.get().map_or(&[], |found| &found.earlier)
}

/// Why campaigns cannot be kept, if they cannot.
pub fn problem() -> Option<&'static str> {
    FOUND.get()?.problem.as_deref()
}

/// The platform's folder for this game's data.
fn user_folder(os: &str, variable: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    let absolute = |name| variable(name).filter(|path| path.is_absolute());
    match os {
        "windows" => Some(absolute("APPDATA")?.join("Statecraft")),
        "macos" => Some(absolute("HOME")?.join("Library/Application Support/Statecraft")),
        _ => absolute("XDG_DATA_HOME")
            .or_else(|| Some(absolute("HOME")?.join(".local/share")))
            .map(|data| data.join("statecraft")),
    }
}

/// Creates the folder and proves that a file can be written there.
fn ready(folder: &Path) -> std::io::Result<()> {
    let saves = folder.join(SAVES);
    std::fs::create_dir_all(&saves)?;
    let probe = saves.join(format!(".write-test-{}", std::process::id()));
    std::fs::write(&probe, b"")?;
    std::fs::remove_file(probe)
}

/// Existing `saves` folders among `starts`, without the current one or repeats.
fn earlier(starts: &[PathBuf], current: &Path) -> Vec<PathBuf> {
    let mut seen: Vec<PathBuf> = current.canonicalize().into_iter().collect();
    let mut found = Vec::new();
    for folder in starts.iter().map(|start| start.join(SAVES)) {
        if let Ok(real) = folder.canonicalize()
            && real.is_dir()
            && !seen.contains(&real)
        {
            seen.push(real);
            found.push(folder);
        }
    }
    found
}

/// Moves to the per-user folder. A source checkout keeps using its own `saves/`.
pub fn prepare() {
    let program = program_folder().to_path_buf();
    let start = std::env::current_dir().unwrap_or_default();
    if start.join("crates/desktop/Cargo.toml").is_file() {
        return;
    }
    let variable = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let home = variable(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
    let problem = match user_folder(std::env::consts::OS, variable) {
        None => Some("Your user folder is unknown".to_owned()),
        Some(folder) => ready(&folder)
            .and_then(|()| std::env::set_current_dir(&folder))
            .err()
            .map(|error| format!("{} cannot be written: {error}", folder.display())),
    }
    .map(|reason| {
        format!(
            "{reason}. Campaigns may not be kept. This time the game uses {}.",
            save_folder().display()
        )
    });
    let starts: Vec<PathBuf> = [start, program].into_iter().chain(home).collect();
    let _ = FOUND.set(Found {
        earlier: earlier(&starts, Path::new(SAVES)),
        problem,
    });
}

/// Opens a file or folder in the player's usual program for it.
pub fn open(path: &Path) {
    let opener = match std::env::consts::OS {
        "windows" => "explorer",
        "macos" => "open",
        _ => "xdg-open",
    };
    let _ = std::process::Command::new(opener).arg(path).spawn();
}

/// Plain words for a window or graphics failure, with the technical reason last.
pub fn explain(error: &eframe::Error) -> String {
    let advice = match error {
        eframe::Error::Wgpu(_) => {
            "Statecraft could not start because it found no suitable graphics driver.\n\n\
             It needs Direct3D 12, Vulkan, Metal or OpenGL ES 3. Install the newest driver for \
             your graphics card, restart the computer and try again. On Linux, install your \
             distribution's Mesa Vulkan drivers. Remote desktops and virtual machines often \
             have no suitable driver."
        }
        eframe::Error::Winit(_) | eframe::Error::WinitEventLoop(_) => {
            "Statecraft could not open a window.\n\n\
             Start it from a desktop session. On Linux it needs X11 or Wayland and libxkbcommon \
             (libxkbcommon-x11-0 on Debian and Ubuntu)."
        }
        _ => "Statecraft could not start.",
    };
    format!("{advice}\n\nYour saved campaigns are unchanged.\n\nDetails: {error}\n")
}

/// Plain words for a crash.
pub fn explain_crash(reason: &(dyn std::any::Any + Send)) -> String {
    let reason = reason
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| reason.downcast_ref::<&str>().copied())
        .unwrap_or("unknown");
    if reason.starts_with("Library ") && reason.contains("could not be loaded") {
        return format!(
            "Statecraft could not start because this computer lacks a system library.\n\n\
             Install it with your package manager and try again. On Debian and Ubuntu the \
             packages are libasound2 (libasound2t64 on newer releases), libxkbcommon0 and \
             libxkbcommon-x11-0.\n\nDetails: {reason}\n"
        );
    }
    format!(
        "Statecraft stopped unexpectedly.\n\n\
         Start it again and choose Continue to return to your last save. If it never gets as far \
         as the main menu, install the newest driver for your graphics card.\n\n\
         Details: {reason}\n"
    )
}

/// Explains a crash of the main thread. This happens inside the panic itself, because on macOS
/// the window system aborts the program instead of letting the panic return to `main`.
/// Worker threads report their own failures in the game.
pub fn report_crashes() {
    static REPORTED: std::sync::Once = std::sync::Once::new();
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        usual(panic);
        if std::thread::current().name() == Some("main") {
            REPORTED.call_once(|| report(&explain_crash(panic.payload())));
        }
    }));
}

/// Tells the player why the game ended. Without a terminal to read, the message opens as a
/// text file, because the game's own window is what failed.
pub fn report(message: &str) {
    use std::io::IsTerminal;
    eprintln!("{message}");
    if std::io::stderr().is_terminal() {
        return;
    }
    for folder in [std::env::current_dir().ok(), Some(std::env::temp_dir())]
        .into_iter()
        .flatten()
    {
        let file = folder.join("statecraft-problem.txt");
        if std::fs::write(&file, message).is_ok() {
            open(&file);
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_platform_has_its_own_folder_and_ignores_unusable_variables() {
        let root = std::env::temp_dir();
        let all = |_: &str| Some(root.clone());
        assert_eq!(user_folder("windows", all), Some(root.join("Statecraft")));
        assert_eq!(
            user_folder("macos", all),
            Some(root.join("Library/Application Support/Statecraft"))
        );
        assert_eq!(user_folder("linux", all), Some(root.join("statecraft")));
        let home_only = |name: &str| match name {
            "HOME" => Some(root.clone()),
            _ => Some(PathBuf::from("relative")),
        };
        assert_eq!(
            user_folder("linux", home_only),
            Some(root.join(".local/share/statecraft"))
        );
        assert_eq!(user_folder("windows", home_only), None);
        assert_eq!(user_folder("macos", |_| None), None);
    }

    #[test]
    fn earlier_folders_are_found_once_and_an_unusable_folder_is_reported() {
        let root = std::env::temp_dir().join(format!("geosim-folders-{}", std::process::id()));
        let (current, old, empty) = (root.join("current"), root.join("old"), root.join("empty"));
        for folder in [&current, &old] {
            ready(folder).unwrap();
            assert_eq!(std::fs::read_dir(folder.join(SAVES)).unwrap().count(), 0);
        }
        let starts = [old.clone(), empty, current.clone(), old.clone()];
        assert_eq!(earlier(&starts, &current.join(SAVES)), [old.join(SAVES)]);
        std::fs::write(root.join("file"), b"").unwrap();
        assert!(ready(&root.join("file")).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_missing_driver_and_a_crash_read_as_plain_words() {
        let text = explain(&eframe::Error::Wgpu(
            eframe::egui_wgpu::WgpuError::NoSurfaceFormatsAvailable,
        ));
        assert!(text.contains("graphics driver") && text.contains("Details"));
        let missing = "Library libxkbcommon-x11.so could not be loaded.".to_owned();
        assert!(explain_crash(&missing).contains("package manager"));
        assert!(explain_crash(&"index out of range").contains("index out of range"));
    }
}
