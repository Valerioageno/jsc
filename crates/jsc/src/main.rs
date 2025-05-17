use jsc_parser::Parser;

const SOURCE: &str = r#"
// Comment
const i = 5;
let x = 12;
console.log(i + x);
"#;

fn main() {
    let mut parser = Parser::new(SOURCE);

    match parser.parse() {
        Ok(program) => {
            dbg!(program);
            std::process::exit(0);
        }
        Err(err) => {
            eprintln!("Error: {:?}", err);
            std::process::exit(1);
        }
    }
}
