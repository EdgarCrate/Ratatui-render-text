use std::{error::Error, io};

use ratatui::{
    DefaultTerminal,
    crossterm::terminal::{disable_raw_mode, enable_raw_mode},
    layout::Rect,
    widgets::Paragraph,
};

fn main() -> Result<(), Box<dyn Error>> {
    enable_raw_mode()?;
    let my_strings = vec!["Hello", "World"];
    ratatui::run(|terminal| run_app(terminal, &my_strings))?;
    disable_raw_mode()?;
    Ok(())
}

fn run_app(terminal: &mut DefaultTerminal, list_of_words: &Vec<&str>) -> io::Result<()> {
    loop {
        terminal.draw(|f| {
            let paragraphs = list_of_words.iter().map(|word| {
                return Paragraph::new(*word);
            });
            for (i, p) in paragraphs.enumerate() {
                let area = Rect {
                    x: f.area().x,
                    y: f.area().y + i as u16,
                    width: f.area().width,
                    height: 1,
                };
                f.render_widget(p, area);
            }
        })?;
    }
}
