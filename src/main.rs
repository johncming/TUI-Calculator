//! TUI Calculator
//!
//! 基于 ratatui 的紧凑型按钮式计算器

use ratatui::crossterm::event::{self, EnableMouseCapture, DisableMouseCapture, Event};
use std::io;
use tui_calc::Calculator;

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let mut calc = Calculator::new();

    // 启用鼠标支持
    let _ = crossterm::execute!(
        std::io::stdout(),
        EnableMouseCapture
    );

    let res = run(&mut terminal, &mut calc);

    // 禁用鼠标支持
    let _ = crossterm::execute!(
        std::io::stdout(),
        DisableMouseCapture
    );

    ratatui::restore();
    res
}

fn run(terminal: &mut ratatui::DefaultTerminal, calc: &mut Calculator) -> io::Result<()> {
    loop {
        terminal.draw(|frame| {
            calc.render(frame);
        })?;

        match event::read()? {
            Event::Key(key) => {
                if !calc.handle_key_event(key.code) {
                    break Ok(());
                }
            }
            Event::Mouse(mouse) => {
                let area = terminal.get_frame().area();
                calc.handle_mouse_event(mouse, area);
            }
            _ => {}
        }
    }
}
