use std::path::{Path, PathBuf};
use std::fs;

#[derive(Debug, Clone)]
pub struct NeoForgeConfig {
    pub mc_version: String,
    pub neoforge_version: String,
}

#[derive(Debug)]
pub struct NeoForgeInstaller {
    pub base_dir: PathBuf,
}

impl NeoForgeInstaller {
    pub fn new(base_dir: impl AsRef<Path>) -> Self {
        Self {
            base_dir: base_dir.as_ref().to_path_buf(),
        }
    }

    pub fn resolve_path(&self, config: &NeoForgeConfig) -> PathBuf {
        self.base_dir
            .join("neoforge")
            .join(format!("{}-{}", config.mc_version, config.neoforge_version))
    }

    pub fn is_installed(&self, config: &NeoForgeConfig) -> bool {
        self.resolve_path(config).exists()
    }

    pub fn install(&self, config: &NeoForgeConfig) -> bool {
        let path = self.resolve_path(config);

        if path.exists() {
            return true;
        }

        fs::create_dir_all(&path).is_ok()
    }

    pub fn build_launch_argument(&self, config: &NeoForgeConfig) -> String {
        format!(
            "-Dneoforge.version={}-{}",
            config.mc_version,
            config.neoforge_version
        )
    }
}