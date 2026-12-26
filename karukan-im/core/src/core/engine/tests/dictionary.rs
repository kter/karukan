use super::*;

fn dict_file(dir: &tempfile::TempDir, name: &str) -> String {
    let path = dir.path().join(name);
    dict_from_json(r#"[{"reading":"かるかん","candidates":[{"surface":"軽羹","score":100.0}]}]"#)
        .save(&path)
        .unwrap();
    path.to_str().unwrap().to_string()
}

fn engine_with(path: &str) -> InputMethodEngine {
    let mut engine = InputMethodEngine::new();
    engine.init_system_dictionary(Some(path));
    engine
}

#[test]
fn engines_share_the_system_dictionary_of_one_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = dict_file(&dir, "a.bin");
    let first = engine_with(&path).dicts.system.expect("loaded");
    let second = engine_with(&path).dicts.system.expect("loaded");
    assert!(std::sync::Arc::ptr_eq(&first, &second));

    let other = engine_with(&dict_file(&dir, "b.bin"));
    let other = other.dicts.system.expect("loaded");
    assert!(!std::sync::Arc::ptr_eq(&first, &other));
}

#[test]
fn a_failed_system_dictionary_load_is_retried() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dict.bin");
    std::fs::write(&path, b"broken").unwrap();
    let path_str = path.to_str().unwrap();
    assert!(engine_with(path_str).dicts.system.is_none());

    dict_file(&dir, "dict.bin");
    assert!(engine_with(path_str).dicts.system.is_some());
}
