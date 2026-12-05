use std::io::{self, Write};

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, size};
use crossterm::{cursor::MoveTo, queue, terminal::{Clear, ClearType}};

use std::string;

fn main() -> io::Result<()> {
    // print terminal dimensions as a test
    let (cols, rows) = size()?;
    println!("Columns: {cols}, Rows: {rows}");

    //enter the raw terminal mode
    enable_raw_mode()?;

    //while user has not quit
    let mut stdout = io::stdout();

    //create mutable string as the text buffer (temp)
    let mut text = String::new();

    // main event loop for obtaining keyboard inputs
    let read_result = loop {
        match event::read() {
            Ok(Event::Key(key)) if key.is_press() => match key.code {
                KeyCode::Char('q') if key.modifiers == (KeyModifiers::CONTROL) => break Ok(()),
                //enter hit, so put in new line
                KeyCode::Enter => text.push('\n'),
                KeyCode::Char(ch) => text.push(ch),
                // pop char from string if backspace is hit
                KeyCode::Backspace => {
                    text.pop();
                }
                _ => continue,
            },
            Ok(_) => continue,
            Err(err) => break Err(err),
        }

        // this current redraw implementation has a flicker issue on character input
        let redraw = queue!(stdout, MoveTo(0,0), Clear(ClearType::All))
            .and_then(|()| write!(stdout, "{}", text.replace('\n', "\r\n")))
            .and_then(|()| stdout.flush());

        if let Err(err) = redraw {
            break Err(err);
        }
    };

    let restore_result = disable_raw_mode();
    read_result.and(restore_result)?;

    println!("Exited nnm");
    Ok(())
}
