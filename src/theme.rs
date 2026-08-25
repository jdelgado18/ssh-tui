use ratatui::style::Color;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    #[default]
    TokioNight,
    Monokai,
    Dracula,
    CatppuccinMocha,
    GruvboxDark,
    Nord,
    SolarizedDark,
    OneDark,
    #[serde(rename = "github-dark")]
    GitHubDark,
    TokioStorm,
    Purple,
}

pub struct Palette {
    pub background: Color,
    pub foreground: Color,
    pub border: Color,
    pub header: Color,
    pub selected_background: Color,
    pub selected_foreground: Color,
    pub muted: Color,
    pub error: Color,
}

impl Theme {
    pub const ALL: [Self; 11] = [
        Self::TokioNight,
        Self::Monokai,
        Self::Dracula,
        Self::CatppuccinMocha,
        Self::GruvboxDark,
        Self::Nord,
        Self::SolarizedDark,
        Self::OneDark,
        Self::GitHubDark,
        Self::TokioStorm,
        Self::Purple,
    ];

    pub fn next(self) -> Self {
        let index = Self::ALL
            .iter()
            .position(|theme| *theme == self)
            .unwrap_or_default();
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    pub fn previous(self) -> Self {
        let index = Self::ALL
            .iter()
            .position(|theme| *theme == self)
            .unwrap_or_default();
        Self::ALL[index.checked_sub(1).unwrap_or(Self::ALL.len() - 1)]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::TokioNight => "Tokio Night",
            Self::Monokai => "Monokai",
            Self::Dracula => "Dracula",
            Self::CatppuccinMocha => "Catppuccin Mocha",
            Self::GruvboxDark => "Gruvbox Dark",
            Self::Nord => "Nord",
            Self::SolarizedDark => "Solarized Dark",
            Self::OneDark => "One Dark",
            Self::GitHubDark => "GitHub Dark",
            Self::TokioStorm => "Tokio Storm",
            Self::Purple => "Purple",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Self::TokioNight => Palette {
                background: Color::Rgb(26, 27, 38),
                foreground: Color::Rgb(169, 177, 214),
                border: Color::Rgb(122, 162, 247),
                header: Color::Rgb(187, 154, 247),
                selected_background: Color::Rgb(122, 162, 247),
                selected_foreground: Color::Rgb(26, 27, 38),
                muted: Color::Rgb(86, 95, 137),
                error: Color::Rgb(247, 118, 142),
            },
            Self::Monokai => Palette {
                background: Color::Rgb(39, 40, 34),
                foreground: Color::Rgb(248, 248, 242),
                border: Color::Rgb(102, 217, 239),
                header: Color::Rgb(174, 129, 255),
                selected_background: Color::Rgb(249, 38, 114),
                selected_foreground: Color::Rgb(248, 248, 242),
                muted: Color::Rgb(117, 113, 94),
                error: Color::Rgb(249, 38, 114),
            },
            Self::Dracula => Palette {
                background: Color::Rgb(40, 42, 54),
                foreground: Color::Rgb(248, 248, 242),
                border: Color::Rgb(139, 233, 253),
                header: Color::Rgb(189, 147, 249),
                selected_background: Color::Rgb(189, 147, 249),
                selected_foreground: Color::Rgb(40, 42, 54),
                muted: Color::Rgb(98, 114, 164),
                error: Color::Rgb(255, 85, 85),
            },
            Self::CatppuccinMocha => Palette {
                background: Color::Rgb(30, 30, 46),
                foreground: Color::Rgb(205, 214, 244),
                border: Color::Rgb(137, 180, 250),
                header: Color::Rgb(203, 166, 247),
                selected_background: Color::Rgb(137, 180, 250),
                selected_foreground: Color::Rgb(30, 30, 46),
                muted: Color::Rgb(108, 112, 134),
                error: Color::Rgb(243, 139, 168),
            },
            Self::GruvboxDark => Palette {
                background: Color::Rgb(40, 40, 40),
                foreground: Color::Rgb(235, 219, 178),
                border: Color::Rgb(131, 165, 152),
                header: Color::Rgb(250, 189, 47),
                selected_background: Color::Rgb(184, 187, 38),
                selected_foreground: Color::Rgb(40, 40, 40),
                muted: Color::Rgb(146, 131, 116),
                error: Color::Rgb(251, 73, 52),
            },
            Self::Nord => Palette {
                background: Color::Rgb(46, 52, 64),
                foreground: Color::Rgb(216, 222, 233),
                border: Color::Rgb(136, 192, 208),
                header: Color::Rgb(129, 161, 193),
                selected_background: Color::Rgb(136, 192, 208),
                selected_foreground: Color::Rgb(46, 52, 64),
                muted: Color::Rgb(76, 86, 106),
                error: Color::Rgb(191, 97, 106),
            },
            Self::SolarizedDark => Palette {
                background: Color::Rgb(0, 43, 54),
                foreground: Color::Rgb(131, 148, 150),
                border: Color::Rgb(38, 139, 210),
                header: Color::Rgb(181, 137, 0),
                selected_background: Color::Rgb(38, 139, 210),
                selected_foreground: Color::Rgb(0, 43, 54),
                muted: Color::Rgb(88, 110, 117),
                error: Color::Rgb(220, 50, 47),
            },
            Self::OneDark => Palette {
                background: Color::Rgb(40, 44, 52),
                foreground: Color::Rgb(171, 178, 191),
                border: Color::Rgb(97, 175, 239),
                header: Color::Rgb(198, 120, 221),
                selected_background: Color::Rgb(97, 175, 239),
                selected_foreground: Color::Rgb(40, 44, 52),
                muted: Color::Rgb(92, 99, 112),
                error: Color::Rgb(224, 108, 117),
            },
            Self::GitHubDark => Palette {
                background: Color::Rgb(13, 17, 23),
                foreground: Color::Rgb(201, 209, 217),
                border: Color::Rgb(88, 166, 255),
                header: Color::Rgb(88, 166, 255),
                selected_background: Color::Rgb(31, 111, 235),
                selected_foreground: Color::Rgb(255, 255, 255),
                muted: Color::Rgb(139, 148, 158),
                error: Color::Rgb(248, 81, 73),
            },
            Self::TokioStorm => Palette {
                background: Color::Rgb(36, 40, 59),
                foreground: Color::Rgb(192, 202, 245),
                border: Color::Rgb(122, 162, 247),
                header: Color::Rgb(187, 154, 247),
                selected_background: Color::Rgb(122, 162, 247),
                selected_foreground: Color::Rgb(36, 40, 59),
                muted: Color::Rgb(86, 95, 137),
                error: Color::Rgb(247, 118, 142),
            },
            Self::Purple => Palette {
                background: Color::Rgb(31, 24, 43),
                foreground: Color::Rgb(231, 219, 255),
                border: Color::Rgb(168, 85, 247),
                header: Color::Rgb(216, 180, 254),
                selected_background: Color::Rgb(126, 34, 206),
                selected_foreground: Color::Rgb(255, 255, 255),
                muted: Color::Rgb(147, 110, 181),
                error: Color::Rgb(244, 114, 182),
            },
        }
    }
}
