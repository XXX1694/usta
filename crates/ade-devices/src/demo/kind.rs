#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DemoKind {
    pub platform: &'static str,
    pub model: &'static str,
    pub label: &'static str,
    pub loses_a_button_to_large_text: bool,
}

impl DemoKind {
    pub const HARBOR: Self = Self {
        platform: "ios",
        model: "iPhone 17 Pro",
        label: "Harbor phone",
        loses_a_button_to_large_text: false,
    };
    pub const IPHONE: Self = Self {
        label: "iPhone 17 Pro",
        ..Self::HARBOR
    };
    pub const PIXEL: Self = Self {
        platform: "android",
        model: "Pixel 9 Pro",
        label: "Pixel 9 Pro",
        loses_a_button_to_large_text: true,
    };
    pub const PAGE: Self = Self {
        platform: "web",
        model: "Web page",
        label: "Web page",
        loses_a_button_to_large_text: false,
    };
}
