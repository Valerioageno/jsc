use jsc_lexer::tokenize;

const SOURCE: &str = r#"
// Comment
let i = 4;
let x = 12;
console.log(i + x);
"#;

fn main() {
    for token in tokenize(SOURCE) {
        dbg!(token);
    }
}
