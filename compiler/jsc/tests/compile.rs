use assert_cmd::Command;
use serial_test::serial;

mod utils;
use utils::MockProject;

#[test]
#[serial]
fn it_should_compile() {
    let _prj = MockProject::new_with_files(vec![("./index.ts", "console.log(5)")]);

    let mut cmd = Command::cargo_bin("jsc").expect("Failed to find binary");

    cmd.assert().success();
}
