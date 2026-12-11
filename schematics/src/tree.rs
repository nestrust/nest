use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Debug, Clone, Default)]
pub struct Tree {
    files: BTreeMap<String, Vec<u8>>,
    deleted: BTreeSet<String>,
}

impl Tree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_from_disk(root: impl AsRef<Path>) -> Result<Self> {
        let mut tree = Self::new();
        let root = root.as_ref();
        if root.exists() {
            load_dir(root, root, &mut tree.files)?;
        }
        Ok(tree)
    }

    pub fn exists(&self, path: impl AsRef<Path>) -> bool {
        normalize_path(path.as_ref())
            .map(|path| self.files.contains_key(&path))
            .unwrap_or(false)
    }

    pub fn read(&self, path: impl AsRef<Path>) -> Option<&[u8]> {
        let path = normalize_path(path.as_ref()).ok()?;
        self.files.get(&path).map(Vec::as_slice)
    }

    pub fn read_to_string(&self, path: impl AsRef<Path>) -> Result<Option<String>> {
        let Some(contents) = self.read(path) else {
            return Ok(None);
        };
        Ok(Some(String::from_utf8(contents.to_vec())?))
    }

    pub fn create(&mut self, path: impl AsRef<Path>, contents: impl Into<Vec<u8>>) -> Result<()> {
        let path = normalize_path(path.as_ref())?;
        if self.files.contains_key(&path) {
            return Err(format!("file already exists: {path}").into());
        }
        self.deleted.remove(&path);
        self.files.insert(path, contents.into());
        Ok(())
    }

    pub fn write(&mut self, path: impl AsRef<Path>, contents: impl Into<Vec<u8>>) -> Result<()> {
        let path = normalize_path(path.as_ref())?;
        self.deleted.remove(&path);
        self.files.insert(path, contents.into());
        Ok(())
    }

    pub fn overwrite(
        &mut self,
        path: impl AsRef<Path>,
        contents: impl Into<Vec<u8>>,
    ) -> Result<()> {
        let path = normalize_path(path.as_ref())?;
        if !self.files.contains_key(&path) {
            return Err(format!("file does not exist: {path}").into());
        }
        self.files.insert(path, contents.into());
        Ok(())
    }

    pub fn delete(&mut self, path: impl AsRef<Path>) -> Result<()> {
        let path = normalize_path(path.as_ref())?;
        self.files.remove(&path);
        self.deleted.insert(path);
        Ok(())
    }

    pub fn list_files(&self) -> Vec<String> {
        self.files.keys().cloned().collect()
    }

    pub fn flush_to_disk(&mut self, root: impl AsRef<Path>) -> Result<()> {
        let root = root.as_ref();
        for path in &self.deleted {
            let disk_path = root.join(to_disk_path(path));
            match fs::remove_file(&disk_path) {
                Ok(()) => prune_empty_parents(root, disk_path.parent())?,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("failed to delete {}: {error}", disk_path.display()).into());
                }
            }
        }

        for (path, contents) in &self.files {
            let disk_path = root.join(to_disk_path(path));
            if let Some(parent) = disk_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
            }
            fs::write(&disk_path, contents)
                .map_err(|error| format!("failed to write {}: {error}", disk_path.display()))?;
        }
        self.deleted.clear();
        Ok(())
    }
}

pub fn normalize_slash_path(path: impl AsRef<Path>) -> Result<String> {
    normalize_path(path.as_ref())
}

fn load_dir(root: &Path, current: &Path, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
    for entry in fs::read_dir(current)
        .map_err(|error| format!("failed to read {}: {error}", current.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            load_dir(root, &path, files)?;
            continue;
        }
        if path.is_file() {
            let relative = path.strip_prefix(root)?;
            let key = normalize_path(relative)?;
            let contents = fs::read(&path)
                .map_err(|error| format!("failed to read {}: {error}", path.display()))?;
            files.insert(key, contents);
        }
    }
    Ok(())
}

fn normalize_path(path: &Path) -> Result<String> {
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Prefix(_) | Component::RootDir | Component::CurDir => {}
            Component::ParentDir => {
                if parts.pop().is_none() {
                    return Err(format!("path escapes tree root: {}", path.display()).into());
                }
            }
            Component::Normal(value) => {
                let value = value
                    .to_str()
                    .ok_or_else(|| format!("path is not valid UTF-8: {}", path.display()))?;
                for part in value.split(['/', '\\']).filter(|part| !part.is_empty()) {
                    match part {
                        "." => {}
                        ".." => {
                            if parts.pop().is_none() {
                                return Err(
                                    format!("path escapes tree root: {}", path.display()).into()
                                );
                            }
                        }
                        _ => parts.push(part.to_string()),
                    }
                }
            }
        }
    }
    Ok(parts.join("/"))
}

fn to_disk_path(path: &str) -> PathBuf {
    path.split('/').collect()
}

fn prune_empty_parents(root: &Path, parent: Option<&Path>) -> Result<()> {
    let Some(parent) = parent else {
        return Ok(());
    };
    if parent == root || !parent.starts_with(root) {
        return Ok(());
    }
    match fs::remove_dir(parent) {
        Ok(()) => prune_empty_parents(root, parent.parent()),
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                || error.kind() == std::io::ErrorKind::DirectoryNotEmpty =>
        {
            Ok(())
        }
        Err(error) => Err(format!("failed to remove {}: {error}", parent.display()).into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_tree_paths_to_slashes() {
        assert_eq!(
            normalize_slash_path("/src\\app/../main.ts").unwrap(),
            "src/main.ts"
        );
        assert!(normalize_slash_path("../../escape.ts").is_err());
    }

    #[test]
    fn tracks_create_overwrite_delete() {
        let mut tree = Tree::new();
        tree.create("src/main.ts", "one").unwrap();
        assert!(tree.exists("/src/main.ts"));
        assert!(tree.create("src/main.ts", "two").is_err());
        tree.overwrite("src/main.ts", "two").unwrap();
        assert_eq!(tree.read_to_string("src/main.ts").unwrap().unwrap(), "two");
        tree.delete("src/main.ts").unwrap();
        assert!(!tree.exists("src/main.ts"));
    }
}
