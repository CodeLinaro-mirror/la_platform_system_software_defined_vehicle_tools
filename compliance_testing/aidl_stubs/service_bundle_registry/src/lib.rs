// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Stub re-exporter crate for Service Bundles Registry AIDL interface.
//!
//! Provides vendor-accessible Rust bindings by re-exporting types from the
//! system-private AIDL interface `google.sdv.service_bundles_registry`.

pub use google_sdv_service_bundles_registry::aidl;
