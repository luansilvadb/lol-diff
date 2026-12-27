//! What a proof says of a table whose notes are right, too bold, or about nobody it knows.

mod common;

use coach::draft::measure::{prove, Played, Proof};
use coach::draft::Strength;
use coach::Lane::Top;
use common::strengths::{damage, proven, Hand};

const USUAL: [&str; 5] = ["TOP1", "JUNGLE1", "MIDDLE1", "BOTTOM1", "SUPPORT1"];

fn played(top: &str, won: usize, ahead: f64) -> Played {
    let gold = |more: f64| [[5000.0 + more, 9.0]; 5];
    let mut mine = USUAL;
    mine[0] = top;
    Played {
        sides: [mine, USUAL].map(|side| side.map(String::from)),
        won,
        at14: Some([gold(ahead), gold(0.0)]),
        ..Played::default()
    }
}

/// `Strong` wins 60 of 100 and has more gold every time.
fn hundred() -> Vec<Played> {
    let one = |at: usize| played("Strong", usize::from(at >= 60), 100.0);
    (0..100).map(one).collect()
}

/// How often the team it prefers won, and who it prefers in the top lane had more gold.
fn said(proof: &Proof) -> (f64, f64) {
    (proof.won.whole.worth, proof.ahead[0].whole.worth)
}

fn proof(table: &Strength, played: &[Played]) -> Proof {
    let judged: Vec<&Played> = played.iter().collect();
    prove(table, 50.0, &judged, &damage)
}

#[test]
fn a_note_that_says_what_happens_has_a_slope_of_one() {
    let told = |wins: f64| {
        let table = Hand::new().with("Strong", Top, wins, 200.0).table;
        proof(&table, &hundred())
    };
    let honest = told(10.0);
    // The one it prefers won 60 times.
    assert_eq!(said(&honest), (60.0, 100.0));
    assert_eq!(honest.matches, 100);
    let slope = honest.slope.worth;
    assert!(
        (told(20.0).slope.worth - slope / 2.0).abs() < 1e-9,
        "twice as bold"
    );
    assert!(
        (told(5.0).slope.worth - slope * 2.0).abs() < 1e-9,
        "half as bold"
    );
    let best = honest.curve.last().expect("the notes of Strong");
    assert_eq!((best.said, best.picks), (10.0, 100));
    assert!((best.happened.worth - 10.0).abs() < 1e-9);
}

#[test]
fn a_table_that_prefers_nobody_is_half_right() {
    let proof = proof(&Hand::new().table, &hundred());
    assert_eq!(said(&proof), (50.0, 50.0));
    let [only] = proof.curve[..] else {
        panic!("{:?}", proof.curve)
    };
    assert_eq!((only.said, only.picks), (0.0, 1000));
}

#[test]
fn the_side_of_the_map_alone_is_told_apart() {
    let judged = hundred();
    let judged: Vec<&Played> = judged.iter().collect();
    let table = Hand::new().table;
    let proof = prove(&table, 55.0, &judged, &damage);
    assert_eq!((proof.side.worth, proof.won_with_side.worth), (60.0, 60.0));
    assert_eq!(said(&proof).0, 50.0, "the draft itself says nothing");
}

#[test]
fn a_match_without_its_gold_still_says_who_won() {
    let line = r#"{"k":"AbCdEf","v":"16.3","sides":[["A","B","C","D","E"],["F","G","H","I","J"]],"won":1,"at14":null}"#;
    let one: Played = serde_json::from_str(line).expect("a line of the file");
    assert_eq!(
        (one.won, one.at14.is_none(), one.patch.as_str()),
        (1, true, "16.3")
    );
    let proof = proof(&Hand::new().table, &[one]);
    assert_eq!(said(&proof), (50.0, 0.0));
}

#[test]
fn what_who_faces_whom_adds_is_told_apart() {
    let table = Hand::new().with("Strong", Top, 0.0, 0.0);
    let table = table.against("Strong", "TOP1", Top, proven(300.0)).table;
    let proof = proof(&table, &hundred());
    let [won, ahead] = [proof.won, proof.ahead[0]];
    assert_eq!((won.alone.worth, won.whole.worth), (50.0, 60.0));
    assert_eq!((ahead.alone.worth, ahead.whole.worth), (50.0, 100.0));
}
