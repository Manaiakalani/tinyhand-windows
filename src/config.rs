use crate::{
    actions::{SIZES, TIMES},
    catalog::*,
    input::Shortcuts,
    render::Scene,
};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

fn atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = (|| {
        let mut file = File::create(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
pub struct Config {
    dir: PathBuf,
    previous: String,
    pub shortcuts: Shortcuts,
    pub hold_space: bool,
}
impl Config {
    pub fn open() -> Self {
        let dir = PathBuf::from(
            std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| std::env::temp_dir().into()),
        )
        .join("TinyHand");
        Self {
            dir,
            previous: String::new(),
            shortcuts: Shortcuts::default(),
            hold_space: true,
        }
    }
    pub fn library(&self) -> crate::custom::Library {
        crate::custom::Library::load(&self.dir)
    }
    pub fn load(&mut self) -> io::Result<(Scene, usize)> {
        let path = self.dir.join("settings.json");
        let v = match fs::read(path) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(value) => value,
                Err(e) => {
                    let backup = self
                        .dir
                        .join(format!("settings.invalid.{}.json", std::process::id()));
                    fs::write(&backup, &bytes)?;
                    return Err(e.into());
                }
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => Value::Null,
            Err(e) => return Err(e),
        };
        self.shortcuts = Shortcuts::load(&v["shortcuts"]);
        self.hold_space = v["holdSpace"].as_bool().unwrap_or(true);
        let slot = v["style"]
            .as_str()
            .and_then(|s| s.strip_prefix("custom-"))
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|s| (1..=crate::custom::LIMIT).contains(s));
        let favorite_ids = v["favorites"].clone();
        let (mut scene, sound) = decode(v);
        scene.library = self.library();
        scene.set_favorites(crate::favorites::Favorites::load(
            &favorite_ids,
            &scene.library,
        ));
        if let Some(index) = slot {
            let _ = scene.select(STYLES.len() + index - 1);
        }
        Ok((scene, sound))
    }
    pub fn save(&mut self, s: &Scene, sound: usize, active: bool) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let mut state = json!({
            "style": if let Some(custom)=s.library.get(s.style){custom.id()}else{STYLES[s.style].id.to_string()},
            "inkColor":s.ink_color.map(|c|format!("#{c:06X}")),
            "inkThickness":s.thickness,
            "theme":s.mode.id(),
            "toolbarHidden":s.layout.hidden,
            "toolbarAutoHide":s.layout.auto_hide,
            "toolbarSnap":s.layout.snap,
            "toolbarPosition":s.layout.position,
            "favorites":s.favorites.ids(&s.library),
            "soundOn": s.sound,
            "effect": SOUNDS[sound].0,
            "size": s.size,
            "fade": s.fade,"holdSpace":self.hold_space,"shortcuts":self.shortcuts.json()
        });
        let settings = state.to_string();
        if self.previous != settings {
            atomic(&self.dir.join("settings.json"), settings.as_bytes())?;
            self.previous = settings;
        }
        state["pid"] = json!(std::process::id());
        state["active"] = json!(active);
        state["clickThrough"] = json!(s.pass);
        state["styles"] = Value::Array(
            STYLES
                .iter()
                .map(|s| {
                    json!({
                        "id": s.id, "name": s.name,
                        "type": if s.image.is_empty() {"laser"} else {"hand"}
                    })
                })
                .chain(
                    s.library
                        .items
                        .iter()
                        .map(|item| json!({"id":item.id(),"name":item.name,"type":"custom"})),
                )
                .collect(),
        );

        atomic(&self.dir.join("state.json"), state.to_string().as_bytes())
    }
    pub fn cleanup(&self) {
        let _ = fs::remove_file(self.dir.join("state.json"));
    }
}
pub fn decode(v: Value) -> (Scene, usize) {
    let mut scene = Scene::new(STYLES.iter().position(|s| v["style"] == s.id).unwrap_or(0));
    scene.layout.auto_hide = v["toolbarAutoHide"].as_bool().unwrap_or_default();
    scene.layout.snap = v["toolbarSnap"].as_bool().unwrap_or(true);
    scene.layout.hidden = v["toolbarHidden"].as_u64().unwrap_or_default() as u16 & 0x3fff;
    for (i, coord) in scene.layout.position.iter_mut().enumerate() {
        if let Some(f) = v["toolbarPosition"][i].as_f64() {
            *coord = f.clamp(0., 1.) as f32;
        }
    }
    scene.mode = crate::theme::Mode::ALL
        .into_iter()
        .find(|m| v["theme"] == m.id())
        .unwrap_or_default();
    scene.ink_color = v["inkColor"]
        .as_str()
        .and_then(|s| s.strip_prefix('#'))
        .filter(|s| s.len() == 6)
        .and_then(|s| u32::from_str_radix(s, 16).ok());
    scene.thickness = v["inkThickness"].as_u64().filter(|&n| n <= 32).unwrap_or(0) as u8;
    scene.sound = v["soundOn"].as_bool().unwrap_or(true);
    if let Some(&size) = SIZES
        .iter()
        .find(|&&x| v["size"].as_f64().map(|f| f as f32) == Some(x))
    {
        scene.size = size
    }
    if let Some(&fade) = TIMES
        .iter()
        .find(|&&x| v["fade"].as_f64().map(|f| f as f32) == Some(x))
    {
        scene.fade = fade
    }
    let sound = SOUNDS
        .iter()
        .position(|s| s.0 == v["effect"].as_str().unwrap_or("thock"))
        .unwrap_or(0);

    (scene, sound)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let dir = std::env::temp_dir().join(format!("tinyhand-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut config = Config {
            dir: dir.clone(),
            previous: String::new(),
            shortcuts: Shortcuts::default(),
            hold_space: true,
        };
        let (mut scene, sound) =
            decode(json!({"style":"unknown","size":999,"fade":-3,"effect":"invalid"}));
        assert_eq!((scene.style, scene.size, scene.fade), (0, 0.13, 3.));
        config.save(&scene, sound, true).unwrap();
        scene.sound = false;
        scene.ink_color = Some(0x013579);
        scene.thickness = 14;
        assert_eq!(scene.mode, crate::theme::Mode::System);
        assert!(!scene.layout.auto_hide && scene.layout.snap);
        scene.layout.auto_hide = true;
        scene.layout.snap = false;
        scene.layout.hidden = 1025;
        scene.layout.position = [0.27, 0.13];
        scene.mode = crate::theme::Mode::Dark;
        let mut favorites = scene.favorites;
        favorites.pin(3, 17);
        scene.set_favorites(favorites);
        config.save(&scene, sound, false).unwrap();
        let (saved, _) = config.load().unwrap();
        assert!(!saved.sound);
        assert_eq!(saved.layout, scene.layout);
        assert_eq!(saved.mode, scene.mode);
        assert_eq!(saved.favorites, favorites);
        assert_eq!((saved.ink_color, saved.thickness), (Some(0x013579), 14));
        let state: Value =
            serde_json::from_slice(&fs::read(dir.join("state.json")).unwrap()).unwrap();
        assert_eq!(state["active"], false);
        config.cleanup();
        fs::write(dir.join("settings.json"), b"{").unwrap();
        assert!(config.load().is_err());
        let backup = dir.join(format!("settings.invalid.{}.json", std::process::id()));
        assert_eq!(fs::read(&backup).unwrap(), b"{");
        fs::remove_file(backup).unwrap();
        fs::remove_file(dir.join("settings.json")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
