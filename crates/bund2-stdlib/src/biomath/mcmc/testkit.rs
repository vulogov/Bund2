//! Chains and options as the `mcmc.` diagnostics' tests build them.

use bund2_api::Vm as _;
use bund2_value::BundValue;

use crate::biomath::testkit::run;

/// One chain, a LIST of columns, as Bund holds it: a LIST of numbers for
/// one variable, else a MATRIX of draws by rows.
pub(crate) fn bund_chain(cols: &[Vec<f64>]) -> BundValue {
    let num = |x: &f64| format!("{x:?}");
    let src = if cols.len() == 1 {
        let xs: Vec<String> = cols[0].iter().map(num).collect();
        format!("[ {} ]", xs.join(" "))
    } else {
        let rows: Vec<String> = (0..cols[0].len())
            .map(|r| {
                let cells: Vec<String> = cols.iter().map(|c| num(&c[r])).collect();
                format!("[ {} ]", cells.join(" "))
            })
            .collect();
        format!("[ {} ] matrix", rows.join(" "))
    };
    run(&src).unwrap().pull().unwrap()
}

/// One chain as itself; several as a LIST of them.
pub(crate) fn operand(chains: &[Vec<Vec<f64>>]) -> BundValue {
    if chains.len() == 1 {
        bund_chain(&chains[0])
    } else {
        held(chains)
    }
}

/// A LIST of chains, even of one.
pub(crate) fn held(chains: &[Vec<Vec<f64>>]) -> BundValue {
    BundValue::list(chains.iter().map(|c| bund_chain(c)).collect())
}

/// An options MAP of one key.
pub(crate) fn opts(key: &str, v: BundValue) -> BundValue {
    BundValue::map([(key.to_string(), v)].into_iter().collect())
}

/// `{}`.
pub(crate) fn empty() -> BundValue {
    BundValue::map(std::collections::BTreeMap::new())
}

/// The value Bund source leaves on top.
pub(crate) fn of(src: &str) -> BundValue {
    run(src).unwrap().pull().unwrap()
}

pub(crate) fn bits(xs: &[f64]) -> Vec<u64> {
    xs.iter().map(|x| x.to_bits()).collect()
}

/// A case's chains from a fixture: `{prefix}.dims` [chains, draws,
/// variables] and `{prefix}.chain{c}` by columns.
pub(crate) fn fixture_chains(text: &str, prefix: &str) -> Vec<Vec<Vec<f64>>> {
    use crate::biomath::testkit::fixture;
    let dims = fixture(text, &format!("{prefix}.dims"));
    let (c, n, k) = (dims[0] as usize, dims[1] as usize, dims[2] as usize);
    (1..=c)
        .map(|i| {
            let cells = fixture(text, &format!("{prefix}.chain{i}"));
            assert_eq!(cells.len(), n * k, "{prefix} chain {i}");
            cells.chunks(n).map(<[f64]>::to_vec).collect()
        })
        .collect()
}
