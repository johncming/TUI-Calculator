use ratatui::{
    crossterm::event::{self, Event, KeyCode, MouseButton, MouseEvent, MouseEventKind},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    DefaultTerminal, Frame,
};
use std::io;

/// 按钮动作
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Digit(char),
    Operator(char),
    Equals,
    Clear,
    Backspace,
    ToggleSign,
    Decimal,
}

/// 计算器状态
pub struct Calculator {
    pub display: String,
    pub current: f64,
    pub operator: Option<char>,
    pub prev: Option<f64>,
    pub focus: (usize, usize),
    has_decimal: bool,
}

impl Calculator {
    pub fn new() -> Self {
        Self {
            display: "0".to_string(),
            current: 0.0,
            operator: None,
            prev: None,
            focus: (1, 0),
            has_decimal: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculator_initial_state() {
        let calc = Calculator::new();
        assert_eq!(calc.display, "0");
        assert_eq!(calc.current, 0.0);
        assert!(calc.operator.is_none());
        assert!(calc.prev.is_none());
        assert_eq!(calc.focus, (1, 0)); // 注意：初始焦点在 '7' 上
    }
}

fn main() {
    println!("Hello, world!");
}
