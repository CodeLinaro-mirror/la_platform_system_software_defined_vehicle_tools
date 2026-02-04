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

//! Generates a vvmconfig, in CBOR, from a source file in JSON.
use anyhow::Context;
use clap::Parser;
use coset::CborSerializable;
use std::fs::File;
use std::io::prelude::*;
use std::io::BufReader;
use std::path::Path;
use std::path::PathBuf;
use vvmconfig::VvmConfig;

/// Arguments supported by the command line tool.
#[derive(Parser, Debug, Default)]
pub(crate) struct Cli {
    /// The input vvmconfig in JSON format.
    #[arg(short, long, value_name = "FILE")]
    input: PathBuf,

    /// The output vvmconfig in CBOR format.
    /// Defaults to "vvmconfig" in the current working directory.
    #[arg(short, long, value_name = "FILE", default_value = "./vvmconfig")]
    output: PathBuf,
}

fn create_vvmconfig_from_json(path: &Path) -> anyhow::Result<VvmConfig> {
    let json_file = File::open(path)
        .with_context(|| format!("Failed to open the source JSON file from {}", path.display()))?;

    serde_json::from_reader(BufReader::new(json_file))
        .context("Failed to parse the source JSON file")
}

fn to_cbor_file(vvmconfig: VvmConfig, path: &Path) -> anyhow::Result<()> {
    let mut cbor_file = File::create(path)
        .with_context(|| format!("Failed to create output CBOR file at {}", path.display()))?;

    cbor_file
        .write_all(&(vvmconfig.to_vec().context("Failed to serialize VvmConfig into CBOR")?))
        .context("Failed to write CBOR file")?;

    Ok(())
}

fn main() -> anyhow::Result<()> {
    run(Cli::parse())
}

fn run(args: Cli) -> anyhow::Result<()> {
    let vvmconfig = create_vvmconfig_from_json(args.input.as_path())?;

    println!("{vvmconfig:?}");

    to_cbor_file(vvmconfig, args.output.as_path())
}

#[cfg(test)]
mod tests {
    use super::{run, Cli};
    use anyhow::Result;
    use std::fs::File;
    use std::io::Write;
    use tempfile::TempDir;
    use vvmconfig::VvmConfig;

    /// Some minimal VvmConfig in JSON
    static VVMCONFIG_JSON: &str = r#"
      {
        "udsCaPub": {
          "kty": "EC",
          "crv": "P-256",
          "x": "InE8FQWvpuPf7kxV7ZXvBLkNBpbohodkdiwIVSJ0TgQ",
          "y": "g-Uz4-uw7vzH_PSKF4OyZ67wNLDxghkkwLRjJSOpw5M"
        },
        "udsCaRevList": [],
        "policies": [
          [
            [ {"Ge" : { "key_spec": [123], "value": 37}} ]
          ],
          [
            [ {"Ge" : { "key_spec": [98], "value": 11}} ]
          ]
        ],
        "vmConfigs": {
          "foo": {
            "ips": [ { "ip": "192.168.1.1", "port": 2000 } ],
            "android": 0,
            "secureWorld": 1
          }
        }
      }"#;

    #[test]
    fn test_run() -> Result<()> {
        let tmp_dir = TempDir::new()?;

        let input = tmp_dir.path().join("vvmconfig.test.json");
        {
            let mut file = File::create(&input)?;
            file.write_all(VVMCONFIG_JSON.as_bytes())?;
        }

        let vvmconfig_path = tmp_dir.path().join("vvmconfig.test");

        run(Cli { input, output: vvmconfig_path.clone() })?;

        // Check that there's a file with a valid VvmConfig in this path
        VvmConfig::from_path(&vvmconfig_path)?;

        Ok(())
    }
}
