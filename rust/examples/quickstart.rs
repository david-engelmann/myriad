//! Minimal library example for `myriad`.
//!
//! Run from a clone with `cargo run --quiet --example quickstart`.

use myriad::explorations::{
    count_by_state, format_counts, load_exploration_text, render_claims, render_map,
};

fn main() {
    let sample = r#"{
  "question": "How should the winter harbour schedule absorb storm delays?",
  "branches": [
    {"id": "b1", "parent": null, "prompt": "Test tidal buffer slack", "state": "taken", "finding": "Twenty minute slack absorbs four of five gales"},
    {"id": "b2", "parent": "b1", "prompt": "Check fuel reserve impact", "state": "open", "claim": "scout-alpha"},
    {"id": "b3", "parent": null, "prompt": "Drop the early crossing", "state": "abandoned", "reason": "Strands morning freight"}
  ]
}"#;

    let (exp, defects) = load_exploration_text(sample);
    assert!(defects.is_empty(), "unexpected defects {:?}", defects);
    let exp = exp.expect("valid exploration");

    println!("{}", format_counts(&count_by_state(&exp)));
    for line in render_map(&exp).expect("valid map") {
        println!("{}", line);
    }
    for line in render_claims(&exp).expect("valid claims") {
        println!("{}", line);
    }
}
