use std::io::{self, Write};

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, size};

fn main() -> io::Result<()> {
    // print terminal dimensions as a test
    let (cols, rows) = size()?;
    println!("Columns: {cols}, Rows: {rows}");

    //enter the raw terminal mode
    enable_raw_mode()?;

    //while user has not quit
    let mut stdout = io::stdout();

    let read_result = loop {
        match event::read() {
            Ok(Event::Key(key)) if key.is_press() => match key.code {
                KeyCode::Char('q') if key.modifiers == (KeyModifiers::CONTROL) => break Ok(()),
                KeyCode::Char(ch) => {
                    if let Err(err) = write!(stdout, "{ch}").and_then(|()| stdout.flush()) {
                        break Err(err);
                    }
                }
                _ => {}
            },
            Ok(_) => {}
            Err(err) => break Err(err),
        }
    };

    let restore_result = disable_raw_mode();
    read_result.and(restore_result)?;

    println!("Exited nnm");
    Ok(())
}
