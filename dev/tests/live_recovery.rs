use aero_dev::live::{
    serve, Access, Bound, Command, GameIo, Key, Photo, PlayInput, Transport, Wire,
};
use serde_json::{json, Value};
use std::io::{BufReader, Cursor};

#[derive(Default)]
struct Clock {
    at: u64,
    stop_focus_after: Option<u64>,
    refuse_at: Option<u64>,
    steps: Vec<PlayInput>,
}
impl GameIo for Clock {
    fn tick(&self) -> u64 {
        self.at
    }
    fn step(&mut self, input: PlayInput) -> Result<(), String> {
        if self.refuse_at == Some(self.at) {
            return Err("local clock fixture refused".into());
        }
        self.at += 1;
        self.steps.push(input);
        Ok(())
    }
    fn frame(&mut self) -> Result<Photo, String> {
        Err("fixture has no video; never used as rendered evidence".into())
    }
    fn focus(&self) -> bool {
        self.stop_focus_after.is_none_or(|tick| self.at < tick)
    }
}
fn op(id: u32, op: Command) -> Wire {
    Wire { v: 1, id, op }
}
fn step(id: u32, ticks: u8) -> Wire {
    op(id, Command::Step { ticks, pulse: None })
}
#[test]
fn partial_focus_abort_says_exactly_how_many_ticks_already_happened() {
    let mut clock = Clock {
        stop_focus_after: Some(2),
        ..Default::default()
    };
    let mut session = Bound::new(Access::Player);
    assert_eq!(
        session.request(
            &mut clock,
            op(
                1,
                Command::Hold {
                    key: Key::Right,
                    down: true
                }
            )
        )["status"],
        "ok"
    );
    let request = step(2, 6);
    let aborted = session.request(&mut clock, request.clone());
    assert_eq!(aborted["code"], "focus-lost-partial");
    assert_eq!(
        aborted["progress"],
        json!({"accepted_ticks":2,"tick":"2","seq":"2","proof":"intent_only"})
    );
    assert_eq!(
        clock.steps.iter().map(|p| p.side).collect::<Vec<_>>(),
        [1, 1]
    );
    clock.stop_focus_after = None;
    assert_eq!(session.request(&mut clock, request), aborted);
    assert_eq!(clock.tick(), 2, "retry must not duplicate accepted input");
    assert_eq!(
        session.request(&mut clock, step(3, 1))["result"]["tick"],
        "3"
    );
    assert_eq!(clock.steps[2].side, 0, "focus loss must clear held input");
}
#[test]
fn refusal_after_some_ticks_is_not_reported_as_an_atomic_noop() {
    let mut clock = Clock {
        refuse_at: Some(3),
        ..Default::default()
    };
    let mut session = Bound::new(Access::Player);
    let request = step(5, 7);
    let reply = session.request(&mut clock, request.clone());
    assert_eq!(reply["code"], "runtime-refused");
    assert_eq!(
        reply["progress"],
        json!({"accepted_ticks":3,"tick":"3","seq":"3","proof":"intent_only"})
    );
    assert_eq!(session.request(&mut clock, request), reply);
    clock.refuse_at = None;
    assert_eq!(
        session.request(&mut clock, step(6, 1))["result"]["tick"],
        "4"
    );
    assert_eq!(clock.steps.len(), 4);
}
#[test]
fn all_line_endings_share_the_same_payload_boundary_and_recover() {
    for transport in [Transport::Cli, Transport::Mcp] {
        let encode = |id| {
            let request = step(id, 1);
            if transport == Transport::Cli {
                serde_json::to_vec(&request).unwrap()
            } else {
                serde_json::to_vec(&json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":"aero_play","arguments":request}})).unwrap()
            }
        };
        let mut input = Vec::new();
        if transport == Transport::Mcp {
            input.extend_from_slice(b"{\"jsonrpc\":\"2.0\",\"id\":\"init\",\"method\":\"initialize\"}\r\n{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n");
        }
        for (id, size, delimiter) in [
            (1, 4096, &b"\r\n"[..]),
            (2, 4097, b"\r\n"),
            (3, 4096, b"\n"),
            (4, 4097, b"\n"),
            (5, 4096, b""),
        ] {
            let mut request = encode(id);
            request.resize(size, b' ');
            input.extend(request);
            input.extend_from_slice(delimiter);
        }
        let mut clock = Clock::default();
        let mut output = Vec::new();
        serve(
            &mut clock,
            Access::Player,
            transport,
            BufReader::with_capacity(103, Cursor::new(input)),
            &mut output,
        )
        .unwrap();
        let lines: Vec<Value> = std::str::from_utf8(&output)
            .unwrap()
            .lines()
            .map(|s| serde_json::from_str(s).unwrap())
            .collect();
        let rows = if transport == Transport::Mcp {
            &lines[1..]
        } else {
            &lines[..]
        };
        assert_eq!(rows.len(), 5);
        for j in [0, 2, 4] {
            let receipt = if transport == Transport::Cli {
                rows[j].clone()
            } else {
                serde_json::from_str(rows[j]["result"]["content"][0]["text"].as_str().unwrap())
                    .unwrap()
            };
            assert_eq!(receipt["id"], j + 1);
            assert_eq!(receipt["result"]["tick"], (j / 2 + 1).to_string());
        }
        for j in [1, 3] {
            if transport == Transport::Cli {
                assert_eq!(
                    rows[j],
                    json!({"status":"error","code":"payload-too-large"})
                );
            } else {
                assert_eq!(
                    rows[j],
                    json!({"jsonrpc":"2.0","id":null,"error":{"code":-32600,"message":"payload-too-large"}})
                );
            }
        }
        assert_eq!(clock.tick(), 3);
    }
}

#[test]
fn drive_is_bounded_and_idempotent() {
    let mut clock = Clock::default();
    let mut session = Bound::new(Access::Player);
    let drive = |id, n| {
        serde_json::from_value(json!({"v":1,"id":id,"op":{"verb":"drive","segments":[{"side":1,"ticks":2,"pulse":"attack"},{"forward":1,"ticks":n}]}})).unwrap()
    };
    assert_eq!(
        session.request(&mut clock, drive(1, 59))["code"],
        "tick-budget"
    );
    assert_eq!(clock.at, 0);
    assert_eq!(
        session.request(&mut clock, op(2, Command::Probe))["code"],
        "forbidden"
    );
    let res = session.request(&mut clock, drive(3, 3));
    assert_eq!(res["status"], "ok");
    assert_eq!(res, session.request(&mut clock, drive(3, 3)));
    assert_eq!(clock.at, 5);
    assert!(clock.steps[0].attack && !clock.steps[1].attack);
    assert_eq!(clock.steps[2].forward, 1);
    clock.refuse_at = Some(8);
    let err = session.request(&mut clock, drive(4, 3));
    assert_eq!(err["progress"]["accepted_ticks"], 3);
    clock.refuse_at = None;
    session.request(&mut clock, step(5, 1));
    assert_eq!(clock.steps.last(), Some(&PlayInput::default()));
}
