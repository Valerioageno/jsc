mod utils;

#[test]
fn it_warns_about_unreferenced_values() {
    let warnings = utils::analyze_warnings("const x = 10;");

    assert_eq!(
        warnings,
        vec!["Variable \"x\" is defined but never used".to_string()]
    );
}

#[test]
fn it_only_warns_about_the_unreferenced_value_when_another_is_referenced() {
    let warnings = utils::analyze_warnings("const x = 10; const a = x;");

    assert_eq!(
        warnings,
        vec!["Variable \"a\" is defined but never used".to_string()]
    );
}

#[test]
fn it_references_values_used_in_a_bin_expression() {
    let warnings = utils::analyze_warnings("const a = 1; const b = 2; const c = a + b; c;");

    assert!(warnings.is_empty());
}

#[test]
fn it_only_warns_about_the_value_missing_from_a_bin_expression() {
    let warnings = utils::analyze_warnings("const a = 1; const b = 2; const c = a + 3; c;");

    assert_eq!(
        warnings,
        vec!["Variable \"b\" is defined but never used".to_string()]
    );
}
