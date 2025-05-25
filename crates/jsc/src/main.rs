use jsc_ast::AstVisitor;
use jsc_codegen_llvm::MyVisitor;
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
        Ok(ast) => {
            let mut codegen = MyVisitor {};
            codegen.visit_program(&ast);
            std::process::exit(0);
        }
        Err(err) => {
            // TODO: deal here with the errors
            // Allow the Result type to return a collection
            // of errors
            eprintln!("Error: {:?}", err);
            std::process::exit(1);
        }
    }
}
