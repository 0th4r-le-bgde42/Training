use minifind::{find, Config, Kind};
use std::fs;
use std::path::{Path, PathBuf};

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

fn make_tree(tag: &str) -> PathBuf {
    let mut root = std::env::temp_dir();
    root.push(format!("minifind_{}_{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("b/d")).unwrap();
    fs::write(root.join("a.txt"), "a").unwrap();
    fs::write(root.join("b/c.txt"), "c").unwrap();
    fs::write(root.join("b/d/e.rs"), "e").unwrap();
    fs::write(root.join("z.md"), "z").unwrap();
    root
}

fn cfg(root: &Path, name: Option<&str>, kind: Option<Kind>) -> Config {
    Config {
        root: root.to_path_buf(),
        name: name.map(String::from),
        kind,
    }
}

fn rel(root: &Path, items: &[&str]) -> Vec<PathBuf> {
    items.iter().map(|s| root.join(s)).collect()
}

// ---------- partie II

#[test]
fn parse_dir_only() {
    assert_eq!(
        Config::parse(&args(&["dir"])),
        Ok(Config {
            root: PathBuf::from("dir"),
            name: None,
            kind: None
        })
    );
}

#[test]
fn parse_all_options() {
    assert_eq!(
        Config::parse(&args(&["dir", "-name", "txt", "-type", "f"])),
        Ok(Config {
            root: PathBuf::from("dir"),
            name: Some("txt".to_string()),
            kind: Some(Kind::File)
        })
    );
}

#[test]
fn parse_options_before_dir() {
    assert_eq!(
        Config::parse(&args(&["-type", "d", "dir"])),
        Ok(Config {
            root: PathBuf::from("dir"),
            name: None,
            kind: Some(Kind::Dir)
        })
    );
}

#[test]
fn parse_name_value_can_start_with_dash() {
    let c = Config::parse(&args(&["dir", "-name", "-x"])).unwrap();
    assert_eq!(c.name, Some("-x".to_string()));
}

#[test]
fn parse_errors() {
    assert!(Config::parse(&args(&[])).is_err());
    assert!(Config::parse(&args(&["a", "b"])).is_err());
    assert!(Config::parse(&args(&["dir", "-name"])).is_err());
    assert!(Config::parse(&args(&["dir", "-type"])).is_err());
    assert!(Config::parse(&args(&["dir", "-type", "x"])).is_err());
    assert!(Config::parse(&args(&["dir", "-foo"])).is_err());
    assert!(Config::parse(&args(&["-name", "x"])).is_err());
}

// ---------- partie III

#[test]
fn find_everything_sorted_preorder() {
    let root = make_tree("all");
    let got = find(&cfg(&root, None, None)).unwrap();
    assert_eq!(
        got,
        rel(
            root.as_path(),
            &["a.txt", "b", "b/c.txt", "b/d", "b/d/e.rs", "z.md"]
        )
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn find_files_only() {
    let root = make_tree("files");
    let got = find(&cfg(&root, None, Some(Kind::File))).unwrap();
    assert_eq!(got, rel(&root, &["a.txt", "b/c.txt", "b/d/e.rs", "z.md"]));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn find_dirs_only() {
    let root = make_tree("dirs");
    let got = find(&cfg(&root, None, Some(Kind::Dir))).unwrap();
    assert_eq!(got, rel(&root, &["b", "b/d"]));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn find_by_name_enters_non_matching_dirs() {
    let root = make_tree("name");
    let got = find(&cfg(&root, Some("txt"), None)).unwrap();
    assert_eq!(got, rel(&root, &["a.txt", "b/c.txt"]));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn find_name_is_a_substring_of_the_entry_name() {
    let root = make_tree("substr");
    let got = find(&cfg(&root, Some("d"), None)).unwrap();
    assert_eq!(got, rel(&root, &["b/d", "z.md"]));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn find_name_ignores_parent_components() {
    let root = make_tree("parents");
    // le nom du dossier racine contient "minifind", mais pas celui de ses entrées
    let got = find(&cfg(&root, Some("minifind"), None)).unwrap();
    assert!(got.is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn find_combined_filters() {
    let root = make_tree("combo");
    assert_eq!(
        find(&cfg(&root, Some("txt"), Some(Kind::File))).unwrap(),
        rel(&root, &["a.txt", "b/c.txt"])
    );
    assert!(find(&cfg(&root, Some("txt"), Some(Kind::Dir)))
        .unwrap()
        .is_empty());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn find_empty_dir() {
    let root = make_tree("empty").join("b/d");
    let empty = root.join("nothing");
    fs::create_dir_all(&empty).unwrap();
    assert_eq!(
        find(&cfg(&empty, None, None)).unwrap(),
        Vec::<PathBuf>::new()
    );
    let _ = fs::remove_dir_all(root.parent().unwrap().parent().unwrap());
}

#[test]
fn find_errors() {
    let root = make_tree("errors");
    assert!(find(&cfg(&root.join("nope"), None, None)).is_err());
    assert!(find(&cfg(&root.join("a.txt"), None, None)).is_err());
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn find_does_not_follow_symlinks() {
    let root = make_tree("symlink");
    let target = root.join("b");
    std::os::unix::fs::symlink(&target, root.join("link")).unwrap();

    let got = find(&cfg(&root, None, None)).unwrap();
    assert_eq!(
        got,
        rel(
            &root,
            &["a.txt", "b", "b/c.txt", "b/d", "b/d/e.rs", "link", "z.md"]
        )
    );
    // un lien n'est ni un fichier ni un dossier
    let dirs = find(&cfg(&root, None, Some(Kind::Dir))).unwrap();
    assert_eq!(dirs, rel(&root, &["b", "b/d"]));
    let _ = fs::remove_dir_all(&root);
}
