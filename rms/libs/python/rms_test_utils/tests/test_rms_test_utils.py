# Copyright (C) 2026 The Android Open Source Project
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

import unittest
from rms_test_utils.src.rms_test_utils import rms_traces_requirement

class TestRmsTestUtils(unittest.TestCase):

    def test_decorator_is_transparent(self):
        """Verify that the decorator returns the original function unmodified."""

        @rms_traces_requirement(product="P", domain="D", req_no=101, min_version="1.0")
        def my_test_function():
            return "executed"

        # The function should run exactly as if it wasn't decorated
        self.assertEqual(my_test_function(), "executed")

    def test_decorator_accepts_multiple_annotations(self):
        """Verify the decorator accepts optional arguments like min_version."""

        @rms_traces_requirement(product="P", domain="D", req_no=102, min_version="2.0")
        @rms_traces_requirement(product="P", domain="D", req_no=103, min_version="2.0")
        def versioned_test():
            return True

        self.assertTrue(versioned_test())

if __name__ == '__main__':
    unittest.main()
