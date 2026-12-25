//! Filesystem reads and view state. Nothing in this module depends on a GPUI window.
use std::{
    fs::{self, File, Metadata},
    io::{self, Read},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Category {
    #[default]
    All,
    Folders,
    Documents,
    Images,
    Media,
    Archives,
    Other,
}

impl Category {
    pub const GROUPS: [Self; 6] = [
        Self::Folders,
        Self::Documents,
        Self::Images,
        Self::Media,
        Self::Archives,
        Self::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All items",
            Self::Folders => "Folders",
            Self::Documents => "Documents",
            Self::Images => "Images",
            Self::Media => "Audio & video",
            Self::Archives => "Archives",
            Self::Other => "Other",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Order {
    #[default]
    Name,
    Reverse,
    Newest,
    Oldest,
    Largest,
    Smallest,
}

impl Order {
    pub const ALL: [(Self, &'static str); 6] = [
        (Self::Name, "Name A–Z"),
        (Self::Reverse, "Name Z–A"),
        (Self::Newest, "Newest"),
        (Self::Oldest, "Oldest"),
        (Self::Largest, "Largest"),
        (Self::Smallest, "Smallest"),
    ];
}

#[derive(Debug)]
pub struct History {
    pub root: PathBuf,
    pub current: PathBuf,
    pub back: Vec<PathBuf>,
    pub forward: Vec<PathBuf>,
}

impl History {
    pub fn new(root: PathBuf) -> Self {
        Self {
            current: root.clone(),
            root,
            back: vec![],
            forward: vec![],
        }
    }

    // Only paths returned by enumeration or a breadcrumb can be visited.
    pub fn visit(&mut self, target: PathBuf) {
        if target != self.current && target.starts_with(&self.root) {
            self.back.push(std::mem::replace(&mut self.current, target));
            self.forward.clear();
        }
    }

    pub fn step(&mut self, forward: bool) -> bool {
        let (from, to) = if forward {
            (&mut self.forward, &mut self.back)
        } else {
            (&mut self.back, &mut self.forward)
        };
        if let Some(next) = from.pop() {
            to.push(std::mem::replace(&mut self.current, next));
            true
        } else {
            false
        }
    }

    pub fn parent(&self) -> Option<&Path> {
        self.current.parent().filter(|p| p.starts_with(&self.root))
    }
}

#[derive(Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub group: Category,
    pub size: Option<u64>,
    pub modified: Option<SystemTime>,
    pub kind: String,
    pub can_preview: bool,
    hidden: bool,
    folded: String,
}

fn classify(ext: &str) -> (Category, bool) {
    use Category::*;
    match ext {
        "jpg" | "jpeg" | "png" | "bmp" | "gif" | "webp" | "avif" | "tif" | "tiff" | "heic"
        | "svg" => (Images, false),
        "wav" | "mp3" | "m4a" | "flac" | "ogg" | "aac" | "mp4" | "mov" | "avi" | "mkv" | "webm" => {
            (Media, false)
        }
        "zip" | "tar" | "gz" | "xz" | "7z" | "rar" | "bz2" | "tgz" => (Archives, false),
        "pdf" | "doc" | "docx" | "rtf" | "xls" | "xlsx" | "odt" | "ods" | "ppt" | "pptx" => {
            (Documents, false)
        }
        "txt" | "md" | "csv" | "tsv" | "log" | "json" | "toml" | "yaml" | "yml" | "xml"
        | "html" | "css" | "rs" | "js" | "py" => (Documents, true),
        _ => (Other, false),
    }
}

fn is_link(info: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Includes junctions and other reparse points.
        info.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    info.is_symlink()
}

fn hidden(name: &str, _info: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if _info.file_attributes() & 0x2 != 0 {
            return true;
        }
    }
    name.starts_with('.')
}

impl Entry {
    fn new(path: PathBuf, info: &Metadata) -> Self {
        let name = basename(&path);
        let ext = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        let link = is_link(info);
        let file = !link && info.is_file();
        let (group, can_preview, kind) = if link {
            (Category::Other, false, "Link".into())
        } else if info.is_dir() {
            (Category::Folders, false, "Folder".into())
        } else if file {
            let (group, text) = classify(&ext);
            let kind = if ext.is_empty() {
                "File".into()
            } else {
                format!("{} file", ext.to_uppercase())
            };
            (group, text, kind)
        } else {
            (Category::Other, false, "Special item".into())
        };
        Self {
            hidden: hidden(&name, info),
            folded: name.to_lowercase(),
            path,
            name,
            group,
            size: file.then_some(info.len()),
            modified: info.modified().ok(),
            kind,
            can_preview,
        }
    }
}

pub fn basename(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

pub fn bytes(n: u64) -> String {
    let mut value = n as f64;
    for unit in ["B", "KB", "MB", "GB", "TB", "PB", "EB"] {
        if value < 1000. {
            return if unit == "B" {
                format!("{n} B")
            } else {
                format!("{value:.1} {unit}")
            };
        }
        value /= 1000.;
    }
    unreachable!()
}

/// Gregorian date in UTC. Shift the epoch to March, putting leap days at the end of a year.
pub fn date(time: SystemTime) -> String {
    let days = match time.duration_since(UNIX_EPOCH) {
        Ok(d) => (d.as_secs() / 86_400) as i64,
        Err(e) => -(e.duration().as_nanos().div_ceil(86_400_000_000_000) as i64),
    };
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let d = z.rem_euclid(146_097);
    let y = (d - d / 1460 + d / 36_524 - d / 146_096) / 365;
    let day = d - (365 * y + y / 4 - y / 100);
    let month = (5 * day + 2) / 153;
    let year = era * 400 + y + i64::from(month >= 10);
    let name = [
        "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec", "Jan", "Feb",
    ][month as usize];
    format!("{name} {}, {year}", day - (153 * month + 2) / 5 + 1)
}

#[derive(Default)]
pub struct Listing {
    entries: Vec<Entry>,
    pub skipped: usize,
    sorted: Option<Order>,
}

impl Listing {
    fn sort(&mut self, order: Order) {
        if self.sorted == Some(order) {
            return;
        }
        self.entries.sort_unstable_by(|a, b| {
            (b.group == Category::Folders)
                .cmp(&(a.group == Category::Folders))
                .then_with(|| match order {
                    Order::Name => a.folded.cmp(&b.folded),
                    Order::Reverse => b.folded.cmp(&a.folded),
                    Order::Newest => b.modified.cmp(&a.modified),
                    Order::Oldest => a.modified.cmp(&b.modified),
                    Order::Largest => b.size.cmp(&a.size),
                    Order::Smallest => a.size.cmp(&b.size),
                })
                .then_with(|| a.folded.cmp(&b.folded))
                .then_with(|| a.path.cmp(&b.path))
        });
        self.sorted = Some(order);
    }
}

pub fn scan(path: &Path, order: Order) -> io::Result<Listing> {
    let mut listing = Listing::default();
    for result in fs::read_dir(path)? {
        // DirEntry::metadata does not follow links.
        match result.and_then(|item| Ok(Entry::new(item.path(), &item.metadata()?))) {
            Ok(item) => listing.entries.push(item),
            Err(_) => listing.skipped += 1,
        }
    }
    listing.sort(order);
    Ok(listing)
}

const PREVIEW_LIMIT: usize = 4096;

pub fn preview(path: &Path) -> io::Result<String> {
    let info = fs::symlink_metadata(path)?;
    if is_link(&info) || !info.is_file() {
        return Err(io::Error::other("Only regular files can be previewed."));
    }
    read_text(File::open(path)?)
}

fn read_text(input: impl Read) -> io::Result<String> {
    let mut raw = Vec::with_capacity(PREVIEW_LIMIT + 1);
    input.take(PREVIEW_LIMIT as u64 + 1).read_to_end(&mut raw)?;
    if raw.contains(&0) {
        return Ok("No plain text preview.".into());
    }
    let truncated = raw.len() > PREVIEW_LIMIT;
    raw.truncate(PREVIEW_LIMIT);
    let mut value = String::from_utf8_lossy(&raw)
        .replace("\r\n", "\n")
        .replace('\t', "    ");
    if truncated {
        value.push('…');
    }
    if value.is_empty() {
        value.push_str("Empty file");
    }
    Ok(value)
}

#[derive(Default)]
pub struct Directory {
    pub listing: Listing,
    pub query: String,
    pub category: Category,
    pub order: Order,
    pub show_hidden: bool,
    pub visible: Vec<usize>,
    pub selected: Option<usize>,
    pub counts: [usize; 6],
    pub total_bytes: u64,
}

impl Directory {
    pub fn item(&self, i: usize) -> &Entry {
        &self.listing.entries[self.visible[i]]
    }

    pub fn selection(&self) -> Option<&Entry> {
        self.selected.map(|i| self.item(i))
    }

    pub fn replace(&mut self, listing: Listing) {
        let selected = self.selection().map(|v| v.path.clone());
        self.listing = listing;
        self.apply_filter(selected);
    }

    pub fn rebuild(&mut self) {
        self.apply_filter(self.selection().map(|item| item.path.clone()));
    }

    fn apply_filter(&mut self, selected: Option<PathBuf>) {
        // Only a new sort order needs a sort. Search and category changes
        // use a linear pass over the existing order.
        self.listing.sort(self.order);
        self.selected = None;
        let needle = self.query.trim().to_lowercase();
        let entries = &self.listing.entries;
        self.counts = [0; 6];
        self.total_bytes = 0;
        self.visible.clear();
        for (i, item) in entries.iter().enumerate() {
            if (!self.show_hidden && item.hidden)
                || (self.category != Category::All && item.group != self.category)
                || !item.folded.contains(&needle)
            {
                continue;
            }
            self.counts[item.group as usize - 1] += 1;
            self.total_bytes = self.total_bytes.saturating_add(item.size.unwrap_or(0));
            if selected.as_ref() == Some(&item.path) {
                self.selected = Some(self.visible.len());
            }
            self.visible.push(i);
        }
    }
}
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
