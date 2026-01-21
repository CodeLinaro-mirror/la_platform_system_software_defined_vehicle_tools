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

# vvmconfig generator tool

This tool takes a JSON file and generates the corresponding `vvmconfig` file in CBOR.

The Service Discovery agent consumes a `vvmconfig` file in CBOR format. Since
CBOR is a binary format, it is convenient to generate it from a human-readable
text format (JSON). Thus in git one would store the JSON source and, during
build, the `vvmconfig`  would be generated from it and put into the appropriate
partition image for the SDV VM.

See [vvmconfig and vvmtruststore] for more information.

[vvmconfig and vvmtruststore]: https://docs.partner.android.com/automotive/sdv/workstreams/core/vm-attestation/config-and-truststore
