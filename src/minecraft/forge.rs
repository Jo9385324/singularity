use std::fs;
use std::path::{Path, PathBuf};

use crate::minecraft::versions::ModLoader;

/// Memory configuration for JVM
#[derive(Debug, Clone)]
pub struct MemoryConfig {
    pub min_mb: u32,
    pub max_mb: u32,
}

impl MemoryConfig {
    pub fn new(min_mb: u32, max_mb: u32) -> Self {
        Self { min_mb, max_mb }
    }

    pub fn to_jvm_args(&self) -> Vec<String> {
        vec![
            format!("-Xms{}M", self.min_mb),
            format!("-Xmx{}M", self.max_mb),
        ]
    }
}

/// Minecraft instance configuration
#[derive(Debug, Clone)]
pub struct InstanceConfig {
    pub id: String,
    pub version: String,
    pub loader: ModLoader,
    pub game_dir: PathBuf,
    pub memory: MemoryConfig,
    pub jvm_extra_args: Vec<String>,
}

impl InstanceConfig {
    pub fn new(
        id: impl Into<String>,
        version: impl Into<String>,
        loader: ModLoader,
        base_dir: impl AsRef<Path>,
        memory: MemoryConfig,
    ) -> Self {
        let id_string = id.into();
        let game_dir = base_dir.as_ref().join(&id_string);

        Self {
            id: id_string,
            version: version.into(),
            loader,
            game_dir,
            memory,
            jvm_extra_args: Vec::new(),
        }
    }

    pub fn add_jvm_arg(&mut self, arg: impl Into<String>) {
        self.jvm_extra_args.push(arg.into());
    }

    /// Ensure directory structure exists
    pub fn prepare_directories(&self) -> bool {
        if !self.game_dir.exists() {
            if fs::create_dir_all(&self.game_dir).is_err() {
                return false;
            }
        }

        let subdirs = ["mods", "config", "saves", "logs"];

        for sub in subdirs {
            let dir = self.game_dir.join(sub);
            if !dir.exists() {
                if fs::create_dir_all(dir).is_err() {
                    return false;
                }
            }
        }

        true
    }

    /// Build full JVM argument list
    pub fn build_jvm_arguments(&self) -> Vec<String> {
        let mut args = Vec::new();

        args.extend(self.memory.to_jvm_args());

        args.push(format!(
            "-Dsingularity.instanceId={}",
            self.id
        ));

        args.push(format!(
            "-Dsingularity.loader={:?}",
            self.loader
        ));

        args.extend(self.jvm_extra_args.clone());

        args
    }

    /// Validate instance before launch
    pub fn validate(&self) -> bool {
        if self.id.trim().is_empty() {
            return false;
        }

        if self.version.trim().is_empty() {
            return false;
        }

        if self.memory.min_mb == 0 || self.memory.max_mb == 0 {
            return false;
        }

        if self.memory.min_mb > self.memory.max_mb {
            return false;
        }

        true
    }
}