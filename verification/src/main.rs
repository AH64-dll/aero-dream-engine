use aero_verification::{fixture, score, Score};
fn main() {
    let a: Vec<_> = std::env::args().skip(1).collect();
    if a.len() == 2 && a[0] == "score" {
        if let Some((r, c)) = fixture(&a[1]) {
            let v = score(&r, c);
            println!("scope=oracle-fixture status={} reason={v:?}", v.tag());
            std::process::exit(if v == Score::Pass { 0 } else { 1 });
        }
    }
    eprintln!(
        "usage: aero-verification score positive|negative:missing-toy|negative:forced-win|..."
    );
    std::process::exit(2);
}
