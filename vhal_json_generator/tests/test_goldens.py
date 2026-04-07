#!/usr/bin/env python3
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

# Script for VSIDL VHAL Proxy JSON generator golden tests.

import argparse
import os
import shutil
from pathlib import Path
import subprocess
import sys
import json

class GoldenTest:

    def __init__(self, is_unit_test=True):
        self.is_unit_test = is_unit_test
        self._gen_test_dir = None

    def run_golden_test(self):
        """Runs golden tests for VHAL Proxy JSON generator.

        Returns:
        A tuple of (test_passed: Bool, failure_message: String).
        """
        (code_generated, error_msg) = self._generate_json(self._generated_dir())
        if not code_generated:
            return (False, error_msg)

        failure_msg = ""
        passed, files_with_changes = self._test()
        if passed:
            print("Golden Tests passed.")
        else:
            failure_msg += "Generated files contain unexpected changes:\n"
            failure_msg += files_with_changes

        return (passed, failure_msg)

    def update_golden_files(self):
        golden_dir = self._golden_dir()
        if golden_dir.exists():
            shutil.rmtree(golden_dir)

        (code_generated, error_msg) = self._generate_json(golden_dir)
        if not code_generated:
            print(error_msg)
            return False

        print(
            f"""
        +-------------------------------+
        |      golden files updated     |
        +-------------------------------+
        """
        )
        return True

    @property
    def _generator_test_dir(self):
        if self._gen_test_dir is None:
            if self.is_unit_test:
                self._gen_test_dir = Path()
            else:
                self._gen_test_dir = (
                    Path(os.environ.get("ANDROID_BUILD_TOP"))
                    / "system"
                    / "software_defined_vehicle"
                    / "samples"
                    / "vhal_proxy"
                    / "vhal_proxy_integration"
                )
        return self._gen_test_dir

    def _golden_dir(self):
        return self._generator_test_dir / "golden"

    def _generated_dir(self):
        return self._generator_test_dir / "generated"

    def _generate_json(self, output_dir) -> bool:
        cmd = ["vhal_json_generator"]
        cmd += [
            "--catalog-path",
            f"{self._generator_test_dir}/catalog",
            "--output-path",
            output_dir,
            # This catalog contains a service bundle that owns a subscriber to an invalid type.
            # The following --ignore flags make sure vsidlc does not fail and vhal_json_generator
            # still generates a valid output.
            "--ignore",
            "E609",
            "--ignore",
            "E504",
        ]

        if self.is_unit_test:
            cmd += [
                "--vsidl-syntax",
                ".",
            ]

        print(
            """
        +----------------------------+
        | generating VHAL Proxy JSON |
        +----------------------------+
        """
        )

        result = subprocess.run(
            cmd,
            capture_output=True,
            text=True,
        )
        print(result.stdout)

        if result.returncode != 0:
            print("[CODE GENERATION FAILED]")
            print(result.stderr)
            return (False, result.stderr)

        return (True, "")

    def _list_files_in(self, dir, relative=True):
        """Finds all files in dir and subdirs.

        Args:
        dir: Base directory to explore.
        relative: If True, returns paths relative to base dir.

        Returns:
        Sorted list of Paths.
        """
        return sorted(
            [
                Path(path, name).relative_to(dir) if relative else Path(path, name)
                for path, _, files in os.walk(dir)
                for name in files
            ]
        )

    def _format_json(self, filepath):
        """Formats a JSON file with indentation.

        Args:
          filepath: Path to the JSON file.
        """
        try:
          with open(filepath, 'r') as f:
            data = json.load(f)

          with open(filepath, 'w') as f:
            json.dump(data, f, indent=2)
            f.write('\n')

        except Exception as e:
          print(f"An error occurred while processing {filepath}: {e}")

    def _find_change(self, rel_filepath):
        golden_filepath = Path(self._golden_dir(), rel_filepath)
        generated_filepath = Path(self._generated_dir(), rel_filepath)
        self._format_json(golden_filepath)
        self._format_json(generated_filepath)

        # Compares both files, treats missing files as empty files.
        result = subprocess.run(
            [
                "diff",
                "-N",
                "--suppress-common-lines",
                "--color=always",
                golden_filepath,
                generated_filepath,
            ],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            universal_newlines=True,
        )

        if result.stderr:
            print(f"ERROR in file diff: {result.stderr}")
        return result

    def _print_change(self, file_path, diff_result):
        if diff_result.stdout:
            golden_filepath = Path(self._golden_dir(), file_path)
            generated_filepath = Path(self._generated_dir(), file_path)
            print(f"Changes in: {file_path}")
            print(f"golden file path: {golden_filepath.resolve()}")
            print(f"generated file path: {generated_filepath.resolve()}")
            print("")
            print(diff_result.stdout)

    def _check_generated_equals_golden(self):
        """Compares all files in the golden dir with files in the generated dir, based on their relative paths.

        Returns:
        A list of files that have changed.
        """

        print(
            f"""
        +-------------------+
        |   testing files   |
        +-------------------+
        """
        )

        golden_files = set()
        files_with_diff = []

        # Checks if golden files have changed:
        for rel_filepath in self._list_files_in(self._golden_dir()):
            golden_files.add(rel_filepath)
            diff = self._find_change(rel_filepath)
            if diff.stdout:
                files_with_diff.append((rel_filepath, diff))

        # Checks if additional files were generated:
        for rel_filepath in self._list_files_in(self._generated_dir()):
            if rel_filepath not in golden_files:
                diff = self._find_change(rel_filepath)
                if diff.stdout:
                    files_with_diff.append((rel_filepath, diff))

        return files_with_diff

    def _clear_generated(self):
        generated_dir = self._generated_dir()

        if generated_dir.exists():
            shutil.rmtree(generated_dir)
            print(f"Generated files cleared.")

    def _print_fail_notice(self):
        print(
            f"""
    TEST FAILED: VHAL Proxy JSON code generation changed.

    [ACTION REQUIRED]
    - OPTION 1: To accept these changes, please run: test_goldens.py -u

    - OPTION 2: To discard changes, please run: test_goldens.py -c
        """
        )

    def _print_success_notice(self):
        print(
            f"""
        +------------------------------+
        | SUCCESS: no files changed |
        +------------------------------+
        """
        )

    def _test(self):
        try:
            files_with_diff = self._check_generated_equals_golden()
            # Prints all the diff
            for file_path, diff_result in files_with_diff:
                self._print_change(file_path, diff_result)

            if files_with_diff:
                self._print_fail_notice()
                return (False, "\n".join(f.as_posix() for f, _ in files_with_diff))
            else:
                self._print_success_notice()
        finally:
            self._clear_generated()

        return (True, "")


# Utils for local testing:


def _build_vhal_json_generator():
    print("Building vhal_json_generator...")
    android_root = os.environ.get("ANDROID_BUILD_TOP")
    result = subprocess.run(
        [
            f"{android_root}/build/soong/soong_ui.bash",
            "--make-mode",
            "vhal_json_generator",
        ],
        capture_output=False,
        text=True,
    )

    return result.returncode == 0


def _is_sdv_lunched():
    return os.environ.get("ANDROID_BUILD_TOP") is not None


def _get_args():
    parser = argparse.ArgumentParser(
        description="generates JSON files and compare them to golden files"
    )
    parser.add_argument(
        "-u",
        "--update",
        action="store_true",
        help="update golden files",
    )
    parser.add_argument(
        "-c", "--clear", action="store_true", help="clear generated files"
    )
    parser.add_argument(
        "-n",
        "--no-build",
        action="store_true",
        help="Don't build `vhal_json_generator` before running tests.",
    )

    return parser.parse_args()


def main():
    args = _get_args()

    if not _is_sdv_lunched():
        sys.exit("[ERROR] ANDROID_BUILD_TOP is missing. Please lunch the SDV target.")

    golden_test = GoldenTest(False)

    golden_test._clear_generated()

    if args.clear:
        sys.exit()

    if not args.no_build:
        if not _build_vhal_json_generator():
            sys.exit(1)

    if args.update:
        update_succeeded = golden_test.update_golden_files()
        sys.exit(0 if update_succeeded else 1)

    (tests_succeeded, _) = golden_test.run_golden_test()
    sys.exit(0 if tests_succeeded else 1)


if __name__ == "__main__":
    main()
