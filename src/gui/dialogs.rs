//! File dialogs with the tools each system already has, so nothing extra needs
//! installing: Linux zenity / kdialog (KDE first) / yad, macOS AppleScript,
//! Windows PowerShell. They run as separate programs on a worker thread, so
//! the window keeps redrawing. Without a tool the path boxes still work.

use std::process::Command;
use std::sync::mpsc::{channel, Receiver};

pub const NO_DIALOG: &str = "No file dialog available (install zenity or kdialog on Linux): type a path into the box instead.";

/// The folder the last file was chosen in (kept in the settings folder), so the
/// next dialog starts there; else the home folder.
pub fn start_folder() -> String {
    let saved = std::fs::read_to_string(super::config_dir().join("last_folder.txt")).unwrap_or_default();
    let saved = saved.trim();
    if !saved.is_empty() && std::path::Path::new(saved).is_dir() {
        return saved.to_string();
    }
    dirs::home_dir().unwrap_or_default().to_string_lossy().to_string()
}

/// Remember the folder of a chosen file (or the folder itself).
pub fn remember_folder(path: &str) {
    let p = std::path::Path::new(path);
    let d = if p.is_dir() { Some(p) } else { p.parent() };
    if let Some(d) = d.filter(|d| d.is_dir()) {
        let _ = std::fs::create_dir_all(super::config_dir());
        let _ = std::fs::write(super::config_dir().join("last_folder.txt"), d.to_string_lossy().as_bytes());
    }
}

/// Whether other programs (file dialogs, the file manager, the browser) may be
/// started: not when PANOSTITCH_NO_EXTERNAL is set (headless tests that click
/// around, so no window opens on the screen).
pub fn external_allowed() -> bool {
    std::env::var_os("PANOSTITCH_NO_EXTERNAL").is_none()
}

/// Show a file in the system's file manager (its folder; the file selected where possible).
pub fn show_in_folder(path: &str) {
    if !external_allowed() {
        return;
    }
    let p = std::path::Path::new(path);
    let dir = if p.is_dir() { p.to_path_buf() } else { p.parent().map(|d| d.to_path_buf()).unwrap_or_default() };
    let mut c = if cfg!(windows) {
        let mut c = Command::new("explorer");
        if p.is_file() {
            // Explorer wants /select,"path" exactly; the usual argument quoting
            // ("/select,path with spaces") makes it open the Documents folder instead.
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                c.raw_arg(format!("/select,\"{}\"", p.display()));
            }
        } else {
            c.arg(&dir);
        }
        c
    } else if cfg!(target_os = "macos") {
        let mut c = Command::new("open");
        if p.is_file() {
            c.arg("-R").arg(p);
        } else {
            c.arg(&dir);
        }
        c
    } else {
        let mut c = Command::new("xdg-open");
        c.arg(&dir);
        c
    };
    // Waited for on a worker thread, so no finished process is left behind.
    std::thread::spawn(move || {
        let _ = c.status();
    });
}

fn tool() -> Option<&'static str> {
    use crate::io::raw::which;
    if !external_allowed() {
        return None;
    }
    if cfg!(windows) {
        return ["powershell", "pwsh"].into_iter().find(|t| which(t).is_some());
    }
    if cfg!(target_os = "macos") {
        return which("osascript").map(|_| "osascript");
    }
    let kde = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_uppercase().contains("KDE");
    let order: [&'static str; 3] = if kde { ["kdialog", "zenity", "yad"] } else { ["zenity", "kdialog", "yad"] };
    order.into_iter().find(|t| which(t).is_some())
}

fn run(mut c: Command) -> Option<String> {
    // The dialog shows; the PowerShell that draws it gets no console window.
    let out = crate::sys::no_console(&mut c).output().ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !s.is_empty()).then_some(s)
}

fn applescript(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}
fn ps(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}
const PS_HEAD: &str = "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; ";

/// Choose files to open. None = no dialog tool; Some(empty) = cancelled.
pub fn open_files(title: &str, multiple: bool, filter: Option<(&str, Vec<String>)>) -> Option<Vec<String>> {
    let t = tool()?;
    let start = start_folder();
    let (name, exts) = filter.unwrap_or(("All files", vec![]));
    let globs: Vec<String> = exts.iter().flat_map(|e| [format!("*{e}"), format!("*{}", e.to_uppercase())]).collect();
    let mut c = Command::new(t);
    match t {
        "zenity" | "yad" => {
            if t == "zenity" {
                c.args(["--file-selection", &format!("--title={title}")]);
            } else {
                c.args(["--file", &format!("--title={title}"), "--width=1000", "--height=650"]);
            }
            c.arg(format!("--filename={}/", start.trim_end_matches('/')));
            if multiple {
                c.args(["--multiple", "--separator=\n"]);
            }
            if !globs.is_empty() {
                c.arg(format!("--file-filter={name} | {}", globs.join(" "))).arg("--file-filter=All files | *");
            }
        }
        "kdialog" => {
            c.args(["--title", title, "--getopenfilename"]).arg(&start);
            if !globs.is_empty() {
                c.arg(format!("{name} ({})", globs.join(" ")));
            }
            if multiple {
                c.args(["--multiple", "--separate-output"]);
            }
        }
        "osascript" => {
            let pick = format!("choose file with prompt {} default location (POSIX file {}){}", applescript(title), applescript(&start), if multiple { " with multiple selections allowed" } else { "" });
            let lines: Vec<String> = if multiple {
                vec![format!("set fs to ({pick})"), "set out to \"\"".into(), "repeat with f in fs".into(), "set out to out & POSIX path of f & linefeed".into(), "end repeat".into(), "return out".into()]
            } else {
                vec![format!("return POSIX path of ({pick})")]
            };
            for l in lines {
                c.args(["-e", &l]);
            }
        }
        _ => {
            let pats = if exts.is_empty() { "All files|*.*".to_string() } else { format!("{name}|{}|All files|*.*", exts.iter().map(|e| format!("*{e}")).collect::<Vec<_>>().join(";")) };
            let script = format!(
                "{PS_HEAD}$d = New-Object System.Windows.Forms.OpenFileDialog; $d.Title = {}; $d.Filter = {}; $d.Multiselect = ${}; $d.InitialDirectory = {}; if ($d.ShowDialog() -eq 'OK') {{ [Console]::Out.Write(($d.FileNames -join \"`n\")) }}",
                ps(title), ps(&pats), multiple, ps(&start)
            );
            c.args(["-NoProfile", "-STA", "-Command", &script]);
        }
    }
    let mut v: Vec<String> = run(c).map(|s| s.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()).unwrap_or_default();
    v.sort();
    if let Some(f) = v.first() {
        remember_folder(f);
    }
    Some(v)
}

/// Choose where to save. Outer None = no dialog tool; inner None = cancelled.
pub fn save_file(title: &str, default: &str) -> Option<Option<String>> {
    save_file_typed(title, default, &[])
}

/// As `save_file`, offering the file `types` ((description, extension), the
/// first one chosen) where the dialog has a list of types (Windows, zenity,
/// yad, kdialog: the first type only).
pub fn save_file_typed(title: &str, default: &str, types: &[(String, String)]) -> Option<Option<String>> {
    let t = tool()?;
    // A '|' would break the Windows list; ';' a glob.
    let types: Vec<(String, String)> = types.iter().map(|(d, e)| (d.replace(['|', ';'], " "), e.trim_start_matches('.').to_string())).filter(|(_, e)| !e.is_empty()).collect();
    // A bare name (no folder yet) goes to the folder used last.
    let joined;
    let default = if std::path::Path::new(default).parent().is_none_or(|d| d.as_os_str().is_empty()) {
        joined = std::path::Path::new(&start_folder()).join(default).to_string_lossy().to_string();
        joined.as_str()
    } else {
        default
    };
    let p = std::path::Path::new(default);
    let dir = p.parent().map(|d| d.to_string_lossy().to_string()).unwrap_or_default();
    let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut c = Command::new(t);
    match t {
        "zenity" => {
            c.args(["--file-selection", "--save", &format!("--title={title}"), &format!("--filename={default}")]);
            for (d, e) in &types {
                c.arg(format!("--file-filter={d} | *.{e} *.{}", e.to_uppercase()));
            }
        }
        "yad" => {
            c.args(["--file", "--save", "--confirm-overwrite", &format!("--title={title}"), "--width=1000", "--height=650", &format!("--filename={default}")]);
            for (d, e) in &types {
                c.arg(format!("--file-filter={d} | *.{e} *.{}", e.to_uppercase()));
            }
        }
        "kdialog" => {
            c.args(["--title", title, "--getsavefilename", default]);
            if let Some((d, e)) = types.first() {
                c.arg(format!("{d} (*.{e})"));
            }
        }
        "osascript" => {
            let loc = if std::path::Path::new(&dir).is_dir() { format!(" default location (POSIX file {})", applescript(&dir)) } else { String::new() };
            c.args(["-e", &format!("return POSIX path of (choose file name with prompt {} default name {}{loc})", applescript(title), applescript(&name))]);
        }
        _ => {
            let script = format!(
                "{PS_HEAD}$d = New-Object System.Windows.Forms.SaveFileDialog; $d.Title = {}; $d.FileName = {}; {}{}if ($d.ShowDialog() -eq 'OK') {{ [Console]::Out.Write($d.FileName) }}",
                ps(title), ps(&name), if std::path::Path::new(&dir).is_dir() { format!("$d.InitialDirectory = {}; ", ps(&dir)) } else { String::new() }, win_types(&types)
            );
            c.args(["-NoProfile", "-STA", "-Command", &script]);
        }
    }
    let r = run(c);
    if let Some(f) = &r {
        remember_folder(f);
    }
    Some(r)
}

/// The "Save as type" list of a Windows save dialog (PowerShell), the first
/// type chosen. In a try block: a list Windows refuses leaves the dialog without one.
fn win_types(types: &[(String, String)]) -> String {
    let Some((_, first)) = types.first() else { return String::new() };
    let list = types.iter().map(|(d, e)| format!("{d} (*.{e})|*.{e}")).collect::<Vec<_>>().join("|");
    format!("try {{ $d.Filter = {}; $d.FilterIndex = 1; $d.DefaultExt = {}; $d.AddExtension = $true }} catch {{ }}; ", ps(&list), ps(first))
}

/// `path` with the extension `ext` added when it has none of the image types
/// PanoStitch saves (a name typed without one, or with another).
pub fn with_image_ext(path: &str, ext: &str) -> String {
    let e = crate::io::ext_of(path);
    if path.trim().is_empty() || crate::io::OUTPUT_FORMATS.iter().any(|f| f.0 == e) || matches!(e.as_str(), "tiff" | "jpeg" | "fit" | "fts" | "bmp") {
        path.to_string()
    } else {
        format!("{path}.{ext}")
    }
}

/// The save formats to offer, the one with extension `cur` first; FITS and XISF only with `night`.
pub fn output_types(cur: &str, night: bool) -> Vec<(String, String)> {
    let cur = match cur {
        "tiff" => "tif",
        "jpeg" => "jpg",
        "fit" | "fts" => "fits",
        c => c,
    };
    let mut v: Vec<(String, String)> = crate::io::OUTPUT_FORMATS.iter().filter(|(e, _)| night || !crate::io::is_astro(&format!("x.{e}")) || *e == cur).map(|(e, d)| (super::i18n::tr(d).to_string(), e.to_string())).collect();
    if let Some(k) = v.iter().position(|(_, e)| e == cur) {
        let t = v.remove(k);
        v.insert(0, t);
    }
    v
}

/// What a dialog thread hands back.
pub enum Picked {
    NoTool,
    Files(Vec<String>),
    Save(Option<String>),
}

/// Image files, on a worker thread.
pub fn pick_images() -> Receiver<Picked> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let r = open_files("Add images", true, Some(("Images", crate::io::image_exts())));
        let _ = tx.send(r.map(Picked::Files).unwrap_or(Picked::NoTool));
    });
    rx
}

/// A save location, on a worker thread.
pub fn pick_save(title: &str, default: &str) -> Receiver<Picked> {
    pick_save_typed(title, default, vec![])
}

/// A save location for a file of one of `types` (see `save_file_typed`), on a worker thread.
pub fn pick_save_typed(title: &str, default: &str, types: Vec<(String, String)>) -> Receiver<Picked> {
    let (tx, rx) = channel();
    let (t, d) = (title.to_string(), default.to_string());
    std::thread::spawn(move || {
        let r = save_file_typed(&t, &d, &types);
        let _ = tx.send(r.map(Picked::Save).unwrap_or(Picked::NoTool));
    });
    rx
}

/// A typed path with a leading ~/ as the home folder.
pub fn expand_home(s: &str) -> String {
    let s = s.trim();
    s.strip_prefix("~/").and_then(|rest| dirs::home_dir().map(|h| h.join(rest).to_string_lossy().to_string())).unwrap_or_else(|| s.to_string())
}

/// Files under a folder (images only, sorted), or the path itself.
pub fn expand_paths(s: &str) -> Vec<String> {
    let s = expand_home(s);
    let p = std::path::Path::new(&s);
    if !p.is_dir() {
        return vec![s];
    }
    let mut v: Vec<String> = std::fs::read_dir(p)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path().to_string_lossy().to_string())
                .filter(|f| crate::io::is_image(f) && !crate::io::basename(f).to_lowercase().starts_with("panorama"))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// One project file to open, on a worker thread.
pub fn pick_open(title: &str, what: &str, exts: &[&str]) -> Receiver<Picked> {
    let (tx, rx) = channel();
    let (t, w) = (title.to_string(), what.to_string());
    let e: Vec<String> = exts.iter().map(|e| e.to_string()).collect();
    std::thread::spawn(move || {
        let r = open_files(&t, false, Some((&w, e)));
        let _ = tx.send(r.map(Picked::Files).unwrap_or(Picked::NoTool));
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_types() {
        let v = output_types("jpg", false);
        assert_eq!(v.iter().map(|t| t.1.as_str()).collect::<Vec<_>>(), ["jpg", "tif", "png"]);
        assert_eq!(output_types("fits", true)[0].1, "fits");
        let w = win_types(&v);
        assert!(w.starts_with("try { $d.Filter = 'JPEG, 8-bit (as shown) (*.jpg)|*.jpg|TIFF, 16-bit (as shown) (*.tif)|*.tif|PNG, 16-bit (as shown) (*.png)|*.png'; $d.FilterIndex = 1; $d.DefaultExt = 'jpg';"), "{w}");
        assert_eq!(win_types(&[]), "");
        assert_eq!(with_image_ext("/a/pano", "jpg"), "/a/pano.jpg");
        assert_eq!(with_image_ext("/a/pano.JPEG", "tif"), "/a/pano.JPEG");
        assert_eq!(with_image_ext("/a/pano.v2", "tif"), "/a/pano.v2.tif");
        assert_eq!(with_image_ext("", "tif"), "");
    }
}
