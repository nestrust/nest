use crate::injector::module::Module;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
fn identity(module: &Arc<Module>) -> usize {
    Arc::as_ptr(module) as usize
}
type ImportSnapshot = HashMap<usize, Vec<Arc<Module>>>;
pub struct TopologyTree {
    depths: Vec<(Arc<Module>, usize)>,
}
impl TopologyTree {
    pub fn new(moduleRef: Arc<Module>) -> Self {
        let (order, imports) = Self::sortTopologically(moduleRef.clone());
        let positions: HashMap<_, _> = order
            .iter()
            .enumerate()
            .map(|(i, m)| (identity(m), i))
            .collect();
        let mut depth = HashMap::from([(identity(&moduleRef), 1usize)]);
        let mut inserted = vec![moduleRef];
        for (position, module) in order.iter().enumerate() {
            let Some(current_depth) = depth.get(&identity(module)).copied() else {
                continue;
            };
            let childDepth = current_depth + 1;
            for child in &imports[&identity(module)] {
                let key = identity(child);
                if positions.get(&key).is_none_or(|p| *p <= position) {
                    continue;
                }
                if let Some(existing) = depth.get_mut(&key) {
                    *existing = (*existing).max(childDepth);
                } else {
                    depth.insert(key, childDepth);
                    inserted.push(child.clone());
                }
            }
        }
        Self {
            depths: inserted
                .into_iter()
                .map(|module| {
                    let d = depth[&identity(&module)];
                    (module, d)
                })
                .collect(),
        }
    }
    pub fn walk(&self, mut callback: impl FnMut(&Arc<Module>, usize)) {
        for (module, depth) in &self.depths {
            callback(module, *depth);
        }
    }
    fn sortTopologically(root: Arc<Module>) -> (Vec<Arc<Module>>, ImportSnapshot) {
        // Iterative DFS, preserving import declaration order.
        let mut stack = vec![(root, false)];
        let mut visited = HashSet::new();
        let mut order = Vec::new();
        let mut imports = HashMap::new();
        while let Some((module, expanded)) = stack.pop() {
            if expanded {
                order.push(module);
                continue;
            }
            if !visited.insert(identity(&module)) {
                continue;
            }
            stack.push((module.clone(), true));
            let children = module.imports();
            for child in children.iter().rev() {
                stack.push((child.clone(), false));
            }
            imports.insert(identity(&module), children);
        }
        order.reverse();
        (order, imports)
    }
}
