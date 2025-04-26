use jsc_lexer::Lexer;

const SOURCE: &str = r#"
// Comment
let i = 4;
let x = 12;
console.log(i + x);
"#;

fn main() {
    let lexer = Lexer::new(SOURCE);

    for token in lexer.tokenize() {
        dbg!(token);
    }
}
