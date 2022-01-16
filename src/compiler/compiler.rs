pub fn compile(source: String) {
    let tokens = match super::lex(source) {
        Ok(t) => t,
        Err(err) => {
            eprintln!("Lexing Error: {:?}", err);
            return;
        }
    };
    println!("{:?}", tokens);

    let commands = match super::parse(tokens) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Parsing Error: {:?}", err);
            return;
        }
    };

    println!("{:?}", commands);
}
