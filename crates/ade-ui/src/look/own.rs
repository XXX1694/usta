use ade_core::Density;
use ade_core::asked::revealed;

use super::file::{Mistake, Source};
use super::{Fonts, Look, accent, named, pairs, usual};

pub const MOST_BYTES: usize = 64 * 1024;
const MOST_LETTERS: usize = 40;
const FORMAT: f32 = 1.0;
const MARK: &str = "own:";

#[derive(Clone)]
pub struct Own {
    pub look: Look,
    pub name: String,
    pub moved: usize,
    pub density: Option<Density>,
    pub not_known: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    TooLarge,
    FromLater,
    Mistaken(Mistake),
    NoSuchBase(String),
    TakenAccent,
    NothingReads,
    Closed(String),
}

impl From<Mistake> for Refused {
    fn from(mistake: Mistake) -> Self {
        Refused::Mistaken(mistake)
    }
}

pub fn id_of(file: &str) -> String {
    format!("{MARK}{file}")
}

pub fn file_of(id: &str) -> Option<&str> {
    id.strip_prefix(MARK)
}

fn plain_name(written: &str) -> String {
    let shown = revealed(written.trim());
    shown.chars().take(MOST_LETTERS).collect()
}

fn density(from: &Source) -> Result<Option<Density>, Mistake> {
    let written = from.maybe::<String>("pace", "density")?;
    Ok(written.and_then(|written| match written.as_str() {
        "tight" => Some(Density::Tight),
        "usual" => Some(Density::Usual),
        "roomy" => Some(Density::Roomy),
        _ => None,
    }))
}

impl Own {
    pub fn read(file: &str, text: &str) -> Result<Self, Refused> {
        if text.len() > MOST_BYTES {
            return Err(Refused::TooLarge);
        }
        let from = &mut Source::parse(text)?;
        if from.head_if_there::<f32>("format")?.unwrap_or(FORMAT) > FORMAT {
            return Err(Refused::FromLater);
        }
        let name = plain_name(&from.head::<String>("name")?);
        let base = match from.head_if_there::<String>("base")? {
            Some(base) => named(&base).ok_or_else(|| Refused::NoSuchBase(plain_name(&base)))?,
            None => usual(),
        };
        let mut look = Look::read_as(id_of(file), base.is_dark, from, Some(base))?;
        let agent = from.maybe("accent", "agent")?;
        let mark = from.maybe::<gpui_kit::Hsla>("accent", "mark")?;
        if let Some(agent) = agent.filter(|_| mark.is_none()) {
            look = accent::dyed(&look, agent).ok_or(Refused::TakenAccent)?;
        }
        let moved = pairs::mended(&mut look).ok_or(Refused::NothingReads)?;
        look.highlighter = crate::code::highlighter(look.code);
        look.fonts = Fonts {
            words: look.fonts.words.as_deref().map(plain_name),
            code: look.fonts.code.as_deref().map(plain_name),
        };
        Ok(Self {
            density: density(from)?,
            not_known: from.nobody_asked_for(),
            look,
            name,
            moved,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::file::Wrong;
    use super::super::shade::reads_on;
    use super::*;

    const KESH: &str = "format = 1\nname = \"Кеш\"\nbase = \"light\"\n\n[accent]\n\
                        agent = \"#0a6b8f\"\n\n[font]\nui = \"Inter\"\n\n[pace]\n\
                        density = \"tight\"\n";

    fn refused(text: &str) -> Refused {
        Own::read("kesh", text).err().unwrap()
    }

    #[test]
    fn what_a_file_does_not_say_comes_from_its_base() {
        let own = Own::read("kesh", KESH).ok().unwrap();
        let base = named("light").unwrap();
        assert_eq!(
            (own.name.as_str(), own.look.id.as_str()),
            ("Кеш", "own:kesh")
        );
        assert_eq!(file_of(&own.look.id), Some("kesh"));
        assert_eq!(own.look.ground, base.ground);
        assert_ne!(own.look.accent.agent, base.accent.agent);
        assert_eq!(own.look.fonts.words.as_deref(), Some("Inter"));
        assert_eq!((own.density, own.moved), (Some(Density::Tight), 0));
        assert!(own.not_known.is_empty(), "{:?}", own.not_known);
    }

    #[test]
    fn a_broken_file_is_refused_with_its_reason() {
        let line = |refused: Refused| match refused {
            Refused::Mistaken(mistake) => mistake.line,
            other => panic!("{other:?}"),
        };
        assert_eq!(
            line(refused("name = \"x\"\n[ground]\npage = \"#12345\"\n")),
            Some(3)
        );
        assert_eq!(line(refused("name = \"x\"\n[ground\n")), Some(2));
        assert_eq!(line(refused("")), None);
        assert!(matches!(
            refused("base = \"light\"\n"),
            Refused::Mistaken(Mistake {
                wrong: Wrong::Missing(_),
                ..
            })
        ));
        assert_eq!(refused("format = 2\nname = \"x\"\n"), Refused::FromLater);
        let base = refused("name = \"x\"\nbase = \"neon\"\n");
        assert_eq!(base, Refused::NoSuchBase("neon".to_owned()));
        let amber = "name = \"x\"\n[accent]\nagent = \"#f7b53c\"\n";
        assert_eq!(refused(amber), Refused::TakenAccent);
        assert_eq!(refused(&" ".repeat(MOST_BYTES + 1)), Refused::TooLarge);
        let grounds = "name = \"x\"\n[ground]\npage = \"#000000\"\ncard = \"#ffffff\"\n";
        assert_eq!(refused(grounds), Refused::NothingReads);
    }

    #[test]
    fn an_ink_that_does_not_read_is_moved_until_it_does() {
        let text = "name = \"x\"\n[ink]\nquiet = \"#303030\"\n[code]\nstring = \"#113311\"\n";
        let own = Own::read("x", text).ok().unwrap();
        assert_eq!(
            own.moved, 3,
            "quiet, the idle that is mixed from it, a string"
        );
        let places = pairs::everywhere(&own.look);
        assert!(reads_on(own.look.ink.quiet, &places, pairs::TEXT));
        assert_eq!(own.look.ground, usual().ground);
    }

    #[test]
    fn whatever_colours_a_file_names_its_text_reads_or_it_is_refused() {
        let mut seed = 7_u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed >> 8
        };
        let mut worn = 0;
        for (base, floor) in [("black", 0), ("light", 0xd0), ("dala", 0)].repeat(150) {
            let page = [next(), next(), next()].map(|part| floor + part % 0x30);
            let [text, quiet, agent] = [next(), next(), next()];
            let file = format!(
                "name = \"x\"\nbase = \"{base}\"\n[ground]\npage = \"#{:02x}{:02x}{:02x}\"\n\
                 [ink]\ntext = \"#{text:06x}\"\nquiet = \"#{quiet:06x}\"\n\
                 [accent]\nagent = \"#{agent:06x}\"\n",
                page[0], page[1], page[2],
            );
            match Own::read("x", &file) {
                Ok(own) => {
                    let places = pairs::everywhere(&own.look);
                    let Look { ink, accent, .. } = &own.look;
                    for color in [ink.text, ink.quiet, accent.agent] {
                        assert!(reads_on(color, &places, pairs::TEXT), "{file}");
                    }
                    worn += 1;
                }
                Err(Refused::NothingReads | Refused::TakenAccent) => {}
                Err(other) => panic!("{other:?}\n{file}"),
            }
        }
        assert!(worn > 150, "{worn} of 450");
    }

    #[test]
    fn a_key_nobody_knows_is_named_and_left_alone() {
        let text = "name = \"x\"\nauthor = \"y\"\n[ground]\nglow = \"#ffffff\"\n";
        let own = Own::read("x", text).ok().unwrap();
        assert_eq!(own.not_known, ["author", "ground.glow"]);
    }

    #[test]
    fn a_ready_look_has_nothing_to_mend() {
        for look in super::super::ready() {
            let mut same = look.clone();
            assert_eq!(pairs::mended(&mut same), Some(0), "{}", look.id);
        }
    }
}
