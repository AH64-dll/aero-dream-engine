use aero_content::{Kind, Manifest, LOBBY};
use std::collections::BTreeSet;

fn failure(s: String, code: &str) {
    let e = Manifest::parse(&s).unwrap_err();
    assert_eq!(e.code, code, "{e}");
    assert!(!e.detail.is_empty() && e.line > 0);
}

#[test]
fn roundtrip_permuted_source_order_and_key_order() {
    let m = Manifest::parse(LOBBY).unwrap();
    let c = m.encode();
    assert_eq!(Manifest::parse(&c).unwrap().encode(), c);
    let reversed = format!(
        "aero-content-v1\n{}\n",
        LOBBY
            .lines()
            .skip(1)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert_eq!(Manifest::parse(&reversed).unwrap().encode(), c);
    assert_eq!(m.records().count(), 31);
}
#[test]
fn rejects_missing_duplicate_cyclic_nonfinite_and_license() {
    let l = LOBBY
        .lines()
        .find(|s| s.starts_with("ren.combo.a\t"))
        .unwrap();
    failure(
        LOBBY.replace(l, &l.replace("ren.clip.a", "absent.clip")),
        "missing-dependency",
    );
    failure(format!("{LOBBY}{l}\n"), "duplicate-id");
    let l = LOBBY
        .lines()
        .find(|s| s.starts_with("lobby.fog\t"))
        .unwrap();
    failure(
        LOBBY.replace(l, &format!("{}\tlobby", l.rsplit_once('\t').unwrap().0)),
        "dependency-cycle",
    );
    failure(
        LOBBY.replace("density=0.04", "density=NaN"),
        "invalid-number",
    );
    failure(
        LOBBY.replace("roughness=0.35", "roughness=inf"),
        "invalid-number",
    );
    failure(
        LOBBY.replacen("LicenseRef-ProjectFixture", "all-rights-reserved", 1),
        "unsupported-license",
    );
}
#[test]
fn rejects_malformed_and_crossed_resources() {
    failure(
        LOBBY.replace("camera=lobby.camera", "camera=lobby.fog"),
        "reference-mismatch",
    );
    failure(
        LOBBY.replace(
            "chain=12;clip=ren.clip.a;end=8;start=5",
            "chain=none;clip=ren.clip.a;end=19;start=5",
        ),
        "invalid-window",
    );
    failure(LOBBY.replace("chain=12;", "chain=2;"), "invalid-chain");
    failure(
        LOBBY.replace("src/lobby.aero", "src/../lobby.aero"),
        "bad-path",
    );
    failure(
        LOBBY.replace("density=0.04", "density=0.04;density=0.09"),
        "bad-field",
    );
    failure(
        LOBBY.replace("rotation=0,0,0,1", "rotation=0,0,0,0"),
        "out-of-range",
    );
    failure(
        LOBBY.replace("density=0.04", "strength=0.04"),
        "unknown-field",
    );
}
#[test]
fn spatial_temporal_and_source_vectors() {
    let m = Manifest::parse(LOBBY).unwrap();
    let prop = m.get("lobby.valve").unwrap();
    let collider = m.get("lobby.valve.collider").unwrap();
    assert_eq!(prop.kind, Kind::Prop);
    assert_eq!(collider.kind, Kind::Collider);
    assert_eq!(
        prop.field("transform").unwrap(),
        collider.field("transform").unwrap()
    );
    assert_eq!(
        prop.vector::<3>("half").unwrap(),
        collider.vector::<3>("half").unwrap()
    );
    assert_eq!(
        m.get(prop.field("transform").unwrap())
            .unwrap()
            .vector::<3>("position")
            .unwrap(),
        [2., 1., -3.]
    );
    assert_eq!(prop.source, "src/lobby.aero");
    assert!(LOBBY
        .lines()
        .nth(prop.line - 1)
        .unwrap()
        .starts_with("lobby.valve\t"));
    assert_eq!(m.get("ren.combo.a").unwrap().ticks("end").unwrap(), 8);
    assert_eq!(
        m.get("lobby.valve.trigger")
            .unwrap()
            .field("collider")
            .unwrap(),
        "lobby.valve.collider"
    );
    let topo = m.order().unwrap();
    for r in m.records() {
        for d in &r.deps {
            assert!(topo.iter().position(|i| i == d) < topo.iter().position(|i| i == &r.id))
        }
    }
    let affected = m
        .affected(&BTreeSet::from(["lobby.valve.pose".into()]))
        .unwrap();
    assert_eq!(
        affected,
        BTreeSet::from(
            [
                "lobby.valve.pose",
                "lobby.valve",
                "lobby.valve.collider",
                "lobby.valve.trigger",
                "lobby"
            ]
            .map(String::from)
        )
    );
}

#[test]
fn contract_digests_are_immutable_and_transitive() {
    use aero_content::k2::{sha256, CookPlan};
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let m = Manifest::parse(LOBBY).unwrap();
    let before = CookPlan::from_manifest(&m).unwrap();
    before.verify(&m).unwrap();
    let moved = LOBBY.replace("position=2,1,-3;", "position=2.1,1,-3;");
    let after = CookPlan::from_manifest(&Manifest::parse(&moved).unwrap()).unwrap();
    let changed: BTreeSet<_> = after
        .objects
        .iter()
        .filter(|(key, v)| before.objects[*key].digest != v.digest)
        .map(|(key, _)| key.clone())
        .collect();
    assert_eq!(
        changed,
        m.affected(&BTreeSet::from(["lobby.valve.pose".into()]))
            .unwrap()
    );
    assert_ne!(before.content_digest, after.content_digest);
    let mut corrupt = before;
    corrupt
        .objects
        .get_mut("lobby.valve")
        .unwrap()
        .bytes
        .push(0);
    assert_eq!(corrupt.verify(&m).unwrap_err().code, "invalid-artifact");
}

#[test]
fn consumers_use_matching_dimensions_linear_colors_and_camera_budget() {
    let m = Manifest::parse(LOBBY).unwrap();
    let v = m.box_geometry("lobby.valve").unwrap();
    let c = m.box_geometry("lobby.valve.collider").unwrap();
    assert_eq!(v.center, c.center);
    assert_eq!(v.full_size(), [0.5, 0.5, 0.3]);
    let surf = m.surface("lobby.coral").unwrap();
    assert_eq!(surf.albedo_srgb, [237, 137, 97]);
    assert_eq!(surf.roughness, 0.48);
    assert!(m.surface("lobby.valve").is_err());
    assert!(m.box_geometry("lobby.coral").is_err());
    assert_eq!(
        m.box_geometry("lobby.target").unwrap().center,
        [2., 1., -3.9]
    );
    for v in [14, 121] {
        failure(LOBBY.replace("fov=68", &format!("fov={v}")), "out-of-range")
    }
    let p = Manifest::parse(&LOBBY.replace("camera=lobby.camera", "camera=missing.camera"))
        .unwrap_err();
    assert_eq!(p.source.as_deref(), Some("src/lobby.aero"));
}
