use std::io::{self, Write};

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, size};
use crossterm::{cursor::MoveTo, queue, terminal::{Clear, ClearType}};

pub struct GapBuffer<T> {
    buf: Vec<T>,
    gap_start: usize,
    gap_end: usize
}

impl<T:Default + Clone> GapBuffer<T> {
    //create GapBuffer with specified gap capacity/size
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1); // so cap = capacity OR 1 if its negative
        Self {
            buf: vec![T::default(); cap],
            gap_start: 0,
            gap_end: cap,
        }
    }

    //func for returning number of active elements not including gap
    pub fn len(&self) -> usize {
        self.buf.len() - (self.gap_end - self.gap_start)
    }

    // TO-DO insert function

    // TO-DO backspace function (maybe delete func too?)

    // TO-DO move curson function 

}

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
