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

//! A tool to construct uds_certs files for testing. See the documentation of the Cli struct for
//! further details.

use anyhow::{ensure, Context};
use clap::Parser;
use coset::CborSerializable;
use openssl::pkey::{PKey, Private, Public};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use test_uds_certs_generator::{
    create_x509_uds_cert_chain_for_uds_pub_from_pkey_secrets,
    create_x509_uds_cert_chain_from_pkey_secrets,
};
use uds_certs::{UdsCertChain, UdsCertificates};

/// Generates an uds_certs file from PEM files containing the private keys of the UDS CAs and from
/// UDS (Unique Device Secret) values provided as input arguments in HEX encoding.
///
/// For example:
///
/// test_uds_certs_generator
/// --ca-private-key-list-pem-files android_ca_private_keys.pem secure_world_ca_private_keys.pem
/// --uds-hexes 279bf45f435dc4a141b9f186711ef9adeb6d109e378faa592806b37783e80576
/// 279bf45f435dc4a141b9f186711ef9adeb6d109e378faa592806b37783e80576
/// --output-uds-certs-file uds_certs
#[derive(Parser, Default)]
pub(crate) struct Cli {
    /// List of PEM files separated by whitespaces where each PEM file contains the private keys of
    /// the UDS CAs in a single UdsCertChain within the output uds_certs file. The length of the
    /// list must match with that of the uds-hexes.
    #[arg(short, long, value_name = "FILE1", num_args = 1..)]
    ca_private_key_list_pem_files: Vec<PathBuf>,

    /// List of UDS HEXes separated by whitespaces where each UDS HEX is used to construct the UDS
    /// certificates within the respective UdsCertChain. The length of the list must match with
    /// that of the ca-private-key-list-pem-files and nth element of the
    /// ca-private-key-list-pem-files will be used together with the nth element of the uds-hexes
    /// to construct a UdsCertChain.
    #[arg(short, long, value_name = "UDS_HEX1", num_args = 1..)]
    uds_hexes: Vec<String>,

    /// List of PEM files separated by whitespaces where each PEM file contains the private keys of
    /// the UDS CAs in a single UdsCertChain within the output uds_certs file. The entries in this
    /// list will be matched with uds-pub-pem-files to construct the UdsCertChain entries. The
    /// length of the list must match with that of the uds-pub-pem-files.
    #[arg(short, long, value_name = "FILE1", num_args = 1..)]
    ca_private_key_list_pem_files_for_uds_pubs: Vec<PathBuf>,

    /// List of PEM files separated by whitespaces where each PEM file contains an UDS public key.
    /// The length of the list must match with that of the
    /// ca-private-key-list-pem-files-for-uds-pubs and nth element of the
    /// ca-private-key-list-pem-files-for-uds-pubs will be used together with the nth element of
    /// the uds-pub-pem-files to construct a UdsCertChain.
    #[arg(short, long, value_name = "FILE1", num_args = 1..)]
    uds_pub_pem_files: Vec<PathBuf>,

    /// The output uds_certs file path.
    #[arg(short, long, value_name = "FILE")]
    output_uds_certs_file: PathBuf,
}

fn to_cbor_file(uds_certs: UdsCertificates, path: &Path) -> anyhow::Result<()> {
    let mut cbor_file = File::create(path)
        .with_context(|| format!("Failed to create output CBOR file at {}", path.display()))?;

    cbor_file
        .write_all(&(uds_certs.to_vec().context("Failed to serialize UdsCertificates into CBOR")?))
        .context("Failed to write CBOR file")?;

    Ok(())
}

fn main() -> anyhow::Result<()> {
    run(Cli::parse())
}

fn run(args: Cli) -> anyhow::Result<()> {
    ensure!(
        args.ca_private_key_list_pem_files.len() == args.uds_hexes.len(),
        "Invalid input: number of CA private keys PEM files doesn't match with number of UDS hexes"
    );
    ensure!(
        args.ca_private_key_list_pem_files_for_uds_pubs.len() == args.uds_pub_pem_files.len(),
        "Invalid input: number of CA private keys PEM files doesn't match with number of UDS Pubs"
    );
    ensure!(
        args.uds_hexes.len() + args.uds_pub_pem_files.len() > 0,
        "Invalid input: There must be at list a single CA key PEM file and UDS provided."
    );

    let mut uds_cert_chains = vec![];

    for (ca_private_key_list_pem_path, uds_hex) in
        args.ca_private_key_list_pem_files.iter().zip(args.uds_hexes.iter())
    {
        let ca_private_keys = uds_ca_pkeys_from_pem_file(ca_private_key_list_pem_path)?;
        let uds =
            hex::decode(uds_hex).context("Could not hex decode UDS")?.as_slice().try_into()?;
        let uds_cert_chain = create_x509_uds_cert_chain_from_pkey_secrets(&ca_private_keys, &uds)?;
        uds_cert_chains.push(UdsCertChain::try_from(uds_cert_chain)?);
    }

    for (ca_private_key_list_pem_path, uds_pub_path) in
        args.ca_private_key_list_pem_files_for_uds_pubs.iter().zip(args.uds_pub_pem_files.iter())
    {
        let ca_private_keys = uds_ca_pkeys_from_pem_file(ca_private_key_list_pem_path)?;
        let uds_pub = uds_pub_from_pem_file(uds_pub_path)?;
        let uds_cert_chain =
            create_x509_uds_cert_chain_for_uds_pub_from_pkey_secrets(&ca_private_keys, &uds_pub)?;
        uds_cert_chains.push(UdsCertChain::try_from(uds_cert_chain)?);
    }

    to_cbor_file(uds_cert_chains.into(), args.output_uds_certs_file.as_path())?;

    Ok(())
}

fn uds_ca_pkeys_from_pem_file(
    ca_private_key_list_pem_path: &Path,
) -> anyhow::Result<Vec<PKey<Private>>> {
    let pem: String = std::fs::read_to_string(ca_private_key_list_pem_path)
        .with_context(|| format!("Failed to read file: {ca_private_key_list_pem_path:?}"))?;
    let key_pem_list = split_private_key_list_pem(&pem);
    key_pem_list
        .into_iter()
        .map(|key_pem| PKey::private_key_from_pem(key_pem.as_bytes()))
        .collect::<Result<Vec<PKey<Private>>, _>>()
        .context("Failed to parse private key PEMs")
}

fn uds_pub_from_pem_file(pem_path: &Path) -> anyhow::Result<PKey<Public>> {
    let uds_pub_pem: String = std::fs::read_to_string(pem_path)
        .with_context(|| format!("Failed to read file: {pem_path:?}"))?;
    PKey::public_key_from_pem(uds_pub_pem.as_bytes()).context("Failed to parse public key PEM")
}

const END_PRIVATE_KEY_PEM_STR: &str = "-----END PRIVATE KEY-----";

fn split_private_key_list_pem(key_list_pem: &str) -> Vec<&str> {
    key_list_pem.trim().split_inclusive(END_PRIVATE_KEY_PEM_STR).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    // Generated by executing:
    // test_sdv_dice_handover_tool print-random-uds-hex
    const UDS_HEX: &str = "279bf45f435dc4a141b9f186711ef9adeb6d109e378faa592806b37783e80576";

    #[test]
    fn generate_uds_certs_with_single_uds_hex() -> anyhow::Result<()> {
        let tmp_dir = TempDir::new()?;
        let uds_certs_path = tmp_dir.path().join("uds_certs");

        run(Cli {
            ca_private_key_list_pem_files: vec![PathBuf::from("test/test_uds_ca_private_keys.pem")],
            uds_hexes: vec![UDS_HEX.to_owned()],
            output_uds_certs_file: uds_certs_path.clone(),
            ..Default::default()
        })?;

        let cbor = std::fs::read(uds_certs_path)?;
        let uds_certificates =
            UdsCertificates::from_slice(&cbor).context("Failed to deserialize UdsCertificates")?;
        assert_eq!(uds_certificates.certificate_chains().len(), 1);

        Ok(())
    }

    #[test]
    fn generate_uds_certs_with_single_uds_pub() -> anyhow::Result<()> {
        let tmp_dir = TempDir::new()?;
        let uds_certs_path = tmp_dir.path().join("uds_certs");

        run(Cli {
            ca_private_key_list_pem_files_for_uds_pubs: vec![PathBuf::from(
                "test/test_uds_ca_private_keys.pem",
            )],
            uds_pub_pem_files: vec![PathBuf::from("test/keymint_uds_pub.pem")],
            output_uds_certs_file: uds_certs_path.clone(),
            ..Default::default()
        })?;

        let cbor = std::fs::read(uds_certs_path)?;
        let uds_certificates =
            UdsCertificates::from_slice(&cbor).context("Failed to deserialize UdsCertificates")?;
        assert_eq!(uds_certificates.certificate_chains().len(), 1);

        Ok(())
    }

    #[test]
    fn generate_uds_certs_with_multiple_udses() -> anyhow::Result<()> {
        let tmp_dir = TempDir::new()?;
        let uds_certs_path = tmp_dir.path().join("uds_certs");
        let ca_keys_path = PathBuf::from("test/test_uds_ca_private_keys.pem");
        let uds_pub_path = PathBuf::from("test/keymint_uds_pub.pem");
        run(Cli {
            ca_private_key_list_pem_files: vec![ca_keys_path.clone(), ca_keys_path.clone()],
            uds_hexes: vec![UDS_HEX.to_owned(), UDS_HEX.to_owned()],
            ca_private_key_list_pem_files_for_uds_pubs: vec![
                ca_keys_path.clone(),
                ca_keys_path.clone(),
            ],
            uds_pub_pem_files: vec![uds_pub_path.clone(), uds_pub_path.clone()],
            output_uds_certs_file: uds_certs_path.clone(),
        })?;

        let cbor = std::fs::read(uds_certs_path)?;
        let uds_certificates =
            UdsCertificates::from_slice(&cbor).context("Failed to deserialize UdsCertificates")?;
        assert_eq!(uds_certificates.certificate_chains().len(), 4);

        Ok(())
    }

    #[test]
    fn split_returns_full_pem_if_there_is_no_end_key() {
        let input = "not END PRIVATE KEY";
        assert_eq!(vec![input], split_private_key_list_pem(input));
    }

    #[test]
    fn split_does_not_create_trailing_newline_slice() {
        let expected_output = String::from("some content") + END_PRIVATE_KEY_PEM_STR;
        let input = expected_output.clone() + "\n";
        assert_eq!(vec![expected_output], split_private_key_list_pem(&input));
    }

    #[test]
    fn split_returns_success_with_two_end_keys() {
        let input_pem1 = String::from(END_PRIVATE_KEY_PEM_STR);
        let input_pem2 =
            String::from("some arbitrary non-end-key string") + END_PRIVATE_KEY_PEM_STR;
        let input = input_pem1.clone() + &input_pem2;
        let pems = split_private_key_list_pem(&input);

        assert_eq!(vec![&input_pem1, &input_pem2], pems);
    }
}
