mod utils;

#[test]
fn it_reports_an_error_when_calling_an_undeclared_function_property() {
    let errors = utils::analyze_errors("function f() {} f.g();");

    assert_eq!(errors, vec!["Property \"f.g\" not found".to_string()]);
}

#[test]
fn it_reports_an_error_when_referencing_a_non_existing_value() {
    let errors = utils::analyze_errors("const a = x;");

    assert_eq!(errors, vec!["Symbol \"x\" not found".to_string()]);
}

#[test]
fn it_reports_an_error_when_referencing_a_non_existing_object_field() {
    let errors = utils::analyze_errors(
        "declare function console_log(x: any); const x = {a: 10}; console_log(x.b);",
    );

    assert_eq!(errors, vec!["Property \"x.b\" not found".to_string()]);
}

#[test]
fn it_reports_an_error_when_using_this_in_an_object_function() {
    let errors =
        utils::analyze_errors("const x = { myFn: function() { return this; } }; x.myFn();");

    assert_eq!(errors, vec!["`this` is not supported".to_string()]);
}

#[test]
fn it_reports_an_error_when_using_this_in_a_nested_arrow_function() {
    let errors = utils::analyze_errors(
        "const x = { myFn: function() { const f = () => this; } }; x.myFn();",
    );

    assert_eq!(errors, vec!["`this` is not supported".to_string()]);
}

#[test]
fn it_does_not_report_an_error_for_an_object_function_without_this() {
    utils::analyze("const x = { myFn: function() {} }; x.myFn();").expect("Failed to analyze");
}
