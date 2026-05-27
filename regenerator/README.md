<!--
Copyright (C) 2026 The Android Open Source Project

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
-->

# SDV Code Regenerator

> [!WARNING] **This tool is DEPRECATED.** Its functionality has been integrated
> into `vsidlc`. Please use `vsidlc -r` instead.

This tool updates generated middleware catalogs.

## Usage

### Build the tool

The tool can be built using the following command:

```bash
m regenerator
```

### Run the tool

The tool can be run using the following command:

```bash
regenerator
```

This will update all the configured catalogs under the `$ANDROID_BUILD_TOP`
directory.

### Catalogs configuration

Each catalog is configured using a `CATALOG_UPDATE` file located in the *root
directory of the catalog*. The `CATALOG_UPDATE` file is a text protobuf file
that defines the following fields:

*   `output_path`: The *relative* path to the directory where the generated code
    should be placed. Corresponds to `vsidlc`s `--output-path` flag.
*   (repeated) `dependency_paths`: A list of *relative* paths to the directories
    containing the dependencies of the catalog. Corresponds to `vsidlc`s
    `--dependency-catalog-path` flag.
*   `vsidlc_gen_args`: A string of args forwarded to `vsildc` generator, e.g.:
    "--rust-formatter none --\<FEATURE_1\> --\<FEATURE_2\>".
*   `prebuilts_output_path`: The *relative* path to the directory where the
    generated prebuilts should be placed. Corresponds to `vsidl_rc_generator`s
    `--output-path` flag.
*   `prebuilts_filegroup`: The name of the filegroup containing the generated
    prebuilts. Corresponds to `vsidl_rc_generator`s `--filegroup` flag.
