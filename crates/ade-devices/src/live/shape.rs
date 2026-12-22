#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    Plain,
    Notch,
    Island,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bezel {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SideButton {
    pub name: String,
    pub edge: Edge,
    pub from: f32,
    pub length: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub screen: (f32, f32),
    pub corner: f32,
    pub front: Front,
    pub bezel: Bezel,
    pub outer_corner: f32,
    pub buttons: Vec<SideButton>,
}
