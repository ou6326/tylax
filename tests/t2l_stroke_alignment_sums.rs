//! Typst lets `+` build a stroke (`1pt + red`), a 2D alignment
//! (`center + horizon`) and a relative length (`50% + 1pt`). MiniEval used to
//! reject these sums, and the error aborted evaluation for the whole
//! document. Typst's named colors were also undefined, with the same effect.

use tylax::{typst_to_latex_with_diagnostics, T2LOptions};

fn convert(source: &str) -> tylax::T2LConversionResult {
    typst_to_latex_with_diagnostics(source, &T2LOptions::default())
}

/// A `#let` + `#for` probe that only expands if evaluation did not abort.
const PROBE: &str = "#let twice(x) = [#x #x]\n#twice[ab] #for i in range(3) [i#i ]\n";

fn assert_evaluated(source: &str) {
    let result = convert(source);
    assert!(
        result.output.contains("ab ab") && result.output.contains("i0 i1 i2"),
        "evaluation aborted\nsource:\n{source}\noutput:\n{}\nwarnings: {:?}",
        result.output,
        result.warnings
    );
    for w in &result.warnings {
        assert!(
            !w.message.contains("cannot add") && !w.message.contains("undefined variable"),
            "unexpected warning {w:?} for\n{source}"
        );
    }
}

#[test]
fn length_plus_color_is_a_stroke() {
    for stroke in [
        "0.5pt + blue",
        "red + 1pt",
        "0.4pt + luma(120)",
        "1pt + rgb(\"#cfe3f5\")",
        "2pt + rgb(10, 20, 30)",
    ] {
        assert_evaluated(&format!(
            "#let s = {stroke}\n#box(stroke: {stroke}, inset: 2pt)[B]\n{PROBE}"
        ));
    }
}

#[test]
fn two_axis_alignments_add() {
    for align in [
        "center + horizon",
        "top + left",
        "right + bottom",
        "(start + top)",
    ] {
        assert_evaluated(&format!("#let a = {align}\n#align({align})[A]\n{PROBE}"));
    }
}

#[test]
fn same_axis_alignments_still_error_like_typst() {
    let result = convert("#let a = left + right\nx");
    assert!(
        result
            .warnings
            .iter()
            .any(|w| w.message.contains("two horizontal alignments")),
        "{:?}",
        result.warnings
    );
}

#[test]
fn ratio_plus_length_is_relative() {
    assert_evaluated(&format!(
        "#let w = 50% + 2pt\n#let v = 1em + 10%\n#block(width: w)[W]\n{PROBE}"
    ));
}

#[test]
fn named_colors_are_defined() {
    for color in [
        "black", "gray", "silver", "white", "navy", "blue", "aqua", "teal", "eastern", "purple",
        "fuchsia", "maroon", "red", "orange", "yellow", "olive", "green", "lime",
    ] {
        assert_evaluated(&format!(
            "#let c = {color}\n#text(fill: {color})[t]\n{PROBE}"
        ));
    }
}

#[test]
fn a_shadowed_color_name_is_the_user_value() {
    let result = convert("#let red = [crimson]\n#red\n");
    assert!(result.output.contains("crimson"), "{}", result.output);
}

#[test]
fn two_dimensional_align_picks_the_horizontal_environment() {
    for (align, env) in [
        ("center + horizon", "center"),
        ("left + bottom", "flushleft"),
        ("top + right", "flushright"),
        ("(end + top)", "flushright"),
        ("horizon", "flushleft"),
    ] {
        let output = convert(&format!("#align({align})[Body]\n")).output;
        assert!(
            output.contains(&format!("\\begin{{{env}}}")),
            "{align}: {output}"
        );
        let body = output
            .replace(&format!("\\begin{{{env}}}"), "")
            .replace(&format!("\\end{{{env}}}"), "");
        for word in ["horizon", "bottom", "top", "left", "right", "end", "start"] {
            assert!(!body.contains(word), "{align}: `{word}` leaked: {output}");
        }
    }
}
