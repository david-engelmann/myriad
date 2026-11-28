//! Tests for MY-15 and MY-16, the returns reading.
//!
//! The reading takes a lineage loaded whole through the
//! MY-13 loader and joins the presences of its entries
//! across the chain. An entry returns at a step when it
//! stands in the atlas the step leads to, does not stand
//! in the atlas the step leads from, and stands in at
//! least one earlier atlas, and one line stands for each
//! return in chain order and then in the order of the
//! atlas it returns in. Refusals of hand-built values
//! follow MY-13 and PORT-11.

mod common;

use common::*;
use myriad::atlas::{
    load_lineage_text, render_changelog, render_lineage, render_returns, Atlas, AtlasEntry, Lineage,
};
use myriad::explorations::{Branch, Exploration};
use myriad::pytext::PText;

fn atlas(title: &str, entries: Vec<AtlasEntry>) -> Atlas {
    Atlas {
        title: pt(title),
        entries,
    }
}

fn entry(label: &str, question: &str, branches: Vec<Branch>) -> AtlasEntry {
    AtlasEntry {
        label: pt(label),
        exploration: Exploration {
            question: pt(question),
            branches,
        },
    }
}

fn plain(label: &str) -> AtlasEntry {
    entry(label, "Q", vec![])
}

fn bad() -> PText {
    PText(vec![0x61, 0xD800])
}

fn atlas_json(title: &str, entries: &[String]) -> String {
    jobj(&[("title", jstr(title)), ("entries", jarr(entries))])
}

fn entry_json(label: &str, question: &str, branches: &[String]) -> String {
    jobj(&[
        ("label", jstr(label)),
        ("exploration", exploration_json(question, branches)),
    ])
}

fn lineage_json(atlases: &[String]) -> String {
    jobj(&[("atlases", jarr(atlases))])
}

fn lineage_loads(data_json: &str) -> Lineage {
    let (found, defects) = load_lineage_text(data_json);
    assert_eq!(defects, Vec::<String>::new());
    found.expect("a clean load holds a lineage")
}

// The three atlases of the return pins, sharing the
// shapes of the lineage corpus. The kept entry stands in
// every atlas, the gone entry departs at the first step
// and returns at the second, and the fresh entry arrives
// at the first step and departs at the second.

fn first() -> Atlas {
    atlas("First", vec![plain("kept"), plain("gone")])
}

fn second() -> Atlas {
    atlas("Second", vec![plain("kept"), plain("fresh")])
}

fn third() -> Atlas {
    atlas("Third", vec![plain("kept"), plain("gone")])
}

#[test]
fn a_chain_of_two_renders_its_closing_line_alone() {
    let lineage = Lineage {
        atlases: vec![first(), second()],
    };
    let lines = render_returns(&lineage).expect("the pair reads");
    assert_eq!(
        lines,
        strings(&["returns counts, returns 0, entries returned 0"])
    );
}

#[test]
fn a_loaded_chain_of_two_renders_its_closing_line_alone() {
    let text = lineage_json(&[
        atlas_json("One", &[entry_json("only", "Q", &[])]),
        atlas_json("Two", &[entry_json("only", "Q", &[])]),
    ]);
    let lineage = lineage_loads(&text);
    let lines = render_returns(&lineage).expect("the loaded pair reads");
    assert_eq!(
        lines,
        strings(&["returns counts, returns 0, entries returned 0"])
    );
}

#[test]
fn the_departed_entry_returns_at_the_second_step() {
    let lineage = Lineage {
        atlases: vec![first(), second(), third()],
    };
    let lines = render_returns(&lineage).expect("the chain reads");
    assert_eq!(
        lines,
        strings(&[
            "entry gone, returned at step 2, absent 1 atlases",
            "returns counts, returns 1, entries returned 1",
        ])
    );
}

#[test]
fn a_loaded_chain_renders_its_return() {
    let one = atlas_json(
        "One",
        &[entry_json("kept", "Q", &[]), entry_json("gone", "Q", &[])],
    );
    let two = atlas_json("Two", &[entry_json("kept", "Q", &[])]);
    let three = atlas_json(
        "Three",
        &[entry_json("kept", "Q", &[]), entry_json("gone", "Q", &[])],
    );
    let lineage = lineage_loads(&lineage_json(&[one, two, three]));
    let lines = render_returns(&lineage).expect("the loaded chain reads");
    assert_eq!(
        lines,
        strings(&[
            "entry gone, returned at step 2, absent 1 atlases",
            "returns counts, returns 1, entries returned 1",
        ])
    );
}

#[test]
fn an_entry_can_return_twice_in_one_chain() {
    let chain = Lineage {
        atlases: vec![
            atlas("One", vec![plain("rover"), plain("anchor")]),
            atlas("Two", vec![plain("anchor")]),
            atlas("Three", vec![plain("rover"), plain("anchor")]),
            atlas("Four", vec![plain("anchor")]),
            atlas("Five", vec![plain("rover"), plain("anchor")]),
        ],
    };
    let lines = render_returns(&chain).expect("the chain reads");
    assert_eq!(
        lines,
        strings(&[
            "entry rover, returned at step 2, absent 1 atlases",
            "entry rover, returned at step 4, absent 1 atlases",
            "returns counts, returns 2, entries returned 1",
        ])
    );
}

#[test]
fn an_entry_absent_for_two_atlases_counts_both_absences() {
    let chain = Lineage {
        atlases: vec![
            atlas("One", vec![plain("far")]),
            atlas("Two", vec![]),
            atlas("Three", vec![]),
            atlas("Four", vec![plain("far")]),
        ],
    };
    let lines = render_returns(&chain).expect("the chain reads");
    assert_eq!(
        lines,
        strings(&[
            "entry far, returned at step 3, absent 2 atlases",
            "returns counts, returns 1, entries returned 1",
        ])
    );
}

#[test]
fn a_first_standing_at_the_last_atlas_is_an_arrival_and_never_a_return() {
    let chain = Lineage {
        atlases: vec![
            atlas("One", vec![plain("base")]),
            atlas("Two", vec![plain("base")]),
            atlas("Three", vec![plain("base"), plain("late")]),
        ],
    };
    let lines = render_returns(&chain).expect("the chain reads");
    assert_eq!(
        lines,
        strings(&["returns counts, returns 0, entries returned 0"])
    );
    // The changelog of the step names the late entry
    // arrived, so the two readings agree on its standing.
    let changelog = render_changelog(&chain.atlases[1], &chain.atlases[2]).expect("the step reads");
    assert!(changelog.contains(&"entry late, arrived".to_string()));
}

#[test]
fn an_entry_standing_in_every_atlas_never_returns() {
    let chain = Lineage {
        atlases: vec![
            atlas("One", vec![plain("kept")]),
            atlas("Two", vec![plain("kept")]),
            atlas("Three", vec![plain("kept")]),
        ],
    };
    let lines = render_returns(&chain).expect("the chain reads");
    assert_eq!(
        lines,
        strings(&["returns counts, returns 0, entries returned 0"])
    );
}

#[test]
fn the_returns_at_one_step_stand_in_the_order_of_the_atlas_they_return_in() {
    let chain = Lineage {
        atlases: vec![
            atlas("One", vec![plain("ex"), plain("wye")]),
            atlas("Two", vec![]),
            atlas("Three", vec![plain("wye"), plain("ex")]),
        ],
    };
    let lines = render_returns(&chain).expect("the chain reads");
    assert_eq!(
        lines,
        strings(&[
            "entry wye, returned at step 2, absent 1 atlases",
            "entry ex, returned at step 2, absent 1 atlases",
            "returns counts, returns 2, entries returned 2",
        ])
    );
}

/// The arrived count of one step pair, read from the
/// changelog counts line the pair closes with.
fn arrived_of(earlier: &Atlas, later: &Atlas) -> usize {
    let lines = render_changelog(earlier, later).expect("the step reads");
    let closing = lines.last().expect("a closing line");
    let head = "changelog counts, entries arrived ";
    let rest = closing.strip_prefix(head).expect("the counts head");
    let digits: String = rest.chars().take_while(|ch| ch.is_ascii_digit()).collect();
    digits.parse().expect("a count")
}

/// The first arrivals of one step, counted in the test
/// from the label sets alone.
fn first_arrivals_of(chain: &Lineage, step: usize) -> usize {
    let later = &chain.atlases[step];
    let earlier = &chain.atlases[step - 1];
    later
        .entries
        .iter()
        .filter(|entry| {
            !earlier.entries.iter().any(|held| held.label == entry.label)
                && !chain.atlases[..step - 1]
                    .iter()
                    .any(|atlas| atlas.entries.iter().any(|held| held.label == entry.label))
        })
        .count()
}

/// The returns the reading states at one step.
fn returns_at(lines: &[String], step: usize) -> usize {
    let mark = format!(", returned at step {step},");
    lines.iter().filter(|line| line.contains(&mark)).count()
}

#[test]
fn each_steps_arrived_count_is_its_first_arrivals_plus_its_returns() {
    let chain = Lineage {
        atlases: vec![
            atlas("One", vec![plain("rover"), plain("anchor"), plain("gone")]),
            atlas("Two", vec![plain("anchor"), plain("fresh")]),
            atlas("Three", vec![plain("rover"), plain("anchor")]),
            atlas("Four", vec![plain("anchor")]),
            atlas("Five", vec![plain("rover"), plain("anchor"), plain("late")]),
        ],
    };
    let lines = render_returns(&chain).expect("the chain reads");
    let lineage = render_lineage(&chain).expect("the chain reads");
    let summed: usize = (0..chain.atlases.len() - 1)
        .map(|index| arrived_of(&chain.atlases[index], &chain.atlases[index + 1]))
        .sum();
    let closing = lineage.last().expect("a closing line");
    assert!(
        closing.contains(&format!("entries arrived {summed}")),
        "the lineage sums the step arrivals, {closing}"
    );
    for step in 1..chain.atlases.len() {
        let arrived = arrived_of(&chain.atlases[step - 1], &chain.atlases[step]);
        assert_eq!(
            arrived,
            first_arrivals_of(&chain, step) + returns_at(&lines, step),
            "step {step} decomposes"
        );
    }
    // The hand reading of the decomposition. Step one
    // arrives the fresh entry alone, a first arrival.
    // Step two arrives the rover, a return. Step three
    // arrives nothing. Step four arrives the rover again,
    // a return, and the late entry, a first arrival.
    assert_eq!(
        lines,
        strings(&[
            "entry rover, returned at step 2, absent 1 atlases",
            "entry rover, returned at step 4, absent 1 atlases",
            "returns counts, returns 2, entries returned 1",
        ])
    );
}

#[test]
fn the_returns_reading_holds_the_vocabulary_bar() {
    let chain = Lineage {
        atlases: vec![first(), second(), third()],
    };
    let lines = render_returns(&chain).expect("the chain reads");
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    assert!(holds_vocabulary_bar(&text));
}

#[test]
fn a_wide_chain_renders_its_returns_whole() {
    let wide_branches: Vec<Branch> = (0..1200)
        .map(|index| {
            branch(
                &format!("b{index}"),
                None,
                "Prompt",
                "open",
                None,
                None,
                None,
            )
        })
        .collect();
    let wide = |title: &str| atlas(title, vec![entry("wide", "Q wide", wide_branches.clone())]);
    let empty = atlas("Empty", vec![]);
    let chain = Lineage {
        atlases: vec![wide("One"), empty, wide("Three")],
    };
    let lines = render_returns(&chain).expect("the wide chain reads");
    assert_eq!(
        lines,
        strings(&[
            "entry wide, returned at step 2, absent 1 atlases",
            "returns counts, returns 1, entries returned 1",
        ])
    );
}

#[test]
fn a_hand_built_lineage_of_fewer_than_two_atlases_is_refused() {
    let one = Lineage {
        atlases: vec![first()],
    };
    assert_eq!(
        render_returns(&one).expect_err("a chain of one is refused"),
        "the lineage holds fewer than two atlases"
    );
    let none = Lineage { atlases: vec![] };
    assert_eq!(
        render_returns(&none).expect_err("an empty chain is refused"),
        "the lineage holds fewer than two atlases"
    );
}

#[test]
fn a_hand_built_surrogate_label_names_its_refusal() {
    let mut broken = second();
    broken.entries[0].label = bad();
    let chain = Lineage {
        atlases: vec![first(), broken, third()],
    };
    assert_eq!(
        render_returns(&chain).expect_err("the broken label is refused"),
        "an entry label holds an unpaired surrogate"
    );
}

#[test]
fn a_hand_built_surrogate_label_in_an_atlas_no_return_reads_still_refuses() {
    let mut broken = third();
    broken.entries[1].label = bad();
    let chain = Lineage {
        atlases: vec![first(), second(), broken],
    };
    assert_eq!(
        render_returns(&chain).expect_err("the broken label is refused"),
        "an entry label holds an unpaired surrogate"
    );
}

#[test]
fn a_label_held_twice_in_the_atlas_it_returns_in_returns_once() {
    // FIX-MY-17. The loaders refuse a label carried by
    // two entries, so no loaded chain reaches this shape,
    // and the shape stands on the library surface alone.
    // Over it the reading reads the label once, at its
    // first standing in the atlas it returns in, and its
    // lines and its closing agree. On the unrepaired
    // reading the return line of x stands twice and the
    // closing states returns 2, entries returned 1, so
    // this pin fails there by assertion.
    let chain = Lineage {
        atlases: vec![
            atlas("One", vec![plain("x"), plain("y")]),
            atlas("Two", vec![plain("y")]),
            atlas("Three", vec![plain("x"), plain("x"), plain("y")]),
        ],
    };
    let lines = render_returns(&chain).expect("the chain reads");
    assert_eq!(
        lines,
        strings(&[
            "entry x, returned at step 2, absent 1 atlases",
            "returns counts, returns 1, entries returned 1",
        ])
    );
}

fn thin_chain(n: usize) -> Lineage {
    let mut atlases = Vec::new();
    for i in 0..n {
        let first = format!("label-{}", i + 1);
        let second = format!("label-{}", (i + 1) % n + 1);
        let title = format!("atlas-{}", i + 1);
        atlases.push(atlas(&title, vec![plain(&first), plain(&second)]));
    }
    Lineage { atlases }
}

fn window_chain() -> Lineage {
    let mut atlases = Vec::new();
    for i in 0..120usize {
        let labels: Vec<String> = (0..5)
            .map(|j| format!("label-{}", (i + j) % 30 + 1))
            .collect();
        let entries: Vec<AtlasEntry> = labels.iter().map(|label| plain(label)).collect();
        let title = format!("atlas-{}", i + 1);
        atlases.push(atlas(&title, entries));
    }
    Lineage { atlases }
}

fn paired_chain() -> Lineage {
    let mut atlases = Vec::new();
    for i in 0..120 {
        let title = format!("atlas-{}", i + 1);
        if i % 2 == 0 {
            atlases.push(atlas(
                &title,
                vec![plain("label-2"), plain("label-1"), plain("label-4")],
            ));
        } else {
            atlases.push(atlas(
                &title,
                vec![plain("label-3"), plain("label-5"), plain("label-2")],
            ));
        }
    }
    Lineage { atlases }
}

fn load(name: &str) -> Lineage {
    let path = repo_root().join("examples").join(name);
    let text = std::fs::read_to_string(&path).expect("a shipped example reads");
    let (lineage, defects) = load_lineage_text(&text);
    assert!(
        defects.is_empty(),
        "a shipped lineage loads clean: {defects:?}"
    );
    lineage.expect("a shipped lineage value stands")
}

/// The label an entry line names.
fn label_of(line: &str) -> String {
    line.strip_prefix("entry ")
        .expect("an entry line opens with the word entry")
        .split(',')
        .next()
        .expect("a label stands")
        .to_string()
}

/// The sections of a presence reading, each the entry
/// lines standing under its opening line.
fn presence_sections(lines: &[String]) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    for line in lines {
        if line.starts_with("atlas ") && !line.contains("standing") {
            out.push(Vec::new());
        } else if line.starts_with("entry ") {
            out.last_mut()
                .expect("an entry line stands inside a section")
                .push(line.clone());
        }
    }
    out
}

/// The returns reading over the thin chain states one
/// return, the label standing in the first and last
/// atlases of the chain returning at the last step
/// after the whole chain's absence, the counts of the
/// closing standing as the count of the return lines
/// and of the labels that return.
#[test]
fn the_thin_chain_returns_stand_as_counted() {
    let lines = render_returns(&thin_chain(302)).expect("the chain reads");
    assert_eq!(
        lines,
        strings(&[
            "entry label-1, returned at step 301, absent 300 atlases",
            "returns counts, returns 1, entries returned 1",
        ])
    );
}

/// The returns reading over the window chain states
/// one return at the head of each later run of a
/// label's standings as the window turns over thirty
/// labels, every absence standing at twenty-five
/// atlases, the counts of the closing standing as the
/// count of the return lines and of the labels that
/// return.
#[test]
fn the_window_chain_returns_stand_as_counted() {
    let lines = render_returns(&window_chain()).expect("the chain reads");
    assert_eq!(lines.len(), 95);
    assert_eq!(
        lines.last().expect("a closing line stands"),
        "returns counts, returns 94, entries returned 30"
    );
    let returns = &lines[..lines.len() - 1];
    assert!(returns
        .iter()
        .all(|line| line.ends_with("absent 25 atlases")));
    assert_eq!(
        returns[0],
        "entry label-1, returned at step 26, absent 25 atlases"
    );
    assert_eq!(
        returns[1],
        "entry label-2, returned at step 27, absent 25 atlases"
    );
    assert_eq!(
        returns[2],
        "entry label-3, returned at step 28, absent 25 atlases"
    );
    assert_eq!(
        returns[93],
        "entry label-4, returned at step 119, absent 25 atlases"
    );
}

/// The returns reading over the paired chain states
/// two returns at every step from the second, the
/// labels of the roster the step leads to that stand
/// in every second atlas, the one label standing in
/// every atlas never returning, the counts of the
/// closing standing as the count of the return lines
/// and of the labels that return.
#[test]
fn the_paired_chain_returns_stand_as_counted() {
    let lines = render_returns(&paired_chain()).expect("the chain reads");
    assert_eq!(lines.len(), 237);
    assert_eq!(
        lines.last().expect("a closing line stands"),
        "returns counts, returns 236, entries returned 4"
    );
    let returns = &lines[..lines.len() - 1];
    assert!(returns
        .iter()
        .all(|line| line.ends_with("absent 1 atlases")));
    for step in 2..=119usize {
        let mark = format!(", returned at step {step},");
        assert_eq!(
            returns.iter().filter(|line| line.contains(&mark)).count(),
            2
        );
    }
    assert_eq!(
        returns[0],
        "entry label-1, returned at step 2, absent 1 atlases"
    );
    assert_eq!(
        returns[1],
        "entry label-4, returned at step 2, absent 1 atlases"
    );
    assert_eq!(
        returns[234],
        "entry label-3, returned at step 119, absent 1 atlases"
    );
    assert_eq!(
        returns[235],
        "entry label-5, returned at step 119, absent 1 atlases"
    );
}

/// The returns of a chain stand bound to the presence
/// reading's sections over the same chain, a return
/// standing at a step exactly when the entry stands
/// in the atlas the step leads to, does not stand in
/// the atlas the step leads from, and stands in an
/// earlier atlas, its absence standing as the count
/// of the atlases in a row ending at the atlas the
/// step leads from that the entry does not stand in,
/// the closing's returns standing as the count of the
/// return lines and its entries returned as the count
/// of the labels holding one.
#[test]
fn the_returns_stand_bound_to_the_presence_sections() {
    let chains = vec![
        load("winter-spring-summer-lineage.json"),
        load("radio-investigation-lineage.json"),
        load("constructed-departures-lineage.json"),
        load("generated-chain-lineage.json"),
        thin_chain(302),
        window_chain(),
        paired_chain(),
    ];
    for chain in &chains {
        let lines = render_returns(chain).expect("the chain reads");
        let presence = myriad::atlas::render_presence(chain).expect("the chain reads");
        let named = presence_sections(&presence);
        assert_eq!(named.len(), chain.atlases.len());
        let mut order: Vec<String> = Vec::new();
        let mut standings: Vec<Vec<usize>> = Vec::new();
        for (index, section) in named.iter().enumerate() {
            for line in section {
                let label = label_of(line);
                match order.iter().position(|held| held == &label) {
                    Some(at) => standings[at].push(index + 1),
                    None => {
                        order.push(label);
                        standings.push(vec![index + 1]);
                    }
                }
            }
        }
        let mut expected: Vec<String> = Vec::new();
        let mut returned: Vec<String> = Vec::new();
        for (step, atlas) in chain.atlases.iter().enumerate().skip(1) {
            let mut seen: Vec<String> = Vec::new();
            for entry in &atlas.entries {
                let label = entry.label.to_string();
                if seen.contains(&label) {
                    continue;
                }
                seen.push(label.clone());
                let at = order
                    .iter()
                    .position(|held| held == &label)
                    .expect("the presence sections name every label");
                let list = &standings[at];
                if !list.contains(&(step + 1)) || list.contains(&step) {
                    continue;
                }
                let mut previous = 0usize;
                for &standing in list {
                    if standing < step {
                        previous = standing;
                    }
                }
                if previous == 0 {
                    continue;
                }
                expected.push(format!(
                    "entry {label}, returned at step {step}, absent {} atlases",
                    step - previous
                ));
                if !returned.contains(&label) {
                    returned.push(label);
                }
            }
        }
        expected.push(format!(
            "returns counts, returns {}, entries returned {}",
            expected.len(),
            returned.len()
        ));
        assert_eq!(lines, expected);
    }
}

/// The scattered chain of the inversion record, five
/// atlases over four labels, the standings of the
/// labels standing scattered over the chain, alpha
/// standing at atlases 1, 4, and 5, beta at atlases 1
/// and 2, gamma at atlases 2 and 4, and delta at atlas
/// 5 alone, the third atlas standing empty.
fn scattered() -> Lineage {
    Lineage {
        atlases: vec![
            atlas("First", vec![plain("alpha"), plain("beta")]),
            atlas("Second", vec![plain("beta"), plain("gamma")]),
            atlas("Third", vec![]),
            atlas("Fourth", vec![plain("gamma"), plain("alpha")]),
            atlas("Fifth", vec![plain("delta"), plain("alpha")]),
        ],
    }
}

#[test]
fn a_scattered_chain_renders_its_returns_whole() {
    let lines = render_returns(&scattered()).expect("the chain reads");
    assert_eq!(
        lines,
        strings(&[
            "entry gamma, returned at step 3, absent 1 atlases",
            "entry alpha, returned at step 3, absent 2 atlases",
            "returns counts, returns 2, entries returned 2",
        ])
    );
}

/// The staggered chain of the scan record, six
/// atlases over five labels, the standings of the
/// labels standing staggered over the chain, alpha
/// standing at atlases 1, 4, and 6, beta at atlases 1
/// and 2, gamma at atlases 2 and 4, delta at atlases
/// 4, 5, and 6, and echo at atlas 6 alone, the third
/// atlas standing empty.
fn staggered() -> Lineage {
    Lineage {
        atlases: vec![
            atlas("First", vec![plain("alpha"), plain("beta")]),
            atlas("Second", vec![plain("beta"), plain("gamma")]),
            atlas("Third", vec![]),
            atlas(
                "Fourth",
                vec![plain("gamma"), plain("delta"), plain("alpha")],
            ),
            atlas("Fifth", vec![plain("delta")]),
            atlas("Sixth", vec![plain("alpha"), plain("echo"), plain("delta")]),
        ],
    }
}

#[test]
fn a_staggered_chain_renders_its_returns_whole() {
    let lines = render_returns(&staggered()).expect("the chain reads");
    assert_eq!(
        lines,
        strings(&[
            "entry gamma, returned at step 3, absent 1 atlases",
            "entry alpha, returned at step 3, absent 2 atlases",
            "entry alpha, returned at step 5, absent 1 atlases",
            "returns counts, returns 3, entries returned 2",
        ])
    );
}
