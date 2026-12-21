//! Deliberately restricted synthetic rules corpus from the plan. Not the real boss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuleInput {
    pub mask: u32,
    pub tick: u32,
    pub closing: u32,
    pub hp: u32,
    pub damage: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleError {
    Revision,
    Length,
    Mask,
    Damage,
    Table,
}
/// Slice-only contract, atomic failure: invalid batches never modify any output.
pub fn apply_batch(revision: u32, input: &[RuleInput], out: &mut [u32]) -> Result<(), RuleError> {
    if !(1..=2).contains(&revision) {
        return Err(RuleError::Revision);
    }
    if out.len() != input.len() || input.len() > 65536 {
        return Err(RuleError::Length);
    }
    for v in input {
        if v.mask > 31 {
            return Err(RuleError::Mask);
        }
        if !(1..=2).contains(&v.damage) {
            return Err(RuleError::Damage);
        }
    }
    for (v, dst) in input.iter().zip(out.iter_mut()) {
        *dst = if v.mask == 31 && v.tick < v.closing {
            v.hp.saturating_sub(v.damage + u32::from(revision == 2 && v.damage == 2))
        } else {
            v.hp
        };
    }
    Ok(())
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attack {
    pub clip: String,
    pub total: u16,
    pub begin: u16,
    pub end: u16,
    pub chain: Option<u16>,
    pub damage: u8,
    pub hitstop: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub revision: u32,
    pub attacks: [Attack; 3],
}
pub const AUTHORED: &str = include_str!("../../rules/attacks.v1.csv");
impl Rules {
    pub fn parse(revision: u32, text: &str) -> Result<Self, RuleError> {
        if revision == 0 {
            return Err(RuleError::Revision);
        }
        let mut rows = text.lines();
        if rows.next() != Some("clip,total,begin,end,chain,damage,hitstop") {
            return Err(RuleError::Table);
        }
        let mut parsed = Vec::new();
        for (i, row) in rows.enumerate() {
            let v: Vec<_> = row.split(',').collect();
            if i >= 3 || v.len() != 7 || v[0] != ["ren.clip.a", "ren.clip.b", "ren.clip.c"][i] {
                return Err(RuleError::Table);
            }
            let n = |s: &str| s.parse::<u16>().map_err(|_| RuleError::Table);
            let atk = Attack {
                clip: v[0].into(),
                total: n(v[1])?,
                begin: n(v[2])?,
                end: n(v[3])?,
                chain: if v[4] == "none" { None } else { Some(n(v[4])?) },
                damage: v[5].parse().map_err(|_| RuleError::Table)?,
                hitstop: v[6].parse().map_err(|_| RuleError::Table)?,
            };
            if atk.total > 3600
                || atk.begin >= atk.end
                || atk.end > atk.total
                || atk.damage == 0
                || atk.hitstop > 60
                || (i < 2) != atk.chain.is_some()
                || atk.chain.is_some_and(|t| t < atk.end || t >= atk.total)
            {
                return Err(RuleError::Table);
            }
            parsed.push(atk)
        }
        Ok(Self {
            revision,
            attacks: parsed.try_into().map_err(|_| RuleError::Table)?,
        })
    }
}
