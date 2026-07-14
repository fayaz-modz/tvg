use tree_sitter::{Parser, Language};
unsafe extern "C" { fn tree_sitter_tvg() -> Language; }
fn main() {
    let mut parser = Parser::new();
    let language = unsafe { tree_sitter_tvg() };
    parser.set_language(&language).unwrap();
    let src = r#"#section(transform: "translate(100, 50)") [
  #rect(x: 0, y: 0, width: 100, height: 50, fill: "#fff", stroke: "#000")[]
]"#;
    let tree = parser.parse(src, None).unwrap();
    println!("{}", tree.root_node().to_sexp());
}
