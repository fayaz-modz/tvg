use std::fs;

fn main() {
    let content = fs::read_to_string("output.json").unwrap();
    // wait I don't have a json output. I can just write a quick script to parse the output AST from tvg
}
