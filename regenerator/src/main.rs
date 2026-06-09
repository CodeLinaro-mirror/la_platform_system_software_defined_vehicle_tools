// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Script that updates generated middleware catalogs and performs basic verification of
//! the generated code.

use anyhow::{Context, Result, anyhow};
use clap::Parser;
use protobuf::text_format;
use regenerator_proto::catalog::Catalog;
use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use walkdir::{DirEntry, WalkDir};

static OUT_DIR: OnceLock<Option<PathBuf>> = OnceLock::new();

/// Arguments supported by the command line tool.
#[derive(Parser, Debug, Default)]
pub(crate) struct Cli {
    /// Relative path to subfolder under ANDROID_BUILD_TOP to be used as
    /// a root folder for scanning for catalogs.
    #[arg(long = "root")]
    pub root: Option<PathBuf>,

    /// Do not attempt to build the tooling required by regeneration process.
    /// Makes regeneration faster. User should ensure tools exist and up to date.
    #[arg(long = "skip_build")]
    pub skip_build: bool,
}

fn run_from_sdv_root(cmd: &str, args: Vec<String>) -> Result<()> {
    let sdv_root = get_build_root().join("system/software_defined_vehicle");

    let exit_code = Command::new(cmd)
        .args(args)
        .stdout(Stdio::inherit())
        .current_dir(&sdv_root)
        .spawn()
        .context(format!("Failed to execute command: {cmd}"))?
        .wait()
        .context(format!("Failed to wait for command: {cmd}"))?;

    if !exit_code.success() {
        return Err(anyhow!("Command execution failed: {cmd}"));
    }

    Ok(())
}

fn get_build_root() -> PathBuf {
    env::var("ANDROID_BUILD_TOP")
        .expect("${ANDROID_BUILD_TOP} is missing. Was the Android target lunched?")
        .into()
}

fn is_file(entry: &DirEntry) -> bool {
    entry.file_type().is_file()
}

fn is_catalog_config_file(entry: &DirEntry) -> bool {
    entry.file_name().to_str().unwrap() == "CATALOG_UPDATE"
}

fn is_build_output_dir(entry: &DirEntry) -> bool {
    let out_dir =
        OUT_DIR.get_or_init(|| env::var_os("OUT_DIR").map(|os_str| get_build_root().join(os_str)));

    out_dir.as_ref().is_some_and(|out_path| entry.path() == out_path)
}

fn is_in_git_repo(path: &Path) -> bool {
    // If it's a file, map to its parent, otherwise fallback to the path itself
    let dir = path.is_file().then(|| path.parent()).flatten().unwrap_or(path);

    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "--is-inside-work-tree"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn main() -> Result<()> {
    eprintln!("WARNING: regenerator is deprecated. Use 'vsidlc -r' instead.");
    let root = get_build_root();
    let cli = Cli::parse();

    let root = root.join(cli.root.unwrap_or_default());

    if !cli.skip_build {
        if let Err(e) = build(&["vsidlc".to_string()]) {
            println!("WARNING: {:#}", e);
        }
        if let Err(e) = build(&["vsidl_rc_generator".to_string()]) {
            println!("WARNING: {:#}", e);
        }
    }

    println!("Processing catalogs under {root:?}");
    let catalogs = WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| !is_build_output_dir(e))
        .flatten()
        .filter(is_catalog_config_file)
        .filter(is_file)
        .filter(|entry| is_in_git_repo(entry.path()))
        .map(|entry| entry.into_path())
        .map(|path| (path.parent().unwrap().to_path_buf(), get_catalog_config(path.clone())))
        .collect::<Vec<_>>();

    println!(">>> Generating catalogs");
    for (catalog_root_path, catalog_config) in &catalogs {
        if let Some(output_path) = &catalog_config.output_path {
            generate_mw(catalog_root_path, catalog_config, output_path)?;
        }
        if let Some(output_path) = &catalog_config.prebuilts_output_path {
            generate_prebuilts(catalog_root_path, catalog_config, output_path)?;
        }
    }
    println!("<<< Generating catalogs");

    if !cli.skip_build {
        println!(">>> Building image");
        build(&["droid".to_string()])?;
        println!("<<< Building image");
    }

    println!("Regeneration completed.");
    Ok(())
}

fn get_catalog_config(catalog_config_path: PathBuf) -> Catalog {
    text_format::parse_from_str::<Catalog>(
        std::fs::read_to_string(&catalog_config_path).unwrap().as_str(),
    )
    .unwrap_or_else(|_| panic!("Failed to parse catalog config: {catalog_config_path:#?}"))
}

fn generate_mw(catalog_path: &Path, catalog_config: &Catalog, output_path: &str) -> Result<()> {
    let output_path = catalog_path.join(output_path);

    let mut generator_arguments = vec![
        "--catalog-path".to_string(),
        path_as_string(catalog_path),
        "--output-path".to_string(),
        path_as_string(&output_path),
    ];

    for dependency in &catalog_config.dependency_catalog_paths {
        generator_arguments.extend_from_slice(&[
            "--dependency-catalog-path".to_string(),
            path_as_string(&catalog_path.join(dependency)),
        ]);
    }

    generator_arguments.extend_from_slice(&["--purge".to_string()]);

    if let Some(args_str) = &catalog_config.vsidlc_gen_args {
        generator_arguments.extend(args_str.split_whitespace().map(str::to_string));
    }

    run_from_sdv_root("vsidlc", generator_arguments)?;
    Ok(())
}

fn generate_prebuilts(
    catalog_path: &Path,
    catalog_config: &Catalog,
    output_path: &str,
) -> Result<()> {
    let output_path = catalog_path.join(output_path);

    let mut generator_arguments = vec![
        "--catalog-path".to_string(),
        path_as_string(catalog_path),
        "--output-path".to_string(),
        path_as_string(&output_path),
        "--variant".to_string(),
        "runtime-config-prebuilts".to_string(),
        "--filegroup".to_string(),
        catalog_config.prebuilts_filegroup.clone().unwrap_or_default(),
    ];

    for dependency in &catalog_config.dependency_catalog_paths {
        generator_arguments.extend_from_slice(&[
            "--dependency-catalog-path".to_string(),
            path_as_string(&catalog_path.join(dependency)),
        ]);
    }

    // Forward the vsidlc version flag (--target-api).
    if let Some(args_str) = &catalog_config.vsidlc_gen_args {
        let args: Vec<&str> = args_str.split_whitespace().collect();
        if let Some(index) = args.iter().position(|&arg| arg == "--target-api") {
            if index + 1 < args.len() {
                generator_arguments.push("--target-api".to_string());
                generator_arguments.push(args[index + 1].to_string());
            }
        }
    }

    run_from_sdv_root("vsidl_rc_generator", generator_arguments)?;
    Ok(())
}

fn path_as_string(path: &Path) -> String {
    path.display().to_string()
}

fn build(targets: &[String]) -> Result<()> {
    println!(">>> Building {targets:#?}");

    let mut parameters = vec!["--make-mode".to_string()];
    parameters.extend_from_slice(targets);

    run_from_sdv_root("../../build/soong/soong_ui.bash", parameters)?;

    println!("<<< Building {targets:#?}");
    Ok(())
}
