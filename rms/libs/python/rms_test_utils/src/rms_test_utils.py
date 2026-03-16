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

"""
RMS Traceability Annotations for Python.

This module provides the `@rms_traces_requirement` decorator used to link
unit tests to requirements. This is a "stub" implementation for runtime
purposes; the actual traceability data is extracted via static analysis (AST)
by the RMS tool.
"""

def rms_traces_requirement(*args, **kwargs):
    """
    Decorates a test function with requirement traceability information.

    Usage:
        @rms_traces_requirement(product="SDV", domain="CORE", number=101)
        def test_something(self):
            ...

    Args:
        *args: Variable length argument list (ignored).
        **kwargs: Arbitrary keyword arguments (e.g., product, domain, number, min_version).
                  These are ignored at runtime but parsed by the RMS static analysis tool.

    Returns:
        The original function, unmodified.
    """
    def decorator(func):
        # Pass-through: Return the original function immediately.
        return func
    return decorator
