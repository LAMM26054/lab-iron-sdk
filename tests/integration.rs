use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("lab_iron_sdk")
        .unwrap()
        .assert()
        .success();
}