//! ComfyUI node packs that models run on when ComfyUI has no nodes of its own for them: each is
//! pinned to one commit, file by file with its size and checksum, and installed only with the
//! model that needs it, into the engine the Local AI setup installed.

/// One file of a node pack, as its commit has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackFile {
    /// Its path inside the pack, with `/`.
    pub path: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// A ComfyUI node pack a model runs on, pinned to one commit: only these files are installed, each
/// checked against its checksum, into the engine's `custom_nodes/<folder>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodePack {
    pub name: &'static str,
    /// Its folder under `custom_nodes`.
    pub folder: &'static str,
    /// `owner/repository` on GitHub.
    pub repo: &'static str,
    pub commit: &'static str,
    pub licence: &'static str,
    /// The files the nodes run with and their licences; the rest of the repository (pictures,
    /// example workflows, tools) is not installed.
    pub files: &'static [PackFile],
}

impl NodePack {
    /// Where `file` is downloaded from: the pinned commit's own bytes.
    pub fn url(&self, file: &PackFile) -> String {
        format!("https://raw.githubusercontent.com/{}/{}/{}", self.repo, self.commit, file.path)
    }

    /// The pack's page.
    pub fn page(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    /// Its size in bytes.
    pub fn size(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }
}

/// Silmas-Labs' ComfyUI-Ideogram46 (Apache-2.0, Markus Reinke): Ideogram 4.6's reference
/// images, its edits and Snapback on ComfyUI's own Ideogram 4 model, with no Python packages of
/// its own (OpenCV is optional; without it Snapback uses SciPy, which ships with ComfyUI). Used by
/// LayerShop with its author's agreement (2026-12-05) until ComfyUI has nodes of its own for 4.6.
/// Reviewed at this commit (2026-12-05): besides Python's own library it imports only torch, numpy,
/// safetensors, PIL, SciPy, typing_extensions and ComfyUI, loads weights with safetensors alone, reaches no network, runs no other program, and
/// writes files only when its Convert Weights node is run (into the models folders, under names of
/// its own). On loading it adds Ideogram 4.6 to ComfyUI's model detection and registers its
/// nodes. Its browser script (`web/`, which changes how every node's text box treats a JSON
/// prompt in ComfyUI's own editor) is not installed: LayerShop doesn't use that editor. A new
/// commit is reviewed again before it is pinned.
pub const IDEOGRAM46_NODES: NodePack = NodePack {
    name: "ComfyUI-Ideogram46",
    folder: "ComfyUI-Ideogram46",
    repo: "Silmas-Labs/ComfyUI-Ideogram46",
    commit: "57596561057026f8741474eacd0ffc2651cbbe0a",
    licence: "Apache-2.0",
    files: &[
        PackFile { path: "__init__.py", size: 432, sha256: "4550fa973c7eb8cbbd1d573d0d030f68a786893105b0fa7f3afb86f2c40159d6" },
        PackFile { path: "ideogram46/__init__.py", size: 0, sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855" },
        PackFile { path: "ideogram46/convert.py", size: 12_611, sha256: "4577e3b3c67343f5a2551ef707a5ec175334d5570fbfa55e316282bb568abcdb" },
        PackFile { path: "ideogram46/convert_node.py", size: 5_222, sha256: "3d8afcbcfb85f47fb1905a3d4b119e8f42928c45b4fddd4fc61dd4d570d9a182" },
        PackFile { path: "ideogram46/model.py", size: 8_620, sha256: "937fffa04ec3a908c9d4907fff8850f8d552f3cae5881afa3bdd980a8037e3a7" },
        PackFile { path: "ideogram46/nodes.py", size: 12_171, sha256: "ea4601977f629dbea84e6b7877d6682021aafeac0f760e019ca3f7d56e70d387" },
        PackFile { path: "ideogram46/registry.py", size: 2_289, sha256: "9eeb9dd4b6795fdd9681829cd224cbca065d3b1e49d738f54e12ddf72d3cb3ac" },
        PackFile { path: "ideogram46/sampling.py", size: 9_802, sha256: "9a1ec3a05ee3fe2a50facfae1a585501ae8ec8b89e2b2a59c5a5a96e7ee9d296" },
        PackFile { path: "LICENSE", size: 11_356, sha256: "43070e2d4e532684de521b885f385d0841030efa2b1a20bafb76133a5e1379c1" },
        PackFile { path: "NOTICE", size: 810, sha256: "6d2e75dee6924dabfe9a574abeb48d8f43b9a65069f62a4b50843fe86ced073b" },
    ],
};

/// The node that tells whether an engine has [`IDEOGRAM46_NODES`]: it takes 4.6's reference
/// images.
pub const IDEOGRAM46_CONDITIONING: &str = "Ideogram46Conditioning";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pack_is_pinned_file_by_file_inside_its_folder() {
        let packs = [&IDEOGRAM46_NODES, &crate::upscale::KSR_NODES, &crate::upscale::STEPPE_NODES];
        for pack in packs {
            assert!(pack.commit.len() == 40 && pack.commit.bytes().all(|b| b.is_ascii_hexdigit()), "{}", pack.name);
            for f in pack.files {
                assert!(f.sha256.len() == 64 && f.sha256.bytes().all(|b| b.is_ascii_hexdigit()), "{} {}", pack.name, f.path);
                assert!(!f.path.starts_with('/') && f.path.split('/').all(|part| !part.is_empty() && part != ".." && part != "."), "{} {}", pack.name, f.path);
                assert!(pack.url(f).ends_with(&format!("/{}/{}", pack.commit, f.path)));
            }
        }
        assert!(IDEOGRAM46_NODES.files.iter().any(|f| f.path == "LICENSE") && IDEOGRAM46_NODES.files.iter().any(|f| f.path == "NOTICE"));
    }
}
