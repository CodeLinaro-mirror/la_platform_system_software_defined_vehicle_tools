/*
 * Copyright (C) 2026 The Android Open Source Project
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

mod command_builder;
use command_builder::CliBuilder;
use sdv_skeleton::create_skeleton;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::str;

struct TestContext {
    root_dir: PathBuf,
}

impl TestContext {
    fn new(dir: PathBuf) -> Self {
        let curr_dir: PathBuf = env::current_dir().unwrap();
        let mut root: PathBuf = PathBuf::new();
        root.push(curr_dir);
        root.push(dir);

        TestContext { root_dir: root }
    }
}

impl Drop for TestContext {
    fn drop(&mut self) {
        println!("Test teardown ...");
        println!("Deleting directory: '{}'.", &self.root_dir.to_string_lossy());
        fs::remove_dir_all(&self.root_dir).unwrap_or_else(|_| {
            panic!("Unable to remove dir {}", &self.root_dir.to_string_lossy())
        });
    }
}

#[test]
fn creates_all_directories() -> Result<(), Box<dyn std::error::Error>> {
    let cmd = CliBuilder::new(String::from("testdir.android.sdv.samples.adc")).build();
    let _ctx = TestContext::new(PathBuf::from("testdir"));

    create_skeleton(&cmd);

    assert!(Path::new("testdir/android/sdv/samples/adc").exists(), "Unable to find root directory");

    Ok(())
}

#[test]
fn creates_android_bp_with_rust_values() -> Result<(), Box<dyn std::error::Error>> {
    let cmd = CliBuilder::new(String::from("rust.android.sdv.samples.adc")).build();
    let _ctx = TestContext::new(PathBuf::from("rust"));

    create_skeleton(&cmd);

    assert!(
        Path::new("rust/android/sdv/samples/adc/Android.bp").exists(),
        "Unable to find root Android.bp file"
    );
    assert_expected_content(
        "rust/android/sdv/samples/adc/Android.bp",
        "tests/expected/rust_bp_test_content.txt",
    )?;

    Ok(())
}

#[test]
fn creates_android_bp_with_rust_crate_and_binary() -> Result<(), Box<dyn std::error::Error>> {
    let cmd = CliBuilder::new(String::from("testcrate.android.sdv.samples.adc"))
        .crate_name(String::from("my_cool_crate"))
        .binary_name(String::from("my_cool_binary"))
        .build();
    let _ctx = TestContext::new(PathBuf::from("testcrate"));

    create_skeleton(&cmd);

    assert!(Path::new("testcrate/android/sdv/samples/adc/Android.bp").exists());
    let contents = fs::read_to_string("testcrate/android/sdv/samples/adc/Android.bp")?;
    assert!(contents.contains(r#"crate_name: "my_cool_crate""#));
    assert!(contents.contains(r#"name: "my_cool_binary""#));
    assert!(contents.contains(r#"name: "libmy_cool_crate_rs""#));
    assert!(contents.contains(
        r#"rustlibs: [
        // See `rust_library` below
        "libmy_cool_crate_rs""#
    ));
    assert!(
        Path::new("testcrate/android/sdv/samples/adc/src/hello/main.rs").exists(),
        "Unable to find 'hello/main.rs' file"
    );
    assert!(
        Path::new("testcrate/android/sdv/samples/adc/src/libhello/lib.rs").exists(),
        "Unable to find 'libhello/lib.rs' file"
    );

    Ok(())
}

#[test]
fn creates_apex_non_updatable() -> Result<(), Box<dyn std::error::Error>> {
    let package = "apex_non_updatable.android.sdv.samples.adc";
    let cmd = CliBuilder::new(package.to_string())
        .apex(true)
        .binary_name(String::from("my_binary_test"))
        .build();
    let _ctx = TestContext::new(PathBuf::from("apex_non_updatable"));

    create_skeleton(&cmd);

    let path: PathBuf = get_generated_path("apex_non_updatable/android/sdv/samples/adc/apex");
    assert!(Path::new(&path).exists(), "Apex root directory doesn't exist.");

    assert!(
        Path::new(&format!("{}/{}.pem", path.to_string_lossy(), &package)).exists(),
        "Apex pem doesn't exist."
    );
    assert!(
        Path::new(&format!("{}/{}.avbpubkey", path.to_string_lossy(), &package)).exists(),
        "Apex avbpubkey doesn't exist."
    );
    assert!(
        Path::new(&format!("{}/{}.pk8", path.to_string_lossy(), &package)).exists(),
        "Apex pk8 doesn't exist."
    );
    assert!(
        Path::new(&format!("{}/{}.x509.pem", path.to_string_lossy(), &package)).exists(),
        "Apex x509 doesn't exist."
    );

    assert_expected_content(
        &path.join("apex_manifest.json").to_string_lossy(),
        "tests/expected/apex_manifest.json",
    )?;
    assert_expected_content(
        &path.join("file_contexts").to_string_lossy(),
        "tests/expected/file_contexts",
    )?;
    assert_expected_content(&path.join("init.rc").to_string_lossy(), "tests/expected/init.rc")?;
    assert_expected_content(
        &path.join("Android.bp").to_string_lossy(),
        "tests/expected/apex_android.txt",
    )?;

    Ok(())
}

#[test]
fn creates_apex_updatable() -> Result<(), Box<dyn std::error::Error>> {
    let package = "apex_updatable.android.sdv.samples.adc";
    let cmd = CliBuilder::new(package.to_string()).apex(true).updatable_apex(true).build();
    let _ctx = TestContext::new(PathBuf::from("apex_updatable"));

    create_skeleton(&cmd);

    let apex_android_path: PathBuf =
        get_generated_path("apex_updatable/android/sdv/samples/adc/apex/Android.bp");
    let contents = fs::read_to_string(apex_android_path)?;
    assert!(contents.contains("updatable: true"));
    assert!(contents.contains(r#"min_sdk_version: "version""#));

    let root_android_path: PathBuf =
        get_generated_path("apex_updatable/android/sdv/samples/adc/Android.bp");
    let contents = fs::read_to_string(root_android_path)?;
    assert!(contents.contains(
        r#"apex_available: [
        // Name of our apex, see apex/Android.bp
        "apex_updatable.android.sdv.samples.adc""#
    ));
    assert!(contents.contains(r#"min_sdk_version: "version""#));

    Ok(())
}

#[test]
fn creates_aidl() -> Result<(), Box<dyn std::error::Error>> {
    let cmd = CliBuilder::new(String::from("aidl.android.sdv.samples.adc")).aidl(true).build();
    let _ctx = TestContext::new(PathBuf::from("aidl"));

    create_skeleton(&cmd);

    assert!(
        Path::new("aidl/android/sdv/samples/adc/aidl/Android.bp").exists(),
        "Unable to find aidl Android.bp file."
    );
    assert_expected_content(
        "aidl/android/sdv/samples/adc/aidl/Android.bp",
        "tests/expected/aidl_android.txt",
    )?;

    Ok(())
}

#[test]
fn creates_owners() -> Result<(), Box<dyn std::error::Error>> {
    let cmd = CliBuilder::new(String::from("owners.android.sdv.samples.adc"))
        .owners(vec![String::from("john snow"), String::from("arya stark")])
        .build();
    let _ctx = TestContext::new(PathBuf::from("owners"));

    create_skeleton(&cmd);

    assert!(
        Path::new("owners/android/sdv/samples/adc/OWNERS").exists(),
        "Unable to find OWNERS file."
    );
    let actual_path: PathBuf = get_generated_path("owners/android/sdv/samples/adc/OWNERS");
    let contents = fs::read_to_string(actual_path)?;
    let expected_contents = String::from("john snow\narya stark");
    assert_eq!(contents, expected_contents);

    Ok(())
}

fn get_generated_path(path: &str) -> PathBuf {
    let dir: PathBuf = env::current_dir().unwrap();
    dir.join(PathBuf::from(path))
}

fn assert_expected_content(actual: &str, expected: &str) -> Result<(), Box<dyn std::error::Error>> {
    let dir: PathBuf = env::current_dir().unwrap();
    let actual_path: PathBuf = dir.join(PathBuf::from(actual));
    let expected_path: PathBuf = PathBuf::from(expected);
    assert!(Path::new(actual).exists(), "Unable to find actual file {}.", &actual);
    assert!(&expected_path.exists(), "Unable to find expected file {}.", &expected);
    let contents = fs::read_to_string(actual_path)?;
    let expected_contents = fs::read_to_string(expected_path)?;
    assert_eq!(contents, expected_contents, "Files {} and {} are not equals", &actual, &expected);
    Ok(())
}
