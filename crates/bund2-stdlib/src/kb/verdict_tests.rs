//! RFC-0024 M4's criteria: `kb.contrary` and `kb.verdict` (8), their
//! refusals E75, E76 and each row of S5's table (10), and the form and
//! `bund2 check` (11).

use bund2_api::Vm as _;
use bund2_value::BundValue;

use super::ring_tests::{err, interp, plain, run_on, top};

/// `key` of the verdict `src` leaves, as [`plain`] writes it.
fn field(src: &str, key: &str) -> String {
    let v = top(src);
    let m = v
        .as_map()
        .unwrap_or_else(|| panic!("{src}: not a MAP: {}", v.display()));
    plain(m.get(key).unwrap_or_else(|| panic!("{src}: no {key}")))
}

/// Each `contradictions` entry as `goal contrary verdict tag contrary_tag`,
/// `-` for a key that is absent.
fn entries(src: &str) -> Vec<String> {
    let v = top(src);
    let list = v.as_map().unwrap()["contradictions"].clone();
    list.as_list()
        .unwrap()
        .iter()
        .map(|e| {
            let m = e.as_map().unwrap();
            let get = |k: &str| m.get(k).map_or("-".into(), plain);
            format!(
                "{} {} {} {} {}",
                get("goal"),
                get("contrary"),
                get("verdict"),
                get("tag"),
                get("contrary_tag")
            )
        })
        .collect()
}

fn contraries(src: &str) -> String {
    let p = top(&format!("{src} :_provenance get"));
    plain(&p.as_map().unwrap()["contrary"])
}

/// **Criterion 8**: `supported`, with no contrary holding.
#[test]
fn a_goal_no_contrary_meets_is_supported() {
    let src = "[ [ p a ] [ q b ] ] kb! \"p\" \"q\" 1 kb.contrary [ p X ] kb.verdict";
    assert_eq!(field(src, "status"), "supported");
    assert_eq!(field(src, "solutions"), "[ {X=a} ]");
    assert_eq!(field(src, "contradictions"), "[]");
    assert_eq!(field(src, "missing"), "[]");
}

/// **Criterion 8**: `unfounded`, with `kb.explain`'s `missing`.
#[test]
fn a_goal_with_no_answers_is_unfounded() {
    let src = "[ [ p a ] [ s b ] [ [ r X ] ← [ p X ] [ s X ] ] ] kb! \
               \"r\" \"q\" 1 kb.contrary [ r X ] kb.verdict";
    assert_eq!(field(src, "status"), "unfounded");
    assert_eq!(field(src, "solutions"), "[]");
    assert_eq!(field(src, "contradictions"), "[]");
    assert_eq!(field(src, "missing"), "[ [ s a ] ]");
}

/// **Criterion 8**: `contention` under `boolean` and under `lineage`, both
/// contraries holding; with no ring an entry has no tags.
#[test]
fn a_holding_contrary_contends_with_no_order() {
    let kb = "[ [ p a ] [ q a ] ] kb! \"p\" \"q\" 1 kb.contrary";
    let src = format!("{kb} [ p X ] kb.verdict");
    assert_eq!(field(&src, "status"), "contention");
    assert_eq!(entries(&src), ["[ p a ] [ q a ] contention - -"]);

    let src = format!(
        "{kb} [ p a ] [ [ \"x\" ] ] kb.tag [ q a ] [ [ \"y\" ] ] kb.tag \
         \"lineage\" kb.ring [ p X ] kb.verdict"
    );
    assert_eq!(field(&src, "status"), "contention");
    assert_eq!(
        entries(&src),
        ["[ p a ] [ q a ] contention [ [ x ] ] [ [ y ] ]"]
    );
}

/// **Criterion 8**: `defeated` under `certainty` and `minplus`, and
/// `supported` under `minplus` when the answer's cost is lower.
#[test]
fn the_preferred_tag_decides() {
    let kb = |ring: &str, p: &str, q: &str| {
        format!(
            "[ [ p a ] [ q a ] ] kb! \"p\" \"q\" 1 kb.contrary \
             [ p a ] {p} kb.tag [ q a ] {q} kb.tag \"{ring}\" kb.ring [ p X ] kb.verdict"
        )
    };
    let src = kb("certainty", "3", "5");
    assert_eq!(field(&src, "status"), "defeated");
    assert_eq!(entries(&src), ["[ p a ] [ q a ] defeated i3 i5"]);
    let src = kb("minplus", "5", "2");
    assert_eq!(field(&src, "status"), "defeated");
    let src = kb("minplus", "2", "5");
    assert_eq!(field(&src, "status"), "supported");
    assert_eq!(entries(&src), ["[ p a ] [ q a ] supported i2 i5"]);
    let src = kb("certainty", "4", "4");
    assert_eq!(field(&src, "status"), "contention");
}

/// **Criterion 8**: one supported and one defeated answer make the goal
/// `supported`, both in `solutions` and one entry in `contradictions`.
#[test]
fn a_goal_stands_if_some_answer_stands() {
    let src = "[ [ p a ] [ p b ] [ q a ] ] kb! \"p\" \"q\" 1 kb.contrary \
               [ p a ] 3 kb.tag [ p b ] 3 kb.tag [ q a ] 5 kb.tag \
               \"certainty\" kb.ring [ p X ] kb.verdict";
    assert_eq!(field(src, "status"), "supported");
    assert_eq!(field(src, "solutions"), "[ {X=a _tag=i3} {X=b _tag=i3} ]");
    assert_eq!(entries(src), ["[ p a ] [ q a ] defeated i3 i5"]);
}

/// **Criterion 8**: two contraries, one weaker and one stronger: the worst
/// decides, two entries.
#[test]
fn the_worst_of_several_contraries_decides() {
    let src = "[ [ p a ] [ q a ] [ r a ] ] kb! \
               \"p\" \"q\" 1 kb.contrary \"r\" \"p\" 1 kb.contrary \
               [ p a ] 4 kb.tag [ q a ] 3 kb.tag [ r a ] 5 kb.tag \
               \"certainty\" kb.ring [ p X ] kb.verdict";
    assert_eq!(field(src, "status"), "defeated");
    assert_eq!(
        entries(src),
        [
            "[ p a ] [ q a ] supported i4 i3",
            "[ p a ] [ r a ] defeated i4 i5"
        ]
    );
}

/// **Criterion 8**: a pair is stored once and sorted; a PTR functor is
/// stored as its name; an INT functor is E09.
#[test]
fn contrary_pairs_are_unordered_and_named() {
    assert_eq!(
        contraries("kb.new \"q\" \"p\" 1 kb.contrary \"p\" \"q\" 1 kb.contrary"),
        "[ [ p/1 q/1 ] ]"
    );
    assert_eq!(
        contraries("kb.new :p \"q\" 2 kb.contrary"),
        "[ [ p/2 q/2 ] ]"
    );
    assert_eq!(
        err("kb.new 7 \"q\" 1 kb.contrary"),
        "KB.CONTRARY: the functor must be a STRING and the arity a non-negative INT"
    );
}

/// **Criterion 8**: a conjunction and a `not` goal are E76.
#[test]
fn the_goal_must_be_one_call() {
    let kb = "[ [ p a ] [ q a ] ] kb! \"p\" \"q\" 1 kb.contrary";
    for goal in ["[ [ p X ] [ q X ] ]", "[ not [ p b ] ]"] {
        let shown = top(goal).summary(super::term::SHOWN);
        assert_eq!(
            err(&format!("{kb} {goal} kb.verdict")),
            format!("KB.VERDICT: verdict: the goal must be one call to a predicate, found {shown}")
        );
    }
}

/// **Criterion 8**: under `prob`, a non-ground answer meets three contrary
/// facts; `contrary_tag` is the most preferred, 0.5, and the answer stays
/// `supported`.
#[test]
fn a_non_ground_answer_is_judged_by_its_strongest_contrary() {
    let src = "[ [ p _ ] [ q a ] [ q b ] [ q c ] ] kb! \"p\" \"q\" 1 kb.contrary \
               [ p _ ] 0.75 kb.tag [ q a ] 0.5 kb.tag [ q b ] 0.5 kb.tag \
               [ q c ] 0.5 kb.tag \"prob\" kb.ring [ p X ] kb.verdict";
    assert_eq!(field(src, "solutions"), "[ {X=∅ _tag=f0.75} ]");
    assert_eq!(field(src, "status"), "supported");
    assert_eq!(entries(src), ["[ p ∅ ] [ q ∅ ] supported f0.75 f0.5"]);
}

/// **Criterion 10**: E75, and each row of S5's table for the two words.
#[test]
fn each_word_refuses_as_its_row_says() {
    // kb.contrary: E00, E01, E02, E03, E09, E75.
    assert_eq!(
        err("\"p\" \"q\" 1 kb.contrary"),
        "Stack is too shallow for inline kb.contrary"
    );
    assert_eq!(
        err("7 \"p\" \"q\" 1 kb.contrary"),
        "KB.CONTRARY: #4 parameter must be a knowledge base"
    );
    assert_eq!(
        err("kb.new :_provenance 7 set \"p\" \"q\" 1 kb.contrary"),
        "KB.CONTRARY: malformed knowledge base: _provenance is not a MAP"
    );
    assert_eq!(
        err("kb.new \"p\" \"not\" 1 kb.contrary"),
        "KB.CONTRARY: not/1 is reserved and cannot be defined"
    );
    assert_eq!(
        err("kb.new \"p\" \"q\" -1 kb.contrary"),
        "KB.CONTRARY: the functor must be a STRING and the arity a non-negative INT"
    );
    assert_eq!(
        err("kb.new \"p\" :p 2 kb.contrary"),
        "KB.CONTRARY: contrary: p/2 and p/2 must be two different predicates"
    );
    // kb.verdict: kb.explain's, and E76.
    assert_eq!(
        err("[ p X ] kb.verdict"),
        "Stack is too shallow for inline kb.verdict"
    );
    assert_eq!(
        err("7 [ p X ] kb.verdict"),
        "KB.VERDICT: #2 parameter must be a knowledge base"
    );
    assert_eq!(
        err("kb.new nodata kb.verdict"),
        "KB.VERDICT: the query has no goal"
    );
    let e = err("kb.new [ p X ] kb.verdict");
    assert!(e.starts_with("KB.VERDICT: ") && e.contains("p/1"), "{e}");
    // A contrary that is not defined is E12 when it is called.
    let e = err("[ [ p a ] ] kb! \"p\" \"q\" 1 kb.contrary [ p X ] kb.verdict");
    assert_eq!(
        e,
        err("kb.new [ q a ] kb.query").replace("KB.QUERY", "KB.VERDICT")
    );
    assert_eq!(
        err("[ [ t 1 ] ] kb! :t 1 kb.table \"prob\" kb.ring [ t X ] kb.verdict"),
        "KB.VERDICT: t/1 is tabled, and a ring is set"
    );
    assert_eq!(
        err("kb.new [ true ] kb.verdict"),
        format!(
            "KB.VERDICT: verdict: the goal must be one call to a predicate, found {}",
            top("[ true ]").summary(super::term::SHOWN)
        )
    );
}

/// **Criterion 11**: `kb.contrary.` at `(1,1)` on the workbench, the plain
/// word `eff(4,1)`, `kb.verdict` opaque over two; and a program using
/// `kb.verdict` passes `bund2 check` with its MAP tracked.
#[test]
fn the_form_and_effects_are_declared() {
    let i = interp();
    let e = i.registry.effect_of("kb.contrary.").unwrap();
    assert_eq!(
        e.bench,
        bund2_api::Bench::Fixed {
            consumes: 1,
            produces: 1
        }
    );
    let e = i.registry.effect_of("kb.contrary").unwrap();
    assert_eq!((e.consumes, e.produces, e.opaque), (4, 1, false));
    let e = i.registry.effect_of("kb.verdict").unwrap();
    assert!(e.opaque && e.consumes == 2, "{e:?}");
    assert!(i.registry.effect_of("kb.verdict.").is_none());

    let mut i = interp();
    run_on(&mut i, "7 kb.new . \"p\" \"q\" 1 kb.contrary.").unwrap();
    assert_eq!(
        i.pull().map(|v: BundValue| v.display()),
        Some(top("7").display())
    );
    let stream = bund2_syntax::compile(
        "[ [ p a ] ] kb! \"p\" \"q\" 1 kb.contrary [ q b ] kb.assert \
         [ p X ] kb.verdict :status get len",
    )
    .unwrap();
    let r = crate::check::check(&stream, &i.registry, 0);
    assert!(r.findings.is_empty() && r.abandoned == 0, "{r:?}");
}
