use std::process::{Command, Stdio, Child};
use std::io::{BufRead, BufReader};
use std::thread;
use std::path::PathBuf;

use crate::minecraft::instance::InstanceConfig;
use crate::minecraft::versions::ModLoader;
use crate::minecraft::forge::{ForgeInstaller, ForgeConfig};
use crate::minecraft::fabric::{FabricInstaller, FabricConfig};
use crate::minecraft::neoforge::{NeoForgeInstaller, NeoForgeConfig};
use crate::identity::validation::{AuthService, UserProfile};

pub struct LaunchResult {
    pub success: bool,
    pub exit_code: Option<i32>,
}

pub struct MinecraftLauncher {
    pub java_path: PathBuf,
    pub loaders_dir: PathBuf,
}

impl MinecraftLauncher {
    pub fn new(java_path: impl Into<PathBuf>, loaders_dir: impl Into<PathBuf>) -> Self {
        Self {
            java_path: java_path.into(),
            loaders_dir: loaders_dir.into(),
        }
    }

    pub fn launch(
        &self,
        instance: &InstanceConfig,
        auth: &dyn AuthService,
    ) -> LaunchResult {

        // --- AUTH CHECK ---
        let mut profile = match auth.active_profile() {
            Some(p) => p,
            None => {
                return LaunchResult { success: false, exit_code: None };
            }
        };

        // Validate token
        if !auth.validate(&profile.uuid) {
            match auth.refresh(&profile.uuid) {
                Ok(updated) => profile = updated,
                Err(_) => {
                    return LaunchResult { success: false, exit_code: None };
                }
            }
        }

        // --- INSTANCE VALIDATION ---
        if !instance.validate() {
            return LaunchResult { success: false, exit_code: None };
        }

        if !instance.prepare_directories() {
            return LaunchResult { success: false, exit_code: None };
        }

        // --- JVM ARGUMENTS ---
        let mut jvm_args = instance.build_jvm_arguments();

        // Inject authentication arguments
        self.inject_auth_args(&mut jvm_args, &profile);

        // Attach loader
        self.attach_loader(instance, &mut jvm_args);

        // Main jar
        jvm_args.push("-jar".into());
        jvm_args.push("minecraft.jar".into());

        // --- PROCESS SPAWN ---
        let mut command = Command::new(&self.java_path);

        command
            .args(&jvm_args)
            .current_dir(&instance.game_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(_) => {
                return LaunchResult { success: false, exit_code: None };
            }
        };

        self.attach_log_stream(&mut child);

        let status = match child.wait() {
            Ok(status) => status,
            Err(_) => {
                return LaunchResult { success: false, exit_code: None };
            }
        };

        LaunchResult {
            success: status.success(),
            exit_code: status.code(),
        }
    }

    fn inject_auth_args(&self, jvm_args: &mut Vec<String>, profile: &UserProfile) {
        jvm_args.push("--username".into());
        jvm_args.push(profile.username.clone());

        jvm_args.push("--uuid".into());
        jvm_args.push(profile.uuid.clone());

        jvm_args.push("--accessToken".into());
        jvm_args.push(profile.access_token.clone());

        jvm_args.push("--userType".into());
        jvm_args.push("msa".into());
    }

    fn attach_loader(&self, instance: &InstanceConfig, jvm_args: &mut Vec<String>) {
        match instance.loader {
            ModLoader::Vanilla => {}

            ModLoader::Forge => {
                let installer = ForgeInstaller::new(&self.loaders_dir);
                let config = ForgeConfig {
                    mc_version: instance.version.clone(),
                    forge_version: "latest".into(),
                };

                installer.install(&config);
                jvm_args.push(installer.build_launch_argument(&config));
            }

            ModLoader::Fabric => {
                let installer = FabricInstaller::new(&self.loaders_dir);
                let config = FabricConfig {
                    mc_version: instance.version.clone(),
                    loader_version: "latest".into(),
                };

                installer.install(&config);
                jvm_args.push(installer.build_launch_argument(&config));
            }

            ModLoader::NeoForge => {
                let installer = NeoForgeInstaller::new(&self.loaders_dir);
                let config = NeoForgeConfig {
                    mc_version: instance.version.clone(),
                    neoforge_version: "latest".into(),
                };

                installer.install(&config);
                jvm_args.push(installer.build_launch_argument(&config));
            }
        }
    }

    fn attach_log_stream(&self, child: &mut Child) {
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        if let Some(out) = stdout {
            let reader = BufReader::new(out);
            thread::spawn(move || {
                for line in reader.lines().flatten() {
                    println!("[MC STDOUT] {}", line);
                }
            });
        }

        if let Some(err) = stderr {
            let reader = BufReader::new(err);
            thread::spawn(move || {
                for line in reader.lines().flatten() {
                    eprintln!("[MC STDERR] {}", line);
                }
            });
        }
    }
}