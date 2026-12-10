//! RFC-0024 M3's criteria: rings (2, 3, 4), tags (5), `kb.merge` (6), the
//! refusals E70–E74 and E02 (10), and the forms (11).

use bund2_api::Vm as _;
use bund2_interp::Interp;
use bund2_value::{BundValue, FLOAT, INTEGER, LIST, MAP, NODATA, STRING};

/// Push `before`, then run `src`.
pub(super) fn run_on(i: &mut Interp, src: &str) -> Result<(), String> {
    let stream = bund2_syntax::compile(src).map_err(|e| e.render(src))?;
    i.eval(&stream).map_err(|e| {
        e.0.rsplit_once(" returned error: ")
            .map_or(e.0.clone(), |(_, m)| m.to_string())
    })
}

pub(super) fn interp() -> Interp {
    let mut i = Interp::new();
    crate::register_all(&mut i.registry);
    i
}

pub(super) fn top(src: &str) -> BundValue {
    let mut i = interp();
    run_on(&mut i, src).unwrap_or_else(|e| panic!("{src} failed: {e}"));
    i.peek().unwrap_or_else(|| panic!("{src}: empty"))
}

pub(super) fn err(src: &str) -> String {
    let mut i = interp();
    match run_on(&mut i, src) {
        Ok(()) => panic!("{src} was expected to fail"),
        Err(e) => e,
    }
}

/// A value as a reader writes it, a name bare and NODATA `∅`; a tag's kind
/// shown: `i5` for an INT, `f0.25` for a FLOAT.
pub(super) fn plain(v: &BundValue) -> String {
    match v.dt() {
        LIST => {
            let items: Vec<String> = v.as_list().unwrap_or(&[]).iter().map(plain).collect();
            if items.is_empty() {
                "[]".into()
            } else {
                format!("[ {} ]", items.join(" "))
            }
        }
        MAP => {
            let m = v.as_map().unwrap();
            let kv: Vec<String> = m.iter().map(|(k, v)| format!("{k}={}", plain(v))).collect();
            format!("{{{}}}", kv.join(" "))
        }
        INTEGER => format!("i{}", v.as_int().unwrap()),
        FLOAT => match v.unboxed() {
            BundValue::Float(f, _) => format!("f{f}"),
            _ => unreachable!(),
        },
        NODATA => "∅".into(),
        _ => v.as_str().unwrap_or_else(|| v.display()),
    }
}

/// Each answer of the LIST on top as `var=… _tag=…`, in order.
fn tagged(src: &str, var: &str) -> Vec<String> {
    let list = top(src);
    list.as_list()
        .unwrap_or_else(|| panic!("{src}: not a LIST: {}", list.display()))
        .iter()
        .map(|a| {
            let m = a.as_map().unwrap();
            let m = m.get("answer").and_then(BundValue::as_map).unwrap_or(m);
            format!(
                "{} {}",
                m.get(var).map_or("-".into(), plain),
                m.get("_tag").map_or("-".into(), plain)
            )
        })
        .collect()
}

/// The draft's §5 ledger, the heron included.
const LEDGER: &str = "[ [ ship marta salt 40 ] [ ship gull wax 12 ] \
    [ ship osprey herring 25 ] [ ship heron wool 8 ] \
    [ rate salt 3 ] [ rate wax 5 ] [ rate herring 2 ] [ mooring 20 ] \
    [ [ due S D ] ← [ ship S C U ] [ rate C R ] [ mooring M ] \
      [ is D { U R * M + } ] ] ] kb!";

const DUE: &str = "[ due S D ] kb.query";

/// The ledger with `tags`, each `clause tag`, put by `kb.tag`, under `ring`.
fn ledger(ring: &str, tags: &[(&str, &str)]) -> String {
    let mut s = LEDGER.to_string();
    for (c, t) in tags {
        s.push_str(&format!(" {c} {t} kb.tag"));
    }
    s.push_str(&format!(" {ring} kb.ring"));
    s
}

const MARTA: &str = "[ ship marta salt 40 ]";
const GULL: &str = "[ ship gull wax 12 ]";
const OSPREY: &str = "[ ship osprey herring 25 ]";
const HERON: &str = "[ ship heron wool 8 ]";
const SALT: &str = "[ rate salt 3 ]";

/// **Criterion 3**, the ledger's table.
#[test]
fn the_ledger_answers_each_rings_tags() {
    let certainty = ledger(
        "\"certainty\"",
        &[
            (MARTA, "5"),
            (GULL, "4"),
            (OSPREY, "5"),
            (HERON, "5"),
            (SALT, "5"),
            ("[ rate wax 5 ]", "5"),
            ("[ rate herring 2 ]", "5"),
            ("[ mooring 20 ]", "5"),
        ],
    );
    assert_eq!(
        tagged(&format!("{certainty} {DUE}"), "S"),
        ["marta i5", "gull i4", "osprey i5"]
    );
    let prob = ledger("\"prob\"", &[(MARTA, "0.5"), (SALT, "0.5"), (GULL, "0.75")]);
    assert_eq!(
        tagged(&format!("{prob} {DUE}"), "S"),
        ["marta f0.25", "gull f0.75", "osprey f1"]
    );
    let minplus = ledger(
        "\"minplus\"",
        &[(MARTA, "1"), (GULL, "2"), (OSPREY, "3"), (SALT, "10")],
    );
    assert_eq!(
        tagged(&format!("{minplus} {DUE}"), "S"),
        ["marta i11", "gull i2", "osprey i3"]
    );
    let lineage = ledger(
        "\"lineage\"",
        &[(MARTA, "[ [ \"log\" ] ]"), (SALT, "[ [ \"tariff\" ] ]")],
    );
    assert_eq!(
        tagged(&format!("{lineage} {DUE}"), "S"),
        ["marta [ [ log tariff ] ]", "gull [ [] ]", "osprey [ [] ]"]
    );
    // With no ring, no `_tag`, and the same answers.
    assert_eq!(
        tagged(&format!("{LEDGER} {DUE}"), "S"),
        ["marta -", "gull -", "osprey -"]
    );
}

const AB: &str = "[ [ a ] [ b ] [ [ p ] ← [ a ] ] [ [ p ] ← [ b ] ] ] kb!";

fn ab(ring: &str, a: &str, b: &str) -> String {
    format!("{AB} [ a ] {a} kb.tag [ b ] {b} kb.tag {ring} kb.ring")
}

/// **Criterion 3**, the second table: one merged answer, two proofs.
#[test]
fn two_derivations_merge_by_or_and_prove_keeps_both() {
    for (ring, a, b, merged, each) in [
        ("\"prob\"", "0.5", "0.5", "f0.75", ["f0.5", "f0.5"]),
        ("\"minplus\"", "4", "7", "i4", ["i4", "i7"]),
        ("\"certainty\"", "3", "5", "i5", ["i3", "i5"]),
        (
            "\"lineage\"",
            "[ [ \"x\" ] ]",
            "[ [ \"y\" ] ]",
            "[ [ x ] [ y ] ]",
            ["[ [ x ] ]", "[ [ y ] ]"],
        ),
    ] {
        let kb = ab(ring, a, b);
        assert_eq!(
            tagged(&format!("{kb} [ p ] kb.query"), "-"),
            [format!("- {merged}")],
            "{ring}"
        );
        assert_eq!(
            tagged(&format!("{kb} [ p ] kb.prove"), "-"),
            each.map(|t| format!("- {t}")),
            "{ring}"
        );
        // `kb.once` answers the merged tag.
        let once = top(&format!("{kb} [ p ] kb.once"));
        assert_eq!(plain(&once.as_map().unwrap()["_tag"]), merged, "{ring}");
        // The `query` conditional with `limit 1`: the merged first answer.
        let q = top(&format!(
            "query :kb {kb} set :goal [ p ] set :limit 1 set :lambda {{ dup drop }} set !"
        ));
        assert_eq!(plain(&q.as_map().unwrap()["_tag"]), merged, "{ring}");
    }
}

/// **Criterion 3**: `findall`'s LIST and the 290 total are the same under
/// every ring.
#[test]
fn findall_and_its_total_ignore_the_ring() {
    let goal = "[ [ findall D [ [ due S D ] ] L ] [ is T { 0 L { + } loop } ] ] kb.query";
    let plain_kb = top(&format!("{LEDGER} {goal}"));
    let m = plain_kb.as_list().unwrap()[0].as_map().unwrap().clone();
    assert_eq!(plain(&m["T"]), "i290");
    for ring in ["\"prob\"", "\"certainty\"", "\"minplus\"", "\"lineage\""] {
        let tagged = ledger(ring, &[]);
        let all = top(&format!("{tagged} {goal}"));
        let got = all.as_list().unwrap()[0].as_map().unwrap().clone();
        assert_eq!(plain(&got["T"]), "i290", "{ring}");
        assert_eq!(plain(&got["L"]), plain(&m["L"]), "{ring}");
    }
}

/// **Criterion 3**: `once` commits to one derivation's tag, `kb.once` does
/// not.
#[test]
fn once_in_a_body_commits_to_one_derivations_tag() {
    let kb = "[ [ r ] [ s ] [ [ p ] ← [ r ] ] [ [ p ] ← [ s ] ] [ [ q ] ← [ once [ p ] ] ] ] kb! \
              [ r ] 3 kb.tag [ s ] 5 kb.tag \"certainty\" kb.ring";
    assert_eq!(tagged(&format!("{kb} [ q ] kb.query"), "-"), ["- i3"]);
    let once = top(&format!("{kb} [ p ] kb.once"));
    assert_eq!(plain(&once.as_map().unwrap()["_tag"]), "i5");
}

/// **Criterion 3**: `minplus`'s INT sum overflows to the FLOAT sum.
#[test]
fn minplus_overflow_answers_the_float_sum() {
    let kb = "[ [ a ] [ b ] [ [ p ] ← [ a ] [ b ] ] ] kb! \
              [ a ] 9223372036854775807 kb.tag [ b ] 1 kb.tag \"minplus\" kb.ring";
    let t = tagged(&format!("{kb} [ p ] kb.query"), "-");
    assert_eq!(
        t,
        [format!("- f{}", 9_223_372_036_854_775_807_i64 as f64 + 1.0)]
    );
}

/// **Criterion 3**: a derivation whose tag computes `zero` is dropped at the
/// answer boundary, not inside `not`, and a commit to it is not undone.
#[test]
fn a_computed_zero_is_dropped_at_the_boundary() {
    let kb = "[ [ a ] [ b ] [ [ p ] ← [ a ] [ b ] ] [ [ q ] ← [ not [ p ] ] ] ] kb! \
              [ a ] 1.0e-200 kb.tag [ b ] 1.0e-200 kb.tag";
    let prob = format!("{kb} \"prob\" kb.ring");
    assert_eq!(
        top(&format!("{prob} [ p ] kb.query")).display(),
        top("list").display()
    );
    assert_eq!(
        top(&format!("{prob} [ p ] kb.holds")).display(),
        top("false").display()
    );
    let ex = top(&format!("{prob} [ p ] kb.explain"));
    let m = ex.as_list().unwrap()[0].as_map().unwrap().clone();
    assert_eq!(m["status"].as_str().as_deref(), Some("unfounded"));
    assert_eq!(plain(&m["missing"]), "[]");
    // A computed `zero` is not tested inside `not`.
    assert_eq!(
        top(&format!("{prob} [ q ] kb.holds")).display(),
        top("false").display()
    );
    // With no ring, one answer, an empty MAP.
    assert_eq!(plain(&top(&format!("{kb} [ p ] kb.query"))), "[ {} ]");

    let kb = "[ [ r ] [ s ] [ [ v ] ← [ r ] [ r ] ] [ [ v ] ← [ s ] ] \
              [ [ w ] ← [ once [ v ] ] ] ] kb! \
              [ r ] 1.0e-200 kb.tag [ s ] 0.5 kb.tag \"prob\" kb.ring";
    assert_eq!(plain(&top(&format!("{kb} [ w ] kb.query"))), "[]");
    assert_eq!(tagged(&format!("{kb} [ v ] kb.query"), "-"), ["- f0.5"]);
}

const CUSTOM: &str = "dict :zero 0 set :one 100 set :and { math.min } set :or { math.max } set";

/// **Criterion 4**: a custom ring of min and max answers as `certainty`;
/// an erroring lambda is E72, an empty one E73; the stack is kept.
#[test]
fn a_custom_ring_answers_as_certainty() {
    let ring = format!("{CUSTOM} kb.ring");
    let kb = format!("{AB} [ a ] 3 kb.tag [ b ] 5 kb.tag {ring}");
    let mut i = interp();
    run_on(&mut i, &format!("42 {kb} [ p ] kb.query")).unwrap();
    let answers = i.pull().unwrap();
    assert_eq!(tagged_value(&answers), ["f5"]);
    assert_eq!(
        i.pull().map(|v| v.display()),
        Some(top("42").display()),
        "the stack is kept"
    );
    assert!(i.pull().is_none());
    let mut i = interp();
    run_on(&mut i, &format!("42 {kb} [ p ] kb.prove")).unwrap();
    let each = i.pull().unwrap();
    assert_eq!(tagged_value_in(&each), ["f3", "f5"]);

    let bad = |and: &str| {
        format!(
            "{AB} [ a ] 3 kb.tag dict :zero 0 set :one 100 set :and {and} set \
             :or {{ math.max }} set kb.ring [ p ] kb.query"
        )
    };
    let e = err(&bad("{ nosuchword }"));
    assert!(e.starts_with("KB.QUERY: ring and lambda returns: "), "{e}");
    assert_eq!(
        err(&bad("{ drop drop }")),
        "KB.QUERY: ring and lambda left nothing"
    );
}

fn tagged_value(list: &BundValue) -> Vec<String> {
    list.as_list()
        .unwrap()
        .iter()
        .map(|a| plain(&a.as_map().unwrap()["_tag"]))
        .collect()
}

fn tagged_value_in(list: &BundValue) -> Vec<String> {
    list.as_list()
        .unwrap()
        .iter()
        .map(|a| plain(&a.as_map().unwrap()["answer"].as_map().unwrap()["_tag"]))
        .collect()
}

/// `kb.clauses`, plain.
fn clauses(src: &str) -> String {
    plain(&top(&format!("{src} kb.clauses")))
}

/// `kb.tags`, plain.
fn tags(src: &str) -> String {
    plain(&top(&format!("{src} kb.tags")))
}

/// **Criterion 5**: tags follow variants.
#[test]
fn tags_follow_variants() {
    let kb = "kb.new [ [ p X ] ← [ q X ] ] 3 kb.tag [ [ p Y ] ← [ q Y ] ] 4 kb.tag";
    assert_eq!(tags(kb), "[ [ [ [ p X ] [ q X ] ] i4 ] ]");
    assert_eq!(clauses(kb), "[ [ [ p X ] [ q X ] ] ]");

    // A fact the literal holds is tagged where it stands.
    assert_eq!(
        clauses(&format!("{LEDGER} {MARTA} 5 kb.tag")),
        clauses(LEDGER)
    );
    assert_eq!(
        plain(&top(&format!("{LEDGER} {MARTA} 5 kb.tag {DUE}"))),
        plain(&top(&format!("{LEDGER} {DUE}")))
    );

    let base = "[ [ a 1 ] [ b 2 ] [ [ p X ] ← [ a X ] ] [ [ p X ] ← [ b X ] ] ] kb! \
                \"certainty\" kb.ring";
    // Asserted after its variant was tagged: tagged.
    let kb = format!("{base} [ c 3 ] 2 kb.tag [ [ p X ] ← [ c X ] ] kb.assert");
    let kb = format!("{kb} [ c 3 ] kb.assert");
    assert_eq!(
        tagged(&format!("{kb} [ c Z ] kb.prove"), "Z"),
        ["i3 i2", "i3 i2"]
    );
    // Retracting one copy leaves the other tagged.
    assert_eq!(
        tagged(&format!("{kb} [ c 3 ] kb.retract [ c Z ] kb.query"), "Z"),
        ["i3 i2"]
    );
    // Retracting both and re-asserting tags it again.
    assert_eq!(
        tagged(
            &format!(
                "{kb} [ c 3 ] kb.retract [ c 3 ] kb.retract [ c 3 ] kb.assert [ c Z ] kb.query"
            ),
            "Z"
        ),
        ["i3 i2"]
    );
    // A fact tagged `zero` fails, and its predicate is not E12.
    let prob = "[ [ a 1 ] [ b 2 ] ] kb! [ a 1 ] 0.0 kb.tag \"prob\" kb.ring";
    assert_eq!(plain(&top(&format!("{prob} [ a Z ] kb.query"))), "[]");
    // Under `prob`, `-0.0` is `zero`.
    let neg = "[ [ a 1 ] [ b 2 ] ] kb! [ a 1 ] -0.0 kb.tag \"prob\" kb.ring";
    assert_eq!(plain(&top(&format!("{neg} [ a Z ] kb.query"))), "[]");
    assert_eq!(tagged(&format!("{neg} [ b Z ] kb.query"), "Z"), ["i2 f1"]);

    // `kb.tags` answers the pairs, `[]` if none.
    assert_eq!(tags("kb.new"), "[]");
    assert_eq!(
        tags("[ [ a 1 ] ] kb! [ a 1 ] 0.5 kb.tag"),
        "[ [ [ a i1 ] f0.5 ] ]"
    );

    // A wrong-kind tag is E71.
    assert_eq!(
        err("[ [ a 1 ] ] kb! [ a 1 ] \"x\" kb.tag \"prob\" kb.ring [ a Z ] kb.query"),
        format!(
            "KB.QUERY: {} is not a prob tag, on {}",
            top("\"x\"").summary(super::term::SHOWN),
            top("[ a 1 ]").summary(super::term::SHOWN)
        )
    );
}

/// **Criterion 5**: `kb.saturate` of a tagged KB is E74, ring or not, and
/// still after every tag is `one`; with `contrary` alone, or `tags` `[]`, it
/// saturates.
#[test]
fn saturate_refuses_tags_and_rings() {
    let e74 = "KB.SATURATE: saturate: a ring or tags are set";
    let kb = "[ [ a 1 ] [ [ b X ] ← [ a X ] ] ] kb!";
    assert_eq!(err(&format!("{kb} [ a 1 ] 5 kb.tag kb.saturate")), e74);
    assert_eq!(
        err(&format!(
            "{kb} [ a 1 ] 5 kb.tag \"certainty\" kb.ring [ a 1 ] 1.0e400 kb.tag kb.saturate"
        )),
        e74
    );
    assert_eq!(err(&format!("{kb} \"prob\" kb.ring kb.saturate")), e74);
    let saturated = clauses(&format!("{kb} kb.saturate"));
    assert_eq!(
        clauses(&format!(
            "{kb} :_provenance dict :contrary [ [ \"a/1\" \"b/1\" ] ] set set kb.saturate"
        )),
        saturated
    );
    assert_eq!(
        clauses(&format!(
            "{kb} :_provenance dict :tags list set set kb.saturate"
        )),
        saturated
    );
}

/// **Criterion 6**: `kb.merge` keeps kb₂'s tags and contraries, kb₁'s tag
/// and ring win, and merging untagged KBs is unchanged.
#[test]
fn merge_carries_provenance() {
    let one = "[ [ a 1 ] ] kb!";
    let two = "[ [ a 1 ] [ b 2 ] ] kb! \
               :_provenance dict :contrary [ [ \"a/1\" \"b/1\" ] ] set set \
               [ b 2 ] 7 kb.tag [ a 1 ] 9 kb.tag";
    let merged = format!("{one} {two} kb.merge");
    assert_eq!(tags(&merged), "[ [ [ b i2 ] i7 ] [ [ a i1 ] i9 ] ]");
    let p = top(&format!("{merged} :_provenance get"));
    assert_eq!(plain(&p.as_map().unwrap()["contrary"]), "[ [ a/1 b/1 ] ]");
    assert!(!p.as_map().unwrap().contains_key("ring"), "kb₁ has no ring");

    // kb₁'s tag wins on a variant both hold, and kb₁'s ring is kept.
    let first = "[ [ a 1 ] ] kb! [ a 1 ] 3 kb.tag \"certainty\" kb.ring";
    let merged = format!("{first} {two} kb.merge");
    assert_eq!(tags(&merged), "[ [ [ a i1 ] i3 ] [ [ b i2 ] i7 ] ]");
    let p = top(&format!("{merged} :_provenance get"));
    assert_eq!(
        p.as_map().unwrap()["ring"].as_str().as_deref(),
        Some("certainty")
    );

    // Neither holds `_provenance`: the merge is today's.
    let plain_merge = top("[ [ a 1 ] ] kb! [ [ a 1 ] [ b 2 ] ] kb! kb.merge");
    assert!(!plain_merge.as_map().unwrap().contains_key("_provenance"));
    assert_eq!(
        clauses("[ [ a 1 ] ] kb! [ [ a 1 ] [ b 2 ] ] kb! kb.merge"),
        "[ [ a i1 ] [ a i1 ] [ b i2 ] ]"
    );

    // Under `prob`, a shared tagged fact counts twice: 1 − 0.75² = 0.4375.
    let l1 = format!("{LEDGER} {MARTA} 0.5 kb.tag {SALT} 0.5 kb.tag \"prob\" kb.ring");
    // kb₂ shares only marta's ship, so her due has two derivations.
    let l2 = format!("[ {MARTA} ] kb! {MARTA} 0.5 kb.tag");
    let both = format!("{l1} {l2} kb.merge [ due marta D ] kb.query");
    let got = tagged(&both, "D");
    assert_eq!(got, ["i140 f0.4375"]);
}

/// **Criterion 2**: the old words ignore the new state when no ring is set.
#[test]
fn old_words_ignore_the_new_state() {
    let own = |kb: &str| format!("{kb} :ring \"prob\" set :tags [ 1 ] set :contrary 7 set");
    let prov = |kb: &str| {
        format!(
            "{kb} :_provenance dict :tags [ [ [ ship marta salt 40 ] 0.5 ] ] set \
             :contrary [ [ \"ship/4\" \"rate/2\" ] ] set set"
        )
    };
    for kb in [
        LEDGER,
        "[ [ parent tom bob ] [ parent bob ann ] \
                [ [ grandparent X Z ] ← [ parent X Y ] [ parent Y Z ] ] ] kb!",
    ] {
        for ask in [
            "[ due S D ] kb.query",
            "[ due S D ] kb.once",
            "[ due heron D ] kb.holds",
            "[ due S D ] kb.prove",
            "[ grandparent A B ] kb.query",
            "[ grandparent A B ] kb.prove",
            "kb.clauses",
            "[ due heron D ] kb.explain",
        ] {
            if kb == LEDGER && ask.contains("grandparent") || kb != LEDGER && ask.contains("due") {
                continue;
            }
            let want = plain(&top(&format!("{kb} {ask}")));
            assert_eq!(plain(&top(&format!("{} {ask}", own(kb)))), want, "{ask}");
            assert_eq!(plain(&top(&format!("{} {ask}", prov(kb)))), want, "{ask}");
        }
    }
    let call = |kb: &str| plain(&top(&format!("{kb} :ship 4 kb.call")));
    let _ = call;
    let q = |kb: &str| {
        plain(&top(&format!(
            "query :kb {kb} set :goal [ due S D ] set :limit 1 set :lambda {{ dup drop }} set !"
        )))
    };
    assert_eq!(q(&own(LEDGER)), q(LEDGER));
    assert_eq!(q(&prov(LEDGER)), q(LEDGER));
    // `kb.saturate` on the first KB as on the plain one; E74 on the second.
    let sat = "[ [ a 1 ] [ [ b X ] ← [ a X ] ] ] kb!";
    assert_eq!(
        clauses(&format!("{} kb.saturate", own(sat))),
        clauses(&format!("{sat} kb.saturate"))
    );
    assert_eq!(
        err(&format!("{} kb.saturate", prov(sat))),
        "KB.SATURATE: saturate: a ring or tags are set"
    );
}

/// **Criterion 10**: E70–E74 and E02's three shapes, texts pinned.
#[test]
fn the_refusals_are_pinned() {
    let e70 = |v: &str| {
        format!(
            "ring must be boolean, prob, certainty, minplus, lineage or a MAP with zero, one, \
             and, or: {v}"
        )
    };
    let fuzzy = top("\"fuzzy\"").summary(super::term::SHOWN);
    assert_eq!(
        err("kb.new \"fuzzy\" kb.ring"),
        format!("KB.RING: {}", e70(&fuzzy))
    );
    assert_eq!(
        err("kb.new 7 kb.ring"),
        format!("KB.RING: {}", e70(&top("7").summary(super::term::SHOWN)))
    );
    assert_eq!(
        err("kb.new dict :zero 0 set kb.ring"),
        format!(
            "KB.RING: {}",
            e70(&top("dict :zero 0 set").summary(super::term::SHOWN))
        )
    );
    // A malformed `ring` entry met at query time.
    assert_eq!(
        err("[ [ a ] ] kb! :_provenance dict :ring \"fuzzy\" set set [ a ] kb.query"),
        format!("KB.QUERY: {}", e70(&fuzzy))
    );
    // E71: NaN, and INT 1 under `prob`.
    let e = err("[ [ a ] ] kb! [ a ] -1.0 math.sqrt kb.tag \"certainty\" kb.ring [ a ] kb.query");
    assert!(
        e.starts_with("KB.QUERY: ") && e.contains("is not a certainty tag, on "),
        "{e}"
    );
    let e = err("[ [ a ] ] kb! [ a ] 1 kb.tag \"prob\" kb.ring [ a ] kb.query");
    assert!(e.starts_with("KB.QUERY: 1 is not a prob tag, on "), "{e}");
    // E74's two texts.
    assert_eq!(
        err("[ [ t 1 ] ] kb! :t 1 kb.table \"prob\" kb.ring [ t X ] kb.query"),
        "KB.QUERY: t/1 is tabled, and a ring is set"
    );
    // E02's three shapes, from every reader.
    let shapes = [
        (":_provenance 7 set", "_provenance is not a MAP"),
        (
            ":_provenance dict :tags 7 set set",
            "_provenance tags is not a LIST of pairs",
        ),
        (
            ":_provenance dict :contrary [ 1 2 ] set set",
            "_provenance contrary is not a LIST of pairs",
        ),
    ];
    for (bad, text) in shapes {
        let kb = format!("[ [ a ] ] kb! {bad}");
        for (word, tail) in [
            ("KB.QUERY", "[ a ] kb.query"),
            ("KB.TAGS", "kb.tags"),
            ("KB.RING", "\"prob\" kb.ring"),
            ("KB.TAG", "[ a ] 0.5 kb.tag"),
            ("KB.MERGE", "kb.new kb.merge"),
            ("KB.EXPLAIN", "[ a ] kb.explain"),
            ("KB.SATURATE", "kb.saturate"),
        ] {
            assert_eq!(
                err(&format!("{kb} {tail}")),
                format!("{word}: malformed knowledge base: {text}"),
                "{tail}"
            );
        }
    }
}

/// **Criterion 10**, S5's per-word table: each new word's codes beyond
/// E70–E76.
#[test]
fn each_new_word_refuses_as_its_row_says() {
    // kb.ring: E00, E01.
    assert_eq!(
        err("\"prob\" kb.ring"),
        "Stack is too shallow for inline kb.ring"
    );
    assert_eq!(
        err("7 \"prob\" kb.ring"),
        "KB.RING: #2 parameter must be a knowledge base"
    );
    // kb.tag: E00, E01, E03, E04/E05, E06.
    assert_eq!(
        err("[ a ] 1 kb.tag"),
        "Stack is too shallow for inline kb.tag"
    );
    assert_eq!(
        err("7 [ a ] 1 kb.tag"),
        "KB.TAG: #3 parameter must be a knowledge base"
    );
    assert_eq!(
        err("kb.new [ true ] 1 kb.tag"),
        "KB.TAG: true/0 is reserved and cannot be defined"
    );
    assert_eq!(
        err("kb.new kb.new kb.assert"),
        err("kb.new kb.new 1 kb.tag").replace("KB.TAG", "KB.ASSERT")
    );
    assert_eq!(
        err("kb.new [ 7 ] kb.assert").replace("KB.ASSERT", "KB.TAG"),
        err("kb.new [ 7 ] 1 kb.tag")
    );
    // kb.tags: E00, E01.
    assert_eq!(err("kb.tags"), "Stack is too shallow for inline kb.tags");
    assert_eq!(
        err("7 kb.tags"),
        "KB.TAGS: #1 parameter must be a knowledge base"
    );
    // kb.explain: the asking words' codes, and E70–E74.
    assert_eq!(
        err("[ a ] kb.explain"),
        "Stack is too shallow for inline kb.explain"
    );
    assert_eq!(
        err("7 [ a ] kb.explain"),
        "KB.EXPLAIN: #2 parameter must be a knowledge base"
    );
    assert_eq!(
        err("kb.new nodata kb.explain"),
        "KB.EXPLAIN: the query has no goal"
    );
    assert_eq!(
        err("[ [ t 1 ] ] kb! :t 1 kb.table \"prob\" kb.ring [ t X ] kb.explain"),
        "KB.EXPLAIN: t/1 is tabled, and a ring is set"
    );
    let e = err("[ [ a ] ] kb! [ a ] 1 kb.tag \"prob\" kb.ring [ a ] kb.explain");
    assert!(e.starts_with("KB.EXPLAIN: 1 is not a prob tag"), "{e}");
}

/// `kb.ring` stores the operand; `"boolean"` removes it and `_provenance`
/// once empty, so the KB is the one it was.
#[test]
fn boolean_restores_the_kb() {
    let kb = top("kb.new \"prob\" kb.ring");
    let p = kb.as_map().unwrap()["_provenance"].clone();
    assert_eq!(p.as_map().unwrap()["ring"].dt(), STRING);
    assert_eq!(
        top("kb.new \"prob\" kb.ring \"boolean\" kb.ring").display(),
        top("kb.new").display()
    );
    let kept = top("kb.new [ a ] 1.0 kb.tag \"prob\" kb.ring \"boolean\" kb.ring");
    let p = kept.as_map().unwrap()["_provenance"]
        .as_map()
        .unwrap()
        .clone();
    assert!(!p.contains_key("ring") && p.contains_key("tags"));
}

/// **Criterion 11**: each `kb.*` form at `(1,1)` on the workbench, the
/// plain words' effects as S1's table lists, and `check` follows them.
#[test]
fn the_forms_and_effects_are_declared() {
    let i = interp();
    for form in ["kb.ring.", "kb.tag.", "kb.tags."] {
        let e = i
            .registry
            .effect_of(form)
            .unwrap_or_else(|| panic!("{form}"));
        assert_eq!(
            e.bench,
            bund2_api::Bench::Fixed {
                consumes: 1,
                produces: 1
            },
            "{form}"
        );
    }
    for (word, c, p) in [("kb.ring", 2, 1), ("kb.tag", 3, 1), ("kb.tags", 1, 1)] {
        let e = i.registry.effect_of(word).unwrap();
        assert_eq!((e.consumes, e.produces, e.opaque), (c, p, false), "{word}");
    }
    // The forms work: the KB from the workbench, the answer left there.
    let mut i = interp();
    run_on(
        &mut i,
        "7 kb.new . \"prob\" kb.ring. [ a ] 0.5 kb.tag. kb.tags.",
    )
    .unwrap();
    assert_eq!(i.pull().map(|v| v.display()), Some(top("7").display()));
    let stream =
        bund2_syntax::compile("kb.new \"prob\" kb.ring [ a ] 0.5 kb.tag kb.tags len").unwrap();
    let r = crate::check::check(&stream, &i.registry, 0);
    assert!(r.findings.is_empty() && r.abandoned == 0, "{r:?}");
}
