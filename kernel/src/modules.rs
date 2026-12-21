use aero_contracts::ErrorCode;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug)]
pub struct Module {
    pub name: String,
    pub capability: String,
    pub interface: u32,
    pub state_schema: u32,
    pub required: Vec<(String, u32)>,
    pub optional: Vec<(String, u32)>,
    pub phase: String,
    pub reload: String,
    pub owner: String,
    pub budget_us: u32,
}
pub fn module(n: &str, cap: &str, deps: &[(&str, u32)]) -> Module {
    Module {
        name: n.into(),
        capability: cap.into(),
        interface: 1,
        state_schema: 1,
        required: deps.iter().map(|(a, b)| (a.to_string(), *b)).collect(),
        optional: vec![],
        phase: "boundary".into(),
        reload: "restart".into(),
        owner: "integration".into(),
        budget_us: 1000,
    }
}
pub fn profile(render: bool) -> Vec<Module> {
    let mut m = vec![
        module("kernel", "clock", &[]),
        module("room", "content", &[("clock", 1)]),
        module("world", "collision", &[("content", 1)]),
        module("play", "game", &[("collision", 1)]),
    ];
    if render {
        m.push(module("present", "render", &[("game", 1)]))
    };
    m
}
/// DAG is indexed by capability/version. Every present optional dependency must also be compatible.
pub fn resolve(items: &[Module]) -> Result<Vec<String>, ErrorCode> {
    let mut providers = BTreeMap::new();
    let mut ns = BTreeSet::new();
    for m in items {
        if m.interface == 0
            || m.state_schema == 0
            || m.name.is_empty()
            || m.capability.is_empty()
            || m.phase.is_empty()
            || m.reload.is_empty()
            || m.owner.is_empty()
            || m.budget_us == 0
        {
            return Err(ErrorCode::InvalidSchema);
        }
        if !ns.insert(&m.name) || providers.insert(&m.capability, m).is_some() {
            return Err(ErrorCode::DuplicateProvider);
        }
    }
    let mut graph = BTreeMap::new();
    for m in items {
        let mut deps = BTreeSet::new();
        for (cap, want, required) in m
            .required
            .iter()
            .map(|(k, v)| (k, v, true))
            .chain(m.optional.iter().map(|(k, v)| (k, v, false)))
        {
            match providers.get(cap) {
                None if required => return Err(ErrorCode::MissingCapability),
                Some(x) if x.interface != *want => return Err(ErrorCode::IncompatibleVersion),
                Some(x) => {
                    deps.insert(x.name.clone());
                }
                None => {}
            }
        }
        graph.insert(m.name.clone(), deps);
    }
    let mut result = vec![];
    while !graph.is_empty() {
        let k = graph
            .iter()
            .find(|(_, v)| v.is_empty())
            .map(|(k, _)| k.clone())
            .ok_or(ErrorCode::DependencyCycle)?;
        graph.remove(&k);
        for d in graph.values_mut() {
            d.remove(&k);
        }
        result.push(k)
    }
    Ok(result)
}
