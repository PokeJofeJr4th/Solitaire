pub struct Theme {
    pub reset: &'static str,
    pub select: &'static str,
    pub cursor: &'static str,
    pub red: &'static str,
    pub black: &'static str,
    pub card_top: &'static str,
    pub card_bottom: &'static str,
    pub card_left: &'static str,
    pub card_right: &'static str,
    pub gray: &'static str,
}

pub const DARK: Theme = Theme {
    black: "",
    red: "\x1b[31m",
    card_bottom: "╰──╯",
    card_left: "│",
    card_right: "│",
    card_top: "╭──╮",
    reset: "\x1b[0m",
    cursor: "\x1b[94m",
    select: "\x1b[90m",
    gray: "\x1b[90m",
};

pub const LIGHT: Theme = Theme {
    black: "\x1b[30;47m",
    card_bottom: "▝▀▀▘",
    card_left: "▐",
    card_right: "▌",
    card_top: "▗▄▄▖",
    red: "\x1b[31;47m",
    reset: "\x1b[40;97m",
    cursor: "\x1b[34m",
    select: "\x1b[90m",
    gray: "\x1b[90;47m",
};
