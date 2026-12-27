//! Finding files: through the index Windows already keeps, and by looking into the user's own folders, because that index
//! may be off, unfinished, or not cover them. Nothing is indexed here.
use smooth_core::search::{fold, score};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Storage::Search::*;
use windows::Storage::*;
use windows::Win32::UI::Shell::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub name: String,
    pub path: String,
    pub folder: bool,
}

/// Files and folders under the user's profile whose name contains every word of `query`.
pub fn search(query: &str, max: usize) -> Result<Vec<Hit>> {
    let Some((home, names)) = home().zip(names(query)) else { return Ok(vec![]) };
    find(&home, &names, max)
}
/// The same everywhere else, for those who let Windows index more than their own folders. A disk it does not index has
/// nothing to say, and says so at once.
pub fn elsewhere(query: &str, max: usize) -> Vec<Hit> {
    let Some((home, names)) = home().zip(names(query)) else { return vec![] };
    let filter = format!("{names} AND NOT System.ItemPathDisplay:~<\"{home}\\\"");
    let mut out = vec![];
    for disk in crate::stats::fixed() {
        if out.len() < max {
            out.extend(find(&format!("{disk}:\\"), &filter, max - out.len()).unwrap_or_default());
        }
    }
    out
}

/// How long to look, and at how much. Whoever has more than that is served by the index.
const TIME: Duration = Duration::from_millis(1500);
const ENTRIES: usize = 200_000;
/// Folders full of files nobody has named, which would only take the time from the others.
const SKIP: [&str; 5] = ["node_modules", "target", "__pycache__", "venv", "AppData"];

/// The folders people keep their things in, wherever they were moved to.
fn places() -> Vec<PathBuf> {
    let ids = [&FOLDERID_Desktop, &FOLDERID_Downloads, &FOLDERID_Documents, &FOLDERID_Pictures, &FOLDERID_Music, &FOLDERID_Videos, &FOLDERID_SkyDrive];
    let mut v: Vec<PathBuf> = vec![];
    for dir in ids.into_iter().filter_map(crate::apps::known_dir) {
        // A share that sleeps would hold up the rest.
        if !dir.to_string_lossy().starts_with(r"\\") && !v.contains(&dir) {
            v.push(dir);
        }
    }
    v
}
/// What the names in the user's own folders say, best first. `go` says whether anybody still wants to know.
pub fn look(query: &str, max: usize, go: impl Fn() -> bool) -> Vec<Hit> {
    walk(places(), query, max, go)
}
/// Level by level, so that what lies near the top is found before the time is up.
fn walk(places: Vec<PathBuf>, query: &str, max: usize, go: impl Fn() -> bool) -> Vec<Hit> {
    use std::os::windows::fs::MetadataExt;
    const HIDDEN: u32 = 2 | 4;
    let since = Instant::now();
    let words: Vec<String> = query.split_whitespace().map(|w| w.chars().map(fold).collect()).collect();
    if words.is_empty() {
        return vec![];
    }
    let roots = places.clone();
    let mut dirs: VecDeque<PathBuf> = places.into();
    let mut seen = 0;
    let mut out: Vec<(i32, Hit)> = vec![];
    'all: while let Some(dir) = dirs.pop_front() {
        for f in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            seen += 1;
            if seen > ENTRIES || since.elapsed() > TIME || !go() {
                break 'all;
            }
            let name = f.file_name().to_string_lossy().into_owned();
            // On Windows both are known from the listing, so no file is opened or fetched from a cloud.
            let (Ok(kind), Ok(meta)) = (f.file_type(), f.metadata()) else { continue };
            if name.starts_with('.') || meta.file_attributes() & HIDDEN != 0 {
                continue;
            }
            let low: String = name.chars().map(fold).collect();
            if words.iter().all(|w| low.contains(w.as_str())) {
                if let Some(s) = score(query, &name) {
                    out.push((s, Hit { name: name.clone(), path: f.path().to_string_lossy().into_owned(), folder: kind.is_dir() }));
                }
            }
            // A link may lead round in a circle.
            if kind.is_dir() && !kind.is_symlink() && !SKIP.contains(&name.as_str()) && !roots.contains(&f.path()) {
                dirs.push_back(f.path());
            }
        }
    }
    out.sort_by_key(|h| std::cmp::Reverse(h.0));
    out.truncate(max);
    out.into_iter().map(|h| h.1).collect()
}
/// Add what is not there yet. Windows does not tell large letters from small ones.
pub fn join(to: &mut Vec<Hit>, more: Vec<Hit>) {
    for h in more {
        if !to.iter().any(|t| t.path.eq_ignore_ascii_case(&h.path)) {
            to.push(h);
        }
    }
}

/// What programs keep for themselves, and shortcuts to apps, which are found as apps.
const OF_NO_USE: [&str; 2] = [r"\AppData\", r"\Start Menu\"];

fn home() -> Option<String> {
    std::env::var("USERPROFILE").ok().filter(|h| !h.is_empty())
}
/// The question to the index: every word somewhere in the name.
fn names(query: &str) -> Option<String> {
    let words: Vec<String> = query.split_whitespace().map(|w| w.replace(['"', '*', '(', ')', ':'], "")).filter(|w| !w.is_empty()).collect();
    (!words.is_empty()).then(|| words.iter().map(|w| format!("System.FileName:~=\"{w}\"")).collect::<Vec<_>>().join(" AND "))
}
fn find(dir: &str, filter: &str, max: usize) -> Result<Vec<Hit>> {
    let o = QueryOptions::new()?;
    o.SetFolderDepth(FolderDepth::Deep)?;
    o.SetIndexerOption(IndexerOption::OnlyUseIndexer)?;
    o.SetUserSearchFilter(&HSTRING::from(filter))?;
    let sort = o.SortOrder()?;
    sort.Clear()?;
    sort.Append(&SortEntry { PropertyName: h!("System.DateModified").clone(), AscendingOrder: false })?;
    let dir = StorageFolder::GetFolderFromPathAsync(&HSTRING::from(dir))?.join()?;
    let items = dir.CreateItemQueryWithOptions(&o)?.GetItemsAsync(0, max as u32)?.join()?;
    Ok(items
        .into_iter()
        .filter_map(|i| Some(Hit { name: i.Name().ok()?.to_string(), path: i.Path().ok()?.to_string(), folder: i.IsOfType(StorageItemTypes::Folder).unwrap_or(false) }))
        .filter(|h| !h.path.is_empty() && !OF_NO_USE.iter().any(|p| h.path.contains(p)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn looks_without_an_index() {
        let dir = std::env::temp_dir().join(format!("smooth-files-{}", std::process::id()));
        for d in ["Trips/2026", "node_modules/plan"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        for f in ["Trips/2026/Trip plan.pdf", "explanation.txt", "Příklad.docx", "node_modules/plan/plan.js", ".plan"] {
            std::fs::write(dir.join(f), "").unwrap();
        }
        let find = |q: &str, max| walk(vec![dir.clone()], q, max, || true).into_iter().map(|h| h.name).collect::<Vec<_>>();
        // The beginning of a word is worth more than its middle, however deep the file is.
        assert_eq!(find("plan", 8), ["Trip plan.pdf", "explanation.txt"]);
        assert_eq!(find("plan", 1), ["Trip plan.pdf"]);
        assert_eq!(find("PLAN trip", 8), ["Trip plan.pdf"]);
        assert_eq!(find("priklad", 8), ["Příklad.docx"]);
        assert!(find("zzzz", 8).is_empty() && find(" ", 8).is_empty());
        assert!(walk(vec![dir.clone()], "trips", 8, || true)[0].folder);
        assert!(walk(vec![dir.clone()], "plan", 8, || false).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn nothing_is_listed_twice() {
        let hit = |p: &str| Hit { name: "a".into(), path: p.into(), folder: false };
        let mut v = vec![hit(r"C:\A.txt")];
        join(&mut v, vec![hit(r"c:\a.TXT"), hit(r"C:\b.txt")]);
        assert_eq!(v, [hit(r"C:\A.txt"), hit(r"C:\b.txt")]);
    }
}
