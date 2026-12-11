use crate::GeneratedFile;
use crate::tree::{Result, Tree, normalize_slash_path};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub type BoxedRule = Box<dyn Rule>;

pub trait Rule {
    fn apply(&self, tree: &mut Tree) -> Result<()>;
}

impl<F> Rule for F
where
    F: Fn(&mut Tree) -> Result<()>,
{
    fn apply(&self, tree: &mut Tree) -> Result<()> {
        self(tree)
    }
}

pub fn rule<F>(apply: F) -> BoxedRule
where
    F: Fn(&mut Tree) -> Result<()> + 'static,
{
    Box::new(apply)
}

pub fn noop() -> BoxedRule {
    rule(|_| Ok(()))
}

pub fn chain(rules: Vec<BoxedRule>) -> BoxedRule {
    rule(move |tree| {
        for rule in &rules {
            rule.apply(tree)?;
        }
        Ok(())
    })
}

pub fn branch_and_merge(branch_rule: BoxedRule) -> BoxedRule {
    rule(move |tree| {
        let original = tree.clone();
        let mut branch = original.clone();
        branch_rule.apply(&mut branch)?;
        merge_tree_changes(tree, &original, &branch)
    })
}

pub fn merge_with(files: Vec<GeneratedFile>) -> BoxedRule {
    rule(move |tree| {
        for file in &files {
            tree.write(&file.path, file.contents.as_bytes().to_vec())?;
        }
        Ok(())
    })
}

pub fn merge_with_relative_to(files: Vec<GeneratedFile>, root: impl Into<PathBuf>) -> BoxedRule {
    let root = root.into();
    rule(move |tree| {
        for file in &files {
            let path = file.path.strip_prefix(&root).unwrap_or(&file.path);
            tree.write(path, file.contents.as_bytes().to_vec())?;
        }
        Ok(())
    })
}

pub fn filter_paths<P>(predicate: P) -> BoxedRule
where
    P: Fn(&str) -> bool + 'static,
{
    rule(move |tree| {
        for path in tree.list_files() {
            if !predicate(&path) {
                tree.delete(path)?;
            }
        }
        Ok(())
    })
}

pub fn move_paths(from: impl Into<PathBuf>, to: impl Into<PathBuf>) -> BoxedRule {
    let from = from.into();
    let to = to.into();
    rule(move |tree| move_tree_paths(tree, &from, &to))
}

fn merge_tree_changes(target: &mut Tree, original: &Tree, branch: &Tree) -> Result<()> {
    let original_paths: BTreeSet<_> = original.list_files().into_iter().collect();
    let branch_paths: BTreeSet<_> = branch.list_files().into_iter().collect();

    for deleted_path in original_paths.difference(&branch_paths) {
        target.delete(deleted_path)?;
    }

    for path in branch_paths {
        let Some(contents) = branch.read(&path) else {
            continue;
        };
        if original.read(&path) != Some(contents) {
            target.write(path, contents.to_vec())?;
        }
    }

    Ok(())
}

fn move_tree_paths(tree: &mut Tree, from: &Path, to: &Path) -> Result<()> {
    let from = normalize_slash_path(from)?;
    let to = normalize_slash_path(to)?;
    let moves = tree
        .list_files()
        .into_iter()
        .filter_map(|path| {
            moved_path(&path, &from, &to).map(|target| {
                let contents = tree.read(&path).map(|contents| contents.to_vec());
                (path, target, contents)
            })
        })
        .collect::<Vec<_>>();

    for (source, target, contents) in moves {
        let Some(contents) = contents else {
            continue;
        };
        tree.delete(source)?;
        tree.write(target, contents)?;
    }

    Ok(())
}

fn moved_path(path: &str, from: &str, to: &str) -> Option<String> {
    if from.is_empty() {
        return Some(join_paths(to, path));
    }
    if path == from {
        return Some(to.to_string());
    }
    path.strip_prefix(&format!("{from}/"))
        .map(|rest| join_paths(to, rest))
}

fn join_paths(left: &str, right: &str) -> String {
    match (left.is_empty(), right.is_empty()) {
        (true, _) => right.to_string(),
        (_, true) => left.to_string(),
        _ => format!("{left}/{right}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chains_rules_in_order() {
        let mut tree = Tree::new();
        chain(vec![
            rule(|tree| tree.write("src/main.ts", "one")),
            rule(|tree| tree.overwrite("src/main.ts", "two")),
        ])
        .apply(&mut tree)
        .unwrap();

        assert_eq!(tree.read_to_string("src/main.ts").unwrap().unwrap(), "two");
    }

    #[test]
    fn branch_and_merge_applies_branch_changes() {
        let mut tree = Tree::new();
        tree.write("src/old.ts", "old").unwrap();

        branch_and_merge(rule(|tree| {
            tree.delete("src/old.ts")?;
            tree.write("src/new.ts", "new")
        }))
        .apply(&mut tree)
        .unwrap();

        assert!(!tree.exists("src/old.ts"));
        assert_eq!(tree.read_to_string("src/new.ts").unwrap().unwrap(), "new");
    }

    #[test]
    fn merges_generated_files_and_filters_paths() {
        let mut tree = Tree::new();
        let files = vec![GeneratedFile {
            path: PathBuf::from("src/app.ts"),
            contents: "export {}".to_string(),
        }];

        chain(vec![
            merge_with(files),
            filter_paths(|path| path.ends_with(".ts")),
        ])
        .apply(&mut tree)
        .unwrap();

        assert!(tree.exists("src/app.ts"));
    }

    #[test]
    fn moves_paths_under_prefix() {
        let mut tree = Tree::new();
        tree.write("src/app/main.ts", "main").unwrap();
        tree.write("src/other.ts", "other").unwrap();

        move_paths("src/app", "lib/app").apply(&mut tree).unwrap();

        assert!(tree.exists("lib/app/main.ts"));
        assert!(tree.exists("src/other.ts"));
        assert!(!tree.exists("src/app/main.ts"));
    }
}
