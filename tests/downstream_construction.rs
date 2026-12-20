//! Regression test for issue #113: response structs must be constructible
//! by downstream consumers.
//!
//! Files under `tests/` compile as a separate crate linking `datamaxi` as an
//! external dependency, so `#[non_exhaustive]` applies here exactly as it
//! would to a real downstream user -- the `..Default::default()` form below
//! fails to compile if it's present.
//!
//! Use only the functional-update form here, never an exhaustive struct
//! literal: the structs are generated, and an exhaustive literal breaks this
//! test (and the codegen sync PR) every time the backend adds a field.

use datamaxi::{CexAnnouncementsView, CexCandleView};

#[test]
fn response_structs_are_constructible_by_downstream_crates() {
    // Functional update syntax -- impossible while `#[non_exhaustive]` is present.
    let candle = CexCandleView {
        close: 1.5,
        timestamp: 1704067200,
        ..Default::default()
    };
    assert_eq!(candle.close, 1.5);

    let ann = CexAnnouncementsView {
        title: "t".into(),
        ..Default::default()
    };
    assert_eq!(ann.title, "t");
}
