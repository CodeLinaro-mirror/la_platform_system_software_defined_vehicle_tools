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

//! Command line tool that creates the skeleton for a new service.
//! Depending on the arguments set, it creates different folders with default files.
use clap::Parser;
use sdv_skeleton::command_line_input::Cli;
use sdv_skeleton::create_skeleton;

fn main() {
    let args = Cli::parse();
    create_skeleton(&args);
}
