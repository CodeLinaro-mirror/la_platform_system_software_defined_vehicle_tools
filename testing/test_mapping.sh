#
# Copyright (C) 2026 The Android Open Source Project
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#      http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

#!/bin/bash
# The script runs all tests in a specific test group of a test mapping file.
# For integration tests use --restart to restart the VM between tests.

# Usage:
# Call the script from the folder containing the TEST_MAPPING file.
# ./test_mapping.sh ${test_group_name} [--restart] [--build]

# Example:
# Go to vpm directory and execute
# ../tools/testing/test_mapping.sh sdv_automotive_service_integration_presubmit --restart


json_file="TEST_MAPPING"

array_name=
while [[ $# -gt 0 ]]; do
  case "$1" in
    --restart) restart=true ;;
    --build) build=true ;;
    *)
       if [[ -z "$array_name" ]]; then
           array_name="$1"
       else
           echo "Unknown option: $1" ; exit 1
       fi
       ;;
  esac
  shift
done

# Check for Required Array Name Argument
if [ -z "$array_name" ]; then
  echo "Usage: $0 <array_name> [--restart] [--build]"
  exit 1
fi

restart=${restart:-false}
build=${build:-false}
sleep_time_for_vm_to_be_ready=10

echo "array_name=${array_name}, build=${build}, restart=${restart}"


# Verify that the file exists
if [ ! -f "$json_file" ]; then
  echo "Error: File not found: $json_file"
  exit 1
fi

# Remove comments and extract the JSON array using jq.
array=$(sed '/^\s*\/\//d' "$json_file" | jq -r ".$array_name[].name")

# Check if the extraction was successful
if [ -z "$array" ] || [ "$array" == "null" ]; then
  echo "Error: Could not find the specified array in the JSON file."
  exit 1
fi

if [ "$build" = "true" ]; then
  m
fi

if [ "$restart" = "false" ]; then
    cvd create -report_anonymous_usage_stats=n -base_instance_num=3 -vsock_guest_cid=3
    sleep $sleep_time_for_vm_to_be_ready
fi

# Iterate over the items in the array
for name in $array; do
    if [ "$restart" = "true" ]; then
        echo ">>> Starting VM! <<<"
        cvd create -report_anonymous_usage_stats=n -base_instance_num=3 -vsock_guest_cid=3
        sleep $sleep_time_for_vm_to_be_ready
    fi
    echo ">>> Running test $name <<<"
    atest $name
    if [ "$restart" = "true" ]; then
        echo ">>> Stopping VM! <<<"
        cvd remove
    fi
done

if [ "$restart" = "false" ]; then
    cvd remove
fi
