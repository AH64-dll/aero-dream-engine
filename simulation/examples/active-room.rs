//! Same scene, same player, 1/10 actual patrols on a shared collision state; CPU delta only.
use aero_simulation::{crowd::OccupiedLobby, Input, World};
use std::{hint::black_box, time::Instant};
fn main() {
    let mut w = World::fixture();
    for _ in 0..20 {
        w.step(Input {
            side: 1,
            ..Default::default()
        })
        .unwrap();
    }
    for _ in 0..30 {
        w.step(Input {
            forward: 1,
            ..Default::default()
        })
        .unwrap();
    }
    w.step(Input {
        interact: true,
        ..Default::default()
    })
    .unwrap();
    let keys: Vec<_> = (0..240)
        .map(|j| Input {
            attack: j % 40 == 0,
            ..Default::default()
        })
        .collect();
    let mut reference = w.clone();
    let mut wanted = Vec::new();
    for &k in &keys {
        wanted.push(reference.step(k).unwrap());
    }
    println!("pair,actors,ticks,nanos,actor_contacts,actor_travel_mm,visible_actors,player_hp");
    for pair in 0..108 {
        for n in if pair % 2 == 0 { [1, 10] } else { [10, 1] } {
            let mut room = OccupiedLobby::new(w.clone(), n).unwrap();
            let mut events = Vec::with_capacity(240);
            let now = Instant::now();
            for &key in &keys {
                events.push(black_box(room.step(black_box(key)).unwrap()))
            }
            let ns = now.elapsed().as_nanos();
            assert_eq!(events, wanted);
            assert_eq!(room.player.checkpoint(), reference.checkpoint());
            let view = room.player.view();
            assert_eq!(view.facing, 0);
            assert!(room
                .patrols()
                .iter()
                .all(|p| p.z_mm > view.z_mm && p.travel_mm > 0));
            let distance: u32 = room.patrols().iter().map(|p| p.travel_mm).sum();
            if n == 10 {
                assert!(room.pair_stops() > 0)
            } else {
                assert_eq!(room.pair_stops(), 0)
            }
            if pair >= 8 {
                println!(
                    "{},{},240,{},{},{},0,{}",
                    pair - 8,
                    n,
                    ns,
                    room.pair_stops(),
                    distance,
                    view.target_hp
                );
            }
        }
    }
}
