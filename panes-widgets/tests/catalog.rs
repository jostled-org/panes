#[path = "../examples/shared/catalog.rs"]
mod catalog;

#[test]
fn every_numbered_control_has_a_distinct_working_gallery_entry() {
    let first = catalog::samples(false).unwrap();
    let second = catalog::samples(true).unwrap();
    assert_eq!(first.len(), 39);
    assert_eq!(second.len(), 39);
    let mut names = std::collections::BTreeSet::new();
    for (before, after) in first.iter().zip(second.iter()) {
        assert!(names.insert(before.name));
        assert_eq!(before.name, after.name);
        assert!(!before.value.is_empty());
        assert_ne!(before.value, after.value, "{}", before.name);
    }
}
