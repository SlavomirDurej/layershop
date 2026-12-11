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

#[cfg(test)]
mod tests {
    #[test]
    fn every_pack_is_pinned_file_by_file_inside_its_folder() {
        let packs = [&crate::upscale::KSR_NODES, &crate::upscale::STEPPE_NODES];
        for pack in packs {
            assert!(pack.commit.len() == 40 && pack.commit.bytes().all(|b| b.is_ascii_hexdigit()), "{}", pack.name);
            for f in pack.files {
                assert!(f.sha256.len() == 64 && f.sha256.bytes().all(|b| b.is_ascii_hexdigit()), "{} {}", pack.name, f.path);
                assert!(!f.path.starts_with('/') && f.path.split('/').all(|part| !part.is_empty() && part != ".." && part != "."), "{} {}", pack.name, f.path);
                assert!(pack.url(f).ends_with(&format!("/{}/{}", pack.commit, f.path)));
            }
        }
    }
}
