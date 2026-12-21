use aero_simulation::{World,Input};use aero_content::{cooker::{cook,load},Manifest,LOBBY};
fn walk(map:&Manifest)->i32 {let mut w=World::from_manifest(map).unwrap();for _ in 0..50{w.step(Input{forward:1,..Default::default()}).unwrap();} w.view().z_mm}
fn main(){let root=std::path::PathBuf::from(std::env::args().nth(1).unwrap());let m=Manifest::parse(LOBBY).unwrap();let old=cook(&m,&root,|_|false).unwrap();let newmap=Manifest::parse(&LOBBY.replace("position=0,1,-1.5","position=0,1,-2.5")).unwrap();
 let no=cook(&newmap,&root,|n|n>=2).unwrap_err();assert_eq!(no.code,"canceled");let previous=load(&root,&old.digest).unwrap();assert_eq!(walk(&previous),-1000);
 let changed=cook(&newmap,&root,|_|false).unwrap();assert_ne!(old.digest,changed.digest);let new=load(&root,&changed.digest).unwrap();assert_eq!(walk(&new),-2000);
 let geom=new.box_geometry("lobby.pillar.collider").unwrap();assert_eq!(geom.center[2],-2.5);let warm=cook(&newmap,&root,|_|false).unwrap();assert!(warm.written.is_empty());assert_eq!(walk(&load(&root,&old.digest).unwrap()),-1000);
 println!("D->B cold {} writes, warm {} writes, canceled=canceled. Successful moved pillar z=-2.5m gave actual stop z=-2000mm vs old -1000mm, old source preserved and runnable. Changed writes {}, retained hits {}.",old.written.len(),warm.written.len(),changed.written.len(),changed.hits);}
