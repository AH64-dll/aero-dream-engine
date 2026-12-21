use aero_contracts::{decode_reference,REFERENCE_V1,REFERENCE_BAD_VERSION,ErrorCode};
use aero_presentation::{example_tag,Capture,CaptureOrigin};
use aero_simulation::{World,Input,Event};
use std::{env,fs,collections::{BTreeMap,BTreeSet}};
fn main(){
 assert!(decode_reference(REFERENCE_V1).is_ok());
 assert_eq!(decode_reference(REFERENCE_BAD_VERSION),Err(ErrorCode::InvalidSchema));
 let t=example_tag();let c=Capture{tag:t.clone(),origin:CaptureOrigin::Offscreen,width:1,height:1,pixels:vec![[255,0,0,255]],renderer:"F-probe".to_string(),depth_center:0.5};
 assert!(c.require(&t).is_ok());let mut wrong=t;wrong.generation+=1;assert!(c.require(&wrong).is_err());
 eprintln!("K1 positive/bad-version; K4 accept matching/reject old gen identical pixels: pass (synthetic)");
 let path=env::args().nth(1).expect("published trace tsv"); let mut edges:BTreeMap<u64,Vec<(String,bool)>>=BTreeMap::new();
 for line in fs::read_to_string(path).unwrap().lines().filter(|x|!x.starts_with('#')&&!x.is_empty()){let f:Vec<_>=line.split('\t').collect();assert_eq!(f.len(),3);edges.entry(f[0].parse().unwrap()).or_default().push((f[1].to_owned(),f[2]=="down"));}
 let mut held=BTreeSet::new();let mut w=World::fixture();println!("tick,x_mm,z_mm,valve,hp,blocked,contact");
 for tick in 1..=80 {let mut input=Input::default();for(e,down)in edges.get(&tick).into_iter().flatten(){if *down {held.insert(e.clone());if e=="attack"{input.attack=true;}if e=="interact"{input.interact=true;}}else{held.remove(e);}}
 input.forward=i8::from(held.contains("forward"))-i8::from(held.contains("back"));input.side=i8::from(held.contains("right"))-i8::from(held.contains("left"));
 let ev=w.step(input).unwrap();let v=w.view();println!("{},{},{},{},{},{},{}",v.tick,v.x_mm,v.z_mm,v.valve,v.target_hp,ev.contains(&Event::Blocked),ev.iter().any(|x|matches!(x,Event::Hit{..})));
 }
}
