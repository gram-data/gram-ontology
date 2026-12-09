//! Spike: lower each *.gram file with gram-frame and print diagnostics plus a row summary.
use gram_frame::lower;

fn main() {
    for path in std::env::args().skip(1) {
        let src = std::fs::read_to_string(&path).unwrap();
        let out = lower(&src);
        let mut kinds = std::collections::BTreeMap::new();
        for c in gram_frame::graph::classify(&out.frame) {
            *kinds.entry(format!("{c:?}")).or_insert(0) += 1;
        }
        println!("{path}: rows={} classes={kinds:?}", gram_frame::graph::classify(&out.frame).len());
        for d in &out.diagnostics {
            println!("  {} [{:?}] {}:{} {}", d.code, d.severity, d.line, d.column, d.message);
        }
    }
}
