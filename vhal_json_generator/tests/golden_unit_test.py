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

# This file defines the unit test target used on CI.
# Use the test_goldens.py script for running test.

import unittest

from test_goldens import GoldenTest

class GoldenHostUnitTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.golden_test = GoldenTest()

    def test_json_codegen(self):
        test_passed, failure_msg = self.golden_test.run_golden_test()
        self.assertTrue(test_passed, failure_msg)


if __name__ == "__main__":
    # atest needs a verbosity level of >= 2 to correctly parse the result.
    unittest.main(verbosity=3)
