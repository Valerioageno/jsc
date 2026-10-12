mod utils;

#[test]
fn it_reports_an_error_when_referencing_a_non_existing_value() {
    let errors = utils::analyze_errors("const a = x;");

    assert_eq!(errors, vec!["Symbol \"x\" not found".to_string()]);
}
