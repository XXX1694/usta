use std::collections::HashMap;

pub(crate) const PLAIN: char = '"';
const YANKED: char = '0';
const NOWHERE: char = '_';
const OF_THE_SYSTEM: [char; 2] = ['+', '*'];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Kept {
    pub(crate) text: String,
    pub(crate) is_lines: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Registers(HashMap<char, Kept>);

pub(crate) fn is_of_the_system(name: char) -> bool {
    OF_THE_SYSTEM.contains(&name)
}

impl Registers {
    pub(crate) fn takes(&mut self, name: Option<char>, kept: Kept, is_yanked: bool) {
        match name {
            Some(NOWHERE) => return,
            Some(name) if name.is_ascii_uppercase() => {
                let known = self.0.entry(name.to_ascii_lowercase()).or_default();
                if kept.is_lines && !known.is_lines && !known.text.is_empty() {
                    known.text.push('\n');
                }
                known.text.push_str(&kept.text);
                known.is_lines |= kept.is_lines;
                let whole = known.clone();
                self.0.insert(PLAIN, whole);
                return;
            }
            Some(name) => {
                self.0.insert(name, kept.clone());
            }
            None if is_yanked => {
                self.0.insert(YANKED, kept.clone());
            }
            None => {}
        }
        self.0.insert(PLAIN, kept);
    }

    pub(crate) fn gives(&self, name: Option<char>, of_the_system: Option<&str>) -> Option<Kept> {
        let name = name.unwrap_or(PLAIN).to_ascii_lowercase();
        if is_of_the_system(name) {
            let text = of_the_system?.to_owned();
            return Some(Kept {
                is_lines: text.ends_with('\n'),
                text,
            });
        }
        let kept = self.0.get(&name)?;
        (!kept.text.is_empty()).then(|| kept.clone())
    }
}
