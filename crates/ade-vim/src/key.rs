#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Letter(char),
    Ctrl(char),
    Esc,
    Enter,
    Back,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
}

impl Key {
    pub(crate) fn digit(self) -> Option<usize> {
        let Key::Letter(letter) = self else {
            return None;
        };
        letter.to_digit(10).and_then(|digit| digit.try_into().ok())
    }
}
