use std::path::{Path, PathBuf};
use std::fs;

#[derive(Debug, Clone)]
pub struct FabricConfig {
    pub mc_version: String,
    pub loader_version: String,
}

#[derive(Debug)]
pub struct FabricInstaller {
    pub base_dir: PathBuf,
}

impl FabricInstaller {
    pub fn new(base_dir: impl AsRef<Path>) -> Self {
        Self {
            base_dir: base_dir.as_ref().to_path_buf(),
        }
    }

    pub fn resolve_path(&self, config: &FabricConfig) -> PathBuf {
        self.base_dir
            .join("fabric")
            .join(format!("{}-{}", config.mc_version, config.loader_version))
    }

    pub fn is_installed(&self, config: &FabricConfig) -> bool {
        self.resolve_path(config).exists()
    }

    pub fn install(&self, config: &FabricConfig) -> bool {
        let path = self.resolve_path(config);

        if path.exists() {
            return true;
        }

        fs::create_dir_all(&path).is_ok()
    }

    pub fn build_launch_argument(&self, config: &FabricConfig) -> String {
        format!(
            "-Dfabric.loader={}-{}",
            config.mc_version,
            config.loader_version
        )
    }
}