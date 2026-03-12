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

    pub fn input_digit(&mut self, digit: char) {
        let digit_value = digit.to_digit(10).unwrap() as f64;
        if self.display == "0" && !self.has_decimal {
            self.display = digit.to_string();
            self.current = digit_value;
        } else if self.has_decimal {
            self.display.push(digit);
            let decimal_places = self.display.len() - self.display.find('.').unwrap() - 1;
            let multiplier = 10_f64.powi(-(decimal_places as i32));
            self.current += digit_value * multiplier;
        } else {
            self.display.push(digit);
            self.current = self.current * 10.0 + digit_value;
        }
    }

    pub fn input_decimal(&mut self) {
        if !self.has_decimal {
            self.display.push('.');
            self.has_decimal = true;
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

    #[test]
    fn test_input_digit() {
        let mut calc = Calculator::new();
        calc.input_digit('5');
        assert_eq!(calc.display, "5");
        assert_eq!(calc.current, 5.0);
        assert_eq!(calc.focus, (1, 0)); // 焦点不变

        calc.input_digit('3');
        assert_eq!(calc.display, "53");
        assert_eq!(calc.current, 53.0);
    }

    #[test]
    fn test_input_decimal() {
        let mut calc = Calculator::new();
        calc.input_digit('5');
        calc.input_decimal();
        calc.input_digit('3');
        assert_eq!(calc.display, "5.3");
        assert!((calc.current - 5.3).abs() < 0.0001);
    }

    #[test]
    fn test_input_decimal_only_once() {
        let mut calc = Calculator::new();
        calc.input_digit('5');
        calc.input_decimal();
        calc.input_decimal(); // 第二次应该无效
        calc.input_digit('3');
        assert_eq!(calc.display, "5.3"); // 不是 "5..3"
    }
}

fn main() {
    println!("Hello, world!");
}
