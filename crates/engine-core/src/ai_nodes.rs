//! The engine's node packs ([`photocraft_aigen::nodes`]): where a pack goes in each engine the
//! Local AI setup installed, and which of its files are missing there.
//!
//! - `ai.modelNodes` says whether a generation model's node pack ([`photocraft_aigen::Family::nodes`],
//!   Ideogram 4.6's for its edits) is in the engine the setup installed.
//! - `ai.modelNodesInstall` downloads it there, each file from its pinned commit with its
//!   checksum, and restarts the engine to load it. A ComfyUI of the user's own is theirs to add
//!   nodes to: the answer says which, and where they are.

#[cfg(not(target_arch = "wasm32"))]
use photocraft_aigen::nodes::PackFile;
use photocraft_aigen::nodes::NodePack;
use serde_json::{Value, json};

use crate::ai_cmds::{bad, settings};
use crate::commands::CommandSpec;
use crate::{EngineError, Result, Session};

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

/// Is `pack` in every engine the setup installed? `None`: the engine is a ComfyUI of the user's
/// own (or none is set up), whose nodes LayerShop doesn't look into. It reads the disk: not for
/// every frame.
#[cfg(not(target_arch = "wasm32"))]
pub fn pack_installed(s: &Session, pack: &'static NodePack) -> Option<bool> {
    let dirs = pack_dirs(s, pack)?;
    Some(!dirs.is_empty() && missing(pack, Some(&dirs)).is_empty())
}

#[cfg(target_arch = "wasm32")]
pub fn pack_installed(_: &Session, _: &'static NodePack) -> Option<bool> {
    None
}

/// The node pack of the model `p.model` names (an id of the settings' models), and its name.
fn model_pack(s: &Session, cmd: &str, p: &Value) -> Result<(String, Option<&'static NodePack>)> {
    let id = p.get("model").and_then(Value::as_str).ok_or_else(|| bad(cmd, "missing `model`: the id of a model in the settings"))?;
    let settings = settings(s);
    let model = settings.model(id).filter(|_| !id.trim().is_empty()).ok_or_else(|| bad(cmd, format!("no model has the id `{id}`")))?;
    let pack = if model.provider.is_local() { model.family.nodes() } else { None };
    let name = if model.name.trim().is_empty() { model.family.label().to_string() } else { model.name.clone() };
    Ok((name, pack))
}

fn pack_json(pack: &NodePack) -> Value {
    json!({"name": pack.name, "page": pack.page(), "commit": pack.commit, "licence": pack.licence, "size": pack.size()})
}

fn status(s: &mut Session, p: &Value) -> Result<Value> {
    let (name, pack) = model_pack(s, "ai.modelNodes", p)?;
    let model = p.get("model").cloned().unwrap_or(Value::Null);
    let Some(pack) = pack else { return Ok(json!({"model": model, "name": name, "nodes": Value::Null})) };
    Ok(json!({"model": model, "name": name, "nodes": pack_json(pack), "installed": pack_installed(s, pack)}))
}

#[cfg(not(target_arch = "wasm32"))]
fn install(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "ai.modelNodesInstall";
    let (name, pack) = model_pack(s, cmd, p)?;
    let model = p.get("model").cloned().unwrap_or(Value::Null);
    let Some(pack) = pack else {
        return Err(bad(cmd, format!("{name} runs on ComfyUI's own nodes: it has no node pack to install")));
    };
    let Some(dirs) = pack_dirs(s, pack) else {
        return Err(EngineError::Other(format!(
            "{name} needs the {} nodes ({}). LayerShop adds them only to the engine File \u{203a} Set Up Local AI installed: add them to your own ComfyUI (its manager lists them), then restart it",
            pack.name,
            pack.page()
        )));
    };
    let files: Vec<(std::path::PathBuf, photocraft_aisetup::manifest::FileEntry)> = missing(pack, Some(&dirs))
        .into_iter()
        .map(|(dest, f)| (dest, photocraft_aisetup::manifest::FileEntry { url: pack.url(f), size: f.size, sha256: f.sha256.to_string(), gated: false }))
        .collect();
    if dirs.is_empty() {
        return Err(EngineError::Other("The Local AI setup's engine is not on this computer any more: run File \u{203a} Set Up Local AI again".into()));
    }
    if files.is_empty() {
        return Ok(json!({"model": model, "nodes": pack_json(pack), "installed": true, "downloaded": false}));
    }
    let nodes = pack_json(pack);
    crate::ai_bg_cmds::fetch_model(s, "Install Model Nodes", pack.name, None, &[], files, move |_| {
        json!({"model": model, "nodes": nodes, "installed": true, "downloaded": true})
    })
}

#[cfg(target_arch = "wasm32")]
fn install(_: &mut Session, _: &Value) -> Result<Value> {
    Err(EngineError::Other("Installing nodes needs the desktop app".into()))
}

fn can_install(s: &Session) -> std::result::Result<(), String> {
    if s.ai.transport.is_none() {
        return Err("installing nodes needs the desktop app".into());
    }
    Ok(())
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: "ai.modelNodes",
            label: "Model Nodes",
            menu: &[],
            shortcut: None,
            params: r##"{"model":str (a model id of the settings)} → {model,name,nodes:{name,page,commit,licence,size (bytes)}|null (null: it runs on ComfyUI's own nodes),installed?:bool|null (null: a ComfyUI of your own, whose nodes LayerShop doesn't look into)}: the node pack a model runs on beside ComfyUI's own nodes (Ideogram 4.6's edits), and whether it is in the engine File › Set Up Local AI installed"##,
            enabled: |_| Ok(()),
            run: status,
            journal: false,
        },
        CommandSpec {
            id: "ai.modelNodesInstall",
            label: "Install Model Nodes",
            menu: &[],
            shortcut: None,
            params: r##"{"model":str (a model id of the settings)} → {model,nodes,installed:true,downloaded (false: they were there already)}: downloads the model's node pack into each engine File › Set Up Local AI installed, file by file from its pinned commit with its checksum, and restarts the engine to load it. A ComfyUI of your own is refused, with the pack's page: its nodes are yours to add. A background job (cancellable)"##,
            enabled: can_install,
            run: install,
            journal: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use photocraft_aigen::{Family, Model, Request, Response, Transport};
    use serde_json::json;

    use crate::Session;

    struct Offline;

    impl Transport for Offline {
        fn send(&self, _: &Request) -> photocraft_aigen::Result<Response> {
            Ok(Response { status: 404, body: Vec::new() })
        }
    }

    /// Ideogram 4.6 and Z-Image in the settings, and a network, with no Local AI set up.
    fn session() -> Session {
        let mut s = crate::install::session();
        let models = [Model { id: "i46".into(), ..Family::Ideogram46.preset() }, Model { id: "z".into(), ..Family::ZImage.preset() }];
        s.execute("prefs.set", json!({"path": "integrations.ai.models", "value": serde_json::to_value(models).unwrap()})).unwrap();
        s.ai.transport = Some(Arc::new(Offline));
        s
    }

    #[test]
    fn a_models_node_pack_is_offered_for_the_setups_engine_alone() {
        let mut s = session();
        let i46 = s.execute("ai.modelNodes", json!({"model": "i46"})).unwrap();
        assert_eq!((&i46["nodes"]["name"], &i46["nodes"]["licence"]), (&json!("ComfyUI-Ideogram46"), &json!("Apache-2.0")));
        // No engine of the setup's: LayerShop doesn't look into a ComfyUI it didn't install.
        assert!(i46["installed"].is_null(), "{i46}");
        assert!(s.execute("ai.modelNodes", json!({"model": "z"})).unwrap()["nodes"].is_null());
        // Nor adds nodes to one: the answer says which, and where they are.
        let e = s.execute("ai.modelNodesInstall", json!({"model": "i46"})).unwrap_err().to_string();
        assert!(e.contains("ComfyUI-Ideogram46") && e.contains("github.com/Silmas-Labs/ComfyUI-Ideogram46"), "{e}");
        // A model on ComfyUI's own nodes has none to install, and an unknown id is refused.
        assert!(s.execute("ai.modelNodesInstall", json!({"model": "z"})).unwrap_err().to_string().contains("no node pack"));
        assert!(s.execute("ai.modelNodes", json!({"model": "nope"})).is_err());
        assert!(s.execute("ai.modelNodesInstall", json!({})).is_err());
    }

    #[test]
    fn a_pack_is_missing_until_each_file_is_there_at_its_size() {
        let pack = &photocraft_aigen::nodes::IDEOGRAM46_NODES;
        let dir = tempfile::tempdir().unwrap();
        let dirs = [dir.path().join("a"), dir.path().join("b")];
        assert_eq!(super::missing(pack, Some(&dirs)).len(), pack.files.len() * 2);
        for d in &dirs {
            for f in pack.files {
                let path = f.path.split('/').fold(d.clone(), |p, part| p.join(part));
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, vec![b'x'; f.size as usize]).unwrap();
            }
        }
        assert!(super::missing(pack, Some(&dirs)).is_empty());
        // A file cut short is fetched again; a ComfyUI of the user's own has nothing missing here.
        std::fs::write(dirs[1].join("ideogram46").join("nodes.py"), b"short").unwrap();
        assert_eq!(super::missing(pack, Some(&dirs)).len(), 1);
        assert!(super::missing(pack, None).is_empty());
    }
}
