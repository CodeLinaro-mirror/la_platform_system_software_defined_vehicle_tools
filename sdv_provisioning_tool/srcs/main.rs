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

//! Generates a /vvmtruststore/uds_pubs file and returns its VVMFactoryTrust.
//! It can also inspect the existing uds_pubs file.

use clap::{Parser, Subcommand};

mod write_uds_pubs;
use write_uds_pubs::write_uds_pubs;

mod mesh_status;
use mesh_status::{mesh_complete, peers_status};

// Documentation below is displayed when --help is passed.
/// Tool for provisioning of the hardware trust in an SDV Mesh.
///
/// If no command is specified, it generates a /vvmtruststore/uds_pubs file according to the
/// current mesh members and prints its VVMFactoryTrust in hex encoding to the standard output.
///
/// It will wait until the mesh is complete before generating the corresponding uds_pubs.
///
/// All SDV VMs stated in the vvmconfig (including this one) must have been booted with SDV Boot
/// Mode UNLOCKED for that procedure to succeed.
#[derive(Parser, Debug, Default)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Print verbose output.
    #[arg(short, long)]
    verbose: bool,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Prints status of the mesh completeness. We consider mesh complete when all nodes are connected securely.
    MeshComplete,
    /// Prints status of peers in the SD Mesh.
    PeersStatus,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::MeshComplete) => mesh_complete(cli.verbose),
        Some(Commands::PeersStatus) => peers_status(cli.verbose),
        None => write_uds_pubs(cli.verbose),
    }
}
