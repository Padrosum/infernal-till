//! Otomatik kayıt: sabah (dükkân açılmadan) ve gece (gün kapanınca).
//!
//! Kayıt düz metin, `rules::Shop::to_save` biçiminde. Yer:
//! `INFERNAL_SAVE_DIR` verilmişse orası; yoksa Windows'ta `%APPDATA%\InfernalTill`,
//! öbürlerinde `$XDG_DATA_HOME/infernal-till` (ya da `~/.local/share/infernal-till`).
//! Çekim modunda kayıt ne okunur ne yazılır.

use std::path::PathBuf;

use bevy::prelude::*;

use crate::rules::{SavePhase, Shop};

#[derive(Resource)]
pub struct SaveFile {
    path: Option<PathBuf>,
    /// Diskte okunabilir bir kayıt var mı (menüde "Devam et").
    pub exists: bool,
}

impl SaveFile {
    pub fn new(shot_mode: bool) -> Self {
        Self::with_path(if shot_mode { None } else { default_path() })
    }

    fn with_path(path: Option<PathBuf>) -> Self {
        let mut file = SaveFile { path, exists: false };
        file.exists = file.load().is_some();
        file
    }

    #[cfg(test)]
    pub fn at(path: PathBuf) -> Self {
        Self::with_path(Some(path))
    }

    /// Kayıt tutulmayan (çekim, test) dosya.
    #[cfg(test)]
    pub fn none() -> Self {
        Self::with_path(None)
    }

    pub fn load(&self) -> Option<(Shop, SavePhase)> {
        let text = std::fs::read_to_string(self.path.as_ref()?).ok()?;
        Shop::from_save(&text)
    }

    /// Önce geçici dosyaya yazar, sonra adını değiştirir: yarıda kalan yazım
    /// eski kaydı bozmaz.
    pub fn write(&mut self, shop: &Shop, phase: SavePhase) {
        let Some(path) = &self.path else {
            return;
        };
        let result = (|| {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let tmp = path.with_extension("tmp");
            std::fs::write(&tmp, shop.to_save(phase))?;
            std::fs::rename(&tmp, path)
        })();
        match result {
            Ok(()) => self.exists = true,
            Err(e) => warn!("kayıt yazılamadı ({}): {e}", path.display()),
        }
    }

    /// Kovulunca ya da yeni oyunda eski kayıt silinir.
    pub fn delete(&mut self) {
        if let Some(path) = &self.path {
            let _ = std::fs::remove_file(path);
        }
        self.exists = false;
    }
}

fn default_path() -> Option<PathBuf> {
    let dir = if let Some(d) = std::env::var_os("INFERNAL_SAVE_DIR") {
        PathBuf::from(d)
    } else if cfg!(windows) {
        PathBuf::from(std::env::var_os("APPDATA")?).join("InfernalTill")
    } else if let Some(d) = std::env::var_os("XDG_DATA_HOME").filter(|d| !d.is_empty()) {
        PathBuf::from(d).join("infernal-till")
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".local/share/infernal-till")
    };
    Some(dir.join("kayit.txt"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_load_delete() {
        let dir = std::env::temp_dir().join(format!("infernal-till-test-{}", std::process::id()));
        let mut file = SaveFile::at(dir.join("kayit.txt"));
        assert!(!file.exists);
        let mut shop = Shop::new(9);
        shop.day = 3;
        file.write(&shop, SavePhase::Night);
        assert!(file.exists);
        assert!(SaveFile::at(dir.join("kayit.txt")).exists, "yeniden açılışta kayıt görülmeli");
        let (back, phase) = file.load().expect("kayıt okunmalı");
        assert_eq!((back.day, phase), (3, SavePhase::Night));
        assert!(!dir.join("kayit.tmp").exists());
        file.delete();
        assert!(!file.exists && !SaveFile::at(dir.join("kayit.txt")).exists);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
