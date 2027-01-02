//! Math Multi inputs with a value of their own (NG-25a): an unwired input
//! that was given a value is in use and counts at it, a stored 0 too; a
//! wire wins over it (NG-24). Scenes without own values evaluate exactly
//! as before: unwired inputs are skipped.
use operandi_core::*;

fn ok(e: &mut Editor, text: &str) -> Option<String> {
    command_line::run_line(e, text)
        .expect("headless")
        .unwrap_or_else(|err| panic!("{text}: {err}"))
}

fn refused(e: &mut Editor, text: &str) -> String {
    match command_line::run_line(e, text).expect("headless") {
        Ok(_) => panic!("{text} should be refused"),
        Err(err) => err.to_string(),
    }
}

fn item(e: &mut Editor) -> u64 {
    e.scene.new_mesh().unwrap();
    e.scene.items.last().unwrap().id
}

const HEIGHT: f64 = 0.8;

struct Rig {
    e: Editor,
    control: u64,
    out: u64,
    multi: u64,
}

impl Rig {
    /// Control `H` wired to A of a Math Multi set to `op`, driving out.pos.Y.
    fn new(op: &str) -> Rig {
        let mut e = Editor::default();
        let (control, out) = (item(&mut e), item(&mut e));
        ok(
            &mut e,
            &format!("operandi.rig.userChannelAdd item:{control} name:H type:distance"),
        );
        ok(
            &mut e,
            &format!("operandi.channel.setValues channels:{{{control}:H}} values:{HEIGHT}"),
        );
        ok(&mut e, "operandi.rig.modifierAdd kind:mathMulti item:0");
        let multi = e.scene.animation.rig.pieces.last().unwrap().id;
        ok(
            &mut e,
            &format!("operandi.rig.modifierSet piece:{multi} op:{op}"),
        );
        ok(
            &mut e,
            &format!("operandi.graph.connect from:item:{control}.H to:piece:{multi}.A"),
        );
        ok(
            &mut e,
            &format!("operandi.graph.connect from:piece:{multi}.out to:item:{out}.pos.Y"),
        );
        Rig {
            e,
            control,
            out,
            multi,
        }
    }

    fn own(&mut self, port: &str, value: f64) {
        let m = self.multi;
        ok(
            &mut self.e,
            &format!("operandi.graph.set port:piece:{m}.{port} value:{value}"),
        );
    }

    fn out(&self) -> f64 {
        let s = self.e.evaluated(evaluate::Purpose::Final);
        animation::read(&s, &animation::ChannelKey::new(self.out, "pos.Y")).unwrap()
    }

    fn reopen(&mut self) {
        let bytes = persistence::encode(&self.e.scene).unwrap();
        self.e = Editor {
            scene: persistence::decode(&bytes).unwrap(),
            ..Default::default()
        };
    }

    fn ports(&self) -> Vec<String> {
        let s = rig_schematic::build(&self.e.scene);
        s.nodes
            .into_iter()
            .find(|n| n.id == self.multi)
            .unwrap()
            .inputs
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

#[test]
fn without_own_values_unwired_inputs_are_skipped_as_before() {
    for (op, want) in [
        ("add", HEIGHT),
        ("multiply", HEIGHT),
        ("min", HEIGHT),
        ("average", HEIGHT),
    ] {
        let mut r = Rig::new(op);
        assert!(close(r.out(), want), "{op}: {}", r.out());
        r.reopen();
        assert!(close(r.out(), want), "{op} after reopen");
        let multi = r.e.scene.animation.rig.piece(r.multi).unwrap();
        assert!(rig::own_values(multi).is_empty(), "nothing stored for {op}");
    }
}

#[test]
fn a_stored_zero_is_a_value_of_its_own_and_counts() {
    let mut r = Rig::new("average");
    r.own("B", 0.);
    assert!(close(r.out(), HEIGHT / 2.), "{}", r.out());
    let mut r = Rig::new("multiply");
    r.own("B", 0.);
    assert!(close(r.out(), 0.), "H x 0");
}

#[test]
fn an_own_value_counts_in_every_operation() {
    for (op, want) in [
        ("average", (HEIGHT + 0.3) / 2.),
        ("add", HEIGHT + 0.3),
        ("subtract", HEIGHT - 0.3),
        ("max", HEIGHT),
        ("min", 0.3),
    ] {
        let mut r = Rig::new(op);
        r.own("B", 0.3);
        assert!(close(r.out(), want), "{op}: {}", r.out());
    }
}

#[test]
fn own_values_survive_save_and_reopen_and_stay_editable() {
    let mut r = Rig::new("average");
    r.own("B", 0.);
    r.reopen();
    assert!(close(r.out(), HEIGHT / 2.), "the stored 0 is kept");
    let c = r.control;
    ok(
        &mut r.e,
        &format!("operandi.channel.setValues channels:{{{c}:H}} values:1.7"),
    );
    assert!(close(r.out(), 0.85));
    r.own("B", 0.3);
    r.reopen();
    assert!(close(r.out(), 1.0));
}

#[test]
fn a_wire_wins_over_an_own_value() {
    let mut r = Rig::new("average");
    r.own("B", 0.3);
    let other = item(&mut r.e);
    r.e.scene.item_mut(other).unwrap().transform.translation.x = 0.5;
    let m = r.multi;
    ok(
        &mut r.e,
        &format!("operandi.graph.connect from:item:{other}.pos.X to:piece:{m}.B"),
    );
    assert!(close(r.out(), (HEIGHT + 0.5) / 2.));
    let why = refused(
        &mut r.e,
        &format!("operandi.graph.set port:piece:{m}.B value:1"),
    );
    assert!(why.contains("from its wire"), "{why}");
    ok(
        &mut r.e,
        &format!("operandi.graph.disconnect to:piece:{m}.B"),
    );
    assert!(close(r.out(), (HEIGHT + 0.3) / 2.), "back to its own value");
}

#[test]
fn an_input_with_an_own_value_is_in_use_and_the_node_offers_one_more() {
    let mut r = Rig::new("add");
    assert_eq!(r.ports(), ["A", "B"]);
    r.own("B", 0.);
    assert_eq!(r.ports(), ["A", "B", "C"]);
    r.own("C", 2.);
    assert_eq!(r.ports(), ["A", "B", "C", "D"]);
    assert!(close(r.out(), HEIGHT + 2.));
}

#[test]
fn setting_an_own_value_is_one_undo_step() {
    let mut r = Rig::new("average");
    r.own("B", 0.);
    assert!(close(r.out(), HEIGHT / 2.));
    r.e.dispatch(Command::Undo).unwrap();
    assert!(close(r.out(), HEIGHT), "undo takes the own value away");
    r.e.dispatch(Command::Redo).unwrap();
    assert!(close(r.out(), HEIGHT / 2.));
}

#[test]
fn only_letters_take_own_values() {
    let mut r = Rig::new("add");
    let m = r.multi;
    let why = refused(
        &mut r.e,
        &format!("operandi.graph.set port:piece:{m}.b1 value:1"),
    );
    assert!(why.contains("A to Z"), "{why}");
}

#[test]
fn a_wired_value_and_a_stored_0_average_to_half_of_it() {
    let mut r = Rig::new("average");
    let c = r.control;
    ok(
        &mut r.e,
        &format!("operandi.channel.setValues channels:{{{c}:H}} values:10"),
    );
    assert!((r.out() - 10.).abs() < 1e-9, "B unused: only A counts");
    r.own("B", 0.);
    assert!((r.out() - 5.).abs() < 1e-9, "B set to 0 counts");
    r.reopen();
    assert!((r.out() - 5.).abs() < 1e-9, "after reopen");
}

#[test]
fn an_unused_slot_and_a_slot_set_to_zero_differ() {
    // Same wiring; only whether B was given a value (0) differs.
    for op in ["average", "multiply", "min"] {
        let unused = Rig::new(op).out();
        let mut set = Rig::new(op);
        set.own("B", 0.);
        assert_ne!(unused, set.out(), "{op}");
    }
}

impl Rig {
    fn version(&self) -> u64 {
        let saved: serde_json::Value =
            serde_json::from_slice(&persistence::encode(&self.e.scene).unwrap()).unwrap();
        saved["version"].as_u64().unwrap()
    }
}

#[test]
fn a_scene_with_own_values_is_saved_at_their_version() {
    // An older Operandi would skip the input, so it must refuse the file.
    let feature = u64::from(scene_features::version_of("math_multi_own_values").unwrap());
    let mut r = Rig::new("average");
    assert!(r.version() < feature, "nothing new without an own value");
    r.own("B", 0.);
    assert!(r.version() >= feature);
}

#[test]
fn mixed_wired_own_and_unused_inputs() {
    // A wired, B set to 0, C left unused, D set to 6: C stays out.
    let mut r = Rig::new("average");
    r.own("B", 0.);
    r.own("D", 6.);
    let want = (HEIGHT + 0. + 6.) / 3.;
    assert!(close(r.out(), want), "{}", r.out());
    r.reopen();
    assert!(close(r.out(), want), "after reopen");
    let multi = r.e.scene.animation.rig.piece(r.multi).unwrap();
    let names: Vec<_> = rig::own_values(multi).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["B", "D"]);
}

#[test]
fn disconnecting_a_wire_undoes_and_redoes_with_its_own_value() {
    let mut r = Rig::new("average");
    r.own("B", 0.);
    let m = r.multi;
    ok(
        &mut r.e,
        &format!("operandi.graph.disconnect to:piece:{m}.A"),
    );
    // A is unused now; only B's own 0 counts.
    assert!(close(r.out(), 0.), "{}", r.out());
    r.e.dispatch(Command::Undo).unwrap();
    assert!(close(r.out(), HEIGHT / 2.), "the wire is back");
    r.e.dispatch(Command::Redo).unwrap();
    assert!(close(r.out(), 0.));
    r.reopen();
    assert!(close(r.out(), 0.), "after reopen");
}

#[test]
fn older_scenes_without_own_values_read_as_before() {
    // A scene saved before own values: same pieces, no `own.` entries.
    let mut r = Rig::new("average");
    let c = r.control;
    ok(
        &mut r.e,
        &format!("operandi.channel.setValues channels:{{{c}:H}} values:10"),
    );
    let saved = persistence::encode(&r.e.scene).unwrap();
    let text = String::from_utf8(saved.clone()).unwrap();
    assert!(!text.contains("\"own."), "nothing new is written");
    r.e.scene = persistence::decode(&saved).unwrap();
    assert!((r.out() - 10.).abs() < 1e-9);
}
