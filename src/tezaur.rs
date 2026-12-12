//! TEZAUR (github.com/chiuta/TEZAUR, Apache-2.0), the local, citation-grounded thesis research assistant.
//! CartaColibri only ever *runs* it as an external program (`tezaur serve`), never links it, exactly as it
//! does with LegatorOCR: look for the program, check that `--version` answers like it, start its local
//! web server on a free port of this computer and hand the address to the page.
//!
//! The index lives in the library folder (`tezaur.idx`), so TEZAUR works on the same documents. Arguments
//! are passed one by one (no shell), only absolute folders are searched, and the program is started with
//! the server bound to 127.0.0.1 only.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// Name of the program, without a platform extension.
pub const PROGRAM: &str = "tezaur";

fn exe_name() -> String {
    if cfg!(windows) {
        format!("{PROGRAM}.exe")
    } else {
        PROGRAM.to_string()
    }
}

/// Relative folders (an empty `PATH` item, `.`) are read from the working folder by some shells, so a
/// program of that name planted in a folder the person merely opened would run. Absolute folders only.
fn searchable(dir: &Path) -> bool {
    dir.is_absolute()
}

/// A file that can be started: on Unix it has an execute bit.
fn startable(p: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        p.is_file() && std::fs::metadata(p).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        p.is_file()
    }
}

/// The folders directly inside `dir` whose name starts with `TEZAUR` (any letter case), newest name first.
fn tezaur_folders(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = rd
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with(PROGRAM)
        })
        .map(|e| e.path())
        .collect();
    v.sort();
    v.reverse();
    v
}

/// Looks in `extra` (the program itself, or a folder), then in the folder of this program, the two above it
/// and their `TEZAUR*` folders (portable layouts), then in every folder of `path`.
pub fn locate_in(extra: &[PathBuf], path: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    let here = std::env::current_exe()
        .ok()
        .and_then(|me| me.parent().map(Path::to_path_buf));
    locate_from(extra, path, here.as_deref())
}

fn locate_from(
    extra: &[PathBuf],
    path: Option<&std::ffi::OsStr>,
    here: Option<&Path>,
) -> Option<PathBuf> {
    let name = exe_name();
    for x in extra {
        if searchable(x) && startable(x) {
            return Some(x.clone());
        }
    }
    let mut dirs: Vec<PathBuf> = extra.to_vec();
    if let Some(d) = here {
        for base in d.ancestors().take(3) {
            dirs.push(base.to_path_buf());
            for sub in tezaur_folders(base) {
                dirs.extend(tezaur_folders(&sub));
                dirs.push(sub);
            }
        }
    }
    if let Some(p) = path {
        dirs.extend(std::env::split_paths(p));
    }
    dirs.iter()
        .filter(|d| searchable(d))
        .map(|d| d.join(&name))
        .find(|c| startable(c))
}

/// The program, from `CARTACOLIBRI_TEZAUR` (file or folder) or the usual places, and only when `--version`
/// answers like TEZAUR (an unrelated file of the same name is not taken for it).
pub fn locate() -> Option<PathBuf> {
    let extra: Vec<PathBuf> = std::env::var_os("CARTACOLIBRI_TEZAUR")
        .map(|v| {
            let p = PathBuf::from(v);
            // a folder given as the place: the program is inside it
            if p.is_dir() {
                vec![p.join(exe_name())]
            } else {
                vec![p]
            }
        })
        .unwrap_or_default();
    let bin = locate_in(&extra, std::env::var_os("PATH").as_deref())?;
    version(&bin).map(|_| bin)
}

/// The version line (`tezaur 0.6.0`), or `None` when the program does not answer like TEZAUR.
pub fn version(bin: &Path) -> Option<String> {
    let mut cmd = Command::new(bin);
    cmd.arg("--version");
    let out = crate::extract::run_cmd(cmd, Duration::from_secs(10)).ok()?;
    if !out.status.success() {
        return None;
    }
    let line = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()?
        .trim()
        .to_string();
    line.to_ascii_lowercase()
        .starts_with(PROGRAM)
        .then_some(line)
}

/// A free port on this computer's loopback address, asked from the system (the first one at or after 8787
/// is not assumed free: another TEZAUR may already run).
pub fn free_port() -> Option<u16> {
    let l = std::net::TcpListener::bind(("127.0.0.1", 0)).ok()?;
    l.local_addr().ok().map(|a| a.port())
}

/// The arguments that start the local server on `port`, bound to the loopback address only, on `index`.
pub fn serve_args(index: &Path, port: u16) -> Vec<std::ffi::OsString> {
    vec![
        "serve".into(),
        "--bind".into(),
        "127.0.0.1".into(),
        "--port".into(),
        port.to_string().into(),
        "--index".into(),
        index.as_os_str().to_owned(),
    ]
}

/// The address the page opens.
pub fn url(port: u16) -> String {
    format!("http://127.0.0.1:{port}/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    fn fake(dir: &Path, name: &str, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join(name);
        std::fs::write(&p, body).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[test]
    fn relative_folders_are_never_searched() {
        // an empty PATH item and "." must not make a program in the working folder run
        let path = std::env::join_paths([PathBuf::from(""), PathBuf::from(".")]).unwrap();
        assert!(locate_from(&[], Some(&path), None).is_none());
    }

    #[test]
    fn serve_args_bind_loopback_only_and_keep_the_index_one_argument() {
        let a = serve_args(Path::new("/lib/my index.idx"), 9001);
        let a: Vec<String> = a.iter().map(|x| x.to_string_lossy().into_owned()).collect();
        assert_eq!(a[..5], ["serve", "--bind", "127.0.0.1", "--port", "9001"]);
        assert_eq!(a[5], "--index");
        assert_eq!(a[6], "/lib/my index.idx");
        assert_eq!(a.len(), 7);
        // a path that looks like an option stays the value of --index, never a new option
        let b = serve_args(Path::new("--bind=0.0.0.0"), 1);
        assert_eq!(b[5], "--index");
        assert_eq!(b.len(), 7);
    }

    #[test]
    fn url_is_loopback() {
        assert_eq!(url(8787), "http://127.0.0.1:8787/");
    }

    #[test]
    fn free_port_is_usable() {
        let p = free_port().unwrap();
        assert!(p > 0);
        assert!(std::net::TcpListener::bind(("127.0.0.1", p)).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn finds_the_program_in_a_tezaur_folder_beside_this_program() {
        let t = tempfile_dir("tz_beside");
        let app = t.join("app");
        let folder = t.join("TEZAUR-0.6.0-x86_64");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::create_dir_all(&folder).unwrap();
        let bin = fake(&folder, "tezaur", "#!/bin/sh\necho tezaur 0.6.0\n");
        assert_eq!(locate_from(&[], None, Some(&app)), Some(bin.clone()));
        assert_eq!(version(&bin).as_deref(), Some("tezaur 0.6.0"));
    }

    #[cfg(unix)]
    #[test]
    fn an_unrelated_program_of_the_same_name_is_not_taken_for_tezaur() {
        let t = tempfile_dir("tz_other");
        let bin = fake(&t, "tezaur", "#!/bin/sh\necho something else 1.0\n");
        assert!(version(&bin).is_none());
        let failing = fake(&t, "tezaur2", "#!/bin/sh\necho tezaur 1\nexit 3\n");
        assert!(version(&failing).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_file_without_the_execute_bit_is_not_started() {
        let t = tempfile_dir("tz_noexec");
        std::fs::write(t.join("tezaur"), "#!/bin/sh\necho tezaur 1\n").unwrap();
        let path = std::env::join_paths([t.clone()]).unwrap();
        assert!(locate_from(&[], Some(&path), None).is_none());
    }

    #[cfg(unix)]
    fn tempfile_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("carta_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
}
