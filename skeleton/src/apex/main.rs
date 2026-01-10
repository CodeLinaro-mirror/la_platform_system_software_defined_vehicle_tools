/*
 * Copyright (C) 2026 The Android Open Source Project
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

//! Generates all apex related directories and files.
use crate::command_line_input::Cli;
use crate::file_creator::create_file_and_write_content;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Creates the main apex directory under the root_dir and all related files using the given Cli arguments.
pub fn generate_apex(root_dir: &Path, args: &Cli) {
    let apex_dir = root_dir.join("apex");
    fs::create_dir_all(&apex_dir).expect("Unable to create apex directory");
    create_public_key(&args.package_name, &apex_dir);
    extract_public_key(&args.package_name, &apex_dir);
    create_x509(&args.package_name, &apex_dir);
    create_pk8(&args.package_name, &apex_dir);

    create_apex_android_bp(args, &apex_dir);
    create_apex_manifest(&args.package_name, &apex_dir);
    create_apex_file_contexts(&args.binary_name, &apex_dir);
    create_apex_init(&apex_dir, args);

    println!("Finished generating APEX files and directories.");
    print_information(&format!(
        "To be able to use your APEX you have to add the following line inside sdv/sdv_core_cf.mk:
        PRODUCT_PACKAGES += \\
        \t.. \\
        \t{} \\

Please, do NOT add your rust_binary inside the product packages if you will use it as an apex.
    ",
        &args.package_name
    ));
}

pub fn create_public_key(package_name: &str, apex_dir: &Path) {
    println!("Creating public key");

    // TODO: add progress bar

    let output = Command::new("openssl")
        .current_dir(format!("{}", apex_dir.to_string_lossy()))
        .arg("genrsa")
        .arg("-out")
        .arg(format!("{package_name}.pem"))
        .arg("4096")
        .output()
        .expect("Unable to generate public key. Please make sure 'openssl' is available for use.");
    if !output.status.success() {
        println!("No success generating the key:\n{output:?}");
    } else {
        println!("Successfully created key.");
    }
}

pub fn extract_public_key(package_name: &str, apex_dir: &Path) {
    println!("Generating avb pub key.");
    let avbtool_binary = find_binary("avbtool").unwrap();
    let output = Command::new(avbtool_binary)
        .arg("extract_public_key")
        .arg("--key")
        .arg(format!("{}/{}.pem", apex_dir.to_string_lossy(), package_name))
        .arg("--output")
        .arg(format!("{}/{}.avbpubkey", apex_dir.to_string_lossy(), package_name))
        .output()
        .expect("Unable to generate avb_pubkey. Please make sure 'avbtool' binary exists.");
    if !output.status.success() {
        println!("No success extracting public key:\n{output:?}.");
    } else {
        println!("Successfully extracting public key.");
    }
}

fn find_binary(name: &str) -> Result<PathBuf, String> {
    let mut current_exe = std::env::current_exe().unwrap();
    current_exe.pop();
    let paths = std::env::var_os("PATH").unwrap();
    for mut path in std::iter::once(current_exe.clone()).chain(std::env::split_paths(&paths)) {
        path.push(name);
        if path.exists() {
            return Ok(path);
        }
    }

    Err(format!(
        "could not find '{}' in the directory of the binary ({}) or in $PATH ({})",
        name,
        current_exe.to_string_lossy(),
        paths.to_string_lossy(),
    ))
}

pub fn create_x509(package_name: &str, apex_dir: &Path) {
    println!("Creating x509 pem...");

    let config =
        format!("/C=US/ST=California/L=Mountain View/O=Google Inc./OU=Android/CN={package_name}");

    let output = Command::new("openssl")
        .current_dir(format!("{}", apex_dir.to_string_lossy()))
        .arg("req")
        .arg("-new")
        .arg("-x509")
        .arg("-sha256")
        .arg("-subj")
        .arg(config)
        .arg("-days")
        .arg("999999")
        .arg("-keyout")
        .arg("key.pem")
        .arg("-out")
        .arg(format!("{package_name}.x509.pem"))
        .arg("-nodes")
        .arg("-newkey")
        .arg("rsa:4096")
        .output()
        .expect("Unable to generate x509 pem. Please make sure 'openssl' is available for use.");
    if !output.status.success() {
        println!("No success creating x509 pem:\n{output:?}");
    } else {
        println!("Successfully created x509 pem.");
    }
}

pub fn create_pk8(package_name: &str, apex_dir: &Path) {
    println!("Creating pk8...");

    let output = Command::new("openssl")
        .current_dir(format!("{}", apex_dir.to_string_lossy()))
        .arg("pkcs8")
        .arg("-topk8")
        .arg("-inform")
        .arg("PEM")
        .arg("-outform")
        .arg("DER")
        .arg("-in")
        .arg("key.pem")
        .arg("-out")
        .arg(format!("{package_name}.pk8"))
        .arg("-nocrypt")
        .output()
        .expect("Unable to generate pkcs8. Please make sure 'openssl' is available for use.");
    if !output.status.success() {
        println!("No success creating pk8:\n{output:?}");
    } else {
        println!("Successfully created pk8.");
    }
    fs::remove_file(format!("{}", apex_dir.join("key.pem").to_string_lossy()))
        .expect("Removing temp key.pem file");
}

fn create_apex_android_bp(args: &Cli, apex_dir: &Path) {
    let mut apex_android_bp =
        include_str!("templates/apex_android.txt").replace("${PACKAGE}", &args.package_name);
    if args.apex && args.updatable_apex {
        apex_android_bp = apex_android_bp
            .replace("${UPDATABLE_SECTION}", include_str!("templates/apex_updatable_android.txt"));
    } else {
        apex_android_bp = apex_android_bp.replace("${UPDATABLE_SECTION}", "    updatable: false,");
    }

    println!("Creating apex Android.bp file");

    create_file_and_write_content(&apex_dir.join("Android.bp"), apex_android_bp);
}

fn create_apex_manifest(name: &str, apex_dir: &Path) {
    let apex_manifest_str =
        include_str!("templates/apex_manifest.json").replace("${PACKAGE}", name);

    println!("Creating apex apex_manifest.json file");

    create_file_and_write_content(&apex_dir.join("apex_manifest.json"), apex_manifest_str);
}

fn create_apex_file_contexts(binary: &str, apex_dir: &Path) {
    let apex_file_contexts_str =
        include_str!("templates/file_contexts.txt").replace("${EXECUTABLE_NAME}", binary);

    println!("Creating apex file_contexts file");

    create_file_and_write_content(&apex_dir.join("file_contexts"), apex_file_contexts_str);

    print_information("For BI core services that have executables to be started by init, the last line in the file is required to assign the type of the executable file during boot. Note that `some_executable_exec` should be predefined in a separate policy such as `devices/google/sdv/sdv_core_cf/sepolicy`; otherwise SELinux would not be able to map the type at runtime. See `sdv_sd_default.te` as an example.");
}

fn create_apex_init(apex_dir: &Path, args: &Cli) {
    let apex_init_str = include_str!("templates/apex_init.rc")
        .replace("${PACKAGE}", &args.package_name)
        .replace("${EXECUTABLE_NAME}", &args.binary_name);

    println!("Creating apex init.rc file");

    let mut apex_init =
        fs::File::create(apex_dir.join("init.rc")).expect("Unable to create apex init.rc file.");

    apex_init
        .write_all(apex_init_str.as_bytes())
        .expect("Error while pushing content to apex init.rc file");

    print_information("To start the service, you'd still need to change google/devices/sdv/sdv_core_cf/init.rc by adding:
    on property:dev.bootcomplete=1
    \tstart {my_service}");
}

fn print_information(text: &str) {
    let green_color: &str = "\x1b[1;32m";
    let default_color: &str = "\x1b[0m";
    println!("\n{green_color}{text}{default_color}\n");
}
