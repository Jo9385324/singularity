use std::path::{Path, PathBuf};

use crate::minecraft::versions::VersionJson;

#[derive(Debug, Clone)]
pub enum OsType {
    Windows,
    Linux,
    Mac,
    Unknown,
}

pub struct ClasspathBuilder {
    base_dir: PathBuf,
}

impl ClasspathBuilder {

    pub fn new(base_dir: impl AsRef<Path>) -> Self {
        Self {
            base_dir: base_dir.as_ref().to_path_buf(),
        }
    }

    fn current_os() -> OsType {
        if cfg!(windows) {
            OsType::Windows
        } else if cfg!(target_os = "linux") {
            OsType::Linux
        } else if cfg!(target_os = "macos") {
            OsType::Mac
        } else {
            OsType::Unknown
        }
    }

    /// Build classpath with OS rule filtering
    pub fn build(&self, version_json: &VersionJson) -> String {

        let os = Self::current_os();

        let mut entries: Vec<String> = Vec::new();

        for library in &version_json.libraries {

            // Library rule filtering placeholder
            // Production version should parse "rules" field

            if let Some(artifact) = &library.downloads.artifact {

                let path = self.base_dir.join(&artifact.path);

                if path.exists() {
                    entries.push(path.to_string_lossy().to_string());
                }
            }
        }

        entries.join(if cfg!(windows) { ";" } else { ":" })
    }
}