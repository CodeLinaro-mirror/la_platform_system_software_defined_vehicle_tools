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

use anyhow::{anyhow, Context, Result};
use clap::Parser;
use protobuf::text_format;
use regenerator_proto::catalog::Catalog;
use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use walkdir::{DirEntry, WalkDir};

/// Arguments supported by the command line tool.
#[derive(Parser, Debug, Default)]
pub(crate) struct Cli {
    /// Flag which indicates whether tests execution should be skipped.
    #[arg(long = "skip-tests")]
    pub skip_tests: bool,
    /// Flag which indicates whether catalogs output directories should be cleared before
    /// generation.
    #[arg(long = "clear")]
    pub clear: bool,
    /// Relative path to subfolder under /system/software_defined_vehicle to be used as
    /// a root folder for scanning for catalogs.
    #[arg(long = "root")]
    pub root: Option<PathBuf>,
}

fn run_from_sdv_root(cmd: &str, args: Vec<String>) -> Result<()> {
    let sdv_root = get_sdv_root();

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

fn get_build_root() -> String {
    env::var("ANDROID_BUILD_TOP")
        .expect("${ANDROID_BUILD_TOP} is missing. Was the Android target lunched?")
}

fn get_sdv_root() -> String {
    format!("{}/system/software_defined_vehicle", get_build_root())
}

fn is_file(entry: &DirEntry) -> bool {
    entry.file_type().is_file()
}

fn is_catalog_config_file(entry: &DirEntry) -> bool {
    entry.file_name().to_str().unwrap() == "CATALOG_UPDATE"
}

fn main() -> Result<()> {
    let root_path_str = get_sdv_root();
    let root = Path::new(&root_path_str);
    let cli = Cli::parse();

    let root = root.join(cli.root.unwrap_or_default());

    if let Err(e) = build(&["vsidlc".to_string()]) {
        println!("WARNING: {:#}", e);
    }
    if let Err(e) = build(&["vsidl_rc_generator".to_string()]) {
        println!("WARNING: {:#}", e);
    }

    println!("Processing catalogs under {root:?}");
    let catalogs = WalkDir::new(root)
        .into_iter()
        .flatten()
        .filter(|entry| is_file(entry) && is_catalog_config_file(entry))
        .map(|entry| entry.into_path())
        .map(|path| (path.parent().unwrap().to_path_buf(), get_catalog_config(path.clone())))
        .collect::<Vec<_>>();

    println!(">>> Generating catalogs");
    for (catalog_root_path, catalog_config) in &catalogs {
        if let Some(output_path) = &catalog_config.output_path {
            generate_mw(catalog_root_path, catalog_config, output_path, cli.clear)?;
        }
        if let Some(output_path) = &catalog_config.prebuilts_output_path {
            generate_prebuilts(catalog_root_path, catalog_config, output_path)?;
        }
    }
    println!("<<< Generating catalogs");

    println!(">>> Building image");
    build(&["droid".to_string()])?;
    println!("<<< Building image");

    if cli.skip_tests {
        println!("Skipping tests run. Regeneration completed.");
        return Ok(());
    }

    if catalogs.iter().flat_map(|(_, config)| &config.test_targets).count() == 0 {
        println!("No tests to run. Regeneration completed.");
        return Ok(());
    }

    println!(">>> Preparing for test runs");
    run_from_sdv_root("cvd", vec!["clear".to_string()])?;
    run_from_sdv_root(
        "cvd",
        "create -base_instance_num=3 -vsock_guest_cid=3 -report_anonymous_usage_stats=y"
            .split(' ')
            .map(|str| str.to_string())
            .collect(),
    )?;
    println!("<<< Preparing for test runs");

    println!(">>> Running tests");
    for (_, catalog_config) in &catalogs {
        verify(catalog_config)?;
    }
    println!("<<< Running tests");
    println!("Regeneration completed.");
    Ok(())
}

fn get_catalog_config(catalog_config_path: PathBuf) -> Catalog {
    text_format::parse_from_str::<Catalog>(
        std::fs::read_to_string(&catalog_config_path).unwrap().as_str(),
    )
    .unwrap_or_else(|_| panic!("Failed to parse catalog config: {catalog_config_path:#?}"))
}

fn verify(catalog_config: &Catalog) -> Result<()> {
    for test_target in &catalog_config.test_targets {
        test(test_target)?
    }
    Ok(())
}

fn generate_mw(
    catalog_path: &Path,
    catalog_config: &Catalog,
    output_path: &str,
    clear: bool,
) -> Result<()> {
    let output_path = catalog_path.join(output_path);

    if clear {
        run_from_sdv_root(
            "rm",
            vec!["-rf".to_string(), path_as_string(&output_path.join("generated_rs"))],
        )?;
        run_from_sdv_root(
            "rm",
            vec!["-rf".to_string(), path_as_string(&output_path.join("generated_cpp"))],
        )?;
    }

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

    run_from_sdv_root("vsidl_rc_generator", generator_arguments)?;
    Ok(())
}

fn path_as_string(path: &Path) -> String {
    path.display().to_string()
}

fn test(target: &str) -> Result<()> {
    println!(">>> Running {target} test");

    run_from_sdv_root("atest", vec![target.to_string()])?;

    println!("<<< Running {target} test");
    Ok(())
}

fn build(targets: &[String]) -> Result<()> {
    println!(">>> Building {targets:#?}");

    let mut parameters = vec!["--make-mode".to_string()];
    parameters.extend_from_slice(targets);

    run_from_sdv_root("../../build/soong/soong_ui.bash", parameters)?;

    println!("<<< Building {targets:#?}");
    Ok(())
}
