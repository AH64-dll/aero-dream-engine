//! Controlled interventions on the *production* Adventure. All travel, interaction,
//! hit and death flows are normal inputs. Author may change rules, never position,
//! toy bits or HP. Independent scoring still belongs to F.
use aero_simulation::adventure::{
    parse_adventure_input, Adventure, AdventureEvent as E, AdventureInput as I, AdventureRules,
};
struct Run {
    w: Adventure,
    tr: Vec<E>,
}
impl Run {
    fn new() -> Self {
        Self {
            w: Adventure::new(),
            tr: vec![],
        }
    }
    fn at_area(area: &str) -> Self {
        let mut a = Self::new();
        if area == "deep-end" {
            return a;
        }
        for i in parse_adventure_input(include_str!(
            "../../fixtures/gameplay/adventure/scripted-normal.csv"
        ))
        .unwrap()
        {
            a.step(i);
            if a.w.view().area == area {
                return a;
            }
        }
        panic!("area {area} not reached")
    }
    fn fork(&self) -> Self {
        Self {
            w: Adventure::restore(&self.w.checkpoint()).unwrap(),
            tr: self.tr.clone(),
        }
    }
    fn step(&mut self, i: I) {
        self.tr.extend(self.w.step(i).unwrap())
    }
    fn wait(&mut self, n: u64) {
        for _ in 0..n {
            self.step(Default::default())
        }
    }
    fn edit(&mut self, f: impl FnOnce(&mut AdventureRules)) {
        let (rev, r) = self.w.active_rules();
        let mut n = r.clone();
        f(&mut n);
        self.w.commit_rules(rev, n).unwrap();
    }
    fn walk(&mut self, x: i32, z: i32) {
        for _ in 0..150 {
            let v = self.w.view();
            if (x, z) == (v.x_mm, v.z_mm) {
                return;
            }
            let s = (x - v.x_mm).signum() as i8;
            let f = if s == 0 {
                (v.z_mm - z).signum() as i8
            } else {
                0
            };
            self.step(I {
                side: s,
                forward: f,
                ..Default::default()
            })
        }
        panic!("unreachable {x},{z}: {:?}", self.w.view())
    }
    fn use_(&mut self) {
        self.step(I {
            interact: true,
            ..Default::default()
        })
    }
    fn useat(&mut self, x: i32, z: i32) {
        self.walk(x, z);
        self.use_()
    }
    fn only(&self, k: &str) -> Vec<&E> {
        self.tr.iter().filter(|x| x.kind == k).collect()
    }
    fn tune(&mut self, i: usize) {
        self.walk(-2000 + i as i32 * 1000, -1600);
        self.step(I {
            tune: true,
            ..Default::default()
        })
    }
    fn all(&mut self) {
        for i in 0..5 {
            self.tune(i)
        }
    }
    fn ren(&mut self) {
        self.step(I {
            swap: true,
            ..Default::default()
        })
    }
    fn fire_at(&mut self, t: u64) {
        assert!(self.w.view().tick + 6 <= t);
        self.wait(t - 6 - self.w.view().tick);
        self.step(I {
            attack: true,
            ..Default::default()
        });
        self.wait(10)
    }
}
fn de1() {
    let mut a = Run::new();
    a.walk(2000, 0);
    // 50 alternating diagonal inputs advance 3,550 mm along -Z with zero net X.
    for n in 0..50 {
        a.step(I {
            side: if n % 2 == 0 { 1 } else { -1 },
            forward: 1,
            ..Default::default()
        })
    }
    for _ in 0..25 {
        a.step(I {
            forward: -1,
            ..Default::default()
        })
    }
    assert_eq!(a.w.view().z_mm, -1050);
    assert!(a.w.view().prompt.is_none());
    a.use_();
    assert!(a.only("valve").is_empty());
    a.edit(|r| r.use_radius_mm += 500);
    assert_eq!(a.w.view().prompt.as_deref(), Some("east-valve"));
    assert!(a.only("valve").is_empty());
    let mut outer = a.fork();
    a.use_();
    assert_eq!(a.only("valve").len(), 1);
    for _ in 0..5 {
        outer.step(I {
            forward: -1,
            ..Default::default()
        })
    }
    assert_eq!(outer.w.view().z_mm, -550);
    assert!(outer.w.view().prompt.is_none());
    outer.use_();
    assert!(outer.only("valve").is_empty());
    println!("DE1 PASS radius 700 to 1200mm. Exact 950mm exposes prompt and normal use is necessary; exact 1450mm remains rejected.")
}
fn de2() {
    let mut a = Run::new();
    for (x, z) in [(0, -3000), (2000, -2000), (0, -3000), (-2000, -2000)] {
        a.useat(x, z)
    }
    let v = a.only("valve");
    assert_eq!(v.iter().map(|e| e.value).collect::<Vec<_>>(), [1, 2, 3]);
    assert_eq!(v[2].subject, "west-valve");
    let d = a.only("unlock");
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].tick, v[2].tick);
    println!(
        "DE2 PASS normal C,A,C,B: unique counts 1,2,3; one drain unlock at tick {}.",
        d[0].tick
    )
}
fn dl2() {
    let mut a = Run::at_area("dream-lab");
    a.edit(|r| r.desk_delay_ticks -= 6);
    a.useat(0, -1500);
    let t = a.only("scatter")[0].tick;
    a.walk(0, -2200);
    a.wait(50);
    assert!(a.w.view().tick > t + 44);
    assert!(a.only("solid").is_empty());
    assert!(!a.w.objects().iter().find(|x| x.id == "desk").unwrap().solid);
    let mut clear = 0;
    while a.w.view().x_mm < 1000 {
        a.step(I {
            side: 1,
            ..Default::default()
        });
        if a.w.view().x_mm > 800 && clear == 0 {
            clear = a.w.view().tick
        }
    }
    let solid = a.only("solid");
    assert_eq!(solid.len(), 1);
    assert_eq!(solid[0].tick, clear);
    for _ in 0..20 {
        a.step(I {
            side: -1,
            ..Default::default()
        })
    }
    assert_eq!(a.w.view().x_mm, 900);
    println!("DL2 PASS 50 to 44 ticks; never re-enabled while occupied, one repair at first clear tick {clear}, re-entry physically blocked at x=900mm.")
}
fn dl3() {
    let mut a = Run::at_area("dream-lab");
    a.edit(|r| r.flip_delay_ticks += 5);
    a.useat(2000, -2700);
    let t = a.w.view().tick;
    assert!(!a.w.view().upside_down);
    a.use_();
    a.wait(3);
    assert!(!a.w.view().upside_down);
    a.wait(1);
    assert_eq!(a.only("gravity").len(), 1);
    assert_eq!(a.only("gravity")[0].tick, t + 5);
    a.wait(32);
    assert_eq!(a.w.view().y_mm, 3200);
    assert!(a.w.view().grounded);
    a.walk(2000, -4000);
    assert_eq!(a.w.view().z_mm, -4000);
    assert_eq!(a.only("gravity").len(), 1);
    println!("DL3 PASS +5 tick delay settled on the 3200mm ceiling and walked to marker; repeated pending use caused no extra flip.")
}
fn nb1() {
    let mut a = Run::at_area("neighborhood");
    a.edit(|r| r.first_memory_x_offset_mm = 1000);
    a.useat(-2000, -1800);
    assert!(a.only("memory").is_empty());
    a.useat(-1000, -1800);
    a.use_();
    assert_eq!(a.only("memory").len(), 1);
    let mut a = a.fork();
    for (x, z) in [
        (0, -1800),
        (2000, -1800),
        (2000, -3500),
        (0, -3500),
        (-2000, -3500),
    ] {
        a.useat(x, z)
    }
    assert_eq!(a.only("memory").len(), 6);
    assert_eq!(a.only("audio").len(), 1);
    println!("NB1 PASS +1m first trigger; old position no credit, double moved interaction/reload deduped, six distinct memories activated TV once.")
}
fn lu1() {
    let initial = Run::at_area("lullaby");
    let mut control = initial.fork();
    control.walk(0, -4100);
    let entry = initial.w.view().tick;
    control.wait(entry + 90 - control.w.view().tick);
    assert_eq!(control.only("hurt").last().unwrap().tick, entry + 90);
    // Return to the pre-encounter legitimate checkpoint and stage the data before entering.
    let mut a = Run::at_area("neighborhood");
    a.edit(|r| r.slam_impact_tick += 4);
    let mut iter = parse_adventure_input(include_str!(
        "../../fixtures/gameplay/adventure/scripted-normal.csv"
    ))
    .unwrap()
    .into_iter()
    .skip(a.w.view().tick as usize);
    for i in &mut iter {
        a.step(i);
        if a.w.view().area == "lullaby" {
            break;
        }
    }
    let entry = a.w.view().tick;
    let mut miss = a.fork();
    a.walk(0, -4100);
    a.wait(entry + 93 - a.w.view().tick);
    assert_eq!(a.w.view().hp, 3);
    assert_eq!(a.only("warn")[0].tick, entry + 70);
    a.wait(1);
    assert_eq!(a.w.view().hp, 2);
    assert_eq!(a.only("hurt").len(), 1);
    a.wait(3);
    assert_eq!(a.w.view().hp, 2);
    miss.wait(94);
    assert!(miss.only("hurt").is_empty());
    println!("LU1 PASS impact 90 to 94 (+4) ticks, warning stayed at +70, single eligible hit, no hit outside contact.");
}
fn lu2() {
    let mut a = Run::at_area("lullaby");
    for id in [0, 1, 2, 2, 4] {
        a.tune(id)
    }
    assert_eq!(a.w.view().toy_mask, 23);
    assert!(!a.w.view().open);
    let mut neg = a.fork();
    neg.wait(300);
    assert_eq!(neg.w.view().toy_mask, 0);
    neg.tune(3);
    assert_eq!(neg.w.view().toy_mask, 8);
    assert!(!neg.w.view().open);
    a.tune(3);
    assert_eq!(a.w.view().toy_mask, 31);
    assert_eq!(a.only("open").len(), 1);
    println!("LU2 PASS [0,1,2,2,4] gives only 0b10111; toy 3 opens once; after regather, toy 3 alone stays closed.")
}
fn lu3() {
    let mut a = Run::at_area("lullaby");
    a.all();
    let origin = a.w.view().tick;
    let old = origin + 480;
    a.wait(474);
    a.edit(|r| r.open_ticks[0] -= 6);
    a.wait(5);
    assert!(a.w.view().open);
    a.wait(1);
    assert_eq!(a.w.view().tick, old);
    assert!(!a.w.view().open);
    a.all();
    let begin = a.w.view().tick;
    let end = begin + 474;
    let opens = a.only("open");
    assert_eq!(opens[1].value, 474);
    a.ren();
    a.walk(0, -4100);
    let mut miss = a.fork();
    a.fire_at(end - 1);
    miss.fire_at(end);
    assert_eq!(a.w.view().boss_hp, 26);
    assert_eq!(a.only("hit").len(), 1);
    assert_eq!(a.only("hit")[0].tick, end - 1);
    assert_eq!(miss.w.view().boss_hp, 30);
    assert!(miss.only("hit").is_empty());
    assert!(!miss.only("guard").is_empty());
    println!("LU3 PASS edit 6 ticks before original close: old close {old}; next 474-tick opening hit once at {}, refused at {end}.",end-1)
}
fn main() {
    de1();
    de2();
    dl2();
    dl3();
    nb1();
    lu1();
    lu2();
    lu3()
}
