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

use anyhow::{anyhow, Context};
use binder::BinderFeatures;
use google_sdv_mesh_provisioning::aidl::google::sdv::mesh::provisioning::IUdsPubsProvisioner::{
    BpUdsPubsProvisioner, IUdsPubsProvisioner,
};
use google_sdv_mesh_provisioning::aidl::google::sdv::mesh::provisioning::IWriteCallback::{
    BnWriteCallback, //
    ErrorCode::ErrorCode,
    IWriteCallback,
};
use google_sdv_mesh_provisioning::binder;
use std::sync::mpsc::{channel, Sender};

static BUSY_ERROR_DESCRIPTION: &str =
    "System is already performing uds_pubs provisioning upon request of another client.";
static IO_ERROR_DESCRIPTION: &str =
    "An IO error has occurred while attempting to write the uds_pubs file.";
static INTERNAL_ERROR_DESCRIPTION: &str = "An unrecoverable internal error has occurred.";
static INVALID_ERROR_DESCRIPTION: &str = "Unknown or invalid error.";

type ProvisioningResult = anyhow::Result<Vec<u8>, ErrorCode>;

struct WriteCallback {
    sender: Sender<ProvisioningResult>,
}

impl binder::Interface for WriteCallback {}

impl IWriteCallback for WriteCallback {
    fn onSuccess(&self, vvm_factory_trust: &[u8]) -> binder::Result<()> {
        if let Err(e) = self.sender.send(Ok(vvm_factory_trust.to_vec())) {
            println!("failed do send vvm_factory_trust in channel: {e}");
        }
        Ok(())
    }

    fn onFailure(&self, error_code: ErrorCode) -> binder::Result<()> {
        if let Err(e) = self.sender.send(Err(error_code)) {
            println!("failed do send error in channel: {e}");
        }
        Ok(())
    }
}

fn describe_error_code(error_code: ErrorCode) -> &'static str {
    match error_code {
        ErrorCode::BUSY => BUSY_ERROR_DESCRIPTION,
        ErrorCode::IO => IO_ERROR_DESCRIPTION,
        ErrorCode::INTERNAL => INTERNAL_ERROR_DESCRIPTION,
        _ => INVALID_ERROR_DESCRIPTION,
    }
}

fn print_vvm_factory_trust(vvm_factory_trust: &[u8], verbose: bool) {
    // Printing the VvmFactoryTrust in hex, in the same format as it's expected in the
    // ro.boot.sdv.vvmfactorytrust property.
    let vvm_factory_trust_in_hex = hex::encode(vvm_factory_trust);
    if verbose {
        println!("/vvmtruststore/uds_pubs was generated successfully.");
        println!("VvmFactoryTrust={vvm_factory_trust_in_hex}");
    } else {
        println!("{vvm_factory_trust_in_hex}");
    }
}

/// Calls IUdsPubsProvisioner::writeUdsPubs and prints the VVMFactoryTrust.
pub fn write_uds_pubs(verbose: bool) -> anyhow::Result<()> {
    // The tool is actually just a client of the binder service who does the actual job.

    binder::ProcessState::start_thread_pool();

    let uds_pubs_provisioner = binder::get_interface::<dyn IUdsPubsProvisioner>(
        &(<BpUdsPubsProvisioner as IUdsPubsProvisioner>::get_descriptor().to_owned() + "/default"),
    )
    .context("Failed to connect to IUdsPubsProvisioner service")?;

    let (sender, receiver) = channel();

    let write_callback =
        BnWriteCallback::new_binder(WriteCallback { sender }, BinderFeatures::default());

    uds_pubs_provisioner
        .writeUdsPubs(&write_callback)
        .context("Failed to call IUdsPubsProvisioner.writeUdsPubs()")?;

    if verbose {
        println!("Waiting for a complete mesh...");
    }

    match receiver.recv()? {
        Ok(vvm_factory_trust) => {
            print_vvm_factory_trust(&vvm_factory_trust, verbose);
            Ok(())
        }
        Err(error_code) => Err(anyhow!("Provisioning failed: {}", describe_error_code(error_code))),
    }
}
