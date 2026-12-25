use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Distinguishes folders from supported text/Markdown files in the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Directory,
    File,
}

/// A single node in the lazily loaded workspace folder tree.
#[derive(Clone, Debug)]
pub struct TreeNode {
    pub name: String,
    pub path: PathBuf,
    pub kind: EntryKind,
    pub expanded: bool,
    /// `None` means this directory's contents have not been read from disk yet.
    pub children: Option<Vec<TreeNode>>,
}

impl TreeNode {
    pub fn is_dir(&self) -> bool {
        self.kind == EntryKind::Directory
    }
}

/// Holds the open root folder and manages lazy loading, expansion, and refresh.
#[derive(Clone, Debug)]
pub struct Workspace {
    root: TreeNode,
}

impl Workspace {
    /// Opens `root_path` and loads only its immediate children.
    pub fn open(root_path: PathBuf) -> Result<Self, String> {
        let name = root_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| root_path.display().to_string());

        let children = read_dir_sorted(&root_path)?;
        Ok(Self {
            root: TreeNode {
                name,
                path: root_path,
                kind: EntryKind::Directory,
                expanded: true,
                children: Some(children),
            },
        })
    }

    pub fn root(&self) -> &TreeNode {
        &self.root
    }

    pub fn root_path(&self) -> &Path {
        &self.root.path
    }

    /// Toggles a directory's expanded state, reading its children from disk
    /// only the first time it is expanded.
    pub fn toggle_dir(&mut self, target: &Path) -> Result<(), String> {
        toggle_node(&mut self.root, target)
    }

    /// Re-reads the workspace root and every currently expanded subdirectory.
    pub fn refresh(&mut self) -> Result<(), String> {
        let mut expanded_paths = HashSet::new();
        collect_expanded(&self.root, &mut expanded_paths);

        let mut children = read_dir_sorted(&self.root.path)?;
        for child in &mut children {
            restore_expanded(child, &expanded_paths)?;
        }

        self.root.expanded = true;
        self.root.children = Some(children);
        Ok(())
    }

    /// Collapses every subfolder while keeping the root folder expanded.
    pub fn collapse_all(&mut self) {
        if let Some(children) = self.root.children.as_mut() {
            for child in children {
                collapse_recursive(child);
            }
        }
    }
}

/// Returns `true` for `.md`, `.markdown`, and `.txt` files (case-insensitive).
pub fn is_supported_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            ext.eq_ignore_ascii_case("md")
                || ext.eq_ignore_ascii_case("markdown")
                || ext.eq_ignore_ascii_case("txt")
        })
}

/// Returns `true` for directories that should be hidden in the folder tree.
pub fn should_skip_dir(name: &str) -> bool {
    name.starts_with('.') || name == "target" || name == "node_modules"
}

/// Reads a single directory level, filtering entries and sorting folders first,
/// then files, both alphabetically (case-insensitive).
pub fn read_dir_sorted(dir: &Path) -> Result<Vec<TreeNode>, String> {
    let entries = fs::read_dir(dir)
        .map_err(|err| format!("Could not read folder \"{}\".\n\n{err}", dir.display()))?;

    let mut nodes = Vec::new();
    for entry_result in entries {
        let entry = match entry_result {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();

        if file_type.is_dir() {
            if should_skip_dir(&name) {
                continue;
            }
            nodes.push(TreeNode {
                name,
                path,
                kind: EntryKind::Directory,
                expanded: false,
                children: None,
            });
        } else if file_type.is_file() && is_supported_file(&path) {
            nodes.push(TreeNode {
                name,
                path,
                kind: EntryKind::File,
                expanded: false,
                children: None,
            });
        }
    }

    nodes.sort_by(|a, b| {
        let kind_ord = (a.kind != EntryKind::Directory).cmp(&(b.kind != EntryKind::Directory));
        kind_ord
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });

    Ok(nodes)
}

fn toggle_node(node: &mut TreeNode, target: &Path) -> Result<(), String> {
    if !node.is_dir() {
        return Ok(());
    }

    if node.path == target {
        if node.expanded {
            node.expanded = false;
        } else {
            if node.children.is_none() {
                node.children = Some(read_dir_sorted(&node.path)?);
            }
            node.expanded = true;
        }
        return Ok(());
    }

    if node.expanded
        && let Some(children) = node.children.as_mut()
    {
        for child in children {
            if target.starts_with(&child.path) {
                return toggle_node(child, target);
            }
        }
    }

    Ok(())
}

fn collect_expanded(node: &TreeNode, out: &mut HashSet<PathBuf>) {
    if node.is_dir() && node.expanded {
        out.insert(node.path.clone());
        if let Some(children) = node.children.as_ref() {
            for child in children {
                collect_expanded(child, out);
            }
        }
    }
}

fn restore_expanded(node: &mut TreeNode, expanded: &HashSet<PathBuf>) -> Result<(), String> {
    if node.is_dir()
        && expanded.contains(&node.path)
        && let Ok(mut children) = read_dir_sorted(&node.path)
    {
        for child in &mut children {
            restore_expanded(child, expanded)?;
        }
        node.expanded = true;
        node.children = Some(children);
    }
    Ok(())
}

fn collapse_recursive(node: &mut TreeNode) {
    if node.is_dir() {
        node.expanded = false;
        if let Some(children) = node.children.as_mut() {
            for child in children {
                collapse_recursive(child);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn make_temp_dir(label: &str) -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("writelet-ws-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn filters_files_and_ignored_dirs_and_sorts_folders_first() {
        let root = make_temp_dir("filter-sort");
        fs::create_dir(root.join("zeta")).unwrap();
        fs::create_dir(root.join("Alpha")).unwrap();
        fs::create_dir(root.join(".git")).unwrap();
        fs::create_dir(root.join("target")).unwrap();
        fs::create_dir(root.join("node_modules")).unwrap();
        fs::write(root.join("readme.MD"), "").unwrap();
        fs::write(root.join("alpha.txt"), "").unwrap();
        fs::write(root.join("guide.markdown"), "").unwrap();
        fs::write(root.join("ignore.rs"), "").unwrap();
        fs::write(root.join("image.png"), "").unwrap();

        let ws = Workspace::open(root.clone()).unwrap();
        let entries: Vec<(&str, EntryKind)> = ws
            .root()
            .children
            .as_ref()
            .unwrap()
            .iter()
            .map(|n| (n.name.as_str(), n.kind))
            .collect();

        assert_eq!(
            entries,
            vec![
                ("Alpha", EntryKind::Directory),
                ("zeta", EntryKind::Directory),
                ("alpha.txt", EntryKind::File),
                ("guide.markdown", EntryKind::File),
                ("readme.MD", EntryKind::File),
            ]
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn lazy_loads_subfolders_on_expand_and_preserves_expanded_on_refresh() {
        let root = make_temp_dir("lazy");
        let sub = root.join("notes");
        fs::create_dir(&sub).unwrap();
        fs::write(sub.join("one.md"), "hello").unwrap();

        let mut ws = Workspace::open(root.clone()).unwrap();
        let notes_node = &ws.root().children.as_ref().unwrap()[0];
        assert!(!notes_node.expanded);
        assert!(notes_node.children.is_none());

        ws.toggle_dir(&sub).unwrap();
        let notes_node = &ws.root().children.as_ref().unwrap()[0];
        assert!(notes_node.expanded);
        assert_eq!(notes_node.children.as_ref().unwrap().len(), 1);

        // Add a new file and refresh; expanded folder should remain open with new file.
        fs::write(sub.join("two.md"), "world").unwrap();
        ws.refresh().unwrap();
        let notes_node = &ws.root().children.as_ref().unwrap()[0];
        assert!(notes_node.expanded);
        assert_eq!(notes_node.children.as_ref().unwrap().len(), 2);

        // Collapse all closes subfolders while keeping root open.
        ws.collapse_all();
        assert!(ws.root().expanded);
        assert!(!ws.root().children.as_ref().unwrap()[0].expanded);

        let _ = fs::remove_dir_all(&root);
    }
}
