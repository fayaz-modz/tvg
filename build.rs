use std::path::PathBuf;

fn main() {
    let dir: PathBuf = ["tree-sitter-tvg", "src"].iter().collect();

    println!("cargo:rerun-if-changed={}", dir.display());

    cc::Build::new()
        .include(&dir)
        .file(dir.join("parser.c"))
        .compile("tree-sitter-tvg");
}
