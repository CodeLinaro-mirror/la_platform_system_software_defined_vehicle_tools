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

package com.google.sdv.rms;

import org.junit.Test;
import static org.junit.Assert.assertTrue;

public class SmokeTest {

    @Test
    @RmsTracesRequirement(product = "P", domain = "D", req_no = 101, min_version = "1.0")
    public void compilesWithRequiredAnnotations() {
        assertTrue(true);
    }

    @Test
    @RmsTracesRequirement(product = "P", domain = "D", req_no = 101, min_version = "1.0")
    @RmsTracesRequirement(product = "P", domain = "D", req_no = 102, min_version = "1.0")
    @RmsTracesRequirement(product = "P", domain = "D", req_no = 103, min_version = "2.0")
    public void compilesWithMultipleAnnotations() {
        assertTrue(true);
    }

}
