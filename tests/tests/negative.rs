use uri_template_system_core::Template;
use uri_template_system_tests::{
    fixtures::{
        self,
        Expansion,
    },
    harnesses::{
        self,
        Harness,
    },
};

// =============================================================================
// Negative
// =============================================================================

// Known Gaps

// Cases from the official negative tests which do not fail yet.
//
// A prefix modifier is not applicable to a variable with a composite value
// (RFC6570 2.4.1). Whether a value is composite is only known when a template
// is expanded, and expansion has no error to report it with: that needs a new
// `ExpandError` variant, which is a breaking change and so waits for 0.2.
//
// A case listed here which starts to fail also fails the test, so that the list
// cannot outlive the gap.

const KNOWN_GAPS: [&str; 2] = ["{keys:1}", "{+keys:1}"];

// -----------------------------------------------------------------------------

// Tests

// Every case in the "official" negative tests (see ./expansion.rs) is a
// template which must fail, either when it is parsed or when it is expanded
// with the values given.

#[test]
fn uri_template_system() {
    let harness = harnesses::uri_template_system::Harness;

    for group in fixtures::negative_tests() {
        let name = format!("Negative Tests: {}", group.name);
        let values = harness.prepare(group.variables);

        for (i, case) in group.cases.iter().enumerate() {
            let template = case.template.as_str();

            assert!(
                matches!(case.expansion, Expansion::Failure),
                "{name} - {i}: Negative sets hold only failure cases.\nTemplate: \"{template}\""
            );

            let actual = Template::parse(template)
                .ok()
                .and_then(|parsed| parsed.expand(&values).ok());

            match (actual, KNOWN_GAPS.contains(&template)) {
                (None, false) | (Some(_), true) => {}
                (Some(actual), false) => panic!(
                    "{name} - {i}: Expected failure, but the template expanded to \
                     \"{actual}\".\nTemplate: \"{template}\"\nValues: {values:#?}"
                ),
                (None, true) => panic!(
                    "{name} - {i}: A known gap now fails as it should, so remove it from \
                     KNOWN_GAPS.\nTemplate: \"{template}\""
                ),
            }
        }
    }
}
