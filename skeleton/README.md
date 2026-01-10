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

# Create skeleton for a new service

This command line tool creates the skeleton for a new service. Depending on the arguments set, it creates different folders with default files.

## Supported arguments

The *--help* command can be called to get more information about the supported arguments.

Currently, this tool supports the following ones:

* Package name (-p or --package): This **required** argument sets the package name for the service and is used to create the directory's structure.

    For example, if *sdv.samples* is set, it creates the directories *sdv/samples*.

* Output directory (-d or -output): This **required** argument sets the file system location where the new service output will get generated.

* Supported languages (-l or --languages): List of string (separated by ',') that indicates the supported programming languages used in the new service. It can be either **CPP** (for C++) or **Rust**. When *Rust* is set, it creates a *src* directory with two subdirectories: *hello* and *libhello*, each containing a base rust file.

    Default value: *Rust*.

    > **Warning** C++ is yet not supported.

* Crate name (-c or --crate_name): The name of the crate.

    > Only applicable for Rust programming language.

* Binary name (-b or --binary_name): The name of the binary.

    > Only applicable for Rust programming language.

* Apex (-x or --apex): Boolean value (true/false) that indicates whether it should create the apex directory and files. It creates the *apex* directory with the following files and keys:

    * Android.bp with apex data.
    * Init file.
    * Manifest.json.
    * File_contexts.
    * Avb pub key.
    * Pem.
    * Pk8.
    * x509.pem.

    Default value: *False*.

* Updatable apex (-u or --updatable): Boolean value (true/false) that indicates whether the apex is updatable or not. This value is then set in the apex *apex Android.bp* and in the *root Android.bp* files.

    Default value: *False*.

    > Requires **apex** argument to be true.

* Aidl (-a or --aidl): Boolean value (true/false) that indicates whether it should create the aidl directory and *Android.bp* file.

    Default value: *True*.

* Owners (-o or --owners): List of string (separated by ',') to be added to a new OWNERS file, indicating the owners of the new service.

## Usage

To run this command line tool, first build the tool with:

> m sdv_skeleton

Then, find the location where the binary is generated (*$REPO/out/host/linux-x86/bin*) and run it with the desired arguments:

> ./sdv_skeleton ...

## Examples

This section shows different results when calling the command line tool.

### Full example

Running

> sdv_skeleton -p "sdv.samples.rpc" -d ~/Documents -l rust -c "my_new_crate" -b "my_new_binary" -x true -u true -a true -o Olaf,Elsa,Anna

Creates the following files and directories inside ~/Documents:

```
sdv
└── samples
    └── rpc
        ├── aidl
        │   └── Android.bp
        │   └── sdv
        │       └── samples
        │           └── rpc
        │               └── ** Folder to add AIDL files **
        ├── Android.bp
        ├── apex
        │   ├── Android.bp
        │   ├── apex_manifest.json
        │   ├── file_contexts
        │   ├── init.rc
        │   ├── sdv.samples.rpc.avbpubkey
        │   ├── sdv.samples.rpc.pem
        │   ├── sdv.samples.rpc.pk8
        │   └── sdv.samples.rpc.x509.pem
        ├── OWNERS
        └── src
            ├── hello
            │   └── main.rs
            └── libhello
                └── lib.rs
```

### Example with only package name provided

Running

> sdv_skeleton -p "sdv.samples.rpc" -d ~/Documents

Creates the following files and directories inside ~/Documents:

```
sdv
└── samples
    └── rpc
        ├── aidl
        │   └── Android.bp
        │   └── sdv
        │       └── samples
        │           └── rpc
        │               └── ** Folder to add AIDL files **
        ├── Android.bp
        └── src
            ├── hello
            │   └── main.rs
            └── libhello
                └── lib.rs
```
