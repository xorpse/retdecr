use std::path::PathBuf;

use retdecr::RetDec;
use retdecr::RetDecBuilder;

const SUPPORT_DIR: &str = env!("RETDECR_SUPPORT_DIR");

const HELLO_START_ADDR: u64 = 0x10011e0;
const HELLO_ADD_AND_DOUBLE_ADDR: u64 = 0x1001210;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("hello")
}

fn open_fixture() -> RetDec {
    RetDecBuilder::default()
        .with_support_dir(SUPPORT_DIR)
        .build(fixture_path())
        .expect("open hello fixture")
}

#[test]
fn decompiles_a_function_to_c_source() {
    let mut decompiler = open_fixture();

    let source = decompiler
        .decompile_function(HELLO_START_ADDR)
        .expect("decompile hello");

    assert!(!source.is_empty());
    assert!(
        source.contains("0x10011e0"),
        "expected the function entry address in decompiled output:\n{source}",
    );
    assert!(
        source.contains("return"),
        "expected a return statement in decompiled output:\n{source}",
    );

    let source = decompiler
        .decompile_function(HELLO_ADD_AND_DOUBLE_ADDR)
        .expect("decompile add_and_double");

    assert!(!source.is_empty());
    assert!(
        source.contains("0x1001210"),
        "expected the function entry address in decompiled output:\n{source}",
    );
    assert!(
        source.contains("return"),
        "expected a return statement in decompiled output:\n{source}",
    );
}
