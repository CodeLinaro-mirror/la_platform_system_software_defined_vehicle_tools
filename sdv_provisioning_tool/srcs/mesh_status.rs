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

use anyhow::{Context, Ok};
use google_sdv_mesh_status::aidl::google::sdv::mesh::IMeshStatus::{BpMeshStatus, IMeshStatus};
use google_sdv_mesh_status::binder;

pub fn mesh_complete(verbose: bool) -> anyhow::Result<()> {
    let mesh_status = binder::get_interface::<dyn IMeshStatus>(
        &(<BpMeshStatus as IMeshStatus>::get_descriptor().to_owned() + "/default"),
    )
    .context("Failed to connect to IMeshStatus service")?;

    let status = mesh_status.isComplete().context("Failed to call IMeshStatus.isComplete()")?;

    if verbose {
        println!("Mesh is {}", if status { "complete" } else { "incomplete" });
    } else {
        println!("{status}");
    }

    Ok(())
}

pub fn peers_status(verbose: bool) -> anyhow::Result<()> {
    let mesh_status = binder::get_interface::<dyn IMeshStatus>(
        &(<BpMeshStatus as IMeshStatus>::get_descriptor().to_owned() + "/default"),
    )
    .context("Failed to connect to IMeshStatus service")?;

    let peers_status = mesh_status
        .getPeersConnectionStatus()
        .context("Failed to call IMeshStatus.getPeersConnectionStatus()")?;

    if verbose {
        println!("Status of the peers connected to the current node:\n{peers_status:#?}");
    } else {
        println!("{peers_status:?}");
    }

    Ok(())
}
