use tree_sitter::{Parser, Language};
use std::fs;

unsafe extern "C" {
    fn tree_sitter_tvg() -> Language;
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let src = if args.len() > 1 {
        fs::read_to_string(&args[1]).unwrap()
    } else {
        r##"#section(transform: "x") [
  #rect(x: 0)[hello]
]"##.to_string()
    };
    let mut parser = Parser::new();
    let language = unsafe { tree_sitter_tvg() };
    parser.set_language(&language).unwrap();
    let tree = parser.parse(&src, None).unwrap();
    let root = tree.root_node();
    println!("{}", root.to_sexp());
}
