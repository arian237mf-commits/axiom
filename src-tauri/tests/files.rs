mod common;
#[test]
fn managed() {
    let mut a = common::Case::default();
    let id = a.save(
        "resources",
        serde_json::json!({"title":"Read","kind":"file"}),
    );
    let path = a.root.path().join("test.txt");
    std::fs::write(&path, "متن").unwrap();
    let f = a
        .app
        .attach(id.as_str().unwrap(), &path, true, a.rev())
        .unwrap();
    let dest = a.app.resource_target(f.as_str().unwrap(), true).unwrap();
    assert_ne!(path.to_str().unwrap(), dest);
    std::fs::write(dest, "modified").unwrap();
    assert!(a.app.resource_target(f.as_str().unwrap(), true).is_err());
}
