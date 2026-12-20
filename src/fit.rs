//! How a video is laid out over a display that is a different shape: the four fit modes.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fit {
    Fill,
    Fit,
    Stretch,
    Center,
}

impl Fit {
    pub fn name(self) -> &'static str {
        match self {
            Fit::Fill => "fill",
            Fit::Fit => "fit",
            Fit::Stretch => "stretch",
            Fit::Center => "center",
        }
    }

    pub fn parse(s: &str) -> Option<Fit> {
        match s {
            "fill" => Some(Fit::Fill),
            "fit" => Some(Fit::Fit),
            "stretch" => Some(Fit::Stretch),
            "center" => Some(Fit::Center),
            _ => None,
        }
    }
}
