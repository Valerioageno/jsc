mod utils;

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
fn it_reports_an_error_when_assigning_a_field_of_a_non_existing_object() {
    let errors = utils::analyze_errors("y.myFn = function () {};");

    assert_eq!(errors, vec!["Symbol \"y\" not found".to_string()]);
}

#[test]
fn it_reports_an_error_when_assigning_a_field_of_a_non_object() {
    let errors = utils::analyze_errors("const x = 10; x.myFn = function () {};");

    assert_eq!(errors, vec!["Cannot assign property \"myFn\"".to_string()]);
}
