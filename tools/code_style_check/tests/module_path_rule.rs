mod support;

use support::lines_of;

#[test]
fn reports_module_qualified_items() {
    let text = "fn main() {\n    let first = std::mem::take(&mut 1);\n    let second = mem::take(&mut 2);\n    let third: io::Result<()> = Ok(());\n    crate::helper::run();\n    ::std::process::exit(0);\n}\n";
    assert_eq!(lines_of("no-paths", text), vec![2, 3, 4, 5, 6]);
}

#[test]
fn reports_module_paths_in_macros() {
    let text = "fn main() {\n    tracing::info!(\"start\");\n    println!(\"{}\", std::process::id());\n}\n";
    assert_eq!(lines_of("no-paths", text), vec![2, 3]);
}

#[test]
fn allows_types_primitives_use_statements_and_attributes() {
    let text = "use std::collections::HashMap;\nuse std::cmp::Ordering;\n#[expect(clippy::too_many_lines, reason = \"example\")]\nfn main() {\n    let map: HashMap<u8, u8> = HashMap::new();\n    let maximum = u32::MAX;\n    let order = Ordering::Less;\n    let created = Self::new();\n}\n";
    assert!(lines_of("no-paths", text).is_empty());
}

#[test]
fn reports_qualified_trait_paths_in_implementations() {
    let text = "impl fmt::Display for Name {}\n";
    assert_eq!(lines_of("no-paths", text), vec![1]);
}
