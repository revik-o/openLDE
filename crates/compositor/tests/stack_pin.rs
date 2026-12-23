use std::fs::read_to_string;
use std::path::Path;

const PINNED_SOURCE: &str = "\"git+https://github.com/Smithay/smithay.git?rev=907cdaa774f9d7d62a2767a4de98bd4c6780df12#907cdaa774f9d7d62a2767a4de98bd4c6780df12\"";

#[test]
fn smithay_comes_from_the_pinned_revision() {
    let lock_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    let lock = read_to_string(lock_path).unwrap();

    let smithay_sources: Vec<&str> = lock
        .split("[[package]]")
        .filter(|package| package.lines().any(|line| line == "name = \"smithay\""))
        .flat_map(|package| package.lines())
        .filter_map(|line| line.strip_prefix("source = "))
        .collect();

    assert_eq!(
        smithay_sources,
        [PINNED_SOURCE],
        "Cargo.lock must name exactly one smithay package, taken from the pinned git revision"
    );
}
