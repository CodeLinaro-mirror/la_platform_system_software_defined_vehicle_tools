// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! RMS Traceability Annotations for Rust.
//!
//! This crate provides the `rms_traces_requirement` attribute macro used to link
//! unit tests to requirements. This macro is a "stub" implementation for compilation
//! purposes; the actual traceability data is extracted via static analysis by the RMS tool.

extern crate proc_macro;
use proc_macro::TokenStream;

/// Annotates a test function with requirement traceability information.
///
/// Usage:
/// #[test]
/// #[rms_traces_requirement(product = "P", domain = "D", reqNo = 100, minVersion = "1.0")]
/// fn test_something() { ... }

/// This macro does not modify the function or runtime behavior.
#[proc_macro_attribute]
pub fn rms_traces_requirement(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}
