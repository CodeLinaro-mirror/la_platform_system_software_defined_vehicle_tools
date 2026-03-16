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
tests to requirements. This is a "stub" implementation for runtime
purposes; the actual traceability data is extracted via static analysis (AST)
by the RMS tool.
"""

def rms_traces_requirement(*, product: str, domain: str, req_no: int, min_version: str):
    """
    Decorates a test function with requirement traceability information.

    Usage:
        @rms_traces_requirement(product="P", domain="D", req_no=101, min_version="1.0")
        def test_something(self):
            ...

    Args:
        product: The product identifier (must be a non-empty string).
        domain: The domain identifier (must be a non-empty string).
        req_no: The requirement number (must be a non-negative integer).
        min_version: The minimum version this applies to (must be a non-empty string).

    Raises:
        ValueError: If arguments have the wrong type or invalid values.

    Returns:
        The original function, unmodified.
    """

    # Type and Value validation at decoration time (Module load time)
    if not isinstance(product, str) or not product.strip():
        raise ValueError("RMS Annotation Error: 'product' must be a non-empty string.")

    if not isinstance(domain, str) or not domain.strip():
        raise ValueError("RMS Annotation Error: 'domain' must be a non-empty string.")

    if not isinstance(req_no, int) or req_no < 0:
        raise ValueError("RMS Annotation Error: 'req_no' must be a non-negative integer.")

    if not isinstance(min_version, str) or not min_version.strip():
        raise ValueError("RMS Annotation Error: 'min_version' must be a non-empty string.")

    def decorator(func):
        # Pass-through: Return the original function immediately.
        return func
    return decorator
