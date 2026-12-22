let module = pyle_highlight::snippets("snippets").expect("the snippets folder");
let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("snippets.rs");
fs::write(out, module).expect("write snippets.rs");
