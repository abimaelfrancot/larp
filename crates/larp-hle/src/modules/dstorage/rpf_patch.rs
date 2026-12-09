//! Read replacement (`LARP_RPF_PATCH=<manifest.txt>`; off when unset).
//! Several packs: manifests (or pack folders, which mean their
//! `patches.txt`) separated by `;`, so two cars on two hosts run together.
//! The manifest is the one VIctory's `VICTORY_RPF_PATCH` reads: each line
//! not empty and not starting with `#` is tab-separated
//! `<file_suffix>\t<offset_hex>\t<size_dec>\t<replacement_path>`. A read of
//! a file whose name ends with the suffix, at that offset, producing that
//! many bytes (a plain read's source size, a compressed one's destination
//! size), is answered with the replacement file's bytes as they are. A
//! relative replacement path is taken from the manifest's own folder, so a
//! car's folder (manifest and files) works wherever it is unpacked.
//!
//! With the variable unset, `car = <pack>[, <pack> ...]` in the package's
//! `options.ini` (the folder above `bin\larp.exe`) names the packs, so a
//! stock launcher that does not know the option still runs them. `;`
//! starts a comment there, so packs in it are separated by `,`; a relative
//! pack is taken from the package's folder. `car = off` (or no line) is no
//! pack.

use super::{File, HashMap, Instance, MEMORY_SOURCE, OnceLock, Request};
use std::path::PathBuf;

struct Entry {
    suffix: String,
    path: PathBuf,
}

/// Entries by `(offset, size)`.
type Table = HashMap<(u64, usize), Vec<Entry>>;

fn parse_line(line: &str) -> Option<((u64, usize), Entry)> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let mut parts = line.split('\t');
    let suffix = parts.next()?.trim().to_ascii_lowercase();
    let offset = parts.next()?.trim();
    let offset = offset.strip_prefix("0x").or_else(|| offset.strip_prefix("0X")).unwrap_or(offset);
    let offset = u64::from_str_radix(offset, 16).ok()?;
    let size = parts.next()?.trim().parse().ok()?;
    let path = PathBuf::from(parts.next()?.trim());
    (!suffix.is_empty()).then_some(((offset, size), Entry { suffix, path }))
}

/// `path` as read from the manifest at `manifest`: a relative one from
/// the manifest's folder.
fn resolve(manifest: &std::path::Path, path: PathBuf) -> PathBuf {
    match manifest.parent() {
        Some(dir) if path.is_relative() => dir.join(path),
        _ => path,
    }
}

/// The manifests `value` names: `;`- or `,`-separated, a relative one
/// taken from `base`, a folder meaning its `patches.txt`, empty parts
/// skipped.
fn manifests(value: &str, base: Option<&std::path::Path>) -> Vec<PathBuf> {
    value
        .split([';', ','])
        .map(|p| p.trim().trim_matches('"').trim())
        .filter(|p| !p.is_empty())
        .map(|p| {
            let path = PathBuf::from(p);
            let path = match base {
                Some(base) if path.is_relative() => base.join(path),
                _ => path,
            };
            if path.is_dir() { path.join("patches.txt") } else { path }
        })
        .collect()
}

/// The `car =` value of an `options.ini` text (its last such line; `;` and
/// `#` start a comment), `None` when there is none or it is `off`.
fn car_option(text: &str) -> Option<String> {
    let mut car = None;
    for line in text.lines() {
        let line = line.split([';', '#']).next().unwrap_or("").trim();
        let Some((key, value)) = line.split_once('=') else { continue };
        if key.trim().eq_ignore_ascii_case("car") {
            car = Some(value.trim().to_owned());
        }
    }
    car.filter(|v| !v.is_empty() && !v.eq_ignore_ascii_case("off"))
}

/// The packs to load: `LARP_RPF_PATCH` when set, else `car =` in the
/// package's `options.ini`.
fn configured() -> Option<Vec<PathBuf>> {
    if let Ok(value) = std::env::var("LARP_RPF_PATCH") {
        return Some(manifests(&value, None));
    }
    let package = std::env::current_exe().ok()?.parent()?.parent()?.to_path_buf();
    let ini = package.join("options.ini");
    let value = car_option(&std::fs::read_to_string(&ini).ok()?)?;
    tracing::info!(path = ?ini, car = %value, "LARP_RPF_PATCH: car packs from options.ini");
    Some(manifests(&value, Some(&package)))
}

/// Adds `text`'s lines (read from `manifest`) to `table`; an entry a pack
/// already loaded keeps the first pack's file. Returns (added, clashes).
fn add_manifest(table: &mut Table, manifest: &std::path::Path, text: &str) -> (usize, usize) {
    let (mut added, mut clashes) = (0, 0);
    for (key, mut entry) in text.lines().filter_map(parse_line) {
        entry.path = resolve(manifest, entry.path);
        let slot = table.entry(key).or_default();
        if slot.iter().any(|e| e.suffix == entry.suffix) {
            clashes += 1;
            continue;
        }
        slot.push(entry);
        added += 1;
    }
    (added, clashes)
}

fn table() -> Option<&'static Table> {
    static TABLE: OnceLock<Option<Table>> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            let packs = configured()?;
            let mut table = Table::new();
            for manifest in packs {
                let text = match std::fs::read_to_string(&manifest) {
                    Ok(text) => text,
                    Err(error) => {
                        tracing::warn!(path = ?manifest, %error, "LARP_RPF_PATCH: the manifest could not be read; its reads are not replaced");
                        continue;
                    }
                };
                let (entries, clashes) = add_manifest(&mut table, &manifest, &text);
                tracing::info!(path = ?manifest, entries, "LARP_RPF_PATCH: reads the manifest names are replaced (the archives on disk are not touched)");
                if clashes > 0 {
                    tracing::warn!(path = ?manifest, clashes, "LARP_RPF_PATCH: lines an earlier pack already replaces were skipped (two packs on one host car)");
                }
            }
            (!table.is_empty()).then_some(table)
        })
        .as_ref()
}

/// `Some(name in lower case)` when an entry's suffix matches `name`.
pub(super) fn file_has_entries(name: &str) -> Option<String> {
    let table = table()?;
    let lower = name.to_ascii_lowercase().replace('/', "\\");
    table
        .values()
        .flatten()
        .any(|e| lower.ends_with(&e.suffix))
        .then_some(lower)
}

/// The replacement for `request`, `size` bytes, if the manifest names it.
pub(super) fn lookup(request: &Request, size: usize) -> Option<Vec<u8>> {
    if request.options & MEMORY_SOURCE != 0 {
        return None;
    }
    let table = table()?;
    // SAFETY: a file object we created; the title keeps it open until the
    // request completes.
    let name = unsafe { &*request.source.cast::<Instance<File>>() }.state.patched.as_deref()?;
    let entry = table.get(&(request.offset, size))?.iter().find(|e| name.ends_with(&e.suffix))?;
    match std::fs::read(&entry.path) {
        Ok(bytes) if bytes.len() == size => {
            tracing::info!(file = name, offset = format_args!("{:#x}", request.offset), size, patch = %entry.path.display(), "LARP_RPF_PATCH: read replaced");
            Some(bytes)
        }
        Ok(bytes) => {
            tracing::warn!(patch = %entry.path.display(), got = bytes.len(), expected = size, "LARP_RPF_PATCH: replacement has the wrong size; the archive's bytes are read");
            None
        }
        Err(error) => {
            tracing::warn!(patch = %entry.path.display(), %error, "LARP_RPF_PATCH: replacement could not be read; the archive's bytes are read");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_manifest_line_parses_like_victorys() {
        let (key, entry) = super::parse_line("levels.rpf\t0x1139f54010\t393216\tD:\\x\\a.bin").unwrap();
        assert_eq!(key, (0x1139f54010, 393216));
        assert_eq!(entry.suffix, "levels.rpf");
        assert!(super::parse_line("# comment").is_none());
        assert!(super::parse_line("").is_none());
        assert!(super::parse_line("levels.rpf\tzz\t1\tx").is_none());
    }

    #[test]
    fn several_packs_load_and_the_first_keeps_a_shared_line() {
        use std::path::Path;
        let mut table = super::Table::new();
        let r34 = "levels.rpf\t0x10\t4\tcar\\elegy.bin\nlevels.rpf\t0x20\t8\tcar\\shared.bin";
        let rav4 = "# rav4\nlevels.rpf\t0x30\t4\tcar\\allander.bin\nlevels.rpf\t0x20\t8\tcar\\other.bin";
        assert_eq!(super::add_manifest(&mut table, Path::new("C:\\cars\\r34\\patches.txt"), r34), (2, 0));
        assert_eq!(super::add_manifest(&mut table, Path::new("C:\\cars\\rav4\\patches.txt"), rav4), (1, 1));
        assert_eq!(table.len(), 3);
        assert!(table[&(0x20, 8)][0].path.to_string_lossy().ends_with("shared.bin"));
    }

    #[test]
    fn the_variable_names_several_manifests() {
        let m = super::manifests(" C:\\a\\patches.txt ; ;\"D:\\b\\patches.txt\"", None);
        assert_eq!(m.len(), 2);
        assert_eq!(m[1], std::path::PathBuf::from("D:\\b\\patches.txt"));
        let m = super::manifests("cars\\r34.txt, D:\\b\\patches.txt", Some(std::path::Path::new("C:\\larp")));
        assert_eq!(m, [std::path::PathBuf::from("C:\\larp\\cars\\r34.txt"), std::path::PathBuf::from("D:\\b\\patches.txt")]);
    }

    #[test]
    fn options_ini_names_the_packs() {
        let ini = "; car = cars\\old\n frame_rate = 60\n ; car = cars\\R34-fixed\n CAR = cars\\R34-fixed, cars\\RAV4-Allander ; both\n";
        assert_eq!(super::car_option(ini).as_deref(), Some("cars\\R34-fixed, cars\\RAV4-Allander"));
        assert_eq!(super::car_option("car = off\n"), None);
        assert_eq!(super::car_option("frame_rate = 60\n"), None);
    }

    #[test]
    fn a_relative_path_is_taken_from_the_manifests_folder() {
        use std::path::{Path, PathBuf};
        let manifest = Path::new("C:\\cars\\r34\\patches.txt");
        assert_eq!(super::resolve(manifest, PathBuf::from("car\\a.bin")), PathBuf::from("C:\\cars\\r34\\car\\a.bin"));
        assert_eq!(super::resolve(manifest, PathBuf::from("D:\\x\\a.bin")), PathBuf::from("D:\\x\\a.bin"));
    }
}
