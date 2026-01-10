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
//! Library that handles the directories and files creation to create a service skeleton.
#![allow(missing_docs)]
pub mod apex;
pub mod command_line_input;
mod file_creator;
use crate::command_line_input::Cli;
use crate::command_line_input::Languages;
use apex::main::generate_apex;
use file_creator::create_file_and_write_content;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

static SRC_FOLDER: &str = "src";

/// Creates the skeleton (directories and files) of the service using the entered arguments.
pub fn create_skeleton(args: &Cli) {
    let dir: PathBuf =
        create_service_folder(&args.get_root_relative_dir(), &args.get_path_expanding_tilde())
            .expect("Unable to create root directory");
    create_root_android_bp(&dir, args);
    create_main_source_files_and_dirs(&dir, args);
    if args.aidl {
        create_aidl_dir(&dir, args);
    }
    if args.apex {
        generate_apex(&dir, args);
    }
    if !args.owners.is_empty() {
        create_owners_file(&dir, args);
    }
}

fn create_service_folder(root_relative_dir: &str, output_dir: &Path) -> std::io::Result<PathBuf> {
    let full_dir = output_dir.join(PathBuf::from(root_relative_dir));
    println!("Creating project root folder at {:?}", &full_dir);
    fs::create_dir_all(&full_dir)?;
    Ok(full_dir)
}

fn create_root_android_bp(root_dir: &Path, args: &Cli) {
    println!("Creating root Android.bp file");

    let mut file_contents = String::from(include_str!("templates/root_android.txt"));
    for language in &args.get_unique_languages_list() {
        match language {
            Languages::Rust => {
                let mut rust = include_str!("templates/rust_root_android.txt")
                    .replace("${PACKAGE}", &args.package_name)
                    .replace("${CRATE_NAME}", &args.crate_name)
                    .replace("${EXECUTABLE_NAME}", &args.binary_name);
                let updatable_section = if args.apex && args.updatable_apex {
                    include_str!("apex/templates/apex_updatable_root_android.txt")
                        .replace("${PACKAGE}", &args.package_name)
                } else {
                    String::from("")
                };
                rust = rust.replace("${APEX_UPDATABLE_SECTION}", &updatable_section);
                file_contents.push_str(&rust)
            }
            Languages::CPP => {
                todo!()
            }
        };
    }

    create_file_and_write_content(&root_dir.join("Android.bp"), file_contents);
}

fn create_main_source_files_and_dirs(root_dir: &Path, args: &Cli) {
    for language in &args.get_unique_languages_list() {
        match language {
            Languages::Rust => {
                println!("Creating main directories and files for rust.");

                let hello_dir = &root_dir.join(SRC_FOLDER).join("hello");
                let libhello_dir = &root_dir.join(SRC_FOLDER).join("libhello");
                fs::create_dir_all(hello_dir).expect("Unable to create src/hello directory");
                fs::create_dir_all(libhello_dir).expect("Unable to create src/libhello directory");

                let mut hello_main = fs::File::create(hello_dir.join("main.rs"))
                    .expect("Unable to create src/hello/main.rs file");
                let mut hello_lib = fs::File::create(libhello_dir.join("lib.rs"))
                    .expect("Unable to create src/libhello/lib.rs file");

                let rust_template = include_str!("templates/rust_template.rs");

                hello_main
                    .write_all(rust_template.as_bytes())
                    .expect("Error while pushing content to src/hello/main.rs file");
                hello_lib
                    .write_all(rust_template.as_bytes())
                    .expect("Error while pushing content to src/libhello/libmain.rs file");
            }
            Languages::CPP => {
                todo!()
            }
        };
    }
}

fn create_aidl_dir(root_dir: &Path, args: &Cli) {
    println!("Creating aidl directory.");

    let aidl_root_dir = root_dir.join("aidl").join(args.get_root_relative_dir());
    fs::create_dir_all(aidl_root_dir).expect("Unable to create root aidl directory");

    let aidl_android_bp = include_str!("templates/aidl_android.txt")
        .replace("${PACKAGE}", &args.package_name)
        .replace("${DIRECTORY}", &args.get_root_relative_dir());

    println!("Creating aidl Android.bp file");

    create_file_and_write_content(
        &root_dir.join("aidl").join("Android.bp"),
        String::from(&aidl_android_bp),
    );
}

fn create_owners_file(root_dir: &Path, args: &Cli) {
    println!("Creating OWNERS file");
    create_file_and_write_content(&root_dir.join("OWNERS"), String::from(&args.owners.join("\n")));
}
