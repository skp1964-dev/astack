use std::env;
use std::io::IsTerminal;

use anstyle::{AnsiColor, Color, Effects, Style};

const BOLD: Style = Style::new().bold();
const GREEN: Style = Style::new()
    .fg_color(Some(Color::Ansi(AnsiColor::Green)))
    .bold();
const YELLOW: Style = Style::new()
    .fg_color(Some(Color::Ansi(AnsiColor::Yellow)))
    .bold();
const RED: Style = Style::new()
    .fg_color(Some(Color::Ansi(AnsiColor::Red)))
    .bold();
const DIM: Style = Style::new().effects(Effects::DIMMED);

pub struct Ui {
    color: bool,
}

impl Ui {
    pub fn new(no_color: bool) -> Self {
        let color =
            !no_color && env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal();
        Self { color }
    }

    fn paint(&self, text: &str, style: Style) -> String {
        if self.color {
            format!("{style}{text}{style:#}")
        } else {
            text.to_string()
        }
    }

    pub fn heading(&self, text: &str) -> String {
        self.paint(text, BOLD)
    }

    pub fn ok(&self, text: &str) -> String {
        self.paint(text, GREEN)
    }

    pub fn warn(&self, text: &str) -> String {
        self.paint(text, YELLOW)
    }

    pub fn error(&self, text: &str) -> String {
        self.paint(text, RED)
    }

    pub fn dim(&self, text: &str) -> String {
        self.paint(text, DIM)
    }
}
