<!--
Copyright (C) 2026 The Android Open Source Project

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
-->

# SDV Provisioning Tool

Used for generating the `/vvmtruststore/uds_pubs` file corresponding to the
current mesh members. It returns the SHA-256 of the generated `uds_pubs`, to be
used as the VVMFactoryTrust matching this file.

The tool will wait until it has been determined that the SDV Secure Mesh is
complete. I.e., once all the SDV VMs stated in the VvmConfig are part of the
Mesh. Only then the `/vvmtruststore/uds_pubs` will be created and the
corresponding VVMFactoryTrust written to STDOUT in hexadecimal encoding.

As part of provisioning, the VVMFactoryTrust must be written into
one-time-programmable memory and its Base64 encoded raw bytes must be passed in
during boot as a kernel parameter named androidboot.sdv.vvmfactorytrust.

## Prerequisites

The system must be started with the SDV Boot Mode UNLOCKED. Otherwise the tool
will immediately fail.

## Background

The `uds_pubs` file defines the hardware whose Virtual Machines may join the SDV
Secure Mesh. A piece of hardware is identified by its Unique Device Secret
Public Key (UDS Pub). Hence the filename.

Note that trust in the hardware listed in `/vvmtruststore/uds_pubs` is
established by one of these two sources:

1.  VvmFactoryTrust passed to the system via a kernel parameter. VvmFactoryTrust
    is a SHA-256 of `/vvmtruststore/uds_pubs`.
2.  Certificates in `/vvmtruststore/uds_certs`.

## Performing the factory provisioning flow with the sample vvmconfig.example

The example vehicle described in [vvmconfig.example] contains three VMs:
`"instance1"`, `"instance2"` and `"instance3"`.

To perform the factory provisioning flow for this sample vehicle VM
configuration, perform the following steps:

### 1) Lunch one of the sample SDV VMs

The sample SDV VMs `aosp_cf_x86_64_sdv_core` and `sdv_ivi_cf` both contain
`vvmconfig.example` in their images. Run `lunch` for one of those two.

```
source build/envsetup.sh
lunch aosp_cf_x86_64_sdv_core-trunk_staging-userdebug
```

### 2) Create the VMs

For provisioning to succeed, the mesh must be complete. Ie, all VMs described in
the vvmconfig must exist and be reachable to each other.

```
sdv-cf create --blank --boot_mode=unlocked --instance_name=instance1
sdv-avb-lock 127.0.0.1:6520

sdv-cf create --blank --boot_mode=unlocked --instance_name=instance2
sdv-avb-lock 127.0.0.1:6521

sdv-cf create --blank --boot_mode=unlocked --instance_name=instance3
sdv-avb-lock 127.0.0.1:6522
```

### 3) Perform the provisioning

Call the `sdv_provisioning_tool` to generate the `/vvmtruststore/uds_pubs` file
on each VM. This tool returns the corresponding VVMFactoryTrust.

```
adb -s 127.0.0.1:6520 shell sdv_provisioning_tool
adb -s 127.0.0.1:6521 shell sdv_provisioning_tool
adb -s 127.0.0.1:6522 shell sdv_provisioning_tool
```

The tool must return the same value for all VMs, for example:
`c779a73d0595a6814ba0414a419e99ad4026ad0feb603f2ad80ee6a9e4d1adb7`

### 4) Reboot VMs in SDV Boot Mode locked

Now all the VMs have to be rebooted with SDV Boot Mode locked and receive the
corresponding VVMFactoryTrust that was output during provisioning: copy the
VVMFactoryTrust from the output of the `sdv_provisioning_tool` and pass it to
the `sdv-cf start` command as `--factory_trust`.

```
cvd -instance_name=instance1 stop
sdv-cf start --blank --instance_name=instance1 --boot_mode=locked --factory_trust=c779a73d0595a6814ba0414a419e99ad4026ad0feb603f2ad80ee6a9e4d1adb7

cvd -instance_name=instance2 stop
sdv-cf start --blank --instance_name=instance2 --boot_mode=locked --factory_trust=c779a73d0595a6814ba0414a419e99ad4026ad0feb603f2ad80ee6a9e4d1adb7

cvd -instance_name=instance3 stop
sdv-cf start --blank --instance_name=instance3 --boot_mode=locked --factory_trust=c779a73d0595a6814ba0414a419e99ad4026ad0feb603f2ad80ee6a9e4d1adb7
```

### 5) Verify that the secure mesh is complete

To ensure the provisioning was indeed successful, meaning that all VMs are
reachable in the newly established secure mesh, run the following commands:

```
adb -s 127.0.0.1:6520 shell sdv_provisioning_tool --verbose mesh-complete
adb -s 127.0.0.1:6521 shell sdv_provisioning_tool --verbose mesh-complete
adb -s 127.0.0.1:6522 shell sdv_provisioning_tool --verbose mesh-complete
```

All three VMs should output:

```
Mesh is complete
```

## References

*   [Mesh Status and Provisioning](https://docs.partner.android.com/automotive/sdv/workstreams/core/vm-attestation/provisioning)
*   [SDV Profile for DICE](https://docs.partner.android.com/automotive/sdv/workstreams/core/vm-attestation/dice-profile)

[vvmconfig.example]: /system/software_defined_vehicle/samples/vvmconfig_generator/README.md
