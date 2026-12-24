use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Holds the active document's text, file path, dirty flag, and cached counts.
#[derive(Clone, Debug)]
pub struct Document {
    path: Option<PathBuf>,
    text: String,
    dirty: bool,
    word_count: usize,
    char_count: usize,
    revision: u64,
}

impl Document {
    /// Creates a new empty untitled document.
    pub fn new_untitled() -> Self {
        Self {
            path: None,
            text: String::new(),
            dirty: false,
            word_count: 0,
            char_count: 0,
            revision: 0,
        }
    }

    /// Opens a UTF-8 text/Markdown file from disk.
    pub fn open(path: PathBuf) -> Result<Self, String> {
        let text = fs::read_to_string(&path).map_err(|err| {
            format!(
                "Could not open \"{}\".\n\n{}",
                path.display(),
                friendly_io_error(&err)
            )
        })?;
        let (word_count, char_count) = compute_counts(&text);
        Ok(Self {
            path: Some(path),
            text,
            dirty: false,
            word_count,
            char_count,
            revision: 0,
        })
    }

    /// Saves the document to its current path using atomic write-and-rename.
    /// Returns an error if the document is untitled.
    pub fn save(&mut self) -> Result<(), String> {
        let path = self
            .path
            .clone()
            .ok_or_else(|| "No file path selected. Use Save As.".to_owned())?;
        self.save_as(path)
    }

    /// Saves the document to `path` via a temp file + sync + rename,
    /// then updates `self.path` and clears the dirty flag.
    pub fn save_as(&mut self, path: PathBuf) -> Result<(), String> {
        atomic_write(&path, &self.text).map_err(|err| {
            format!(
                "Could not save \"{}\".\n\n{}",
                path.display(),
                friendly_io_error(&err)
            )
        })?;
        self.path = Some(path);
        self.dirty = false;
        Ok(())
    }

    /// Returns the file path on disk, or `None` for an untitled document.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Returns an immutable reference to the document text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns a mutable reference to the document buffer for editing widgets.
    /// Call [`Self::mark_edited`] whenever the buffer changes.
    pub fn text_mut(&mut self) -> &mut String {
        &mut self.text
    }

    /// Returns whether the document has unsaved edits.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Cached word count (updated only when text changes).
    pub fn word_count(&self) -> usize {
        self.word_count
    }

    /// Cached Unicode scalar character count (updated only when text changes).
    pub fn char_count(&self) -> usize {
        self.char_count
    }

    /// Monotonically increasing revision bumped on every edit.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Marks the document as modified and refreshes cached counts.
    pub fn mark_edited(&mut self) {
        self.dirty = true;
        self.revision = self.revision.wrapping_add(1);
        let (words, chars) = compute_counts(&self.text);
        self.word_count = words;
        self.char_count = chars;
    }

    /// Short filename for dialogs and window title.
    pub fn file_name(&self) -> String {
        self.path
            .as_deref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled".to_owned())
    }

    /// Path string for the status bar.
    pub fn display_path(&self) -> String {
        self.path
            .as_deref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Untitled".to_owned())
    }

    /// Window title reflecting the open document and dirty state.
    pub fn window_title(&self) -> String {
        let name = self.file_name();
        if self.dirty {
            format!("{name} • — Writelet")
        } else {
            format!("{name} — Writelet")
        }
    }
}

/// Computes `(word_count, char_count)` in a single pass over `text`.
pub fn compute_counts(text: &str) -> (usize, usize) {
    let mut words = 0usize;
    let mut chars = 0usize;
    let mut in_word = false;

    for ch in text.chars() {
        chars += 1;
        if ch.is_whitespace() {
            in_word = false;
        } else if !in_word {
            in_word = true;
            words += 1;
        }
    }

    (words, chars)
}

/// Writes `content` to a temporary sibling file, flushes it with `sync_all`,
/// and atomically renames it over `target`. Cleans up the temp file on failure.
pub fn atomic_write(target: &Path, content: &str) -> io::Result<()> {
    let parent = match target.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };

    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(".writelet-{}-{seq}.tmp", std::process::id());
    let tmp_path = parent.join(tmp_name);

    let write_result = (|| -> io::Result<()> {
        let mut file = File::create(&tmp_path)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_result {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    if let Err(err) = fs::rename(&tmp_path, target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    Ok(())
}

fn friendly_io_error(err: &io::Error) -> String {
    match err.kind() {
        io::ErrorKind::NotFound => "The file could not be found.".to_owned(),
        io::ErrorKind::PermissionDenied => "Permission denied.".to_owned(),
        io::ErrorKind::InvalidData => {
            "The file is not valid UTF-8 text and cannot be opened.".to_owned()
        }
        _ => err.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_test_dir(name: &str) -> PathBuf {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("writelet-{name}-{}-{seq}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn counts_ascii_and_bangla_text() {
        assert_eq!(compute_counts(""), (0, 0));
        assert_eq!(compute_counts("   \n\t  "), (0, 7));
        assert_eq!(compute_counts("Hello Writelet"), (2, 14));
        let bangla = "আমার সোনার বাংলা";
        assert_eq!(compute_counts(bangla), (3, bangla.chars().count()));
    }

    #[test]
    fn save_as_and_open_roundtrip() {
        let dir = unique_test_dir("roundtrip");
        let path = dir.join("note.md");

        let mut doc = Document::new_untitled();
        doc.text_mut()
            .push_str("# Title\n\nবাংলা লেখা ও **Markdown**।");
        doc.mark_edited();
        assert!(doc.is_dirty());
        assert_eq!(doc.revision(), 1);

        doc.save_as(path.clone()).unwrap();
        assert!(!doc.is_dirty());
        assert_eq!(doc.path(), Some(path.as_path()));

        let reopened = Document::open(path.clone()).unwrap();
        assert_eq!(reopened.text(), doc.text());
        assert!(!reopened.is_dirty());
        assert_eq!(reopened.word_count(), doc.word_count());
        assert_eq!(reopened.char_count(), doc.char_count());

        // Overwrite existing file atomically and confirm no leftover .tmp files.
        let mut updated = reopened;
        updated.text_mut().push_str("\nMore text");
        updated.mark_edited();
        updated.save().unwrap();

        let entries: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, vec!["note.md".to_owned()]);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn open_missing_file_returns_friendly_error() {
        let dir = unique_test_dir("missing");
        let err = Document::open(dir.join("does-not-exist.md")).unwrap_err();
        assert!(err.contains("Could not open"));
        assert!(err.contains("not be found"));
        let _ = fs::remove_dir_all(&dir);
    }
}
