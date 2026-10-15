//! Works out which engine a game was built with, from its files alone.
//!
//! Ferry can only run a game on iPhone if it has an iOS build of that game's
//! engine, so the engine decides everything. Detection only looks at file names
//! and a few magic bytes; it never runs or modifies the game.

use serde::Serialize;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Engine {
    Love,
    RenPy,
    RpgMakerMvMz,
    Godot,
    Fna,
    RpgMakerRgss,
    GameMaker,
    Unity,
    Unreal,
    Source,
    Unknown,
}

/// How far Ferry is from running an engine. Ordered best-first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Support {
    /// The engine Ferry is being built around first.
    FirstTarget,
    /// Has an open-source engine that can run on iOS; on the roadmap.
    Planned,
    /// Might be possible; needs someone to investigate.
    Research,
    /// Compiled native code for PC. Cannot run on iPhone without translation.
    Unsupported,
    Unknown,
}

impl Engine {
    pub fn label(self) -> &'static str {
        match self {
            Engine::Love => "LÖVE",
            Engine::RenPy => "Ren'Py",
            Engine::RpgMakerMvMz => "RPG Maker MV/MZ",
            Engine::Godot => "Godot",
            Engine::Fna => "FNA / XNA / MonoGame",
            Engine::RpgMakerRgss => "RPG Maker XP/VX/Ace",
            Engine::GameMaker => "GameMaker",
            Engine::Unity => "Unity",
            Engine::Unreal => "Unreal",
            Engine::Source => "Source",
            Engine::Unknown => "Unrecognized",
        }
    }

    pub fn support(self) -> Support {
        match self {
            Engine::Love => Support::FirstTarget,
            Engine::RenPy | Engine::RpgMakerMvMz | Engine::Godot | Engine::Fna => Support::Planned,
            Engine::RpgMakerRgss | Engine::GameMaker => Support::Research,
            Engine::Unity | Engine::Unreal | Engine::Source => Support::Unsupported,
            Engine::Unknown => Support::Unknown,
        }
    }
}

impl Support {
    pub fn label(self) -> &'static str {
        match self {
            Support::FirstTarget => "first target",
            Support::Planned => "planned",
            Support::Research => "needs research",
            Support::Unsupported => "unsupported",
            Support::Unknown => "unrecognized",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Detection {
    pub engine: Engine,
    /// The file(s) that gave the engine away, so reports can be checked.
    pub evidence: String,
}

/// Relative, lower-cased, `/`-separated paths of files in a game folder.
struct Listing {
    root: PathBuf,
    files: Vec<String>,
}

const MAX_DEPTH: usize = 4;
const MAX_FILES: usize = 50_000;

impl Listing {
    fn of(root: &Path) -> Listing {
        let mut files = Vec::new();
        walk(root, root, 0, &mut files);
        Listing {
            root: root.to_path_buf(),
            files,
        }
    }

    fn find(&self, pred: impl Fn(&str) -> bool) -> Option<&str> {
        self.files.iter().map(String::as_str).find(|f| pred(f))
    }

    fn all(&self, pred: impl Fn(&str) -> bool) -> impl Iterator<Item = &str> {
        self.files
            .iter()
            .map(String::as_str)
            .filter(move |f| pred(f))
    }

    fn path(&self, rel: &str) -> Option<PathBuf> {
        // `files` is lower-cased for matching; recover the real on-disk name.
        let mut path = self.root.clone();
        for part in rel.split('/') {
            let entry = fs::read_dir(&path)
                .ok()?
                .flatten()
                .find(|e| e.file_name().to_string_lossy().to_lowercase() == part)?;
            path.push(entry.file_name());
        }
        Some(path)
    }
}

fn walk(root: &Path, dir: &Path, depth: usize, out: &mut Vec<String>) {
    if depth > MAX_DEPTH || out.len() >= MAX_FILES {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            walk(root, &path, depth + 1, out);
        } else if let Ok(rel) = path.strip_prefix(root) {
            let rel = rel.to_string_lossy().replace('\\', "/").to_lowercase();
            out.push(rel);
        }
    }
}

fn file_name(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

pub fn detect(game_dir: &Path) -> Detection {
    let files = Listing::of(game_dir);
    let found = |engine, evidence: &str| Detection {
        engine,
        evidence: evidence.to_string(),
    };

    // Commercial engines first: their markers are unambiguous, and their games
    // often ship files (e.g. Wwise `.pck` sound banks) that look like others'.
    if let Some(f) = files.find(|f| {
        let n = file_name(f);
        n.starts_with("unityplayer.") || f.ends_with("_data/globalgamemanagers")
    }) {
        return found(Engine::Unity, f);
    }
    // Unreal 4/5 ship `Content/Paks/*.pak`; Unreal 3 ships cooked `.upk` packages.
    if let Some(f) =
        files.find(|f| (f.contains("content/paks/") && f.ends_with(".pak")) || f.ends_with(".upk"))
    {
        return found(Engine::Unreal, f);
    }
    if let Some(f) = files.find(|f| file_name(f) == "gameinfo.txt")
        && files.find(|f| f.ends_with(".vpk")).is_some()
    {
        return found(Engine::Source, f);
    }

    if let Some(d) = detect_love(&files) {
        return d;
    }
    if let Some(f) =
        files.find(|f| f.ends_with(".rpa") || f.ends_with(".rpyc") || f.starts_with("renpy/"))
    {
        return found(Engine::RenPy, f);
    }
    if let Some(f) = files.find(|f| f.ends_with("js/rpg_core.js") || f.ends_with("js/rmmz_core.js"))
    {
        return found(Engine::RpgMakerMvMz, f);
    }
    if let Some(d) = detect_godot(&files) {
        return d;
    }
    if let Some(f) = files.find(|f| {
        let n = file_name(f);
        n == "fna.dll" || n == "monogame.framework.dll" || n.starts_with("microsoft.xna.framework")
    }) {
        return found(Engine::Fna, f);
    }
    if let Some(f) = files.find(|f| {
        f.ends_with(".rgssad") || f.ends_with(".rgss2a") || f.ends_with(".rgss3a") || {
            let n = file_name(f);
            n.starts_with("rgss") && n.ends_with(".dll")
        }
    }) {
        return found(Engine::RpgMakerRgss, f);
    }
    if let Some(f) = files.find(|f| {
        matches!(
            file_name(f),
            "data.win" | "game.unx" | "game.ios" | "game.droid"
        )
    }) {
        return found(Engine::GameMaker, f);
    }

    found(Engine::Unknown, "no known engine files")
}

/// LÖVE games ship game data as a `.love` zip, or "fused" onto the end of the
/// executable (Balatro does this). Either way the archive contains `main.lua`.
fn detect_love(files: &Listing) -> Option<Detection> {
    if let Some(f) = files.find(|f| f.ends_with(".love")) {
        return Some(Detection {
            engine: Engine::Love,
            evidence: f.to_string(),
        });
    }
    let runtime =
        files.find(|f| matches!(file_name(f), "love.dll" | "liblove.so" | "liblove-11.so"));
    for exe in files.all(|f| f.ends_with(".exe") || !file_name(f).contains('.')) {
        let Some(path) = files.path(exe) else {
            continue;
        };
        if zip_contains(&path, "main.lua").unwrap_or(false) {
            return Some(Detection {
                engine: Engine::Love,
                evidence: format!("main.lua fused into {exe}"),
            });
        }
    }
    runtime.map(|f| Detection {
        engine: Engine::Love,
        evidence: format!("{f} (game data not found)"),
    })
}

/// Godot packs start with the magic `GDPC`, or end with it when embedded in the
/// executable. Checking the magic avoids mistaking Wwise `.pck` files for Godot.
fn detect_godot(files: &Listing) -> Option<Detection> {
    for pck in files.all(|f| f.ends_with(".pck")).take(8) {
        if files
            .path(pck)
            .and_then(|p| read_at(&p, SeekFrom::Start(0)))
            == Some(*b"GDPC")
        {
            return Some(Detection {
                engine: Engine::Godot,
                evidence: pck.to_string(),
            });
        }
    }
    for exe in files.all(|f| f.ends_with(".exe")) {
        if files.path(exe).and_then(|p| read_at(&p, SeekFrom::End(-4))) == Some(*b"GDPC") {
            return Some(Detection {
                engine: Engine::Godot,
                evidence: format!("pack embedded in {exe}"),
            });
        }
    }
    None
}

fn read_at(path: &Path, pos: SeekFrom) -> Option<[u8; 4]> {
    let mut f = File::open(path).ok()?;
    f.seek(pos).ok()?;
    let mut buf = [0; 4];
    f.read_exact(&mut buf).ok()?;
    Some(buf)
}

/// Whether a zip archive, possibly with other data (an executable) in front of
/// it, contains an entry named `wanted`. Only reads the archive's directory.
pub fn zip_contains(path: &Path, wanted: &str) -> std::io::Result<bool> {
    const EOCD_SIG: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
    const CDIR_SIG: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];

    let mut f = File::open(path)?;
    let len = f.metadata()?.len();
    // The end-of-central-directory record is 22 bytes plus up to 64 KiB of comment.
    let tail_len = len.min(22 + 65_535);
    f.seek(SeekFrom::Start(len - tail_len))?;
    let mut tail = vec![0; tail_len as usize];
    f.read_exact(&mut tail)?;

    let Some(eocd) = (0..tail.len().saturating_sub(21))
        .rev()
        .find(|&i| tail[i..i + 4] == EOCD_SIG)
    else {
        return Ok(false);
    };
    let u32_at =
        |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as u64;
    let u16_at = |b: &[u8], i: usize| u16::from_le_bytes([b[i], b[i + 1]]) as usize;

    // Use the directory's size rather than its stored offset: when the zip is
    // appended to an executable, stored offsets are relative to the zip's start.
    let cdir_size = u32_at(&tail, eocd + 12);
    let eocd_pos = len - tail_len + eocd as u64;
    if cdir_size > eocd_pos || cdir_size > 64 * 1024 * 1024 {
        return Ok(false);
    }
    f.seek(SeekFrom::Start(eocd_pos - cdir_size))?;
    let mut cdir = vec![0; cdir_size as usize];
    f.read_exact(&mut cdir)?;

    let mut i = 0;
    while i + 46 <= cdir.len() && cdir[i..i + 4] == CDIR_SIG {
        let name_len = u16_at(&cdir, i + 28);
        let extra_len = u16_at(&cdir, i + 30);
        let comment_len = u16_at(&cdir, i + 32);
        let name = cdir.get(i + 46..i + 46 + name_len).unwrap_or_default();
        if name == wanted.as_bytes() {
            return Ok(true);
        }
        i += 46 + name_len + extra_len + comment_len;
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> TempDir {
            let dir =
                std::env::temp_dir().join(format!("ferry-test-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }

        fn file(&self, rel: &str, contents: &[u8]) -> &TempDir {
            let path = self.0.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
            self
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A one-entry, uncompressed zip archive.
    fn tiny_zip(name: &str, data: &[u8]) -> Vec<u8> {
        let mut z = Vec::new();
        let n = name.len() as u16;
        let sz = data.len() as u32;
        z.write_all(&[
            0x50, 0x4b, 0x03, 0x04, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ])
        .unwrap();
        z.write_all(&sz.to_le_bytes()).unwrap();
        z.write_all(&sz.to_le_bytes()).unwrap();
        z.write_all(&n.to_le_bytes()).unwrap();
        z.write_all(&[0, 0]).unwrap();
        z.write_all(name.as_bytes()).unwrap();
        z.write_all(data).unwrap();
        let cdir_start = z.len() as u32;
        z.write_all(&[
            0x50, 0x4b, 0x01, 0x02, 20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ])
        .unwrap();
        z.write_all(&sz.to_le_bytes()).unwrap();
        z.write_all(&sz.to_le_bytes()).unwrap();
        z.write_all(&n.to_le_bytes()).unwrap();
        z.write_all(&[0; 12]).unwrap(); // extra, comment, disk, attrs
        z.write_all(&0u32.to_le_bytes()).unwrap(); // local header offset
        z.write_all(name.as_bytes()).unwrap();
        let cdir_size = z.len() as u32 - cdir_start;
        z.write_all(&[0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0, 1, 0, 1, 0])
            .unwrap();
        z.write_all(&cdir_size.to_le_bytes()).unwrap();
        z.write_all(&cdir_start.to_le_bytes()).unwrap();
        z.write_all(&[0, 0]).unwrap();
        z
    }

    #[test]
    fn detects_love_fused_into_exe() {
        let mut exe = b"MZ fake windows executable".repeat(100);
        exe.extend(tiny_zip("main.lua", b"function love.load() end"));
        let dir = TempDir::new("love");
        dir.file("Balatro.exe", &exe).file("love.dll", b"");
        let d = detect(&dir.0);
        assert_eq!(d.engine, Engine::Love);
        assert!(
            d.evidence.contains("main.lua fused into balatro.exe"),
            "{}",
            d.evidence
        );
    }

    #[test]
    fn zip_without_main_lua_is_not_love() {
        let dir = TempDir::new("notlove");
        dir.file("Game.exe", &tiny_zip("readme.txt", b"hi"));
        assert_eq!(detect(&dir.0).engine, Engine::Unknown);
    }

    #[test]
    fn wwise_pck_is_not_godot_but_gdpc_is() {
        let dir = TempDir::new("pck");
        dir.file("Audio/Init.pck", b"AKPK....");
        assert_eq!(detect(&dir.0).engine, Engine::Unknown);
        dir.file("Game.pck", b"GDPC....");
        assert_eq!(detect(&dir.0).engine, Engine::Godot);
    }

    #[test]
    fn detects_common_engines() {
        let cases: &[(&str, Engine)] = &[
            ("game/archive.rpa", Engine::RenPy),
            ("www/js/rpg_core.js", Engine::RpgMakerMvMz),
            ("FNA.dll", Engine::Fna),
            ("Game.rgss3a", Engine::RpgMakerRgss),
            ("data.win", Engine::GameMaker),
            ("UnityPlayer.dll", Engine::Unity),
            ("MyGame/Content/Paks/MyGame-Windows.pak", Engine::Unreal),
            ("WillowGame/CookedPCConsole/Startup.upk", Engine::Unreal),
        ];
        for (i, (file, engine)) in cases.iter().enumerate() {
            let dir = TempDir::new(&format!("engine{i}"));
            dir.file(file, b"");
            assert_eq!(detect(&dir.0).engine, *engine, "{file}");
        }
    }
}
