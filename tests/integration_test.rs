use sigmaos_true::run;
use pretty_assertions::assert_eq;

#[test]
fn always_succeeds() {
    assert_eq!(run(&[]), 0);
    assert_eq!(run(&["anything".into(), "--help".into()]), 0);
}
