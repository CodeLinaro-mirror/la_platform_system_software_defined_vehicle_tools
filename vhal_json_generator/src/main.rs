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

//! VHAL Proxy JSON generator
//! Parses VSIDL for VHAL mapping and outputs a JSON file for VHAL Proxy.

use vsidl_v1::vhal_proxy::vhal_mapping::data_source::SdvAction;
use vsidl_v1::vhal_proxy::VhalMapping;
use vsidl_v1_parser::publisher_symbol::PublisherSymbol;
use vsidl_v1_parser::{Catalog, SymbolTable};
use vsidl_vhal_json_proto::json_schema::mappings::{AreaMapping, MessageMapping, PropertyMapping};
use vsidl_vhal_json_proto::json_schema::Mappings;
use vsidlc_cli::VsidlcCommonCli;

use anyhow::{bail, Result};
use clap::Parser;
use indexmap::IndexSet;
use protobuf::descriptor::{DescriptorProto, FileDescriptorProto, FileDescriptorSet};
use protobuf::Message;
use protobuf_json_mapping::print_to_string;
use sdv_vsidl_common::proto_size_utils::compute_message_length_including_header;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::fs;
use std::ops::Deref;
use std::path::Path;
use std::path::PathBuf;

/// Client args.
#[derive(Parser, Clone)]
pub struct Cli {
    #[arg(long)]
    catalog_path: PathBuf,

    #[arg(long)]
    output_path: PathBuf,

    /// Optional. Needed for tests.
    #[arg(long)]
    vsidl_syntax: Option<PathBuf>,

    /// Ignore context condition findings with the given IDs
    #[arg(short, long)]
    ignore: Vec<String>,
}

impl From<Cli> for VsidlcCommonCli {
    fn from(cli: Cli) -> Self {
        VsidlcCommonCli {
            catalog_path: cli.catalog_path,
            output_path: cli.output_path,
            ignore: cli.ignore,
            genrule: false,
            ..Default::default()
        }
    }
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    eprintln!("Parsing VSIDL VHAL Proxy mapping from folder '{}'.", &cli.catalog_path.display());

    let vsidlc_cli = VsidlcCommonCli::from(cli.clone());
    let catalog = vsidlc_cli.create_catalog(cli.vsidl_syntax.clone())?;
    let symbol_table = vsidlc_cli.create_symbol_table_from_catalog(&catalog)?;

    generate(&catalog, symbol_table, &cli.output_path)?;

    Ok(())
}

/// Generates JSON config file for VHAL Proxy. Generated file is written to `output_path`.
fn generate(catalog: &Catalog, symbol_table: SymbolTable, output_dir: &Path) -> Result<()> {
    fs::create_dir_all(output_dir)?;
    let mappings = build_mappings(catalog, symbol_table)?;
    write_bytes_to_file(
        print_to_string(&mappings)?.as_bytes(),
        &output_dir.join("VhalProxyConfig.json"),
    )?;
    Ok(())
}

/// Prepares data in VSIDL configuration to fill into JSON file template.
fn build_mappings(catalog: &Catalog, symbol_table: SymbolTable) -> Result<Mappings> {
    let vhal_mappings = collect_vsidl_mappings(catalog);
    let mapped_messages = collect_mapped_messages(&vhal_mappings);
    let file_descriptors =
        filter_file_descriptors(&collect_file_descriptors(catalog), &mapped_messages);
    let file_descriptor_set = FileDescriptorSet { file: file_descriptors, ..Default::default() };

    let mut property_mappings = Vec::<PropertyMapping>::new();
    for vhal_mapping in &vhal_mappings {
        let message_fqn = &vhal_mapping.source.unit_type;
        let publications = symbol_table.resolve_proto_publication_fqn(message_fqn);
        let mut publishers: Vec<&PublisherSymbol> = Vec::new();
        if !publications.is_empty() {
            publishers = publications
                .first()
                .expect("Unit type for `{message_fqn}` not found")
                .publishers(&symbol_table);
        }

        if publishers.is_empty() {
            bail!("Publishers for `{message_fqn}` not found");
        };

        let mut area_mappings = Vec::<AreaMapping>::new();
        let default_area_config = vhal_mapping.property.default_area_config.deref();
        for area_mapping in &vhal_mapping.area_mapping {
            let publishers_for_instance: Vec<_> = publishers
                .clone()
                .into_iter()
                .filter(|publisher| {
                    publisher
                        .channels(&symbol_table)
                        .contains(&area_mapping.publication_instance.clone())
                })
                .collect();

            let offering_service_bundle_fqn = publishers_for_instance
                .iter()
                .map(|publisher| publisher.owning_service_bundle(&symbol_table))
                .map(|bundle| bundle.full_name(&symbol_table))
                .collect::<HashSet<_>>();

            if offering_service_bundle_fqn.len() > 1 {
                bail!(
                    "Multiple offering service bundles found for `{message_fqn}::{0}`",
                    &area_mapping.publication_instance
                );
            }
            if offering_service_bundle_fqn.is_empty() {
                bail!(
                    "No offering service bundle found for `{message_fqn}::{0}`",
                    &area_mapping.publication_instance
                );
            };

            let publisher = publishers_for_instance.first().unwrap();
            let offering_service_bundle = publisher.owning_service_bundle(&symbol_table);

            let mut area_config = default_area_config.clone();
            area_config.area_id = 0;
            // `merge_from_bytes` merges repeated field while overwriting is needed.
            area_config.supported_enum_values.clear();
            area_config
                .merge_from_bytes(&area_mapping.area.area_config.deref().write_to_bytes()?)?;
            if area_config.supported_enum_values.is_empty() {
                area_config.supported_enum_values =
                    default_area_config.supported_enum_values.clone();
            }
            let service_unit_name =
                publisher.service_unit_name(&symbol_table, &area_mapping.publication_instance);

            area_mappings.push(AreaMapping {
                area: Some(area_config).into(),
                default_value: area_mapping.area.default_value.clone(),
                unit_name: service_unit_name.clone(),
                package_name: offering_service_bundle.package(&symbol_table).clone(),
                service_bundle_name: offering_service_bundle.name.clone(),
                ..Default::default()
            });
        }

        let (message_size, message_count) = if !publications.is_empty() {
            let publication =
                publications.first().expect("Unit type for `{message_fqn}` not found");
            let message_size_including_header =
                compute_message_length_including_header(publication.message_size.size.try_into()?);
            (message_size_including_header, publication.message_count)
        } else {
            (0, 0)
        };
        let message_mapping = MessageMapping {
            unit_type: message_fqn.to_string(),
            field_path: vhal_mapping.source.field_path.clone(),
            message_size,
            message_count,
            version: 0,
            status_field_path: vhal_mapping.source.status_field_path.clone(),
            dt_action: if vhal_mapping.source.action
                == protobuf::EnumOrUnknown::new(SdvAction::ACTION_PUBLISH)
            {
                SdvAction::ACTION_PUBLISH.into()
            } else {
                SdvAction::ACTION_SUBSCRIBE.into()
            },
            ..Default::default()
        };

        let mut property_config = vhal_mapping.property.prop_config.clone();
        property_config.mut_or_insert_default().area_configs.clear();
        property_mappings.push(PropertyMapping {
            property: property_config,
            default_value: vhal_mapping.property.default_value.clone(),
            message_mapping: Some(message_mapping.clone()).into(),
            areas: area_mappings,
            ..Default::default()
        });
    }
    Ok(Mappings {
        api_version: 1,
        file_descriptors: Some(file_descriptor_set.clone()).into(),
        properties: property_mappings,
        ..Default::default()
    })
}

/// Collects all the vehicle property / message mappings in a catalog.
fn collect_vsidl_mappings(catalog: &Catalog) -> Vec<VhalMapping> {
    let mut mappings = Vec::new();
    for (_, vsidl_entry) in &catalog.catalog_vsidl_files {
        for vhal_mapping in &vsidl_entry.vhal_mapping {
            mappings.push(vhal_mapping.clone());
        }
    }
    mappings
}

/// Collects all the Protobuf messages (in format of `[package_name].[message_name]`) referenced from VSIDL vehicle property / message mappings.
fn collect_mapped_messages(mappings: &[VhalMapping]) -> IndexSet<String> {
    mappings.iter().map(|mapping| mapping.source.unit_type.to_string()).collect()
}

/// Collects all the file descriptor protos declared and referenced in the catalog.
fn collect_file_descriptors(catalog: &Catalog) -> Vec<FileDescriptorProto> {
    let mut file_descriptors = Vec::new();
    for (_, descriptor) in &catalog.proto_descriptors {
        let mut des = descriptor.clone();
        des.source_code_info.clear();
        file_descriptors.push(des);
    }
    file_descriptors
}

/// Returns the file descriptors that define the specific set of messages or their dependencies.
fn filter_file_descriptors(
    all_file_descriptors: &Vec<FileDescriptorProto>,
    message_names: &IndexSet<String>,
) -> Vec<FileDescriptorProto> {
    let mut visited: IndexSet<&str> = IndexSet::new();
    let mut queue: VecDeque<&FileDescriptorProto> = VecDeque::new();
    let mut result: Vec<FileDescriptorProto> = Vec::new();

    for fd in all_file_descriptors {
        if fd
            .message_type
            .iter()
            .any(|message| is_message_contained(message_names, message, fd.package.as_deref()))
        {
            queue.push_back(fd);
            visited.insert(fd.name.as_deref().unwrap_or(""));
        }
    }

    while let Some(fd) = queue.pop_front() {
        for dep in &fd.dependency {
            if !visited.contains(dep.as_str()) {
                if let Some(dep_fd) =
                    all_file_descriptors.iter().find(|f| f.name.as_deref() == Some(dep))
                {
                    queue.push_back(dep_fd);
                    visited.insert(dep);
                }
            }
        }
        result.push(fd.clone());
    }

    result
}

/// Returns true if a message type or any of its nested types is contained in the `message_names` set.
fn is_message_contained(
    message_names: &IndexSet<String>,
    message: &DescriptorProto,
    package: Option<&str>,
) -> bool {
    let Some(message_name) = message.name.as_deref() else {
        return false;
    };
    if message_names.contains(&build_message_full_name(package, message_name)) {
        return true;
    }
    if message
        .nested_type
        .iter()
        .any(|nested_type| is_message_contained(message_names, nested_type, package))
    {
        return true;
    }
    false
}

fn build_message_full_name(package_name: Option<&str>, message_name: &str) -> String {
    if let Some(package) = package_name {
        format!("{package}.{message_name}")
    } else {
        message_name.to_string()
    }
}

/// Writes the content to the file with path, if content is different
fn write_bytes_to_file(content: &[u8], path: &Path) -> anyhow::Result<()> {
    // Skips if the same content already exists in the path.
    if let Ok(existing_content) = fs::read(path) {
        if existing_content == content {
            return Ok(());
        }
    }
    Ok(fs::write(path, content)?)
}
