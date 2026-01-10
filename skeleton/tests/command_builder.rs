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

//! Builder for new commands to use in tests.
use sdv_skeleton::command_line_input::Cli;
use sdv_skeleton::command_line_input::Languages;
use std::env;
use std::path::PathBuf;

/// Builder for a new command to create a new service.
#[derive(Default)]
pub struct CliBuilder {
    package_name: String,
    languages: Vec<Languages>,
    crate_name: String,
    binary_name: String,
    apex: bool,
    updatable_apex: bool,
    aidl: bool,
    owners: Vec<String>,
}

impl CliBuilder {
    pub fn new(package: String) -> Self {
        CliBuilder {
            package_name: package,
            languages: vec![Languages::Rust],
            crate_name: String::from("crate_name"),
            binary_name: String::from("some_executable"),
            apex: false,
            updatable_apex: false,
            aidl: true,
            owners: Vec::new(),
        }
    }

    #[allow(dead_code)]
    // TODO(adellanzo): add test that checks that tool panics when CPP is selected.
    pub fn languages(mut self, languages: Vec<Languages>) -> Self {
        self.languages = languages;
        self
    }

    pub fn crate_name(mut self, crate_name: String) -> Self {
        self.crate_name = crate_name;
        self
    }

    pub fn binary_name(mut self, binary_name: String) -> Self {
        self.binary_name = binary_name;
        self
    }

    pub fn apex(mut self, apex: bool) -> Self {
        self.apex = apex;
        self
    }

    pub fn updatable_apex(mut self, updatable_apex: bool) -> Self {
        self.updatable_apex = updatable_apex;
        self
    }

    pub fn aidl(mut self, aidl: bool) -> Self {
        self.aidl = aidl;
        self
    }

    pub fn owners(mut self, owners: Vec<String>) -> Self {
        self.owners = owners;
        self
    }

    pub fn build(self) -> Cli {
        let curr_dir: PathBuf = env::current_dir().unwrap();
        Cli {
            package_name: self.package_name,
            output_directory: curr_dir,
            languages: self.languages,
            crate_name: self.crate_name,
            binary_name: self.binary_name,
            apex: self.apex,
            updatable_apex: self.updatable_apex,
            aidl: self.aidl,
            owners: self.owners,
        }
    }
}
