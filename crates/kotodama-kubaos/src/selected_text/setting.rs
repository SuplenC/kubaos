//! The Selected text's settings in the user layer's Command menu file,
//! `~/.config/kubaos/menu/kotodama/user.toml`: `[selected_text] enabled` and `fresh_seconds`. The
//! Daemon merges the file over KubaOS's `kubaos.toml` and applies a save at once, so writing it is
//! all a change takes.
//!
//! # Owns
//!
//! - Reading `enabled` as the Daemon merges it from all its config files, and from the one file.
//! - Setting either key in place, and taking `fresh_seconds` out: the user's comments, other keys
//!   and tables stay as they are, and the file is written through a temporary one and a rename.
//!
//! # Not here
//!
//! - A limit set in another of the Daemon's config files (home-manager's, `/etc/xdg`'s): taking it
//!   out of this file leaves that one in force, and no value here means "no limit".
//! - What the keys do: Kotodama's Daemon. Their defaults as KubaOS ships them:
//!   `config/kotodama/kubaos.toml`.
//! - The menu's Items for them: [`crate::selected_text`].

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::ops::Range;
use std::ops::RangeFrom;
use std::path::Path;
use std::path::PathBuf;

use kubaos_user_layer::App;
use toml_edit::Document;
use toml_edit::DocumentMut;
use toml_edit::Item;
use toml_edit::Table;
use toml_edit::Value;

/// The file's name in the menu's folder of the user layer.
pub const FILE: &str = "user.toml";
/// The Daemon's table of the Selected text.
const TABLE: &str = "selected_text";
/// Whether the menu offers the Selected text at all.
pub const ENABLED: &str = "enabled";
/// How long after a highlight the menu offers it, in seconds; without it, until the next highlight.
pub const FRESH_SECONDS: &str = "fresh_seconds";

/// Whether the menu offers the Selected text while no file sets `enabled`: Kotodama's default,
/// which `config/kotodama/kubaos.toml` keeps.
pub const DEFAULT_ENABLED: bool = true;
/// What the Daemon takes for `fresh_seconds`, up to the largest TOML integer; it sets aside any
/// other value as a problem.
pub const FRESH_SECONDS_RANGE: RangeFrom<i64> = 1..;

/// Why the file couldn't be read or changed. The messages are what the menu says.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SettingError {
    #[error("reading the menu's settings")]
    Read(#[source] io::Error),
    #[error("the menu's settings aren't TOML, so they were left as they are")]
    Toml(#[source] toml_edit::TomlError),
    #[error("the menu's settings have a `selected_text` that isn't a table, so they were left as they are")]
    NotATable,
    #[error("writing the menu's settings")]
    Write(#[source] io::Error),
}

/// The file: `~/.config/kubaos/menu/kotodama/user.toml`; none without a config home.
pub fn path() -> Option<PathBuf> {
    kubaos_user_layer::config_home().map(|config| path_in(&config))
}

/// The file under the config home `config`.
pub fn path_in(config: &Path) -> PathBuf {
    kubaos_user_layer::dir(config, App::Kotodama).join(FILE)
}

/// Whether the file at `path` leaves the Selected text on: [`DEFAULT_ENABLED`] without the file,
/// or where it doesn't set `enabled` to true or false, as the Daemon takes it then.
///
/// # Errors
///
/// When the file exists and can't be read, or isn't TOML.
pub fn read_enabled(path: &Path) -> Result<bool, SettingError> {
    Ok(enabled(&document(path)?))
}

/// The folders the Daemon reads its config from, least important first, from this process's
/// environment, which the Daemon hands its Extensions: `KOTODAMA_CONFIG_DIR` alone when it is set,
/// else `<dir>/kotodama` for each of `XDG_CONFIG_DIRS` (`/etc/xdg` without it), the first listed
/// last, and then the config home's `kotodama`. None without a config home, as the Daemon then
/// doesn't start.
pub fn daemon_dirs() -> Vec<PathBuf> {
    daemon_dirs_from(
        env::var_os(CONFIG_DIR_VAR),
        env::var_os("XDG_CONFIG_DIRS"),
        kubaos_user_layer::config_home(),
    )
}

/// The variable that names the Daemon's one config folder, for tests and odd setups.
const CONFIG_DIR_VAR: &str = "KOTODAMA_CONFIG_DIR";

/// [`daemon_dirs`] from the variables' values. An empty value counts as unset.
fn daemon_dirs_from(named: Option<OsString>, system: Option<OsString>, config_home: Option<PathBuf>) -> Vec<PathBuf> {
    if let Some(named) = named.filter(|named| !named.is_empty()) {
        return vec![PathBuf::from(named)];
    }
    let Some(config_home) = config_home else {
        return Vec::new();
    };
    // A value that isn't UTF-8 counts as unset, as the Daemon takes it.
    let system = system
        .and_then(|system| system.into_string().ok())
        .filter(|system| !system.is_empty());
    let mut dirs: Vec<PathBuf> = system
        .as_deref()
        .unwrap_or("/etc/xdg")
        .split(':')
        .filter(|dir| !dir.is_empty())
        .map(|dir| Path::new(dir).join("kotodama"))
        .collect();
    dirs.reverse();
    dirs.push(config_home.join("kotodama"));
    dirs
}

/// What the Daemon's merged config says of one key of `selected_text`.
#[derive(Debug, Clone, PartialEq)]
pub enum Merged<T> {
    /// No folders, or a file that can't be read or isn't TOML: the Daemon then keeps the config it
    /// had, which the files no longer say.
    Unknown,
    /// No file sets it.
    Unset,
    /// The value, and the file the Daemon takes it from.
    Set { value: T, file: PathBuf },
}

/// Whether the Daemon leaves the Selected text on, reading the `*.toml` files of `dirs` as
/// [`read_merged_key`] does. [`DEFAULT_ENABLED`] where no file sets `enabled` to true or false.
///
/// None when the reading is [`Merged::Unknown`].
pub fn read_merged(dirs: &[PathBuf]) -> Option<bool> {
    match read_merged_key(dirs, ENABLED) {
        Merged::Unknown => None,
        Merged::Unset => Some(DEFAULT_ENABLED),
        Merged::Set { value, .. } => Some(value.as_bool().unwrap_or(DEFAULT_ENABLED)),
    }
}

/// The limit the Daemon reads from the `*.toml` files of `dirs`, and the file that sets it, as
/// [`read_merged_key`] reads it; unset where the merged `fresh_seconds` is no whole number from 1,
/// which the Daemon takes as no limit.
pub fn read_merged_limit(dirs: &[PathBuf]) -> Merged<i64> {
    match read_merged_key(dirs, FRESH_SECONDS) {
        Merged::Unknown => Merged::Unknown,
        Merged::Unset => Merged::Unset,
        Merged::Set { value, file } => match value
            .as_integer()
            .filter(|seconds| FRESH_SECONDS_RANGE.contains(seconds))
        {
            Some(value) => Merged::Set { value, file },
            None => Merged::Unset,
        },
    }
}

/// The value of `key` in `selected_text` as the Daemon merges the `*.toml` files of `dirs`, and the
/// file it came from: folder by folder, each folder's files by name, a later `selected_text` table
/// merged over an earlier one key by key, anything else replacing it whole.
fn read_merged_key(dirs: &[PathBuf], key: &str) -> Merged<Value> {
    if dirs.is_empty() {
        return Merged::Unknown;
    }
    let mut merged = Merged::Unset;
    for dir in dirs {
        let Ok(files) = config_files(dir) else {
            return Merged::Unknown;
        };
        for path in files {
            let Some(doc) = fs::read_to_string(&path)
                .ok()
                .and_then(|text| text.parse::<DocumentMut>().ok())
            else {
                return Merged::Unknown;
            };
            if let Some(item) = doc.get(TABLE) {
                merged = match item.as_table_like() {
                    Some(table) => match table.get(key).and_then(Item::as_value) {
                        Some(value) => Merged::Set {
                            value: value.clone(),
                            file: path,
                        },
                        None if table.contains_key(key) => Merged::Unset,
                        None => merged,
                    },
                    None => Merged::Unset,
                };
            }
        }
    }
    merged
}

/// The `*.toml` files in `dir` by name, as the Daemon reads them; none without the folder.
///
/// # Errors
///
/// When the folder is there and can't be listed.
fn config_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err),
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "toml") && path.is_file())
        .collect();
    files.sort();
    Ok(files)
}

/// Whether `doc` leaves the Selected text on, as [`read_enabled`].
fn enabled(doc: &DocumentMut) -> bool {
    doc.get(TABLE)
        .and_then(Item::as_table_like)
        .and_then(|table| table.get(ENABLED))
        .and_then(Item::as_bool)
        .unwrap_or(DEFAULT_ENABLED)
}

/// Sets `enabled` in the file at `path` to `on`, making the file or the table when it is new.
///
/// # Errors
///
/// As [`read_enabled`], when `selected_text` is there and isn't a table, and when the file
/// can't be written.
pub fn set_enabled(path: &Path, on: bool) -> Result<(), SettingError> {
    set(path, ENABLED, Value::from(on))
}

/// Sets `fresh_seconds` in the file at `path` to `seconds`, as [`set_enabled`] does `enabled`;
/// `seconds` is within [`FRESH_SECONDS_RANGE`].
///
/// # Errors
///
/// As [`set_enabled`].
pub fn set_fresh_seconds(path: &Path, seconds: i64) -> Result<(), SettingError> {
    set(path, FRESH_SECONDS, Value::from(seconds))
}

/// Takes `fresh_seconds` out of the file at `path`, so this file sets no limit. Only the key's
/// line goes, with a comment at its end; every other byte stays, the table and the comments around
/// it included, as [`set_enabled`] never takes a table out either. In an inline table the key goes
/// and the table is laid out again. Nothing is written when the file sets no limit.
///
/// # Errors
///
/// As [`read_enabled`], when `selected_text` is there and isn't a table, and when the file
/// can't be written.
pub fn unset_fresh_seconds(path: &Path) -> Result<(), SettingError> {
    let text = read(path)?;
    let doc = Document::parse(text.as_str()).map_err(SettingError::Toml)?;
    let Some(item) = doc.get(TABLE) else {
        return Ok(());
    };
    let table = item.as_table_like().ok_or(SettingError::NotATable)?;
    let Some((key, value)) = table.get_key_value(FRESH_SECONDS) else {
        return Ok(());
    };
    let line = key
        .span()
        .zip(value.span())
        .and_then(|(key, value)| line_of(&text, key.start, value.end));
    let Some(line) = line.filter(|_| !item.is_inline_table()) else {
        return unset_in_document(path, doc.into_mut());
    };
    let mut kept = text;
    kept.replace_range(line, "");
    replace(&followed(path), &kept).map_err(SettingError::Write)
}

/// The bytes of `text` a key from `start` to its value's `end` takes up when it is alone on its
/// line: from the line's start through its line break, or, on a last line with none, from the line
/// break before it. None when anything but a dotted path is before the key on its line.
fn line_of(text: &str, start: usize, end: usize) -> Option<Range<usize>> {
    let line_start = text[..start].rfind('\n').map_or(0, |at| at + 1);
    let before = &text[line_start..start];
    if before.contains(['=', '{', ',', '[']) {
        return None;
    }
    if let Some(at) = text[end..].find('\n') {
        return Some(line_start..end + at + 1);
    }
    let head = &text[..line_start];
    let line_break = if head.ends_with("\r\n") {
        2
    } else {
        usize::from(head.ends_with('\n'))
    };
    Some(line_start - line_break..text.len())
}

/// Takes `fresh_seconds` out of `doc` where its line can't be cut out alone, as in an inline table,
/// laid out again then.
fn unset_in_document(path: &Path, mut doc: DocumentMut) -> Result<(), SettingError> {
    if let Some(table) = doc.get_mut(TABLE).and_then(Item::as_table_like_mut) {
        table.remove(FRESH_SECONDS);
    }
    if let Some(inline) = doc.get_mut(TABLE).and_then(Item::as_inline_table_mut) {
        inline.fmt();
    }
    save(path, &doc)
}

fn set(path: &Path, key: &str, value: Value) -> Result<(), SettingError> {
    let mut doc = document(path)?;
    if !doc.contains_key(TABLE) {
        insert_table(&mut doc);
    }
    let table = doc
        .get_mut(TABLE)
        .and_then(Item::as_table_like_mut)
        .ok_or(SettingError::NotATable)?;
    if let Some(written) = table.get_mut(key).and_then(Item::as_value_mut) {
        // The value is replaced in place, so a comment after it stays on its line.
        let decor = written.decor().clone();
        *written = value;
        *written.decor_mut() = decor;
    } else {
        table.insert(key, Item::Value(value));
        // A key added to an inline table takes the spacing after the last value, ` , `; laid out
        // again, the table reads as one written by hand.
        if let Some(inline) = doc.get_mut(TABLE).and_then(Item::as_inline_table_mut) {
            inline.fmt();
        }
    }
    save(path, &doc)
}

/// Adds an empty `[selected_text]` at the end of `doc`, below the comments there, which are the
/// document's trailing text until a table takes them as its own: the file KubaOS seeds is all
/// comments.
fn insert_table(doc: &mut DocumentMut) {
    let mut table = Table::new();
    let trailing = doc.trailing().as_str().unwrap_or_default().to_owned();
    if !trailing.trim().is_empty() {
        table.decor_mut().set_prefix(trailing + "\n");
        doc.set_trailing("");
    } else if !doc.is_empty() {
        table.decor_mut().set_prefix("\n");
    }
    doc.insert(TABLE, Item::Table(table));
}

/// The file as a document to edit, empty when missing.
fn document(path: &Path) -> Result<DocumentMut, SettingError> {
    read(path)?.parse().map_err(SettingError::Toml)
}

/// The file's text, empty when missing.
fn read(path: &Path) -> Result<String, SettingError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(err) => Err(SettingError::Read(err)),
    }
}

/// Writes `doc` over the file at `path` through a temporary file and a rename, so the Daemon
/// never reads half a file. A link at `path` stays a link, even one that points nowhere yet: the
/// file it points to is the one written.
fn save(path: &Path, doc: &DocumentMut) -> Result<(), SettingError> {
    replace(&followed(path), &doc.to_string()).map_err(SettingError::Write)
}

/// The most links followed, as Linux follows at most 40 in a path (`MAXSYMLINKS`).
const MAX_LINKS: usize = 40;

/// The file a write at `path` lands in: `path`, or the end of the links there, which may not
/// exist yet.
fn followed(path: &Path) -> PathBuf {
    let mut path = path.to_path_buf();
    for _ in 0..MAX_LINKS {
        let Ok(target) = fs::read_link(&path) else {
            break;
        };
        // An absolute target replaces the whole path in `join`; a relative one is beside the link.
        path = path.parent().map_or_else(|| target.clone(), |dir| dir.join(&target));
    }
    path
}

/// Replaces the file `target` with `text`, through a temporary file beside it that takes the
/// replaced file's mode, so a file the user kept private stays so. The temporary file never
/// outlives a failure.
fn replace(target: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir)?;
    }
    // Not `*.toml`: the Daemon merges every one in the folder, and never reads this one.
    let tmp = target.with_extension("toml.new");
    let mode = fs::metadata(target).ok().map(|metadata| metadata.permissions());
    let written = fs::write(&tmp, text)
        .and_then(|()| mode.map_or(Ok(()), |mode| fs::set_permissions(&tmp, mode)))
        .and_then(|()| fs::rename(&tmp, target));
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written
}

#[cfg(test)]
mod tests;
