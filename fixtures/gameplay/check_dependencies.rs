// Standalone D-side consumer used by check_dependencies.py. No production dev dependency.
use aero_content::{Manifest,LOBBY};
fn main(){
 use aero_contracts::ErrorCode;
 let mut a=aero_kernel::Arena::new();let h=a.insert("target").unwrap();a.remove(h).unwrap();let h2=a.insert("other").unwrap();
 assert_eq!(a.get(h),Err(ErrorCode::StaleHandle));assert_eq!(*a.get(h2).unwrap(),"other");aero_contracts::g0_probe().unwrap();
 println!("K1: good new generation read; stale old handle refused; canonical reference.");
 aero_content::g0_probe().unwrap(); let m=Manifest::parse(LOBBY).unwrap();
 for (key,pos) in [("lobby.target",[2.,1.,-3.9]),("lobby.valve",[2.,1.,-3.]),("lobby.pillar",[0.,1.,-1.5])]{
   let tr=m.get(m.get(key).unwrap().field("transform").unwrap()).unwrap();
   assert_eq!(tr.vector::<3>("position").unwrap(),pos);
   assert_eq!(tr.vector::<4>("rotation").unwrap(),[0.,0.,0.,1.]);
   let c=m.get(&format!("{key}.collider")).unwrap();assert_eq!(c.field("transform").unwrap(),tr.id);
   if !key.ends_with("pillar"){assert_eq!(m.get(&format!("{key}.trigger")).unwrap().field("collider").unwrap(),c.id)}
 }
 let rules=aero_simulation::Rules::parse(1,aero_simulation::AUTHORED).unwrap();
 for (i,s) in ["a","b","c"].iter().enumerate(){
  let a=m.get(&format!("ren.combo.{s}")).unwrap(); let clip=m.get(a.field("clip").unwrap()).unwrap(); let r=&rules.attacks[i];
  assert_eq!(clip.id,r.clip);assert_eq!(clip.ticks("duration").unwrap(),u32::from(r.total));assert_eq!(a.ticks("start").unwrap(),u32::from(r.begin));assert_eq!(a.ticks("end").unwrap(),u32::from(r.end));
  assert_eq!(a.field("chain").unwrap(),r.chain.map(|k|k.to_string()).unwrap_or_else(||"none".into()));
 }
 assert!(Manifest::parse(&LOBBY.replace("start=5","start=8")).is_err());
 assert!(Manifest::parse(&LOBBY.replace("ren.clip.a\tclip","ren.clip.gone\tclip")).is_err());
 assert!(Manifest::parse(&LOBBY.replace("half=0.65,1,0.25","half=-0.65,1,0.25")).is_err());
 println!("K2: target/valve/pillar geometry and active A/B/C clip IDs/windows match D; broken refs, zero active window and negative bounds rejected.");
 use aero_dev::{Session,Sandbox,Role,Envelope,Op,Action,Reply};
 let mut ss=Session::attach(81,Role::Player); let mut sb=Sandbox::default();
 let env=|id,op|Envelope{protocol:1,session:81,id,claimed:None,op};
 assert_eq!(ss.handle(&mut sb,env(1,Op::Input{action:Action::Right,down:true})),Ok(Reply::Intent));
 let mut w=aero_simulation::World::fixture();let mut i=aero_simulation::Input::default();for a in ss.held(){if *a==Action::Right{i.side=1}}w.step(i).unwrap();assert_eq!(w.view().x_mm,100);
 assert_eq!(ss.handle(&mut sb,env(2,Op::Audit)),Err("forbidden"));ss.focused(false);assert_eq!(ss.held().count(),0);
 println!("K5: bound player input moved D 100mm without diagnostics; audit refused and focus release cleared input.");
 for (label,pass) in [("positive",true),("negative:missing-toy",false),("negative:forced-win",false),("negative:regather",false),("negative:late-contact",false)]{let(r,c)=aero_verification::fixture(label).unwrap();let res=aero_verification::score(&r,c);assert_eq!(res==aero_verification::Score::Pass,pass,"{label}: {res:?}");println!("K6 {label}: {res:?}")}
}
