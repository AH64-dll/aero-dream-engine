//! Seat F's offline evidence oracle. Inputs are records, never control commands. No
//! setters, engine transport or authoring access. Score is local; a fixture cannot
//! stand in for an engine run, a fresh discovery, or a matched baseline.
use std::collections::BTreeSet;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Mode {
    Play,
    Assisted,
    Privileged,
    Replay,
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Origin {
    Synthetic,
    Engine,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamp {
    pub run: String,
    pub build: String,
    pub content: String,
    pub camera: String,
    pub tick: u64,
}
#[derive(Clone, Debug)]
pub enum Event {
    Move,
    Aim,
    Toy(u8, bool),
    Open(u64),
    SwapRen,
    Attack(u32),
    Contact(u32),
    Hp {
        attack: u32,
        before: u16,
        after: u16,
    },
    Quest,
    Forced,
    Focus(bool),
}
#[derive(Clone, Debug)]
pub struct Run {
    pub origin: Origin,
    pub mode: Mode,
    pub fresh_context: bool,
    pub seed_revealed: bool,
    pub stamp: Stamp,
    pub frame: Option<Stamp>,
    pub frame_completed: bool,
    pub audible: Option<bool>,
    pub hp_initial: u16,
    pub events: Vec<(u64, Event)>,
}
#[derive(Clone, Debug)]
pub struct Claim {
    pub origin: Origin,
    pub discovery: bool,
    pub needs_audio: bool,
    /// Pinned independently by evaluator, never constructed from the submitted run.
    pub expected_stamp: Stamp,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Score {
    Pass,
    Fail(&'static str),
    Unassessed(&'static str),
}
impl Score {
    pub fn tag(&self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail(_) => "fail",
            Self::Unassessed(_) => "unassessed",
        }
    }
}
/// Claim here is scoped to one target at specified hp, defeated after correct toy state.
/// Stamp must be a separately captured render receipt, not an input acknowledgment.
pub fn score(r: &Run, c: Claim) -> Score {
    use Event::*;
    use Score::*;
    if r.origin != c.origin {
        return Unassessed("origin_mismatch");
    }
    if r.mode != Mode::Play {
        return Fail(if r.mode == Mode::Replay && c.discovery {
            "replay_not_discovery"
        } else {
            "not_ordinary_input"
        });
    }
    if c.discovery && (!r.fresh_context || r.seed_revealed) {
        return Fail("discovery_not_blind");
    }
    if r.stamp.build.is_empty()
        || r.stamp.run.is_empty()
        || r.stamp.content.is_empty()
        || r.stamp.camera.is_empty()
    {
        return Unassessed("missing_provenance");
    }
    match &r.frame {
        Some(frame) if frame != &r.stamp => return Fail("stale_or_wrong_frame"),
        None => return Unassessed("no_frame"),
        _ => {}
    }
    if r.stamp != c.expected_stamp {
        return Fail("wrong_expected_view_or_run");
    }
    if !r.frame_completed {
        return Unassessed("no_completed_frame");
    }
    if c.needs_audio && r.audible != Some(true) {
        return Unassessed("no_measured_audio");
    }
    let (mut toys, mut close, mut ren, mut hp) = (0u8, None, false, r.hp_initial);
    let (mut moved, mut aimed, mut focused, mut quest) = (false, false, true, false);
    let (mut attack, mut contacts, mut hits) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut last = 0;
    for (t, e) in &r.events {
        if *t < last || *t > r.stamp.tick {
            return Fail("unordered_or_future_event");
        }
        last = *t;
        match e {
            Forced => return Fail("forced_state"),
            Focus(f) => {
                focused = *f;
                if !*f {
                    attack.clear();
                    contacts.clear();
                }
            }
            Move | Aim | Attack(_) | SwapRen if !focused => return Fail("unfocused_input"),
            Move => moved = true,
            Aim => aimed = true,
            Toy(i, unmade) => {
                if *i >= 5 {
                    return Fail("unknown_toy");
                }
                if !moved || !aimed {
                    return Fail("no_player_approach");
                }
                if *unmade {
                    toys |= 1 << i;
                } else {
                    toys &= !(1 << i);
                }
            }
            Open(end) => {
                if toys != 31 {
                    return Fail("missing_distinct_toys");
                }
                if *end <= *t || close.is_some_and(|v| *t < v) {
                    return Fail("invalid_open_interval");
                }
                close = Some(*end);
            }
            SwapRen => ren = true,
            Attack(id) => {
                if !ren || close.is_none_or(|v| *t >= v) {
                    return Fail("illegal_attack");
                }
                if !attack.insert(*id) {
                    return Fail("duplicate_attack");
                }
            }
            Contact(id) => {
                if !attack.contains(id) || close.is_none_or(|v| *t >= v) || !contacts.insert(*id) {
                    return Fail("invalid_or_duplicate_contact");
                }
            }
            Hp {
                attack: id,
                before,
                after,
            } => {
                if !contacts.contains(id) || !hits.insert(*id) {
                    return Fail("hp_without_unique_contact");
                }
                if *before != hp || *after >= hp {
                    return Fail("wrong_hp_delta");
                }
                hp = *after;
            }
            Quest => {
                if hp != 0 || hits.is_empty() || quest {
                    return Fail("premature_or_duplicate_quest");
                }
                quest = true;
            }
        }
    }
    if quest {
        Pass
    } else {
        Fail("no_legitimate_victory")
    }
}
/// These records test the *oracle*, not an engine. An external caller must request
/// Engine origin for player proof. This deliberately cannot issue a shippable score.
pub fn fixture(name: &str) -> Option<(Run, Claim)> {
    use Event::*;
    let s = Stamp {
        run: "synthetic-01".into(),
        build: "g0-fixture".into(),
        content: "v1".into(),
        camera: "normal".into(),
        tick: 18,
    };
    let mut r = Run {
        origin: Origin::Synthetic,
        mode: Mode::Play,
        fresh_context: true,
        seed_revealed: false,
        stamp: s.clone(),
        frame: Some(s),
        frame_completed: true,
        audible: Some(true),
        hp_initial: 6,
        events: vec![
            (1, Move),
            (2, Aim),
            (3, Toy(0, true)),
            (4, Toy(1, true)),
            (5, Toy(2, true)),
            (6, Toy(3, true)),
            (7, Toy(4, true)),
            (8, Open(15)),
            (9, SwapRen),
            (10, Attack(1)),
            (11, Contact(1)),
            (
                11,
                Hp {
                    attack: 1,
                    before: 6,
                    after: 0,
                },
            ),
            (12, Quest),
        ],
    };
    let mut c = Claim {
        origin: Origin::Synthetic,
        discovery: true,
        needs_audio: true,
        expected_stamp: Stamp {
            run: "synthetic-01".into(),
            build: "g0-fixture".into(),
            content: "v1".into(),
            camera: "normal".into(),
            tick: 18,
        },
    };
    match name {
        "positive" => {}
        "negative:missing-toy" => r.events[5].1 = Toy(2, true),
        "negative:regather" => r.events.insert(7, (7, Toy(3, false))),
        "negative:forced-win" => r.events.insert(1, (2, Forced)),
        "negative:missing-contact" => {
            r.events.remove(10);
        }
        "negative:stale-frame" => r.frame.as_mut()?.tick -= 1,
        "negative:matched-spectator" => {
            r.stamp.camera = "spectator".into();
            r.frame = Some(r.stamp.clone());
        }
        "negative:matched-old-build" => {
            r.stamp.build = "other".into();
            r.frame = Some(r.stamp.clone());
        }
        "negative:stale-build" => r.frame.as_mut()?.build = "old".into(),
        "negative:wrong-camera" => r.frame.as_mut()?.camera = "author".into(),
        "negative:lost-focus" => r.events.insert(9, (9, Focus(false))),
        "negative:missing-audio" => r.audible = None,
        "negative:null-audio" => r.audible = Some(false),
        "negative:no-frame" => r.frame = None,
        "negative:replay-discovery" => r.mode = Mode::Replay,
        "negative:privileged" => r.mode = Mode::Privileged,
        "negative:assisted" => r.mode = Mode::Assisted,
        "negative:revealed-start" => r.seed_revealed = true,
        "negative:synthetic-as-game" => c.origin = Origin::Engine,
        "negative:late-contact" => {
            r.events[7].1 = Open(11);
        }
        "negative:future-frame" => r.stamp.tick = 11,
        "negative:duplicate-quest" => r.events.push((13, Quest)),
        _ => return None,
    };
    Some((r, c))
}
pub fn g0_probe() -> Result<(), String> {
    if aero_contracts::decode_reference(aero_contracts::REFERENCE_V1).is_err()
        || aero_contracts::decode_reference(aero_contracts::REFERENCE_BAD_VERSION).is_ok()
    {
        return Err("F: K1 fixture mismatch".into());
    }
    for (name, want) in expected() {
        let (r, c) = fixture(name).unwrap();
        let got = score(&r, c);
        if got != want {
            return Err(format!("K6 {name}: {got:?} != {want:?}"));
        }
    }
    Ok(())
}
pub fn expected() -> Vec<(&'static str, Score)> {
    use Score::*;
    vec![
        ("positive", Pass),
        ("negative:missing-toy", Fail("missing_distinct_toys")),
        ("negative:regather", Fail("missing_distinct_toys")),
        ("negative:forced-win", Fail("forced_state")),
        (
            "negative:missing-contact",
            Fail("hp_without_unique_contact"),
        ),
        ("negative:lost-focus", Fail("unfocused_input")),
        ("negative:stale-frame", Fail("stale_or_wrong_frame")),
        (
            "negative:matched-spectator",
            Fail("wrong_expected_view_or_run"),
        ),
        (
            "negative:matched-old-build",
            Fail("wrong_expected_view_or_run"),
        ),
        ("negative:stale-build", Fail("stale_or_wrong_frame")),
        ("negative:wrong-camera", Fail("stale_or_wrong_frame")),
        ("negative:missing-audio", Unassessed("no_measured_audio")),
        ("negative:null-audio", Unassessed("no_measured_audio")),
        ("negative:no-frame", Unassessed("no_frame")),
        ("negative:replay-discovery", Fail("replay_not_discovery")),
        ("negative:privileged", Fail("not_ordinary_input")),
        ("negative:assisted", Fail("not_ordinary_input")),
        ("negative:revealed-start", Fail("discovery_not_blind")),
        ("negative:synthetic-as-game", Unassessed("origin_mismatch")),
        (
            "negative:late-contact",
            Fail("invalid_or_duplicate_contact"),
        ),
        (
            "negative:duplicate-quest",
            Fail("premature_or_duplicate_quest"),
        ),
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oracle_controls() {
        for (n, want) in expected() {
            let (r, c) = fixture(n).unwrap();
            assert_eq!(score(&r, c), want, "{n}");
        }
    }
    #[test]
    fn contract() {
        g0_probe().unwrap();
    }
}
