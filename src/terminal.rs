use crate::engine::Engine;

use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};

use std::io::{stdout, Write};
use std::time::Duration;

pub fn run() {
    let mut out = stdout();

    if terminal::enable_raw_mode().is_err() {
        return;
    }

    let _ = execute!(
        out,
        EnterAlternateScreen,
        cursor::Hide,
        Clear(ClearType::All)
    );

    let (width, height) = terminal::size().unwrap_or((80, 24));

    let mut engine = Engine::new(
        width as usize,
        height.saturating_sub(1) as usize,
    );

    loop {
        if event::poll(Duration::from_millis(1)).unwrap_or(false) {
            if let Ok(Event::Key(key)) = event::read() {
                if key.code == KeyCode::Char('q')
                    || key.code == KeyCode::Esc
                {
                    break;
                }
            }
        }

        let frame = engine.update(0.05);

        let _ = execute!(
            out,
            cursor::MoveTo(0, 0),
            SetForegroundColor(Color::Green)
        );

        for row in frame {
            let line: String = row
                .into_iter()
                .map(|cell| cell.map(|c| c.character).unwrap_or(' '))
                .collect();
            let _ = execute!(out, Print(line), Print("\r\n"));
        }

        let _ = execute!(out, ResetColor);
        let _ = out.flush();

        std::thread::sleep(Duration::from_millis(50));
    }

    let _ = execute!(
        out,
        ResetColor,
        cursor::Show,
        LeaveAlternateScreen
    );

    let _ = terminal::disable_raw_mode();
}