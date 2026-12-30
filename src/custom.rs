use crate::{catalog::STYLES, render::Hand};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

pub const LIMIT: usize = 50;
const MAX_BYTES: u64 = 16 * 1024 * 1024;
#[derive(Clone)]
pub struct Custom {
    pub slot: usize,
    pub name: String,
    path: PathBuf,
    pending: Option<Arc<[u8]>>,
}
impl Custom {
    pub fn index(&self) -> usize {
        STYLES.len() + self.slot - 1
    }
    pub fn id(&self) -> String {
        format!("custom-{}", self.slot)
    }
    pub fn hand(&self) -> Result<Hand, String> {
        if let Some(bytes) = &self.pending {
            return Hand::custom(bytes).ok_or_else(|| "Could not preview PNG.".to_owned());
        }
        let bytes = read_png(&self.path)?;
        Hand::custom(&bytes).ok_or_else(|| format!("{} is not a usable pointer PNG.", self.name))
    }
}

fn read_png(path: &Path) -> Result<Vec<u8>, String> {
    let mut bytes = vec![];
    fs::File::open(path)
        .and_then(|f| f.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("Choose a PNG smaller than 16 MiB.".into());
    }
    Ok(bytes)
}

#[derive(Clone, Default)]
pub struct Library {
    pub folder: PathBuf,
    pub items: Vec<Custom>,
}
impl Library {
    pub fn load(dir: &Path) -> Self {
        let folder = dir.join("hands");
        let mut items = vec![];
        if let Ok(files) = fs::read_dir(&folder) {
            for entry in files.flatten() {
                let path = entry.path();
                let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                if path.extension().and_then(|s| s.to_str()) != Some("png") {
                    continue;
                }
                let Some((slot, name)) = stem.split_once('-') else {
                    continue;
                };
                let Ok(slot) = slot.parse::<usize>() else {
                    continue;
                };
                if !(1..=LIMIT).contains(&slot)
                    || items.iter().any(|item: &Custom| item.slot == slot)
                {
                    continue;
                }
                items.push(Custom {
                    slot,
                    name: name.to_owned(),
                    path,
                    pending: None,
                });
            }
        }
        items.sort_by_key(|item| item.slot);
        Self { folder, items }
    }
    pub fn name(&self, id: usize) -> &str {
        STYLES
            .get(id)
            .map(|s| s.name)
            .or_else(|| self.get(id).map(|c| c.name.as_str()))
            .unwrap_or("Unavailable")
    }
    pub fn get(&self, index: usize) -> Option<&Custom> {
        self.items.iter().find(|s| s.index() == index)
    }
    pub fn stage(&mut self, source: &Path) -> Result<(), String> {
        let slot = (1..=LIMIT)
            .find(|i| !self.items.iter().any(|s| s.slot == *i))
            .ok_or("The custom hand library is full.")?;
        let bytes = read_png(source)?;
        Hand::custom(&bytes).ok_or("Choose a transparent PNG with visible artwork pointing up. Use 8 to 4096 pixels per side and at most 8 megapixels.")?;
        let name: String = source
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .chars()
            .take(48)
            .collect();
        let path = self.folder.join(format!("{slot}-{name}.png"));
        self.items.push(Custom {
            slot,
            name,
            path,
            pending: Some(bytes.into()),
        });
        Ok(())
    }
    // The file picker only stages data. Save copies the validated bytes,
    // never moving or modifying the user's original PNG.
    pub fn commit(&mut self) -> Result<(), String> {
        if !self.items.iter().any(|item| item.pending.is_some()) {
            return Ok(());
        }
        fs::create_dir_all(&self.folder).map_err(|e| e.to_string())?;
        let mut created = Vec::new();
        for item in &self.items {
            if let Some(bytes) = &item.pending {
                let result = fs::File::create_new(&item.path).and_then(|mut file| {
                    created.push(&item.path);
                    file.write_all(bytes)?;
                    file.sync_all()
                });
                if let Err(e) = result {
                    for path in created {
                        let _ = fs::remove_file(path);
                    }
                    return Err(format!("Could not save the imported hand: {e}"));
                }
            }
        }
        for item in &mut self.items {
            item.pending = None
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imported_copy_survives_restart() {
        let dir = std::env::temp_dir().join(format!("tinyhand-import-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let source = dir.join("Test hand.png");
        fs::write(&source, STYLES[0].image).unwrap();
        let mut library = Library::load(&dir);
        library.stage(&source).unwrap();
        assert!(Library::load(&dir).items.is_empty());
        library.commit().unwrap();
        assert_eq!(fs::read(&source).unwrap(), STYLES[0].image);
        fs::remove_file(source).unwrap();
        let library = Library::load(&dir);
        let custom = &library.items[0];
        assert_eq!(custom.id(), "custom-1");
        assert_eq!(custom.name, "Test hand");
        assert!(custom.hand().is_ok());
        fs::remove_file(&custom.path).unwrap();
        fs::remove_dir(library.folder).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
