//! Source: nestjs-upstream/packages/core/injector/topology-tree/topology-tree.ts.

use std::collections::{HashMap, HashSet};

use crate::core::metadata::ModuleId;

use super::super::ModulesContainer;
use super::TreeNode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopologyTree {
    nodes: Vec<TreeNode<ModuleId>>,
    links: HashMap<ModuleId, usize>,
}

impl TopologyTree {
    pub fn new(root: ModuleId, modules: &ModulesContainer) -> Self {
        let mut tree = Self {
            nodes: vec![TreeNode::new(root.clone(), None)],
            links: HashMap::from([(root, 0)]),
        };
        tree.traverse_and_map_to_tree(0, modules, 1);
        tree
    }

    pub fn walk(&self, mut callback: impl FnMut(&ModuleId, usize)) {
        self.walk_node(0, 1, &mut callback);
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    fn walk_node(
        &self,
        node_index: usize,
        depth: usize,
        callback: &mut impl FnMut(&ModuleId, usize),
    ) {
        let node = &self.nodes[node_index];
        callback(node.value(), depth);
        for child in node.children() {
            self.walk_node(*child, depth + 1, callback);
        }
    }

    fn traverse_and_map_to_tree(
        &mut self,
        node_index: usize,
        modules: &ModulesContainer,
        depth: i32,
    ) {
        let Some(module) = modules.get(self.nodes[node_index].value()) else {
            return;
        };

        for child in &module.imports {
            if let Some(existing_index) = self.links.get(child).copied() {
                if self.has_cycle_with(node_index, child) {
                    continue;
                }
                let existing_depth = self.get_depth(existing_index);
                if existing_depth >= 0 && existing_depth < depth {
                    self.relink(existing_index, node_index);
                }
                continue;
            }

            let child_index = self.nodes.len();
            self.nodes
                .push(TreeNode::new(child.clone(), Some(node_index)));
            self.nodes[node_index].children_mut().push(child_index);
            self.links.insert(child.clone(), child_index);
            self.traverse_and_map_to_tree(child_index, modules, depth + 1);
        }
    }

    fn relink(&mut self, node_index: usize, parent_index: usize) {
        if let Some(old_parent) = self.nodes[node_index].parent() {
            self.nodes[old_parent]
                .children_mut()
                .retain(|child| *child != node_index);
        }
        self.nodes[node_index].set_parent(Some(parent_index));
        if !self.nodes[parent_index].children().contains(&node_index) {
            self.nodes[parent_index].children_mut().push(node_index);
        }
    }

    fn get_depth(&self, node_index: usize) -> i32 {
        let mut visited = HashSet::new();
        let mut depth = 0;
        let mut current = Some(node_index);

        while let Some(index) = current {
            if !visited.insert(index) {
                return -1;
            }
            depth += 1;
            current = self.nodes[index].parent();
        }

        depth
    }

    fn has_cycle_with(&self, node_index: usize, target: &ModuleId) -> bool {
        let mut visited = HashSet::new();
        let mut current = Some(node_index);

        while let Some(index) = current {
            if self.nodes[index].value() == target {
                return true;
            }
            if !visited.insert(index) {
                return false;
            }
            current = self.nodes[index].parent();
        }

        false
    }
}
