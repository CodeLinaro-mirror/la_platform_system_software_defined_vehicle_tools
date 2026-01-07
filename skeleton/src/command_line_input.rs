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

//! Manages the supported input for the command line tool.
use clap::Parser;
use clap::ValueEnum;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const HOME_VAR: &str = "HOME";

/// Arguments supported by the command line tool.
#[derive(Parser, Debug, Default)]
pub struct Cli {
    /// Name of the new package to create.
    #[arg(short = 'p', long = "package", required = true, value_parser = validate_package_name)]
    pub package_name: String,

    /// The directory to store the generated skeleton.
    #[arg(short = 'd', long = "output", required = true)]
    pub output_directory: PathBuf,

    /// Programming languages to initialize the skeleton with.
    #[arg(short = 'l', long)]
    #[arg(default_values_t = vec![Languages::Rust])]
    #[arg(value_enum)]
    #[arg(num_args(1..), value_delimiter = ',')]
    pub languages: Vec<Languages>,

    /// Name of the crate (only aplicable for Rust language).
    #[arg(short = 'c', long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
    #[arg(default_value_t = String::from("crate_name"))]
    // TODO(adellanzo): We can make this required_if_eq contains Rust. Check how to do it.
    pub crate_name: String,

    /// Name of the binary (only aplicable for Rust language).
    #[arg(short = 'b', long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
    #[arg(default_value_t = String::from("some_executable"))]
    // TODO(adellanzo): We can make this required_if_eq contains Rust. Check how to do it.
    pub binary_name: String,

    /// Whether if should initialize the apex directory
    #[arg(short = 'x', long = "apex", default_value_t = false)]
    #[clap(long, action = clap::ArgAction::Set)]
    pub apex: bool,

    /// Whether the apex is updatable.
    #[arg(short = 'u', long = "updatable", default_value_t = false, requires = "apex")]
    #[clap(long, action = clap::ArgAction::Set)]
    pub updatable_apex: bool,

    /// Whether if should initializes the aidl directory
    #[arg(short = 'a', long = "aidl", default_value_t = true)]
    #[clap(long, action = clap::ArgAction::Set)]
    pub aidl: bool,

    /// Creates an OWNERS file with the supplied owners.
    #[arg(short = 'o', long = "owners", value_delimiter = ',', value_parser = clap::builder::NonEmptyStringValueParser::new())]
    pub owners: Vec<String>,
}

impl Cli {
    /// Returns the list of supported programming languages with no duplicates.
    pub fn get_unique_languages_list(&self) -> HashSet<Languages> {
        HashSet::from_iter(self.languages.iter().cloned())
    }

    /// Returns the relative directory converted from the package_name by replacing '.' for '/'.
    pub fn get_root_relative_dir(&self) -> String {
        self.package_name.replace('.', "/")
    }

    /// Returns the output directory variable with some particular handling in case there's a '~':
    /// If path is exactly "~" or starts with "~/", it replaces it with home var if set.
    /// Otherwise, return the directory from the input.
    pub fn get_path_expanding_tilde(&self) -> PathBuf {
        let output_path_str = self.output_directory.to_string_lossy();
        if output_path_str == "~" {
            let home_env = std::env::var(HOME_VAR);
            if let Ok(home) = home_env {
                return Path::new(&home).to_path_buf();
            }
        } else if output_path_str.starts_with("~/") {
            let (_, remaining) = output_path_str.split_at(2);
            let home_env = std::env::var(HOME_VAR);
            if let Ok(home) = home_env {
                return Path::new(&home).join(remaining);
            }
        }
        self.output_directory.to_path_buf()
    }
}

/// Supported programming languages.
#[derive(ValueEnum, Clone, Debug, Hash, Eq, PartialEq)]
pub enum Languages {
    /// C++
    CPP,
    /// Rust
    Rust,
}

fn validate_package_name(package: &str) -> Result<String, String> {
    if package.trim().is_empty() {
        Err("A non empty value is required but none was supplied".to_string())
    } else {
        Ok(package.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unique_language_list() {
        let cli = Cli {
            languages: vec![Languages::CPP, Languages::CPP, Languages::Rust, Languages::Rust],
            ..Default::default()
        };
        let languages = cli.get_unique_languages_list();
        assert_eq!(languages.len(), 2);
        assert!(languages.contains(&Languages::CPP));
        assert!(languages.contains(&Languages::Rust));
    }

    #[test]
    fn test_relative_dir_from_package_name() {
        let cli = Cli { package_name: "sdv.example.package".to_string(), ..Default::default() };
        assert_eq!(cli.get_root_relative_dir(), "sdv/example/package");
    }

    #[test]
    fn test_expands_exact_tilde_path() {
        let cli = Cli { output_directory: PathBuf::from("~"), ..Default::default() };
        if std::env::var(HOME_VAR).is_err() {
            std::env::set_var(HOME_VAR, "home/example/");
        }
        let home_env = std::env::var(HOME_VAR);
        assert!(home_env.is_ok());
        assert_eq!(cli.get_path_expanding_tilde(), PathBuf::from(home_env.unwrap()));
    }

    #[test]
    fn test_expands_partial_tilde_path() {
        let cli = Cli { output_directory: PathBuf::from("~/Documents"), ..Default::default() };
        if std::env::var(HOME_VAR).is_err() {
            std::env::set_var(HOME_VAR, "home/example/");
        }
        let home_env = std::env::var(HOME_VAR);
        assert!(home_env.is_ok());
        let path = Path::new(&home_env.unwrap()).join("Documents");
        assert_eq!(cli.get_path_expanding_tilde(), path);
    }

    #[test]
    fn test_does_not_expands_path_on_no_tilde() {
        let path = "/Documents";
        let cli = Cli { output_directory: PathBuf::from(path), ..Default::default() };
        assert_eq!(cli.get_path_expanding_tilde(), PathBuf::from(path));
    }

    #[test]
    fn test_empty_package_name() {
        assert!(validate_package_name("").is_err());
    }

    #[test]
    fn test_blank_package_name() {
        assert!(validate_package_name(" ").is_err());
    }

    #[test]
    fn test_valid_package_name() {
        assert!(validate_package_name("sample.abc").is_ok());
    }
}
