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

#include <gtest/gtest.h>
#include "rms_test_utils.h"

namespace sdv {
namespace tests {

RMS_TRACES_REQUIREMENT(product= "P", domain="D", req_no=101, min_version="1.0")
TEST(RmsTestUtilsCcTest, CompilesWithAnnotation) {
    EXPECT_TRUE(true);
}

// Verify multiple annotations on one test
RMS_TRACES_REQUIREMENT(product="P", domain="D", req_no=100, min_version="3.0")
RMS_TRACES_REQUIREMENT(product="P", domain="E", req_no=500, min_version="3.0")
TEST(RmsTestUtilsCcTest, CompilesWithMultipleAnnotations) {
    EXPECT_TRUE(true);
}

} // namespace tests
} // namespace sdv