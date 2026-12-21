//! Original authored Adventure. Uses normal continuous movement and action edges.
//! No teleport, named-object activation, "advance", or direct HP setters in the public input API.
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, sync::OnceLock};
const DATA: &str = include_str!("../../fixtures/gameplay/adventure/rooms.csv");
const AREAS: [&str; 6] = [
    "deep-end",
    "dream-lab",
    "neighborhood",
    "lullaby",
    "arcade",
    "broken-sky",
];
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AdventureInput {
    pub side: i8,
    pub forward: i8,
    pub turn: i8,
    pub interact: bool,
    pub attack: bool,
    pub jump: bool,
    pub dash: bool,
    pub dive: bool,
    pub glide: bool,
    pub slide: bool,
    pub tune: bool,
    pub swap: bool,
    pub retry: bool,
    pub interrupt: bool,
    pub unfocused: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AdventureObject {
    pub id: String,
    pub kind: String,
    pub center: [i32; 3],
    pub half: [i32; 3],
    pub tint_rgb: [u8; 3],
    pub active: bool,
    pub solid: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AdventureEvent {
    pub tick: u64,
    pub ordinal: u16,
    pub kind: String,
    pub subject: String,
    pub value: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AdventureView {
    pub tick: u64,
    pub area: String,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub eye_y_mm: i32,
    pub facing: u8,
    pub grounded: bool,
    pub swimming: bool,
    pub submerged: bool,
    pub prompt: Option<String>,
    pub seated: bool,
    pub scatter_age_ticks: Option<u16>,
    pub scatter_duration_ticks: u16,
    pub scatter_seed: u32,
    pub tv_hum_millidb: Option<i32>,
    pub drain_completed: bool,
    pub upside_down: bool,
    pub actor: String,
    pub hp: u8,
    pub boss_hp: u8,
    pub verse: u8,
    pub toy_mask: u8,
    pub open: bool,
    pub stamps: u8,
    pub objective: String,
}
/// Presentation facts derived from the same pinned clocks and range queries
/// used for ordinary input. Observing them cannot change a checkpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LullabyCue {
    pub tune_target: Option<String>,
    pub slam_warning: bool,
    pub in_slam_zone: bool,
    pub strike_aligned: bool,
    pub open_ticks: Option<u64>,
    pub regather_ticks: Option<u64>,
}

#[derive(Clone, Debug)]
struct Site {
    area: u8,
    o: AdventureObject,
}
fn sites() -> &'static [Site] {
    static CACHE: OnceLock<Vec<Site>> = OnceLock::new();
    CACHE.get_or_init(|| {
        DATA.lines()
            .skip(1)
            .map(|line| {
                let r: Vec<_> = line.split(',').collect();
                assert_eq!(r.len(), 9);
                let n = |i: usize| r[i].parse::<i32>().expect("compiled fixture dimension");
                let kind = r[2];
                Site {
                    area: AREAS.iter().position(|a| *a == r[0]).expect("fixture area") as u8,
                    o: AdventureObject {
                        id: r[1].into(),
                        kind: kind.into(),
                        center: [n(3), n(4), n(5)],
                        half: [n(6), n(7), n(8)],
                        tint_rgb: match kind {
                            "valve" => [225, 125, 44],
                            "portal" => [38, 178, 199],
                            "memory" => [237, 191, 76],
                            "enemy" => [193, 61, 94],
                            "toy" => [125, 173, 222],
                            "desk" => [125, 97, 76],
                            "switch" | "tuner" => [58, 184, 188],
                            "beacon" => [108, 209, 127],
                            _ => [115, 133, 154],
                        },
                        active: true,
                        solid: kind == "desk" || kind == "scenery",
                    },
                }
            })
            .collect()
    })
}
const TOYS: [&str; 5] = ["bell", "kite", "top", "doll", "moon"];
const LIGHTS: [&str; 3] = ["green", "blue", "apricot"];
fn object(id: &str) -> &'static AdventureObject {
    &sites()
        .iter()
        .find(|s| s.o.id == id)
        .expect("compiled fixture id")
        .o
}
/// Bounded authoring data. Already scheduled OPEN/desk/action/slam intervals stay pinned.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AdventureRules {
    /// Planar placement overrides for non-solid interactables. Millimetres, shared by
    /// rendering and the ordinary proximity/aim tests. Empty keeps old fixtures byte-identical.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub placements: std::collections::BTreeMap<String, [i32; 2]>,
    pub exit_fade_ticks: u16,
    pub flip_delay_ticks: u16,
    pub effect_seed: u32,
    pub scatter_ticks: u16,
    pub retry_delay_ticks: u16,
    pub first_memory_x_offset_mm: i32,
    pub seat_camera_lift_mm: i32,
    pub tv_hum_millidb: i32,
    pub use_radius_mm: i32,
    pub desk_delay_ticks: u16,
    pub gravity_per_tick: i32,
    pub gather_ticks: u16,
    pub open_ticks: [u16; 3],
    pub slam_warn_tick: u16,
    pub slam_impact_tick: u16,
    pub hit_begin: u16,
    pub hit_end: u16,
    pub recovery: u16,
}
impl AdventureRules {
    pub fn authored() -> Self {
        serde_json::from_str(include_str!("../../rules/adventure.v1.json"))
            .expect("compiled authoring data")
    }
    /// Editor preflight. Physical bounds apply to the full footprint, and a
    /// moved target cannot hide inside another object in the same area.
    pub fn check_placement_conflicts(&self) -> Result<(), String> {
        let center = |o: &AdventureObject| {
            self.placements.get(&o.id).copied().unwrap_or([
                o.center[0].saturating_add(if o.id == "amber-memory" {
                    self.first_memory_x_offset_mm
                } else {
                    0
                }),
                o.center[2],
            ])
        };
        for (id, [x, z]) in &self.placements {
            let obj = sites()
                .iter()
                .find(|s| s.o.id == *id)
                .ok_or_else(|| format!("unknown object {id}"))?;
            if !matches!(obj.o.kind.as_str(), "valve" | "memory" | "toy" | "beacon") {
                return Err(format!("{id}: fixed object"));
            }
            let half = obj.o.half;
            if !(-3800 + half[0]..=3800 - half[0]).contains(x) {
                return Err(format!("{id}: x_mm outside room"));
            }
            if !(-6000 + half[2]..=500 - half[2]).contains(z) {
                return Err(format!("{id}: z_mm outside room"));
            }
            for other in sites()
                .iter()
                .filter(|s| s.area == obj.area && s.o.id != *id)
            {
                let [ox, oz] = center(&other.o);
                if x.abs_diff(ox) < (half[0] + other.o.half[0]) as u32
                    && z.abs_diff(oz) < (half[2] + other.o.half[2]) as u32
                {
                    return Err(format!("{id}: footprint overlaps {}", other.o.id));
                }
            }
        }
        Ok(())
    }
    fn valid(&self) -> bool {
        self.placements.len() <= 16
            && self.placements.iter().all(|(id, [x, z])| {
                (-3800..=3800).contains(x)
                    && (-6000..=500).contains(z)
                    && !(id == "amber-memory" && self.first_memory_x_offset_mm != 0)
                    && sites().iter().any(|s| {
                        s.o.id == *id
                            && matches!(s.o.kind.as_str(), "valve" | "memory" | "toy" | "beacon")
                    })
            })
            && self.exit_fade_ticks <= 600
            && self.flip_delay_ticks <= 600
            && self.retry_delay_ticks <= 600
            && (1..=600).contains(&self.scatter_ticks)
            && (-1200..=1200).contains(&self.first_memory_x_offset_mm)
            && (-650..=650).contains(&self.seat_camera_lift_mm)
            && (-96000..=0).contains(&self.tv_hum_millidb)
            && (100..=1400).contains(&self.use_radius_mm)
            && (1..=600).contains(&self.desk_delay_ticks)
            && (1..=50).contains(&self.gravity_per_tick)
            && (30..=1800).contains(&self.gather_ticks)
            && self.open_ticks.iter().all(|t| (2..=1800).contains(t))
            && self.slam_warn_tick > 0
            && self.slam_warn_tick < self.slam_impact_tick
            && self.slam_impact_tick <= 1800
            && self.hit_begin < self.hit_end
            && self.hit_end <= self.recovery
            && self.recovery <= 300
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Adventure {
    schema: u8,
    seated: bool,
    fade_due: Option<u64>,
    flip_due: Option<u64>,
    retry_due: Option<u64>,
    drain_completed: bool,
    drain_target: String,
    effect_born: Option<u64>,
    effect_ticks: u16,
    effect_seed: u32,
    effect_counter: u32,
    rules: AdventureRules,
    rev: u32,
    swing_clock: [u16; 3],
    slam_clock: [u16; 2],
    tick: u64,
    area: u8,
    x: i32,
    y: i32,
    z: i32,
    vy: i32,
    facing: u8,
    flipped: bool,
    ever_flipped: bool,
    desk_due: Option<u64>,
    desk_opened: bool,
    desk_remade: bool,
    valves: BTreeSet<String>,
    memories: BTreeSet<String>,
    tuner: bool,
    ren: bool,
    hp: u8,
    boss: u8,
    verse: u8,
    mask: u8,
    gather_until: Option<u64>,
    open_until: Option<u64>,
    progress: u8,
    light_until: Option<u64>,
    stamp: bool,
    action_start: Option<u64>,
    action_landed: bool,
    last_slam: u64,
    dash_until: u64,
    dead: bool,
}
impl Default for Adventure {
    fn default() -> Self {
        Self::new()
    }
}
impl Adventure {
    /// Vocabulary for clients validating event predicates, including zero-count assertions.
    pub const EVENT_KINDS: &'static [&'static str] = &[
        "audio",
        "beacon",
        "closed",
        "dash",
        "defeated",
        "down",
        "enter",
        "enter-water",
        "equip",
        "fade",
        "gather",
        "gravity",
        "guard",
        "hit",
        "hurt",
        "jump",
        "leave-water",
        "lookout",
        "memory",
        "miss",
        "open",
        "out-of-range",
        "regather",
        "retry",
        "scatter",
        "seat",
        "slide",
        "solid",
        "stamp",
        "stand",
        "submerge",
        "surface",
        "swap",
        "swing",
        "timeout",
        "unavailable",
        "unlock",
        "unmade",
        "valve",
        "verse",
        "warn",
    ];
    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn new() -> Self {
        let _ = sites();
        Self {
            schema: 3,
            seated: false,
            fade_due: None,
            flip_due: None,
            retry_due: None,
            drain_completed: false,
            drain_target: "drain".into(),
            effect_born: None,
            effect_ticks: 0,
            effect_seed: 0,
            effect_counter: 0,
            rules: AdventureRules::authored(),
            rev: 1,
            swing_clock: [5, 8, 18],
            slam_clock: [70, 90],
            tick: 0,
            area: 0,
            x: 0,
            y: 0,
            z: 0,
            vy: 0,
            facing: 0,
            flipped: false,
            ever_flipped: false,
            desk_due: None,
            desk_opened: false,
            desk_remade: false,
            valves: BTreeSet::new(),
            memories: BTreeSet::new(),
            tuner: false,
            ren: false,
            hp: 3,
            boss: 30,
            verse: 1,
            mask: 0,
            gather_until: None,
            open_until: None,
            progress: 0,
            light_until: None,
            stamp: false,
            action_start: None,
            action_landed: false,
            last_slam: 0,
            dash_until: 0,
            dead: false,
        }
    }
    /// Bind a fully validated authored scene profile. Unknown destinations cannot enter
    /// the live state. This author-only call is not available in player input scripts.
    pub fn apply_scene_profile(
        &mut self,
        p: &aero_content::scene_profile::Profile,
    ) -> Result<(), &'static str> {
        let id = p.drain_target();
        if !sites()
            .iter()
            .any(|s| s.area == 0 && s.o.kind == "portal" && s.o.id == id)
        {
            return Err("unknown-drain");
        }
        let mut next = self.rules.clone();
        next.use_radius_mm = p.use_radius_mm();
        self.commit_rules(self.rev, next)?;
        self.drain_target = id.into();
        Ok(())
    }
    /// Read-only room state queries for presentation cues. Never mutate simulation state.
    pub fn turned_valve_count(&self) -> usize {
        self.valves.len()
    }
    pub fn turned_valves(&self) -> &BTreeSet<String> {
        &self.valves
    }
    pub fn collected_memories(&self) -> &BTreeSet<String> {
        &self.memories
    }
    pub fn arcade_progress(&self) -> u8 {
        self.progress
    }
    pub fn flip_pending(&self) -> bool {
        self.flip_due.is_some()
    }
    pub fn desk_scattered(&self) -> bool {
        self.desk_due.is_some()
    }
    /// Read-only presentation lanes: actual swing age, pending gravity-gather and stamp.
    pub fn presentation_phase(&self) -> (Option<u16>, Option<u16>, bool) {
        (
            self.action_start.map(|t| (self.tick - t) as u16),
            self.flip_due.map(|t| t.saturating_sub(self.tick) as u16),
            self.stamp,
        )
    }
    pub fn active_rules(&self) -> (u32, &AdventureRules) {
        (self.rev, &self.rules)
    }
    pub fn commit_rules(
        &mut self,
        expected: u32,
        next: AdventureRules,
    ) -> Result<u32, &'static str> {
        if expected != self.rev {
            return Err("stale-rules");
        }
        if !next.valid() {
            return Err("invalid-rules");
        }
        self.rev = self.rev.checked_add(1).ok_or("revision-exhausted")?;
        self.rules = next;
        Ok(self.rev)
    }
    fn reset_slam(&mut self) {
        self.last_slam = self.tick;
        self.slam_clock = [self.rules.slam_warn_tick, self.rules.slam_impact_tick]
    }
    fn pool(&self) -> bool {
        self.area == 0 && (2600..=3800).contains(&self.x) && (-5500..=-1100).contains(&self.z)
    }
    fn usable(kind: &str) -> bool {
        matches!(
            kind,
            "valve" | "desk" | "switch" | "memory" | "tuner" | "portal" | "beacon" | "seat"
        )
    }
    fn flip(&mut self, e: &mut Vec<AdventureEvent>) {
        self.flipped = !self.flipped;
        self.ever_flipped = true;
        self.vy = 0;
        self.emit(e, "gravity", "lab", if self.flipped { -1 } else { 1 })
    }
    pub fn view(&self) -> AdventureView {
        let goal = if self.dead {
            "Defeated: retry the encounter"
        } else {
            match self.area {
                0 if self.valves.len() < 3 => "Turn the three distinct pump valves",
                0 => "Take the unlocked drain",
                1 if !self.desk_opened => "Use the desk to scatter it; walk inside and out",
                1 if !self.ever_flipped => "Operate the gravity console",
                1 if !self.desk_remade => "Leave the desk footprint until it reforms",
                1 => "Use the lab exit",
                2 if self.memories.len() < 6 => "Collect six neighborhood memories",
                2 if !self.tuner => "Use the television to collect the tuner",
                2 => "Sit at the sofa",
                3 if self.boss == 0 => "The heart is quiet. Use the arcade gate",
                3 if self.open_until.is_none() => {
                    "As Scientist, face each of five toys and tune it before any regathers"
                }
                3 => "Swap to Ren and strike the open heart",
                4 if self.progress < 3 => "Touch the beacons in order: green, blue, apricot",
                4 => "Use the return portal for a stamp",
                _ => "Reach the overlook; your arcade stamp is saved",
            }
        };
        AdventureView {
            tick: self.tick,
            area: AREAS[self.area as usize].into(),
            x_mm: self.x,
            y_mm: self.y,
            z_mm: self.z,
            eye_y_mm: if self.flipped {
                self.y - 1550
            } else {
                self.y
                    + if self.seated {
                        1150 + self.rules.seat_camera_lift_mm
                    } else {
                        1550
                    }
            },
            facing: self.facing,
            grounded: !self.pool() && self.y == self.ground_level(),
            swimming: self.pool(),
            submerged: self.pool() && self.y + 1550 < -220,
            prompt: if self.dead {
                Some("retry".into())
            } else if self.seated {
                Some("stand".into())
            } else {
                self.nearest(false, self.rules.use_radius_mm, Self::usable)
                    .map(|o| o.id.clone())
            },
            seated: self.seated,
            scatter_age_ticks: self.effect_born.and_then(|b| {
                if self.tick - b < self.effect_ticks.into() {
                    Some((self.tick - b) as u16)
                } else {
                    None
                }
            }),
            scatter_seed: self.effect_seed,
            scatter_duration_ticks: self.effect_ticks,
            tv_hum_millidb: (self.area == 2 && self.memories.len() == 6)
                .then_some(self.rules.tv_hum_millidb),
            drain_completed: self.drain_completed,
            upside_down: self.flipped,
            actor: if self.ren { "Ren" } else { "Scientist" }.into(),
            hp: self.hp,
            boss_hp: self.boss,
            verse: self.verse,
            toy_mask: self.mask,
            open: self.open_until.is_some(),
            stamps: u8::from(self.stamp),
            objective: goal.into(),
        }
    }
    fn position(&self, o: &AdventureObject) -> [i32; 2] {
        self.rules
            .placements
            .get(&o.id)
            .copied()
            .unwrap_or_else(|| {
                [
                    o.center[0]
                        + if o.id == "amber-memory" {
                            self.rules.first_memory_x_offset_mm
                        } else {
                            0
                        },
                    o.center[2],
                ]
            })
    }
    pub fn objects(&self) -> Vec<AdventureObject> {
        sites()
            .iter()
            .filter(|s| s.area == self.area)
            .map(|s| {
                let mut o = s.o.clone();
                let [x, z] = self.position(&o);
                o.center[0] = x;
                o.center[2] = z;
                match o.kind.as_str() {
                    "desk" => {
                        o.solid = self.desk_due.is_none();
                        o.active = o.solid;
                        if !o.solid {
                            o.tint_rgb = [77, 199, 221]
                        }
                    }
                    "valve" if self.valves.contains(&o.id) => {
                        o.active = false;
                        o.tint_rgb = [72, 179, 91]
                    }
                    "memory" if self.memories.contains(&o.id) => {
                        o.active = false;
                        o.tint_rgb = [58, 62, 78]
                    }
                    "toy"
                        if self.mask & (1 << TOYS.iter().position(|id| *id == o.id).unwrap())
                            != 0 =>
                    {
                        o.active = false;
                        o.tint_rgb = [58, 62, 78]
                    }
                    "enemy" => {
                        o.active = self.boss > 0;
                        o.tint_rgb = if self.open_until.is_some() {
                            [255, 163, 80]
                        } else {
                            [139, 61, 103]
                        }
                    }
                    "beacon" if self.area == 4 => {
                        let idx = LIGHTS.iter().position(|id| *id == o.id).unwrap();
                        o.active = idx == self.progress as usize;
                        o.tint_rgb = if o.active {
                            [[44, 202, 106], [71, 152, 255], [255, 158, 79]][idx]
                        } else {
                            [67, 75, 82]
                        }
                    }
                    _ => {}
                }
                o
            })
            .collect()
    }
    fn emit(&self, e: &mut Vec<AdventureEvent>, k: &str, id: &str, v: i32) {
        debug_assert!(Self::EVENT_KINDS.contains(&k));
        e.push(AdventureEvent {
            tick: self.tick,
            ordinal: e.len() as u16,
            kind: k.into(),
            subject: id.into(),
            value: v,
        })
    }
    fn go(&mut self, area: u8, e: &mut Vec<AdventureEvent>) {
        if self.area == 0 && area == 1 {
            self.drain_completed = true
        }
        self.fade_due = None;
        self.flip_due = None;
        self.retry_due = None;
        self.seated = false;
        self.effect_born = None;
        self.area = area;
        self.x = 0;
        self.y = 0;
        self.z = 0;
        self.vy = 0;
        self.facing = 0;
        self.flipped = false;
        self.desk_due = None;
        self.action_start = None;
        self.action_landed = false;
        self.dash_until = 0;
        self.reset_slam();
        self.emit(e, "enter", AREAS[area as usize], 0)
    }
    fn in_footprint(&self, id: &str, x: i32, z: i32) -> bool {
        let o = object(id);
        (x - o.center[0]).abs() <= o.half[0] + 150 && (z - o.center[2]).abs() <= o.half[2] + 150
    }
    fn solid(&self, x: i32, z: i32) -> bool {
        if !(-3800..=3800).contains(&x) || !(-6000..=500).contains(&z) {
            return true;
        }
        self.collider_tops(x, z).any(|top| self.y < top)
    }
    fn collider_tops(&self, x: i32, z: i32) -> impl Iterator<Item = i32> + '_ {
        sites()
            .iter()
            .filter(move |s| {
                s.area == self.area
                    && s.o.solid
                    && (s.o.id != "desk" || self.desk_due.is_none())
                    && self.in_footprint(&s.o.id, x, z)
            })
            .map(|s| s.o.center[1] + s.o.half[1] + 100)
    }
    fn support_below_feet(&self) -> i32 {
        // Authored blockers start at the floor. Sweep a descent against their tops
        // using the same padded footprint as ordinary horizontal collision, rather
        // than permitting the feet to enter a solid that movement cannot escape.
        self.collider_tops(self.x, self.z)
            .filter(|&top| top <= self.y)
            .max()
            .unwrap_or(0)
    }
    fn ground_level(&self) -> i32 {
        if self.flipped {
            3200
        } else {
            self.support_below_feet()
        }
    }
    fn cancel_swing(&mut self) {
        self.action_start = None;
        self.action_landed = false;
    }
    fn nearest(
        &self,
        looker: bool,
        range: i32,
        valid: impl Fn(&str) -> bool,
    ) -> Option<&'static AdventureObject> {
        let (fx, fz) = [(0, -1), (1, 0), (0, 1), (-1, 0)][self.facing as usize];
        sites()
            .iter()
            .filter(|s| s.area == self.area && valid(&s.o.kind))
            .filter_map(|s| {
                let [x, z] = self.position(&s.o);
                let (dx, dz) = (x - self.x, z - self.z);
                let d = dx * dx + dz * dz;
                (d <= range * range
                    && (!looker || dx * fx + dz * fz > 0 && (dx * fz - dz * fx).abs() <= 350))
                    .then_some((d, &s.o))
            })
            .min_by_key(|(d, o)| (*d, &o.id))
            .map(|(_, o)| o)
    }
    fn toy_in_aim(&self) -> Option<&'static AdventureObject> {
        self.nearest(true, 1400, |k| k == "toy")
    }
    fn heart_in_aim(&self) -> bool {
        self.nearest(true, 1100, |k| k == "enemy").is_some()
    }
    fn slam_range(&self) -> bool {
        self.nearest(false, 1350, |k| k == "enemy").is_some()
    }
    pub fn lullaby_cue(&self) -> Option<LullabyCue> {
        if self.area != 3 || self.boss == 0 || self.dead {
            return None;
        }
        let age = self.tick - self.last_slam;
        let mut tune_target = None;
        if self.tuner && !self.ren && self.open_until.is_none() {
            if let Some(o) = self.toy_in_aim() {
                let bit = 1 << TOYS.iter().position(|id| *id == o.id).unwrap();
                if self.mask & bit == 0 {
                    tune_target = Some(o.id.clone());
                }
            }
        }
        Some(LullabyCue {
            tune_target,
            slam_warning: self.open_until.is_none()
                && (u64::from(self.slam_clock[0])..u64::from(self.slam_clock[1])).contains(&age),
            in_slam_zone: self.slam_range(),
            strike_aligned: self.heart_in_aim(),
            open_ticks: self.open_until.map(|t| t.saturating_sub(self.tick)),
            regather_ticks: self.gather_until.map(|t| t.saturating_sub(self.tick)),
        })
    }
    fn damage(&mut self, amount: u8, e: &mut Vec<AdventureEvent>) {
        let prior = self.boss;
        self.boss = self.boss.saturating_sub(amount);
        self.emit(e, "hit", "lullaby-heart", i32::from(self.boss));
        if self.boss == 0 {
            self.open_until = None;
            self.emit(e, "defeated", "lullaby-heart", 0)
        } else if (prior > 20 && self.boss <= 20) || (prior > 10 && self.boss <= 10) {
            self.verse += 1;
            self.reset_slam();
            self.open_until = None;
            self.mask = 0;
            self.gather_until = None;
            self.emit(e, "verse", "lullaby-heart", self.verse.into())
        }
    }
    pub fn step(&mut self, mut i: AdventureInput) -> Result<Vec<AdventureEvent>, &'static str> {
        if !(-1..=1).contains(&i.side)
            || !(-1..=1).contains(&i.forward)
            || !(-1..=1).contains(&i.turn)
            || self.tick >= u64::MAX - 10000
        {
            return Err("invalid-input");
        }
        if i.unfocused {
            i = AdventureInput::default()
        }
        self.tick += 1;
        let mut e = Vec::new();
        if let Some(t) = self.fade_due {
            if self.tick >= t {
                self.go(1, &mut e)
            }
            return Ok(e);
        }
        if self.flip_due.is_some_and(|t| self.tick >= t) {
            self.flip_due = None;
            self.flip(&mut e);
            i.interact = false;
        }
        if self.seated {
            if i.interact {
                self.seated = false;
                self.emit(&mut e, "stand", "reading-seat", 0)
            }
            return Ok(e);
        }
        if self.dead {
            if i.retry && self.retry_due.is_none() {
                self.retry_due = Some(self.tick + self.rules.retry_delay_ticks as u64)
            }
            if self.retry_due.is_some_and(|t| self.tick >= t) {
                self.dead = false;
                self.hp = 3;
                self.boss = 30;
                self.verse = 1;
                self.mask = 0;
                self.gather_until = None;
                self.open_until = None;
                self.ren = false;
                self.go(3, &mut e);
                self.emit(&mut e, "retry", "lullaby-heart", 3)
            }
            return Ok(e);
        }
        if self.gather_until.is_some_and(|t| t <= self.tick) {
            self.gather_until = None;
            self.mask = 0;
            self.emit(&mut e, "regather", "toys", 0)
        }
        if self.open_until.is_some_and(|t| t <= self.tick) {
            self.open_until = None;
            self.reset_slam();
            self.mask = 0;
            self.emit(&mut e, "closed", "lullaby-heart", 0)
        }
        if self.light_until.is_some_and(|t| t <= self.tick) {
            self.progress = 0;
            self.light_until = None;
            self.emit(&mut e, "timeout", "arcade", 0)
        }
        self.facing = (self.facing as i8 + i.turn).rem_euclid(4) as u8;
        let (fx, fz) = [(0, -1), (1, 0), (0, 1), (-1, 0)][self.facing as usize];
        let was_pool = self.pool();
        let was_submerged = was_pool && self.y + 1550 < -220;
        let support = self.support_below_feet();
        let floor = if self.flipped { 3200 } else { support };
        if was_pool {
            self.vy = 0;
            let goal = if i.dive {
                -2200
            } else if i.jump {
                0
            } else {
                -550
            };
            self.y += (goal - self.y).clamp(-110, 110)
        } else {
            if i.jump && self.y == floor {
                self.vy = if self.flipped { -195 } else { 195 };
                self.emit(&mut e, "jump", "player", 0)
            }
            self.vy = (self.vy
                + if self.flipped {
                    self.rules.gravity_per_tick
                } else {
                    -self.rules.gravity_per_tick
                })
            .clamp(-216, 216);
            if i.glide && !self.flipped && self.y > 0 && self.vy < -55 {
                self.vy = -55;
            }
            let y = self.y + self.vy;
            self.y = y.clamp(support, 3200);
            if y != self.y || self.y == floor {
                self.vy = 0
            }
        }
        let d = if i.side != 0 && i.forward != 0 {
            71
        } else {
            100
        };
        let dx = (i.forward as i32 * fx - i.side as i32 * fz) * d;
        let dz = (i.forward as i32 * fz + i.side as i32 * fx) * d;
        if !self.solid(self.x + dx, self.z) {
            self.x += dx
        }
        if !self.solid(self.x, self.z + dz) {
            self.z += dz
        }
        if i.slide && !was_pool && self.y == floor && self.tick >= self.dash_until {
            self.dash_until = self.tick + 10;
            for _ in 0..2 {
                if !self.solid(self.x + fx * 100, self.z + fz * 100) {
                    self.x += fx * 100;
                    self.z += fz * 100
                }
            }
            self.emit(&mut e, "slide", "player", 0)
        }
        if i.dash && self.tick >= self.dash_until {
            self.dash_until = self.tick + 18;
            for _ in 0..3 {
                if !self.solid(self.x + fx * 100, self.z + fz * 100) {
                    self.x += fx * 100;
                    self.z += fz * 100
                }
            }
            self.emit(&mut e, "dash", "player", 0)
        }
        if self.pool() != was_pool {
            self.emit(
                &mut e,
                if self.pool() {
                    "enter-water"
                } else {
                    "leave-water"
                },
                "deep-end.pool",
                0,
            );
            if !self.pool() && self.y < 0 {
                self.y = 0;
                self.vy = 0
            }
        }
        let is_submerged = self.pool() && self.y + 1550 < -220;
        if is_submerged != was_submerged {
            self.emit(
                &mut e,
                if is_submerged { "submerge" } else { "surface" },
                "deep-end.pool",
                self.y + 1550,
            )
        }
        if self.area == 1
            && self.desk_due.is_some_and(|t| t <= self.tick)
            && !self.in_footprint("desk", self.x, self.z)
        {
            self.desk_due = None;
            self.desk_remade = true;
            self.emit(&mut e, "solid", "desk", 1)
        }
        if i.swap && self.tuner && self.area == 3 {
            self.ren = !self.ren;
            self.cancel_swing();
            self.emit(
                &mut e,
                "swap",
                if self.ren { "ren" } else { "scientist" },
                0,
            )
        }
        if i.tune
            && self.area == 3
            && !self.ren
            && self.tuner
            && self.boss > 0
            && self.open_until.is_none()
        {
            if let Some(o) = self.toy_in_aim() {
                let b = 1 << TOYS.iter().position(|s| *s == o.id).unwrap();
                if self.mask & b == 0 {
                    self.mask |= b;
                    self.gather_until
                        .get_or_insert(self.tick + u64::from(self.rules.gather_ticks));
                    self.emit(&mut e, "unmade", &o.id, self.mask.into());
                    if self.mask == 31 {
                        let until = self.tick
                            + u64::from(self.rules.open_ticks[usize::from(self.verse - 1)]);
                        self.open_until = Some(until);
                        self.gather_until = None;
                        self.emit(&mut e, "open", "lullaby-heart", (until - self.tick) as i32)
                    }
                }
            }
        }
        if i.interrupt {
            self.cancel_swing();
        }
        if self.area == 3 && self.ren && i.attack && !i.interrupt && self.action_start.is_none() {
            self.action_start = Some(self.tick);
            self.swing_clock = [
                self.rules.hit_begin,
                self.rules.hit_end,
                self.rules.recovery,
            ];
            self.action_landed = false;
            self.emit(&mut e, "swing", "ren", 0)
        }
        if let Some(start) = self.action_start {
            let a = self.tick - start;
            if self.boss > 0
                && (u64::from(self.swing_clock[0])..u64::from(self.swing_clock[1])).contains(&a)
                && !self.action_landed
                && self.heart_in_aim()
            {
                self.action_landed = true;
                if self.open_until.is_some() {
                    self.damage(4, &mut e)
                } else {
                    self.emit(&mut e, "guard", "lullaby-heart", 0)
                }
            }
            // The hit window excludes its upper edge. Report a miss only
            // after the last eligible contact check, never on an interrupted swing.
            if self.boss > 0 && !self.action_landed && a + 1 == u64::from(self.swing_clock[1]) {
                self.emit(&mut e, "miss", "lullaby-heart", 0);
            }
            if a >= u64::from(self.swing_clock[2]) {
                self.cancel_swing();
            }
        }
        if self.area == 3 && self.boss > 0 && self.open_until.is_none() {
            let age = self.tick - self.last_slam;
            if age == u64::from(self.slam_clock[0]) {
                self.emit(
                    &mut e,
                    "warn",
                    "slam",
                    i32::from(self.slam_clock[1] - self.slam_clock[0]),
                )
            }
            if age >= u64::from(self.slam_clock[1]) {
                self.reset_slam();
                if self.slam_range() && self.y < 450 {
                    self.hp = self.hp.saturating_sub(1);
                    self.emit(&mut e, "hurt", "slam", self.hp.into());
                    if self.hp == 0 {
                        self.dead = true;
                        // The defeated state does not advance fight actions. Discard them
                        // now, rather than leaving saves with stale timers past recovery.
                        self.cancel_swing();
                        self.gather_until = None;
                        self.mask = 0;
                        self.emit(&mut e, "down", "player", 0);
                        return Ok(e);
                    }
                }
            }
        }
        if i.interact {
            if let Some(o) = self.nearest(false, self.rules.use_radius_mm, Self::usable) {
                let id = o.id.as_str();
                match (self.area, o.kind.as_str()) {
                    (0, "valve") => {
                        if self.valves.insert(id.into()) {
                            self.emit(&mut e, "valve", id, self.valves.len() as i32);
                            if self.valves.len() == 3 {
                                self.emit(&mut e, "unlock", "drain", 3)
                            }
                        }
                    }
                    (0, "portal") if self.valves.len() == 3 && id == self.drain_target => {
                        if self.rules.exit_fade_ticks == 0 {
                            self.go(1, &mut e)
                        } else {
                            self.fade_due = Some(self.tick + self.rules.exit_fade_ticks as u64);
                            self.emit(&mut e, "fade", "drain", self.rules.exit_fade_ticks.into())
                        }
                    }
                    (1, "desk") if self.desk_due.is_none() => {
                        self.desk_opened = true;
                        self.effect_born = Some(self.tick);
                        self.effect_counter = self.effect_counter.wrapping_add(1);
                        self.effect_ticks = self.rules.scatter_ticks;
                        self.effect_seed = self
                            .rules
                            .effect_seed
                            .wrapping_add(self.effect_counter.wrapping_mul(1664525));
                        self.desk_due = Some(self.tick + u64::from(self.rules.desk_delay_ticks));
                        self.emit(
                            &mut e,
                            "scatter",
                            "desk",
                            i32::from(self.rules.desk_delay_ticks),
                        )
                    }
                    (1, "switch") if self.flip_due.is_none() => {
                        if self.rules.flip_delay_ticks == 0 {
                            self.flip(&mut e)
                        } else {
                            self.flip_due = Some(self.tick + self.rules.flip_delay_ticks as u64);
                            self.emit(
                                &mut e,
                                "gather",
                                "gravity-console",
                                self.rules.flip_delay_ticks.into(),
                            )
                        }
                    }
                    (2, "seat") => {
                        self.seated = true;
                        self.emit(&mut e, "seat", "reading-seat", 1)
                    }
                    (1, "portal") if self.ever_flipped && self.desk_remade => self.go(2, &mut e),
                    (2, "memory") => {
                        if self.memories.insert(id.into()) {
                            self.emit(&mut e, "memory", id, self.memories.len() as i32);
                            if self.memories.len() == 6 {
                                self.emit(&mut e, "audio", "tv-hum", 1)
                            }
                        }
                    }
                    (2, "tuner") if self.memories.len() == 6 && !self.tuner => {
                        self.tuner = true;
                        self.emit(&mut e, "equip", "tuner", 1)
                    }
                    (2, "portal") if self.tuner => self.go(3, &mut e),
                    (3, "portal") if self.boss == 0 => self.go(4, &mut e),
                    (4, "beacon") if LIGHTS.get(self.progress as usize) == Some(&id) => {
                        self.progress += 1;
                        if self.progress == 1 {
                            self.light_until = Some(self.tick + 240)
                        }
                        if self.progress == 3 {
                            self.light_until = None
                        }
                        self.emit(&mut e, "beacon", id, self.progress.into())
                    }
                    (4, "portal") if self.progress == 3 => {
                        if !self.stamp {
                            self.stamp = true;
                            self.emit(&mut e, "stamp", "arcade", 1)
                        }
                        self.go(5, &mut e)
                    }
                    (5, "beacon") => self.emit(&mut e, "lookout", "horizon", self.stamp.into()),
                    _ => self.emit(&mut e, "unavailable", id, 0),
                }
            } else {
                self.emit(&mut e, "out-of-range", "use", 0)
            }
        }
        Ok(e)
    }
    pub fn checkpoint(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("authored adventure state")
    }
    pub fn restore(raw: &[u8]) -> Result<Self, &'static str> {
        if raw.len() > 8192 {
            return Err("size");
        }
        let s: Self = serde_json::from_slice(raw).map_err(|_| "schema")?;
        let bad = s.schema != 3
            || s.tick > u64::MAX - 10000
            || !sites()
                .iter()
                .any(|o| o.area == 0 && o.o.kind == "portal" && o.o.id == s.drain_target)
            || (s.area > 0) != s.drain_completed
            || s.seated && s.area != 2
            || s.effect_born.is_some_and(|b| {
                b > s.tick || s.area != 1 || s.effect_ticks == 0 || s.effect_ticks > 600
            })
            || s.fade_due.is_some_and(|t| {
                t <= s.tick || t > s.tick + 600 || s.area != 0 || s.valves.len() != 3
            })
            || s.retry_due
                .is_some_and(|t| t <= s.tick || t > s.tick + 600 || !s.dead)
            || s.flip_due
                .is_some_and(|t| t <= s.tick || t > s.tick + 600 || s.area != 1)
            || s.rev == 0
            || !s.rules.valid()
            || !(s.swing_clock[0] < s.swing_clock[1]
                && s.swing_clock[1] <= s.swing_clock[2]
                && s.swing_clock[2] <= 300)
            || !(0 < s.slam_clock[0]
                && s.slam_clock[0] < s.slam_clock[1]
                && s.slam_clock[1] <= 1800)
            || s.area > 5
            || !(-3800..=3800).contains(&s.x)
            || !(-6000..=500).contains(&s.z)
            || !(-2200..=3200).contains(&s.y)
            || (s.y < 0 && !s.pool())
            || !(-216..=216).contains(&s.vy)
            || s.facing > 3
            || s.hp > 3
            || s.dead != (s.hp == 0)
            || s.boss > 30
            || !(1..=3).contains(&s.verse)
            || s.mask > 31
            || s.progress > 3
            || s.last_slam > s.tick
            || s.valves
                .iter()
                .any(|v| !sites().iter().any(|r| r.o.id == *v && r.o.kind == "valve"))
            || s.memories
                .iter()
                .any(|v| !sites().iter().any(|r| r.o.id == *v && r.o.kind == "memory"))
            || (s.area > 0 && s.valves.len() != 3)
            || (s.area > 1 && !(s.desk_remade && s.ever_flipped))
            || (s.tuner && s.memories.len() != 6)
            || (s.area > 2 && !s.tuner)
            || (s.area > 3 && s.boss != 0)
            || s.stamp != (s.area == 5)
            || (s.area == 5 && s.progress != 3)
            || (s.area < 4 && s.progress != 0)
            || s.light_until.is_some() != (s.area == 4 && (1..=2).contains(&s.progress))
            || s.open_until
                .is_some_and(|t| t <= s.tick || t > s.tick + 1800 || s.boss == 0 || s.mask != 31)
            || s.action_start
                .is_some_and(|t| t > s.tick || s.tick - t > u64::from(s.swing_clock[2]))
            || s.gather_until
                .is_some_and(|t| t <= s.tick || t > s.tick + 1800 || s.mask == 0 || s.mask == 31)
            || s.light_until
                .is_some_and(|t| t <= s.tick || t > s.tick + 240)
            || s.dash_until > s.tick + 18
            || s.desk_due.is_some_and(|t| t > s.tick + 600);
        if bad {
            return Err("incompatible-checkpoint");
        }
        Ok(s)
    }
}
/// Discrete, normal player axes and edge pulses for every 60-Hz tick.
/// Format: CSV header + (1-based consecutive tick, side, forward, turn, action).
/// Chords join distinct canonical action tokens with +; '-' means no edge.
pub fn parse_adventure_input(source: &str) -> Result<Vec<AdventureInput>, String> {
    if source.len() > 8_388_608 {
        return Err("oversize normal-input script".into());
    }
    let mut l = source.lines();
    if l.next() != Some("tick,side,forward,turn,action") {
        return Err("expected tick,side,forward,turn,action".into());
    }
    let mut out = Vec::new();
    for (row, s) in l.enumerate() {
        if row >= 100000 {
            return Err("exceeds 100000 ticks".into());
        }
        let p: Vec<_> = s.split(',').collect();
        let err = || format!("invalid normal input at row {}", row + 2);
        if p.len() != 5 || p[0].parse::<usize>().ok() != Some(row + 1) {
            return Err(err());
        }
        let axis = |v: &str| {
            v.parse::<i8>()
                .ok()
                .filter(|n| (-1..=1).contains(n))
                .ok_or_else(err)
        };
        let mut i = AdventureInput {
            side: axis(p[1])?,
            forward: axis(p[2])?,
            turn: axis(p[3])?,
            ..Default::default()
        };
        if p[4] != "-" {
            for a in p[4].split('+') {
                let key = match a {
                    "interact" => &mut i.interact,
                    "attack" => &mut i.attack,
                    "jump" => &mut i.jump,
                    "dash" => &mut i.dash,
                    "dive" => &mut i.dive,
                    "glide" => &mut i.glide,
                    "slide" => &mut i.slide,
                    "tune" => &mut i.tune,
                    "swap" => &mut i.swap,
                    "retry" => &mut i.retry,
                    "interrupt" => &mut i.interrupt,
                    "unfocused" => &mut i.unfocused,
                    _ => return Err(err()),
                };
                if *key {
                    return Err(err());
                }
                *key = true
            }
        }
        out.push(i)
    }
    if out.is_empty() {
        return Err("empty input".into());
    }
    Ok(out)
}
/// Ordinary replay from an already chosen legitimate start/checkpoint. Ordered output
/// events go to evaluator/trace after play; do not use them to steer blind discovery.
pub fn replay_adventure(
    world: &mut Adventure,
    frames: &[AdventureInput],
) -> Result<Vec<AdventureEvent>, String> {
    if frames.len() > 100000 {
        return Err("too many ticks".into());
    }
    let mut out = Vec::new();
    for &i in frames {
        out.extend(world.step(i).map_err(str::to_owned)?)
    }
    Ok(out)
}
