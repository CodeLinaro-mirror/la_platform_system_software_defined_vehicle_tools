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

#[cfg(test)]
mod tests {
    use rms_test_utils::rms_traces_requirement;

    #[test]
    #[rms_traces_requirement(product = "TEST", domain = "DEMO", req_no = 1)]
    fn verify_macro_compiles() {
        // Just verify the test runs. The existence of the test compiling
        // proves the macro expanded correctly (or was ignored correctly).
        let x = 1;
        assert_eq!(x, 1);
    }

    #[test]
    #[rms_traces_requirement(product = "TEST", domain = "DEMO", req_no = 2, min_version = "1.5")]
    fn verify_macro_with_version() {
        // Just verify the test runs.
        let x = 1;
        assert_eq!(x, 1);
    }
}
