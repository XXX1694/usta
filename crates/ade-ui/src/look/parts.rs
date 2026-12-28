use gpui_kit::Hsla;

use super::file::{Mistake, Source};

macro_rules! parts {
    ($($name:ident in $group:literal { $($role:ident $(as $key:literal)?: $kind:ty,)* })*) => {
        $(
            #[derive(Clone, Copy, Debug, Default, PartialEq)]
            pub struct $name {
                $(pub $role: $kind,)*
            }

            impl $name {
                pub(super) fn read(from: &mut Source, base: Option<&Self>) -> Result<Self, Mistake> {
                    Ok(Self {
                        $($role: from.value(
                            $group,
                            parts!(@key $role $($key)?),
                            base.map(|base| base.$role),
                        )?,)*
                    })
                }

                pub(super) fn write(&self) -> String {
                    use super::file::Written as _;
                    let mut lines = vec![format!("[{}]", $group)];
                    $(lines.push(format!(
                        "{} = {}",
                        parts!(@key $role $($key)?),
                        self.$role.write(),
                    ));)*
                    lines.join("\n")
                }

                #[cfg(test)]
                pub(super) fn colours(&self) -> Vec<(String, Hsla)> {
                    use super::file::Written as _;
                    let mut all = Vec::new();
                    $(all.extend(self.$role.colours().into_iter().map(|colour| {
                        (format!("{}.{}", $group, parts!(@key $role $($key)?)), colour)
                    }));)*
                    all
                }
            }
        )*
    };
    (@key $role:ident $key:literal) => { $key };
    (@key $role:ident) => { stringify!($role) };
}

parts! {
    Ground in "ground" {
        page: Hsla,
        inset: Hsla,
        card: Hsla,
        popover: Hsla,
        hover: Hsla,
        selected: Hsla,
        menu: Hsla,
        pressed: Hsla,
        scrim: Hsla,
    }
    Line in "line" {
        hair: Hsla,
        field: Hsla,
        switch: Hsla,
    }
    Accent in "accent" {
        agent: Hsla,
        agent_hover: Hsla,
        agent_pressed: Hsla,
        on_agent: Hsla,
        mark: Hsla,
        selection: Hsla,
        ring: f32,
    }
    State in "state" {
        waits: Hsla,
        waits_hover: Hsla,
        waits_pressed: Hsla,
        failed: Hsla,
        failed_hover: Hsla,
        failed_pressed: Hsla,
        passed: Hsla,
        passed_hover: Hsla,
        passed_pressed: Hsla,
    }
    Diff in "diff" {
        added: Hsla,
        removed: Hsla,
        added_word: Hsla,
        removed_word: Hsla,
    }
    Code in "code" {
        text: Hsla,
        keyword: Hsla,
        string: Hsla,
        number: Hsla,
        function: Hsla,
        kind as "type": Hsla,
        property: Hsla,
        tag: Hsla,
        comment: Hsla,
        operator: Hsla,
        added: Hsla,
        removed: Hsla,
    }
    Drawn in "drawn" {
        note: Hsla,
        edge: Hsla,
        series: [Hsla; 5],
    }
    Agents in "agents" {
        signs: [Hsla; 4],
    }
    Sessions in "sessions" {
        inks: [Hsla; 6],
    }
    Pills in "pills" {
        share: f32,
        waits: Hsla,
        failed: Hsla,
        passed: Hsla,
    }
    Team in "team" {
        works_share: f32,
        held: Hsla,
        done: Hsla,
        waited: Hsla,
        future: Hsla,
        wire: Hsla,
    }
    Terminal in "terminal" {
        ground: Hsla,
        text: Hsla,
        cursor: Hsla,
        least_contrast: f32,
        black: Hsla,
        white: Hsla,
        bright_black: Hsla,
        bright_white: Hsla,
        normal: [Hsla; 6],
        bright: [Hsla; 6],
    }
    Scroll in "scroll" {
        thumb: Hsla,
        thumb_hover: Hsla,
    }
    Device in "device" {
        bezel: Hsla,
        finger: Hsla,
        finger_edge: Hsla,
    }
    Shares in "shares" {
        offered: f32,
        grave: f32,
        grave_near: f32,
        back: f32,
    }
    Field in "field" {
        strength: f32,
        glow: f32,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ink {
    pub text: Hsla,
    pub soft: Hsla,
    pub quiet: Hsla,
    pub idle: Hsla,
    pub at_rest: Hsla,
    pub control: Hsla,
    pub off: Hsla,
}

#[cfg(test)]
impl Ink {
    pub(super) fn colours(&self) -> Vec<(String, Hsla)> {
        [
            ("ink.text", self.text),
            ("ink.soft", self.soft),
            ("ink.quiet", self.quiet),
            ("ink.idle", self.idle),
            ("ink.at_rest", self.at_rest),
            ("ink.control", self.control),
            ("ink.off", self.off),
        ]
        .map(|(name, color)| (name.to_owned(), color))
        .to_vec()
    }
}
