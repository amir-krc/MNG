//! The design checks and the offscreen preview.

use nullui::{Environment, Size};
use nullui::{Host, Node, Rule, View, button, column, lint, preview, title};

struct Bad;

impl View for Bad {
    fn body(&self) -> Node<Self> {
        column([
            title("TODO"),
            button("One", |_: &mut Self| {}),
            button("Two 🚀", |_: &mut Self| {}),
        ])
    }
}

fn phone() -> Environment {
    Environment {
        size: Size {
            width: 360.0,
            height: 640.0,
        },
        scale: 1.0,
        ..Environment::default()
    }
}

#[test]
fn reports_slop_and_competing_buttons() {
    let rules: Vec<_> = lint(&mut Host::new(Bad), &phone())
        .into_iter()
        .map(|issue| issue.rule)
        .collect();
    assert!(rules.contains(&Rule::PlaceholderCopy));
    assert!(rules.contains(&Rule::Emoji));
    assert!(rules.contains(&Rule::CompetingButtons));
    assert!(!rules.contains(&Rule::LowContrast));
}

#[test]
fn writes_a_png() {
    let path = std::env::temp_dir().join("nullui-preview-test.png");
    preview(&mut Host::new(Bad), &phone(), &path).expect("needs a GPU adapter");
    let file = std::fs::read(path).expect("written");
    assert_eq!(&file[1..4], b"PNG");
}
