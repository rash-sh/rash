use crate::cli::modules::{run_test, run_test_with_env};

use std::fs;
use std::os::unix::fs::PermissionsExt;

use tempfile::tempdir;

#[test]
fn test_grub_configure_check_mode() {
    let script_text = r#"
#!/usr/bin/env rash
- name: Configure GRUB
  grub:
    action: configure
    kernel_params:
      - quiet
      - splash
    timeout: 5
        "#
    .to_string();

    let args = ["--diff", "--check"];
    let (stdout, stderr) = run_test(&script_text, &args);

    assert!(stderr.is_empty());
    assert!(stdout.contains("changed:"));
}

#[test]
fn test_grub_configure_with_config() {
    let script_text = r#"
#!/usr/bin/env rash
- name: Configure GRUB with config dict
  grub:
    action: configure
    config:
      GRUB_CMDLINE_LINUX: "root=ZFS=rpool/ROOT/ubuntu"
      GRUB_TIMEOUT: "0"
        "#
    .to_string();

    let args = ["--diff", "--check"];
    let (stdout, stderr) = run_test(&script_text, &args);

    assert!(stderr.is_empty());
    assert!(stdout.contains("changed:"));
}

#[test]
fn test_grub_install_bios_check_mode() {
    let script_text = r#"
#!/usr/bin/env rash
- name: Install GRUB for BIOS
  grub:
    action: install
    device: /dev/sda
    target: i386-pc
        "#
    .to_string();

    let args = ["--diff", "--check"];
    let (stdout, stderr) = run_test(&script_text, &args);

    assert!(stderr.is_empty());
    assert!(stdout.contains("changed:"));
}

#[test]
fn test_grub_install_uefi_check_mode() {
    let script_text = r#"
#!/usr/bin/env rash
- name: Install GRUB for UEFI
  grub:
    action: install
    efi_directory: /boot/efi
    target: x86_64-efi
    removable: true
        "#
    .to_string();

    let args = ["--diff", "--check"];
    let (stdout, stderr) = run_test(&script_text, &args);

    assert!(stderr.is_empty());
    assert!(stdout.contains("changed:"));
}

#[test]
fn test_grub_install_missing_device() {
    let script_text = r#"
#!/usr/bin/env rash
- name: Install GRUB without device for BIOS
  grub:
    action: install
    target: i386-pc
        "#
    .to_string();

    let args = ["--diff"];
    let (_stdout, stderr) = run_test(&script_text, &args);

    assert!(!stderr.is_empty());
    assert!(stderr.contains("device is required"));
}

#[test]
fn test_grub_install_missing_efi_directory() {
    let script_text = r#"
#!/usr/bin/env rash
- name: Install GRUB without EFI directory for UEFI
  grub:
    action: install
    target: x86_64-efi
        "#
    .to_string();

    let args = ["--diff"];
    let (_stdout, stderr) = run_test(&script_text, &args);

    assert!(!stderr.is_empty());
    assert!(stderr.contains("efi_directory is required"));
}

#[test]
fn test_grub_update_check_mode() {
    let script_text = r#"
#!/usr/bin/env rash
- name: Update GRUB
  grub:
    action: update
        "#
    .to_string();

    let args = ["--diff", "--check"];
    let (stdout, stderr) = run_test(&script_text, &args);

    assert!(stderr.is_empty());
    assert!(stdout.contains("changed:"));
}

#[test]
fn test_grub_configure_serial() {
    let script_text = r#"
#!/usr/bin/env rash
- name: Configure serial console
  grub:
    action: configure
    terminal: serial
    serial: "--unit=0 --speed=115200"
        "#
    .to_string();

    let args = ["--diff", "--check"];
    let (stdout, stderr) = run_test(&script_text, &args);

    assert!(stderr.is_empty());
    assert!(stdout.contains("changed:"));
}

#[test]
fn test_grub_configure_no_changes() {
    let script_text = r#"
#!/usr/bin/env rash
- name: Configure GRUB with no changes
  grub:
    action: configure
        "#
    .to_string();

    let args = ["--diff"];
    let (stdout, stderr) = run_test(&script_text, &args);

    assert!(stderr.is_empty());
    assert!(
        stdout.contains("changed: false")
            || stdout.contains("changed:False")
            || !stdout.contains("changed: true")
    );
}

#[test]
fn test_grub_configure_disable_os_prober() {
    let script_text = r#"
#!/usr/bin/env rash
- name: Disable os-prober
  grub:
    action: configure
    disable_os_prober: true
        "#
    .to_string();

    let args = ["--diff", "--check"];
    let (stdout, stderr) = run_test(&script_text, &args);

    assert!(stderr.is_empty());
    assert!(stdout.contains("changed:"));
}

#[test]
fn test_grub_configure_kernel_params_default() {
    let script_text = r#"
#!/usr/bin/env rash
- name: Configure kernel params default
  grub:
    action: configure
    kernel_params_default:
      - console=tty1
      - console=ttyS0,115200n8
        "#
    .to_string();

    let args = ["--diff", "--check"];
    let (stdout, stderr) = run_test(&script_text, &args);

    assert!(stderr.is_empty());
    assert!(stdout.contains("changed:"));
}

// Run real module subprocesses against an isolated PATH; never invoke host GRUB.
fn run_with_mock_grub(
    script: &str,
    commands: &[(&str, i32)],
    args: &[&str],
) -> (String, String, String) {
    let dir = tempdir().unwrap();
    let log_path = dir.path().join("calls");
    for (name, status) in commands {
        let path = dir.path().join(name);
        fs::write(
            &path,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"${{0##*/}}\" \"$@\" >> \"$GRUB_TEST_LOG\"\n\
                 printf 'mock diagnostic\\n' >&2\nexit {status}\n"
            ),
        )
        .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let (stdout, stderr) = run_test_with_env(
        script,
        args,
        &[
            ("PATH", dir.path().to_str().unwrap()),
            ("GRUB_TEST_LOG", log_path.to_str().unwrap()),
        ],
    );
    let calls = if log_path.exists() {
        fs::read_to_string(log_path).unwrap()
    } else {
        String::new()
    };
    (stdout, stderr, calls)
}

const UPDATE_SCRIPT: &str = "- grub:\n    action: update\n";

#[test]
fn test_grub_update_prefers_debian_wrapper() {
    let (_, stderr, calls) = run_with_mock_grub(
        UPDATE_SCRIPT,
        &[("update-grub", 0), ("grub-mkconfig", 0)],
        &[],
    );
    assert!(stderr.is_empty(), "{stderr}");
    assert_eq!(calls, "update-grub\n");
}

#[test]
fn test_grub_update_arch_native() {
    let (_, stderr, calls) = run_with_mock_grub(UPDATE_SCRIPT, &[("grub-mkconfig", 0)], &[]);
    assert!(stderr.is_empty(), "{stderr}");
    assert_eq!(calls, "grub-mkconfig\n-o\n/boot/grub/grub.cfg\n");
}

#[test]
fn test_grub_update_grub2_native() {
    let (_, stderr, calls) = run_with_mock_grub(UPDATE_SCRIPT, &[("grub2-mkconfig", 0)], &[]);
    assert!(stderr.is_empty(), "{stderr}");
    assert_eq!(calls, "grub2-mkconfig\n-o\n/boot/grub2/grub.cfg\n");
}

#[test]
fn test_grub_update_custom_path_bypasses_wrapper() {
    let script = "- grub:\n    action: update\n    boot_directory: /mnt/boot\n    grub_cfg_path: /custom boot/grub.cfg\n";
    let (_, stderr, calls) =
        run_with_mock_grub(script, &[("update-grub", 0), ("grub-mkconfig", 0)], &[]);
    assert!(stderr.is_empty(), "{stderr}");
    assert_eq!(calls, "grub-mkconfig\n-o\n/custom boot/grub.cfg\n");
}

#[test]
fn test_grub_update_custom_boot_directory() {
    let script = "- grub:\n    action: update\n    boot_directory: /mnt/boot\n";
    let (_, stderr, calls) =
        run_with_mock_grub(script, &[("update-grub", 0), ("grub2-mkconfig", 0)], &[]);
    assert!(stderr.is_empty(), "{stderr}");
    assert_eq!(calls, "grub2-mkconfig\n-o\n/mnt/boot/grub2/grub.cfg\n");
}

#[test]
fn test_grub_update_does_not_retry_failed_command() {
    let (_, stderr, calls) = run_with_mock_grub(
        UPDATE_SCRIPT,
        &[("grub-mkconfig", 1), ("grub2-mkconfig", 0)],
        &[],
    );
    assert!(stderr.contains("grub-mkconfig"), "{stderr}");
    assert!(stderr.contains("mock diagnostic"), "{stderr}");
    assert_eq!(calls, "grub-mkconfig\n-o\n/boot/grub/grub.cfg\n");
}

#[test]
fn test_grub_update_missing_executables() {
    let (_, stderr, calls) = run_with_mock_grub(UPDATE_SCRIPT, &[], &[]);
    assert!(stderr.contains("no supported executable found"), "{stderr}");
    assert!(stderr.contains("update-grub"), "{stderr}");
    assert!(stderr.contains("grub-mkconfig"), "{stderr}");
    assert!(stderr.contains("grub2-mkconfig"), "{stderr}");
    assert!(calls.is_empty());
}

#[test]
fn test_grub_update_check_mode_never_executes() {
    let (stdout, stderr, calls) =
        run_with_mock_grub(UPDATE_SCRIPT, &[("update-grub", 0)], &["--check"]);
    assert!(stderr.is_empty(), "{stderr}");
    assert!(stdout.contains("changed:"), "{stdout}");
    assert!(calls.is_empty());
}

#[test]
fn test_grub_install_bios_grub2_fallback() {
    let script = "- grub:\n    action: install\n    device: /dev/mock\n    target: i386-pc\n    recheck: true\n";
    let (_, stderr, calls) = run_with_mock_grub(script, &[("grub2-install", 0)], &[]);
    assert!(stderr.is_empty(), "{stderr}");
    assert_eq!(
        calls,
        "grub2-install\n--boot-directory=/boot\n--target=i386-pc\n--recheck\n/dev/mock\n"
    );
}

#[test]
fn test_grub_install_uefi_does_not_fallback_to_grub2_install() {
    let script =
        "- grub:\n    action: install\n    target: x86_64-efi\n    efi_directory: /boot/efi\n";
    let (_, stderr, calls) = run_with_mock_grub(script, &[("grub2-install", 0)], &[]);
    assert!(stderr.contains("no supported executable found"), "{stderr}");
    assert!(calls.is_empty());
}
