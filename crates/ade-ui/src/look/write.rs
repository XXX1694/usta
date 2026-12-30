use ade_core::Density;

use super::file::Written as _;
use super::{Ink, Look};

const FORMAT: u32 = 1;

fn name_of(density: Density) -> &'static str {
    match density {
        Density::Tight => "tight",
        Density::Usual => "usual",
        Density::Roomy => "roomy",
    }
}

impl Ink {
    fn write(&self) -> String {
        let roles = [
            ("text", self.text),
            ("soft", self.soft),
            ("quiet", self.quiet),
            ("idle", self.idle),
            ("at_rest", self.at_rest),
            ("control", self.control),
            ("off", self.off),
        ];
        let roles = roles.map(|(role, color)| format!("{role} = {}", color.write()));
        format!("[ink]\n{}", roles.join("\n"))
    }
}

impl Look {
    fn write_the_fonts(&self) -> Option<String> {
        let fonts = [("ui", &self.fonts.words), ("mono", &self.fonts.code)];
        let fonts = fonts.into_iter().filter_map(|(role, font)| {
            let font = font.as_ref()?;
            Some(format!("{role} = {}", font.write()))
        });
        let fonts: Vec<String> = fonts.collect();
        (!fonts.is_empty()).then(|| format!("[font]\n{}", fonts.join("\n")))
    }

    pub fn written(&self, name: &str, density: Density) -> String {
        let base = if self.is_dark { "black" } else { "light" };
        let head = format!(
            "format = {FORMAT}\nname = {}\nbase = \"{base}\"",
            name.to_owned().write()
        );
        let groups = [
            self.ground.write(),
            self.line.write(),
            self.ink.write(),
            self.accent.write(),
            self.state.write(),
            self.diff.write(),
            self.code.write(),
            self.drawn.write(),
            self.agents.write(),
            self.sessions.write(),
            self.pills.write(),
            self.team.write(),
            self.terminal.write(),
            self.scroll.write(),
            self.device.write(),
            self.shares.write(),
            self.field.write(),
            self.glass.write(),
        ];
        let pace = format!("[pace]\ndensity = \"{}\"", name_of(density));
        let all = [head]
            .into_iter()
            .chain(groups)
            .chain(self.write_the_fonts());
        let all: Vec<String> = all.chain([pace]).collect();
        all.join("\n\n") + "\n"
    }
}

#[cfg(test)]
mod tests {
    use super::super::own::Own;
    use super::super::ready;
    use super::*;

    #[test]
    fn a_saved_theme_is_read_back_as_it_was() {
        for look in ready() {
            let text = look.written("Of \"mine\"", Density::Roomy);
            let own = Own::read("mine", &text).ok().unwrap();
            assert_eq!(own.name, "Of \"mine\"");
            assert_eq!((own.moved, own.density), (0, Some(Density::Roomy)));
            assert!(own.not_known.is_empty(), "{:?}", own.not_known);
            assert_eq!(own.look.is_dark, look.is_dark);
            assert_eq!(own.look.written(&own.name, Density::Roomy), text);
        }
    }
}
