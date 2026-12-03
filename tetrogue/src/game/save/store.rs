use super::component::{Profile, VERSION};
use bevy::log::warn;
use bevy::prelude::Resource;
use directories::ProjectDirs;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// 保存先。`File` はセーブのファイル、`Memory` は何も書かない(テスト、保存先が決まらない環境)。
/// IO を持つ型なので、読み書きはこの型のメソッドにする(アダプタ)。
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub enum SaveStore {
    File(PathBuf),
    Memory,
}

impl SaveStore {
    /// OS 標準のデータのフォルダの `save.toml`。決められない環境では、警告を出して `Memory`。
    /// どこに保存するかを決めるのは、`main.rs` だけ(`game::Plugin` の前に Resource として入れる)。
    pub fn os_default() -> Self {
        match ProjectDirs::from("", "", "tetrogue") {
            Some(dirs) => Self::File(dirs.data_dir().join("save.toml")),
            None => {
                warn!("セーブの場所が決まらないので、保存しない");
                Self::Memory
            }
        }
    }

    /// 保存データを読む。使う保存先も返す(普通は自分自身。壊れたセーブを退避できなかったときは `Memory`)。
    /// - ファイルがない: 既定の値。
    /// - 読めない・壊れている・版が新しい: 警告を出し、`.broken` に退避して、既定の値で始める(上書きで消さない)。
    ///   退避できなければ、元のファイルを守るため、このセッションは保存しない。
    pub fn load(&self) -> (Profile, Self) {
        let Self::File(path) = self else {
            return (Profile::default(), Self::Memory);
        };
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return (Profile::default(), self.clone());
            }
            Err(error) => {
                warn!("セーブを読めない({}): {error}", path.display());
                return (Profile::default(), self.set_aside(path));
            }
        };
        match toml::from_str::<Profile>(&text) {
            // 版の移行は、ここ1か所で行う(いまは、版を今のものにそろえるだけ)。
            Ok(profile) if profile.version() <= VERSION => (profile.migrated(), self.clone()),
            Ok(profile) => {
                warn!(
                    "セーブの版({})が新しい({}): {}",
                    profile.version(),
                    VERSION,
                    path.display()
                );
                (Profile::default(), self.set_aside(path))
            }
            Err(error) => {
                warn!("セーブが壊れている({}): {error}", path.display());
                (Profile::default(), self.set_aside(path))
            }
        }
    }

    /// 読めないセーブを `.broken` に移す。移せたら今の保存先のまま、移せなければ `Memory`。
    fn set_aside(&self, path: &Path) -> Self {
        let mut name: OsString = path.file_name().unwrap_or_default().to_owned();
        name.push(".broken");
        let broken = path.with_file_name(name);
        match fs::rename(path, &broken) {
            Ok(()) => {
                warn!("壊れたセーブを退避した: {}", broken.display());
                self.clone()
            }
            Err(error) => {
                warn!("壊れたセーブを退避できない。このセッションは保存しない: {error}");
                Self::Memory
            }
        }
    }

    /// 保存データを書く。失敗しても警告を出すだけで、ゲームは続ける。
    pub fn save(&self, profile: &Profile) {
        if let Err(error) = self.write(profile) {
            warn!("セーブを書けない: {error}");
        }
    }

    /// 保存データを書く。ゲームからは、失敗を警告にする `save` を使う。
    /// 同じフォルダの `save.toml.tmp` に書いて `sync_all` してから `rename` するので、途中で落ちても元のファイルは壊れない。
    /// フォルダがなければ作る。`Memory` は何もしない。
    pub fn write(&self, profile: &Profile) -> io::Result<()> {
        let Self::File(path) = self else {
            return Ok(());
        };
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = toml::to_string(profile).map_err(io::Error::other)?;
        let mut name: OsString = path.file_name().unwrap_or_default().to_owned();
        name.push(".tmp");
        let tmp = path.with_file_name(name);
        let mut file = fs::File::create(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    }
}
