use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use tetrogue::game::save::component::{Profile, VERSION};
use tetrogue::game::save::store::SaveStore;

/// 一時フォルダ(`std::env::temp_dir()` 配下の一意な名前)。落とすときに中身ごと消す。
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "tetrogue-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        Self(dir)
    }

    fn save(&self) -> PathBuf {
        self.0.join("save.toml")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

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
    let store = SaveStore::File(dir.0.join("nested").join("save.toml"));
    let profile = Profile::default().earn(120).reach(7);
    store.write(&profile).expect("書ける");
    assert_eq!(store.load().0, profile);
    // 一時ファイルは残らない。
    assert!(!dir.0.join("nested").join("save.toml.tmp").exists());
}

#[test]
fn 壊れたファイルは_broken_に退避して既定の値で始める() {
    let dir = TempDir::new();
    fs::create_dir_all(&dir.0).unwrap();
    fs::write(dir.save(), "これは toml ではない = = =").unwrap();
    let store = SaveStore::File(dir.save());
    let (profile, used) = store.load();
    assert_eq!(profile, Profile::default());
    assert_eq!(used, store);
    assert!(!dir.save().exists());
    assert_eq!(
        fs::read_to_string(dir.0.join("save.toml.broken")).unwrap(),
        "これは toml ではない = = ="
    );
}

#[test]
fn 版が新しいファイルは_読まずに退避する() {
    let dir = TempDir::new();
    fs::create_dir_all(&dir.0).unwrap();
    fs::write(dir.save(), format!("version = {}\ngold = 99", VERSION + 1)).unwrap();
    let (profile, _) = SaveStore::File(dir.save()).load();
    assert_eq!(profile.gold(), 0);
    assert!(dir.0.join("save.toml.broken").exists());
}

#[test]
fn 退避できないときは_保存しない状態になり_元のファイルを守る() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.save()).unwrap(); // 同じ名前のフォルダがあって、読めない。
    fs::create_dir_all(dir.0.join("save.toml.broken").join("x")).unwrap(); // 退避先が空でないフォルダで、移せない。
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
