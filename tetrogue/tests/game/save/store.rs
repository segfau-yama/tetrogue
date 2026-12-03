use crate::fixtures::TempDir;
use std::fs;
use tetrogue::game::save::component::{Profile, VERSION};
use tetrogue::game::save::store::SaveStore;

#[test]
fn ファイルがなければ既定の値() {
    let dir = TempDir::new();
    let store = SaveStore::File(dir.save());
    let (profile, used) = store.load();
    assert_eq!(profile, Profile::default());
    assert_eq!(used, store);
}

#[test]
fn 書いて読むと同じ値に戻る_フォルダがなければ作る() {
    let dir = TempDir::new();
    let store = SaveStore::File(dir.path().join("nested").join("save.toml"));
    let profile = Profile::default().earn(120).reach(7);
    store.write(&profile).expect("書ける");
    assert_eq!(store.load().0, profile);
    // 一時ファイルは残らない。
    assert!(!dir.path().join("nested").join("save.toml.tmp").exists());
}

#[test]
fn 壊れたファイルは_broken_に退避して既定の値で始める() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path()).unwrap();
    fs::write(dir.save(), "これは toml ではない = = =").unwrap();
    let store = SaveStore::File(dir.save());
    let (profile, used) = store.load();
    assert_eq!(profile, Profile::default());
    assert_eq!(used, store);
    assert!(!dir.save().exists());
    assert_eq!(
        fs::read_to_string(dir.path().join("save.toml.broken")).unwrap(),
        "これは toml ではない = = ="
    );
}

#[test]
fn 版が新しいファイルは_読まずに退避する() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path()).unwrap();
    fs::write(dir.save(), format!("version = {}\ngold = 99", VERSION + 1)).unwrap();
    let (profile, _) = SaveStore::File(dir.save()).load();
    assert_eq!(profile.gold(), 0);
    assert!(dir.path().join("save.toml.broken").exists());
}

#[test]
fn 退避できないときは_保存しない状態になり_元のファイルを守る() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.save()).unwrap(); // 同じ名前のフォルダがあって、読めない。
    fs::create_dir_all(dir.path().join("save.toml.broken").join("x")).unwrap(); // 退避先が空でないフォルダで、移せない。
    let (profile, used) = SaveStore::File(dir.save()).load();
    assert_eq!(profile, Profile::default());
    assert_eq!(used, SaveStore::Memory);
}

#[test]
fn メモリは何も書かず_既定の値() {
    let store = SaveStore::Memory;
    store
        .write(&Profile::default().earn(1))
        .expect("何もしない");
    assert_eq!(store.load().0, Profile::default());
}

#[test]
fn 古い版のファイルは_読めたら今の版にそろえる() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path()).unwrap();
    fs::write(dir.save(), "version = 0\ngold = 3").unwrap();
    let (profile, _) = SaveStore::File(dir.save()).load();
    assert_eq!(profile.gold(), 3);
    assert_eq!(profile.version(), VERSION);
}
