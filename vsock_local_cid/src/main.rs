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

//! Retrieves and stores local vsock cid as a system property with the specified name or just
//! prints it to stdout if no system property is specified.

use anyhow::{Context, Result};
use rustutils::android::system_properties;

fn main() -> Result<()> {
    // Using the alternate form (#) to ensure anyhow errors are printed with their cause in the
    // same line, making both context and cause visible in logcat.
    run().inspect_err(|error| log::error!("{error:#}"))
}

fn run() -> Result<()> {
    let cid = vsock::get_local_cid().context("Unable to retrieve local vsock CID")?;
    if let Some(property_name) = std::env::args().nth(1) {
        system_properties::write(&property_name, &cid.to_string())
            .with_context(|| format!("Unable to set system property {property_name}"))?;
        log::debug!("Local vsock CID {cid} has been stored into {property_name}");
    } else {
        println!("{cid}");
    }
    Ok(())
}
