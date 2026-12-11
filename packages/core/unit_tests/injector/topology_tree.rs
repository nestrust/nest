use crate::injector::{module::Module, topology_tree::TopologyTree};
use std::collections::HashMap;
#[test]
fn longest_path_and_cycles() {
    let a = Module::new::<u8>("A");
    let b = Module::new::<u16>("B");
    let c = Module::new::<u32>("C");
    let d = Module::new::<u64>("D");
    a.addImport(d.clone());
    a.addImport(b.clone());
    b.addImport(c.clone());
    c.addImport(d.clone());
    d.addImport(a.clone());
    let tree = TopologyTree::new(a.clone());
    let mut depths = HashMap::new();
    tree.walk(|m, d| {
        depths.insert(m.name().to_owned(), d);
    });
    assert_eq!(depths["A"], 1);
    assert_eq!(depths["B"], 2);
    assert_eq!(depths["C"], 3);
    assert_eq!(depths["D"], 4);
}

fn depths(root: &std::sync::Arc<Module>) -> HashMap<String, usize> {
    let mut result = HashMap::new();
    TopologyTree::new(root.clone()).walk(|module, depth| {
        assert!(
            result.insert(module.name().to_owned(), depth).is_none(),
            "duplicate module visit"
        );
    });
    result
}
fn assert_depths(root: &std::sync::Arc<Module>, expected: &[(&str, usize)]) {
    assert_eq!(
        depths(root),
        expected
            .iter()
            .map(|(name, d)| (name.to_string(), *d))
            .collect()
    );
}
#[test]
fn singleton_root_preserves_identity_and_depth() {
    let root = Module::new::<u8>("Root");
    let mut count = 0;
    TopologyTree::new(root.clone()).walk(|m, depth| {
        assert!(std::sync::Arc::ptr_eq(m, &root));
        assert_eq!(depth, 1);
        count += 1;
    });
    assert_eq!(count, 1);
}
#[test]
fn children_have_depth_two() {
    let root = Module::new::<u8>("Root");
    let a = Module::new::<u16>("A");
    let b = Module::new::<u32>("B");
    root.addImport(a.clone());
    root.addImport(b.clone());
    assert_depths(&root, &[("Root", 1), ("A", 2), ("B", 2)]);
}
#[test]
fn grandchild_has_depth_three() {
    let root = Module::new::<u8>("Root");
    let child = Module::new::<u16>("Child");
    let grandchild = Module::new::<u32>("Grandchild");
    root.addImport(child.clone());
    child.addImport(grandchild.clone());
    assert_depths(&root, &[("Root", 1), ("Child", 2), ("Grandchild", 3)]);
}
#[test]
fn reciprocal_imports_visit_each_module_once() {
    let root = Module::new::<u8>("Root");
    let a = Module::new::<u16>("A");
    let b = Module::new::<u32>("B");
    root.addImport(a.clone());
    a.addImport(b.clone());
    b.addImport(a.clone());
    assert_depths(&root, &[("Root", 1), ("A", 2), ("B", 3)]);
}
#[test]
fn expired_weak_import_is_skipped() {
    let root = Module::new::<u8>("Root");
    let child = Module::new::<u16>("Child");
    let gone = Module::new::<u32>("Gone");
    root.addImport(gone.clone());
    root.addImport(child.clone());
    drop(gone);
    assert_depths(&root, &[("Root", 1), ("Child", 2)]);
}
#[test]
fn diamond_shared_module_is_visited_once_at_max_depth() {
    let root = Module::new::<u8>("Root");
    let a = Module::new::<u16>("A");
    let b = Module::new::<u32>("B");
    let shared = Module::new::<u64>("Shared");
    root.addImport(a.clone());
    root.addImport(b.clone());
    a.addImport(shared.clone());
    b.addImport(shared.clone());
    assert_depths(&root, &[("Root", 1), ("A", 2), ("B", 2), ("Shared", 3)]);
}
#[test]
fn sibling_import_overrides_shallower_path() {
    let root = Module::new::<u8>("Root");
    let db = Module::new::<u16>("Db");
    let users = Module::new::<u32>("Users");
    root.addImport(db.clone());
    root.addImport(users.clone());
    users.addImport(db.clone());
    assert_depths(&root, &[("Root", 1), ("Users", 2), ("Db", 3)]);
}
#[test]
fn deepest_import_path_wins() {
    let root = Module::new::<u8>("Root");
    let db = Module::new::<u16>("Db");
    let users = Module::new::<u32>("Users");
    let payments = Module::new::<u64>("Payments");
    let orders = Module::new::<u128>("Orders");
    root.addImport(db.clone());
    root.addImport(users.clone());
    root.addImport(orders.clone());
    orders.addImport(payments.clone());
    payments.addImport(users.clone());
    users.addImport(db.clone());
    assert_depths(
        &root,
        &[
            ("Root", 1),
            ("Orders", 2),
            ("Payments", 3),
            ("Users", 4),
            ("Db", 5),
        ],
    );
}
#[test]
fn moving_a_module_deeper_also_moves_its_imports() {
    let modules: Vec<_> = ["Root", "A", "B", "Shared", "Late", "Y", "X"]
        .into_iter()
        .map(Module::new::<u8>)
        .collect();
    let [root, a, b, shared, late, y, x] = modules.as_slice() else {
        unreachable!()
    };
    root.addImport(a.clone());
    root.addImport(late.clone());
    root.addImport(x.clone());
    a.addImport(b.clone());
    b.addImport(shared.clone());
    late.addImport(shared.clone());
    x.addImport(y.clone());
    y.addImport(late.clone());
    assert_depths(
        root,
        &[
            ("Root", 1),
            ("A", 2),
            ("X", 2),
            ("B", 3),
            ("Y", 3),
            ("Late", 4),
            ("Shared", 5),
        ],
    );
}
#[test]
fn cycle_closing_import_is_ignored() {
    let root = Module::new::<u8>("Root");
    let a = Module::new::<u16>("A");
    let b = Module::new::<u32>("B");
    root.addImport(a.clone());
    root.addImport(b.clone());
    a.addImport(b.clone());
    b.addImport(a.clone());
    assert_depths(&root, &[("Root", 1), ("A", 2), ("B", 3)]);
}
#[test]
fn topology_handles_deep_graph_without_recursive_stack() {
    let modules: Vec<_> = (0..2048)
        .map(|i| Module::new::<u8>(format!("Module{i}")))
        .collect();
    for pair in modules.windows(2) {
        pair[0].addImport(pair[1].clone());
    }
    let actual = depths(&modules[0]);
    assert_eq!(actual.len(), modules.len());
    assert_eq!(actual["Module2047"], 2048);
}

#[test]
fn topology_snapshot_is_stable_after_import_mutation() {
    let root = Module::new::<u8>("Root");
    let child = Module::new::<u16>("Child");
    root.addImport(child.clone());
    let tree = TopologyTree::new(root.clone());
    root.removeImport(&child);
    let mut first = Vec::new();
    tree.walk(|m, d| first.push((m.name().to_owned(), d)));
    assert_eq!(first, vec![("Root".into(), 1), ("Child".into(), 2)]);
    assert_depths(&root, &[("Root", 1)]);
}
#[test]
fn dag_depths_match_independent_forward_dynamic_program() {
    let nodes: Vec<_> = (0..128)
        .map(|n| Module::new::<u8>(format!("{n}")))
        .collect();
    let mut expected = vec![0; nodes.len()];
    expected[0] = 1;
    for i in 0..nodes.len() {
        for j in i + 1..nodes.len() {
            if j == i + 1 || (i * 17 + j * 13) % 19 == 0 {
                nodes[i].addImport(nodes[j].clone());
                expected[j] = expected[j].max(expected[i] + 1);
            }
        }
    }
    let actual = depths(&nodes[0]);
    assert_eq!(actual.len(), nodes.len());
    for (i, depth) in expected.into_iter().enumerate() {
        assert_eq!(actual[&i.to_string()], depth);
    }
}
