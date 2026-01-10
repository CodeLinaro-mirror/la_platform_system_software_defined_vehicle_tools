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

//! Utilities to help creation of files.
use std::fs;
use std::io::Write;
use std::path::Path;

/// Creates a file with the given path and writes the given content to it.
pub fn create_file_and_write_content(path: &Path, content: String) {
    let mut file = fs::File::create(path)
        .unwrap_or_else(|_| panic!("Unable to create file '{}'.", path.to_string_lossy()));

    file.write_all(content.as_bytes()).unwrap_or_else(|_| {
        panic!("Error while pushing content to file '{}'.", path.to_string_lossy())
    });
}
