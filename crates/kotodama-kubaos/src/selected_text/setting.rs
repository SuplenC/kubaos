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
use std::iter;
use std::ops::RangeFrom;
use std::path::Path;
use std::path::PathBuf;

use kubaos_user_layer::App;
use toml_edit::Decor;
use toml_edit::DocumentMut;
use toml_edit::Item;
use toml_edit::RawString;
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

/// Whether the Daemon leaves the Selected text on, reading the `*.toml` files of `dirs` as it
/// does: folder by folder, each folder's files by name, a later `selected_text` table merged over
/// an earlier one key by key, anything else replacing it whole. [`DEFAULT_ENABLED`] where no file
/// sets `enabled` to true or false.
///
/// None without folders, and when a file can't be read or isn't TOML: the Daemon then keeps the
/// config it had, which the files no longer say.
pub fn read_merged(dirs: &[PathBuf]) -> Option<bool> {
    if dirs.is_empty() {
        return None;
    }
    let mut enabled = None;
    for dir in dirs {
        for path in config_files(dir).ok()? {
            let doc: DocumentMut = fs::read_to_string(path).ok()?.parse().ok()?;
            if let Some(item) = doc.get(TABLE) {
                enabled = match item.as_table_like() {
                    Some(table) => table.get(ENABLED).map(Item::as_bool).or(enabled),
                    None => None,
                };
            }
        }
    }
    Some(enabled.flatten().unwrap_or(DEFAULT_ENABLED))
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

/// Takes `fresh_seconds` out of the file at `path`, so this file sets no limit. A table that is
/// left empty goes too, as [`insert_table`] would have added it, unless comments above it would go
/// with it. Nothing is written when the file sets no limit.
///
/// # Errors
///
/// As [`read_enabled`], when `selected_text` is there and isn't a table, and when the file
/// can't be written.
pub fn unset_fresh_seconds(path: &Path) -> Result<(), SettingError> {
    let mut doc = document(path)?;
    let Some(item) = doc.get_mut(TABLE) else {
        return Ok(());
    };
    let table = item.as_table_like_mut().ok_or(SettingError::NotATable)?;
    if table.remove(FRESH_SECONDS).is_none() {
        return Ok(());
    }
    if table.is_empty() {
        remove_empty_table(&mut doc);
    } else if let Some(inline) = doc.get_mut(TABLE).and_then(Item::as_inline_table_mut) {
        inline.fmt();
    }
    save(path, &doc)
}

/// Takes the empty `selected_text` out of `doc`. Comments above a table written last go back to
/// the end of the document, where [`insert_table`] took them from; an empty table with comments
/// above it anywhere else stays, so they stay where the user wrote them.
fn remove_empty_table(doc: &mut DocumentMut) {
    let last = last_position(doc.as_table());
    let (comments, at_end) = match doc.get(TABLE) {
        Some(Item::Table(table)) if !table.is_dotted() => (comments_of(table.decor()), table.position() >= last),
        Some(Item::Value(_)) => (doc.key(TABLE).and_then(|key| comments_of(key.leaf_decor())), false),
        _ => (None, true),
    };
    match comments {
        None => {}
        Some(comments) if at_end => {
            let comments = comments.strip_suffix('\n').unwrap_or(&comments);
            let trailing = doc.trailing().as_str().unwrap_or_default();
            let trailing = format!("{comments}{trailing}");
            doc.set_trailing(trailing);
        }
        Some(_) => return,
    }
    doc.remove(TABLE);
    if doc.to_string().starts_with('\n') {
        trim_first_table(doc.as_table_mut());
    }
}

/// Takes the blank lines off the top of the table written first in `root`, which a removed table
/// above it had below itself.
fn trim_first_table(root: &mut Table) {
    let Some(first) = tables(root).into_iter().filter_map(Table::position).min() else {
        return;
    };
    visit_tables(root, &mut |table| {
        if table.position() == Some(first) {
            let prefix = prefix_text(table.decor()).trim_start_matches('\n').to_owned();
            table.decor_mut().set_prefix(prefix);
        }
    });
}

fn prefix_text(decor: &Decor) -> &str {
    decor.prefix().and_then(RawString::as_str).unwrap_or_default()
}

/// The tables in `table`, at any depth.
fn tables(table: &Table) -> Vec<&Table> {
    table
        .iter()
        .flat_map(|(_, item)| match item {
            Item::Table(table) => vec![table],
            Item::ArrayOfTables(tables) => tables.iter().collect(),
            _ => Vec::new(),
        })
        .flat_map(|table| iter::once(table).chain(tables(table)))
        .collect()
}

/// Calls `visit` on each table in `table`, at any depth.
fn visit_tables(table: &mut Table, visit: &mut impl FnMut(&mut Table)) {
    for (_, item) in table.iter_mut() {
        match item {
            Item::Table(table) => {
                visit(table);
                visit_tables(table, visit);
            }
            Item::ArrayOfTables(array) => {
                for table in array.iter_mut() {
                    visit(table);
                    visit_tables(table, visit);
                }
            }
            _ => {}
        }
    }
}

/// The text written before an item, when it holds a comment.
fn comments_of(decor: &Decor) -> Option<String> {
    Some(prefix_text(decor))
        .filter(|prefix| prefix.lines().any(|line| line.trim_start().starts_with('#')))
        .map(str::to_owned)
}

/// The position of the table written last in `table`, at any depth.
fn last_position(table: &Table) -> Option<isize> {
    tables(table).into_iter().filter_map(Table::position).max()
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
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(SettingError::Read(err)),
    };
    text.parse().map_err(SettingError::Toml)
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
