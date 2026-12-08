const LITS: &str = "prose";

fn main() {
    mdlit_core::register_literate_modules(LITS).expect("failed to generate literate modules")
}
