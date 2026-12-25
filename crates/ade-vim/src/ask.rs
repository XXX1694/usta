#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scroll {
    Middle,
    Top,
    Bottom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Undo(usize),
    Redo(usize),
    Save,
    SaveAll,
    Close,
    CloseAnyway,
    SaveAndClose,
    Scroll(Scroll),
    Definition,
    GoBack,
    GoAhead,
    HideTheFound,
    Copy(String),
    Tell(News),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    NotFound(String),
    NotACommand(String),
    NotAPattern(String),
    Replaced { places: usize, lines: usize },
}
