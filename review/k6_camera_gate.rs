// Independently substitute a spectator camera consistently in both records. Equal
// receipt/stamp is necessary, but not sufficient for proof of ordinary play.
use aero_verification::{fixture,score,Score};
fn main(){let(mut r,c)=fixture("positive").expect("positive fixture");r.stamp.camera="spectator-debug".into();r.frame=Some(r.stamp.clone());let s=score(&r,c);println!("camera swap result: {:?}",s);if s==Score::Pass{std::process::exit(1)}}
