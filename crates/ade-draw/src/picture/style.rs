use roxmltree::Node;
use simplecss::{
    AttributeOperator, DeclarationTokenizer, PseudoClass, Rule, SelectorToken, SelectorTokenizer,
    StyleSheet,
};

pub(super) const HEAVIEST: usize = 16 * 1024;
pub(super) const COPIED: u64 = 100_000;
pub(super) const TRIED: u64 = 2_000_000;
const VEILS: [&str; 6] = [
    "opacity",
    "mask",
    "clip-path",
    "filter",
    "mix-blend-mode",
    "isolation",
];

pub(super) fn copied(text: &str) -> u64 {
    let count = |sign: char| text.matches(sign).count() as u64;
    let blocks = count('{') + 1;
    (count(',') + blocks).saturating_mul(count(';') + blocks)
}

pub(super) fn declared(style: &str) -> u64 {
    style.matches(';').count() as u64 + 1
}

pub(super) fn is_veil(name: &str) -> bool {
    VEILS.contains(&name)
}

pub(super) fn said(style: &str) -> impl Iterator<Item = (&str, &str)> {
    DeclarationTokenizer::from(style).map(|declared| (declared.name, declared.value))
}

fn ways(from: u64, take: u64) -> u64 {
    let mut ways = 1u64;
    for step in 0..take.min(from) {
        ways = ways.saturating_mul(from - step) / (step + 1);
    }
    ways
}

struct Element<'a, 'input>(Node<'a, 'input>);

impl simplecss::Element for Element<'_, '_> {
    fn parent_element(&self) -> Option<Self> {
        self.0.parent_element().map(Element)
    }

    fn prev_sibling_element(&self) -> Option<Self> {
        self.0.prev_sibling_element().map(Element)
    }

    fn has_local_name(&self, name: &str) -> bool {
        self.0.tag_name().name() == name
    }

    fn attribute_matches(&self, name: &str, operator: AttributeOperator<'_>) -> bool {
        let value = self.0.attribute(name);
        value.is_some_and(|value| operator.matches(value))
    }

    fn pseudo_class_matches(&self, class: PseudoClass<'_>) -> bool {
        matches!(class, PseudoClass::FirstChild) && self.0.prev_sibling_element().is_none()
    }
}

#[derive(Default)]
pub(super) struct Sheets<'a> {
    rules: Vec<Rule<'a>>,
}

impl<'a> Sheets<'a> {
    pub(super) fn read(texts: &[&'a str]) -> Self {
        let mut sheet = StyleSheet::new();
        for text in texts {
            sheet.parse_more(text);
        }
        Self { rules: sheet.rules }
    }

    pub(super) fn tried(&self, shapes: u64, deepest: u64) -> u64 {
        let mut tried = 0u64;
        for rule in &self.rules {
            let selector = rule.selector.to_string();
            let spaces = SelectorTokenizer::from(selector.as_str())
                .filter(|token| matches!(token, Ok(SelectorToken::DescendantCombinator)))
                .count() as u64;
            let ways = ways(deepest, spaces).saturating_mul(spaces + 1);
            let once = ways.saturating_add(rule.declarations.len() as u64);
            tried = tried.saturating_add(shapes.saturating_mul(once));
        }
        tried
    }

    pub(super) fn say_of(&self, node: Node<'_, '_>) -> impl Iterator<Item = (&'a str, &'a str)> {
        let fitting = self
            .rules
            .iter()
            .filter(move |rule| rule.selector.matches(&Element(node)));
        let declared = fitting.flat_map(|rule| rule.declarations.iter());
        declared.map(|declared| (declared.name, declared.value))
    }
}
