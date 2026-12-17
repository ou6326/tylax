//! A `#import` of a Typst package (`@preview/...`) has nothing the converter
//! can load. It must neither abort macro evaluation for the whole document
//! nor leak the package spec and imported names into the LaTeX body.

use tylax::{typst_to_latex_with_diagnostics, typst_to_latex_with_options, T2LOptions};

const IMPORT_FORMS: [&str; 4] = [
    "#import \"@preview/faithful-acmart:0.2.0\": *",
    "#import \"@preview/algorithmic:1.0.7\": algorithm, algorithmic as alg",
    "#import \"@preview/algorithmic:1.0.7\"",
    "#import \"@preview/cetz:0.3.4\" as cz",
];

fn assert_no_import_leak(source: &str, output: &str) {
    for needle in [
        "@preview",
        "preview",
        "faithful-acmart",
        "algorithmic",
        "cetz",
        "import",
    ] {
        assert!(
            !output.contains(needle),
            "`{needle}` leaked into output\nsource:\n{source}\noutput:\n{output}"
        );
    }
}

#[test]
fn package_import_does_not_abort_evaluation() {
    for import in IMPORT_FORMS {
        let source = format!(
            "{import}\n#let twice(x) = [#x #x]\nHello #twice[ab]. #for i in range(3) [i#i ]\n"
        );
        let result = typst_to_latex_with_diagnostics(&source, &T2LOptions::default());
        assert_no_import_leak(&source, &result.output);
        assert!(
            result.output.contains("ab ab"),
            "#let after the import was not expanded:\n{}",
            result.output
        );
        assert!(
            result.output.contains("i0 i1 i2"),
            "#for after the import was not evaluated:\n{}",
            result.output
        );
        assert!(
            result
                .warnings
                .iter()
                .any(|w| w.message.contains("package import") && w.message.contains("@preview/")),
            "expected a warning naming the skipped package import, got {:?}",
            result.warnings
        );
    }
}

#[test]
fn package_import_is_dropped_without_evaluation() {
    for import in IMPORT_FORMS {
        let source = format!("{import}\nHello $x$.\n");
        let output = typst_to_latex_with_options(&source, &T2LOptions::default());
        assert_no_import_leak(&source, &output);
        assert!(output.contains("Hello $x$."), "body lost:\n{output}");
    }
}

#[test]
fn local_import_is_dropped_without_evaluation() {
    let source = "#import \"defs.typ\": thm, lemma\nHello.\n";
    let output = typst_to_latex_with_options(source, &T2LOptions::default());
    assert!(!output.contains("defs.typ"), "{output}");
    assert!(!output.contains("lemma"), "{output}");
    assert!(output.contains("Hello."), "{output}");
}
