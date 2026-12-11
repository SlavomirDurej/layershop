//! The engine's node packs ([`photocraft_aigen::nodes`], the upscalers' that ComfyUI has no
//! nodes of its own for): where a pack goes in each engine the Local AI setup installed, and
//! which of its files are missing there.

#[cfg(not(target_arch = "wasm32"))]
use photocraft_aigen::nodes::{NodePack, PackFile};
#[cfg(not(target_arch = "wasm32"))]
use crate::Session;

/// Where a model's node pack goes: its folder under `custom_nodes` in each engine File › Set Up
/// Local AI installed. `None` for a ComfyUI of the user's own, which LayerShop doesn't change:
/// its nodes are the user's to add.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn pack_dirs(s: &Session, pack: &NodePack) -> Option<Vec<std::path::PathBuf>> {
    use photocraft_aisetup::{plan, runtime, state};
    let record = s.ai_setup.record();
    let engine_dir = record.choices.engine_dir.trim().to_string();
    if record.phase != state::Phase::Done || record.choices.route != plan::Route::Managed || engine_dir.is_empty() {
        return None;
    }
    let engines = runtime::installed_engines(std::path::Path::new(&engine_dir));
    Some(engines.into_iter().map(|(root, _)| root.join("ComfyUI").join("custom_nodes").join(pack.folder)).collect())
}

/// The files of `pack` missing from `dirs` (or not at their pinned size): where each goes, and
/// what it is. None when there are no `dirs` (a ComfyUI of the user's own).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn missing(pack: &'static NodePack, dirs: Option<&[std::path::PathBuf]>) -> Vec<(std::path::PathBuf, &'static PackFile)> {
    let Some(dirs) = dirs else { return Vec::new() };
    let mut out = Vec::new();
    for dir in dirs {
        for file in pack.files {
            let path = file.path.split('/').fold(dir.clone(), |p, part| p.join(part));
            if std::fs::metadata(&path).map(|m| m.len()).ok() != Some(file.size) {
                out.push((path, file));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_pack_is_missing_until_each_file_is_there_at_its_size() {
        let pack = &photocraft_aigen::upscale::KSR_NODES;
        let dir = tempfile::tempdir().unwrap();
        let dirs = [dir.path().join("a"), dir.path().join("b")];
        assert_eq!(super::missing(pack, Some(&dirs)).len(), pack.files.len() * 2);
        let path_of = |d: &std::path::Path, f: &photocraft_aigen::nodes::PackFile| f.path.split('/').fold(d.to_path_buf(), |p, part| p.join(part));
        for d in &dirs {
            for f in pack.files {
                let path = path_of(d, f);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, vec![b'x'; f.size as usize]).unwrap();
            }
        }
        assert!(super::missing(pack, Some(&dirs)).is_empty());
        // A file cut short is fetched again; a ComfyUI of the user's own has nothing missing here.
        std::fs::write(path_of(&dirs[1], &pack.files[0]), b"short").unwrap();
        assert_eq!(super::missing(pack, Some(&dirs)).len(), 1);
        assert!(super::missing(pack, None).is_empty());
    }
}
