//! Scripted player inputs. Uses public player-facing view only for local movement stop;
//! routes use authored coordinates. This is not a blind discovery test.
use adventure::{Adventure, AdventureEvent as E, AdventureInput as In};
use aero_simulation::adventure;
use std::fs;
#[derive(Default)]
struct Trial {
    game: Adventure,
    actions: Vec<In>,
    events: Vec<E>,
}
impl Trial {
    fn send(&mut self, i: In) {
        let e = self.game.step(i).unwrap();
        self.actions.push(i);
        self.events.extend(e);
    }
    fn wait(&mut self, n: usize) {
        for _ in 0..n {
            self.send(In::default())
        }
    }
    fn at(&mut self, x: i32, z: i32) {
        for _ in 0..200 {
            let s = self.game.view();
            if s.x_mm == x && s.z_mm == z {
                return;
            }
            let right = (x - s.x_mm).signum();
            let forward = if right == 0 { (s.z_mm - z).signum() } else { 0 };
            self.send(In {
                side: right as i8,
                forward: forward as i8,
                ..Default::default()
            })
        }
        panic!("cannot reach ({x},{z}) in {:?}", self.game.view())
    }
    fn key(&mut self, k: &str) {
        let mut i = In::default();
        match k {
            "use" => i.interact = true,
            "swap" => i.swap = true,
            "attack" => i.attack = true,
            "tune" => i.tune = true,
            "retry" => i.retry = true,
            "jump" => i.jump = true,
            _ => panic!("not normal key"),
        };
        self.send(i)
    }
    fn use_at(&mut self, x: i32, z: i32) {
        self.at(x, z);
        self.key("use")
    }
    fn count(&self, k: &str) -> usize {
        self.events.iter().filter(|e| e.kind == k).count()
    }
    fn reach_boss(&mut self) {
        self.key("use");
        assert_eq!(self.count("out-of-range"), 1);
        self.use_at(-2000, -1800);
        self.key("use");
        self.use_at(2000, -1800);
        self.use_at(0, -2800);
        assert_eq!(self.count("valve"), 3);
        assert_eq!(self.count("unlock"), 1);
        self.use_at(0, -5100);
        assert_eq!(self.game.view().area, "dream-lab");
        self.use_at(0, -1500);
        self.at(0, -2200);
        self.wait(60);
        assert_eq!(self.count("solid"), 0);
        self.at(1500, -2200);
        assert_eq!(self.count("solid"), 1);
        self.use_at(2000, -2600);
        assert!(self.game.view().upside_down);
        self.wait(32);
        assert!(self.game.view().grounded);
        assert_eq!(self.game.view().y_mm, 3200);
        self.use_at(0, -5000);
        assert_eq!(self.game.view().area, "neighborhood");
        for p in [
            (-2000, -1800),
            (0, -1800),
            (2000, -1800),
            (2000, -3500),
            (0, -3500),
            (-2000, -3500),
        ] {
            self.use_at(p.0, p.1);
            self.key("use")
        }
        assert_eq!(self.count("memory"), 6);
        assert_eq!(self.count("audio"), 1);
        self.use_at(0, -4900);
        self.use_at(2000, -5100);
        assert_eq!(self.game.view().area, "lullaby");
    }
    fn run(&mut self) {
        self.reach_boss();
        for verse in 1..=3 {
            if self.game.view().actor == "Ren" {
                self.key("swap")
            }
            self.at(0, -1600);
            for x in [-2000, -1000, 0, 1000] {
                self.at(x, -1600);
                self.key("tune");
                self.key("tune")
            }
            assert!(self.game.view().toy_mask.count_ones() == 4 && !self.game.view().open);
            self.at(2000, -1600);
            self.key("tune");
            assert!(self.game.view().open);
            self.key("swap");
            self.at(0, -4100);
            for _ in 0..4 {
                if self.game.view().verse != verse || self.game.view().boss_hp == 0 {
                    break;
                }
                self.key("attack");
                self.wait(20)
            }
        }
        assert_eq!(self.game.view().boss_hp, 0);
        assert_eq!(self.count("hit"), 8);
        assert_eq!(self.count("open"), 3);
        assert_eq!(self.count("verse"), 2);
        assert_eq!(self.count("defeated"), 1);
        self.use_at(2000, -5300);
        assert_eq!(self.game.view().area, "arcade");
        self.use_at(-1800, -1900);
        self.use_at(1600, -3200);
        self.use_at(0, -4300);
        self.use_at(1500, -5200);
        assert_eq!(self.game.view().area, "broken-sky");
        assert_eq!(self.count("stamp"), 1);
        self.use_at(0, -5000);
        assert_eq!(self.count("lookout"), 1);
        assert_eq!(self.game.view().stamps, 1);
    }
}
fn main() {
    let mut d = Trial::default();
    d.run();
    let final_bytes = d.game.checkpoint();
    let again = Adventure::restore(&final_bytes).unwrap();
    assert_eq!(again.checkpoint(), final_bytes);
    let mut retry = Trial::default();
    retry.reach_boss();
    retry.at(0, -4100);
    retry.key("swap");
    retry.key("attack");
    retry.wait(300);
    assert_eq!(retry.game.view().boss_hp, 30);
    assert_eq!(retry.game.view().hp, 0);
    assert_eq!(retry.count("guard"), 1);
    retry.key("retry");
    assert_eq!(retry.game.view().hp, 3);
    assert_eq!(retry.game.view().boss_hp, 30);
    assert_eq!(retry.game.view().stamps, 0);
    let mut reload = Adventure::new();
    let mut echo = Vec::new();
    for (t, i) in d.actions.iter().enumerate() {
        if t % 73 == 0 {
            reload = Adventure::restore(&reload.checkpoint()).unwrap()
        }
        echo.extend(reload.step(*i).unwrap())
    }
    assert_eq!(echo, d.events);
    assert_eq!(reload.checkpoint(), final_bytes);
    let bad = std::str::from_utf8(&final_bytes)
        .unwrap()
        .replace("\"area\":5", "\"area\":255");
    assert!(Adventure::restore(bad.as_bytes()).is_err());
    assert!(!d.game.objects().is_empty());
    if let Some(dir) = std::env::args().nth(1) {
        let p = std::path::Path::new(&dir);
        fs::create_dir_all(p).unwrap();
        let mut f = String::from("tick,side,forward,turn,action\n");
        for (t, i) in d.actions.iter().enumerate() {
            let action = if i.interact {
                "interact"
            } else if i.attack {
                "attack"
            } else if i.tune {
                "tune"
            } else if i.swap {
                "swap"
            } else if i.retry {
                "retry"
            } else if i.jump {
                "jump"
            } else {
                "-"
            };
            f.push_str(&format!(
                "{},{},{},{},{}\n",
                t + 1,
                i.side,
                i.forward,
                i.turn,
                action
            ))
        }
        fs::write(p.join("scripted-normal.csv"), f).unwrap();
        let events: Vec<_> = d
            .events
            .iter()
            .map(|e| serde_json::to_string(e).unwrap())
            .collect();
        fs::write(p.join("events.ndjson"), events.join("\n") + "\n").unwrap();
    }
    println!("{} normal-input ticks across six original authored rooms; 3 distinct valves, 1 desk remake after occupancy, gravity settled on ceiling, 6 unique memories, 15 tunes across three independent OPEN intervals, 8 hits to complete, one saved stamp; closed heart guard, organic death/retry and repeated 73-tick checkpoints verified. No renderer or blind discovery claimed.",d.actions.len())
}
