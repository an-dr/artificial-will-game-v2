use super::*;

#[test]
fn copy_tree_copies_nested_files() {
    let base = std::env::temp_dir().join(format!("xtask-copy-tree-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let from = base.join("from");
    std::fs::create_dir_all(from.join("inner")).unwrap();
    std::fs::write(from.join("top.txt"), "top").unwrap();
    std::fs::write(from.join("inner/deep.txt"), "deep").unwrap();

    copy_tree(&from, &base.join("to")).unwrap();

    assert_eq!(
        std::fs::read_to_string(base.join("to/top.txt")).unwrap(),
        "top"
    );
    assert_eq!(
        std::fs::read_to_string(base.join("to/inner/deep.txt")).unwrap(),
        "deep"
    );
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn copy_tree_reports_a_missing_source() {
    let missing = std::env::temp_dir().join("xtask-copy-tree-missing-source");
    assert!(copy_tree(&missing, &missing.with_extension("out")).is_err());
}
