//! TUI Calculator library
//!
//! 基于 ratatui 的紧凑型按钮式计算器

// 这些导入将在后续 Task 中使用（UI 渲染）
#[allow(unused_imports)]
use ratatui::{
    crossterm::event::{self, Event, KeyCode, MouseButton, MouseEvent, MouseEventKind},
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    DefaultTerminal, Frame,
};
#[allow(unused_imports)]
use std::io;

/// 按钮网格布局
pub const BUTTONS: [[char; 4]; 5] = [
    ['C', '⌫', '±', '÷'],
    ['7', '8', '9', '×'],
    ['4', '5', '6', '-'],
    ['1', '2', '3', '+'],
    ['0', '.', '=', ' '],
];

/// 深色背景
pub const DARK_BG: Color = Color::Rgb(40, 44, 52);
/// 浅色背景
pub const LIGHT_BG: Color = Color::Rgb(60, 64, 72);
/// 显示屏背景
pub const DISPLAY_BG: Color = Color::Rgb(30, 34, 42);
/// 等号背景
pub const EQUALS_BG: Color = Color::Rgb(76, 175, 80);
/// 焦点边框色
pub const FOCUS_FG: Color = Color::Yellow;

/// 按钮位置到动作的映射
pub fn button_to_action(button: char) -> Option<Action> {
    match button {
        '0'..='9' => Some(Action::Digit(button)),
        '+' | '-' | '×' | '÷' => Some(Action::Operator(button)),
        '.' => Some(Action::Decimal),
        '=' => Some(Action::Equals),
        'C' => Some(Action::Clear),
        '⌫' => Some(Action::Backspace),
        '±' => Some(Action::ToggleSign),
        _ => None,
    }
}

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

    pub fn input_operator(&mut self, op: char) {
        if self.operator.is_some() {
            self.compute_internal();
        }
        self.prev = Some(self.current);
        self.operator = Some(op);
        self.current = 0.0;
        self.display = "0".to_string();
        self.has_decimal = false;
    }

    pub fn compute(&mut self) {
        if self.operator.is_some() && self.prev.is_some() {
            self.compute_internal();
            self.operator = None;
            self.prev = None;
        }
    }

    fn compute_internal(&mut self) {
        if let (Some(op), Some(prev)) = (self.operator, self.prev) {
            let result = match op {
                '+' => prev + self.current,
                '-' => prev - self.current,
                '×' | '*' => prev * self.current,
                '÷' | '/' => {
                    if self.current == 0.0 {
                        self.display = "Error".to_string();
                        self.current = 0.0;
                        self.operator = None;
                        self.prev = None;
                        self.has_decimal = false;
                        return;
                    }
                    prev / self.current
                }
                _ => self.current,
            };

            if result.fract() == 0.0 {
                self.display = format!("{}", result as i64);
            } else {
                self.display = format!("{}", result);
            }
            self.current = result;
            self.has_decimal = result.fract() != 0.0;
        }
    }

    pub fn clear(&mut self) {
        self.display = "0".to_string();
        self.current = 0.0;
        self.operator = None;
        self.prev = None;
        self.has_decimal = false;
    }

    pub fn backspace(&mut self) {
        if self.display.len() > 1 {
            self.display.pop();
            if !self.display.contains('.') {
                self.has_decimal = false;
            }
            self.current = self.display.parse().unwrap_or(0.0);
        } else {
            self.display = "0".to_string();
            self.current = 0.0;
            self.has_decimal = false;
        }
    }

    pub fn toggle_sign(&mut self) {
        if self.current != 0.0 {
            self.current = -self.current;
            if self.display.starts_with('-') {
                self.display.remove(0);
            } else {
                self.display.insert(0, '-');
            }
        }
    }

    pub fn handle_key_event(&mut self, key: KeyCode) -> bool {
        match key {
            KeyCode::Char(c @ '0'..='9') => {
                self.input_digit(c);
            }
            KeyCode::Char('.') => {
                self.input_decimal();
            }
            KeyCode::Char('+') => self.input_operator('+'),
            KeyCode::Char('-') => self.input_operator('-'),
            KeyCode::Char('*') => self.input_operator('×'),
            KeyCode::Char('/') => self.input_operator('÷'),
            KeyCode::Enter | KeyCode::Char('=') => {
                self.compute();
            }
            KeyCode::Char('c') | KeyCode::Char('C') => {
                self.clear();
            }
            KeyCode::Backspace => {
                self.backspace();
            }
            KeyCode::Esc => {
                return false;
            }
            KeyCode::Up => {
                if self.focus.0 > 0 {
                    self.focus.0 -= 1;
                }
            }
            KeyCode::Down => {
                if self.focus.0 < 4 {
                    self.focus.0 += 1;
                }
            }
            KeyCode::Left => {
                if self.focus.1 > 0 {
                    self.focus.1 -= 1;
                }
            }
            KeyCode::Right => {
                if self.focus.1 < 3 {
                    self.focus.1 += 1;
                }
            }
            _ => {}
        }
        true
    }

    pub fn handle_mouse_event(&mut self, mouse: MouseEvent, frame_area: Rect) {
        if mouse.kind != MouseEventKind::Down(MouseButton::Left) {
            return;
        }

        let button_width = 4 * 3 + 1;
        let button_height = 5 * 3 + 1;
        let display_height = 3u16;

        let start_x = (frame_area.width.saturating_sub(button_width)) / 2;
        let start_y = display_height + (frame_area.height.saturating_sub(display_height + button_height)) / 2;

        let col = mouse.column.saturating_sub(start_x) / 3;
        let row = mouse.row.saturating_sub(start_y) / 3;

        if row < 5 && col < 4 {
            let button = BUTTONS[row as usize][col as usize];
            if button != ' ' {
                self.focus = (row as usize, col as usize);
                if let Some(action) = button_to_action(button) {
                    self.execute_action(action);
                }
            }
        }
    }

    pub fn execute_action(&mut self, action: Action) {
        match action {
            Action::Digit(d) => self.input_digit(d),
            Action::Decimal => self.input_decimal(),
            Action::Operator(op) => self.input_operator(op),
            Action::Equals => self.compute(),
            Action::Clear => self.clear(),
            Action::Backspace => self.backspace(),
            Action::ToggleSign => self.toggle_sign(),
        }
    }
}

/// 为 Calculator 实现 ratatui Widget trait，支持渲染
impl ratatui::widgets::Widget for &Calculator {
    fn render(self, area: ratatui::layout::Rect, buf: &mut ratatui::buffer::Buffer) {
        use ratatui::widgets::{Block, Borders, Paragraph};

        // 渲染显示屏（最小实现，后续 Task 10 将完善）
        let display = Paragraph::new(self.display.as_str())
            .block(Block::default().borders(Borders::ALL).title("Calculator"));
        display.render(area, buf);
    }
}

impl Calculator {
    /// 渲染计算器到 Frame
    pub fn render(&self, frame: &mut Frame) {
        use ratatui::layout::{Constraint, Direction, Layout, Rect};

        let area = frame.area();

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(10)])
            .split(area);

        // 显示屏
        let display = Paragraph::new(format!("> {}", self.display))
            .style(Style::default().bg(DISPLAY_BG).fg(Color::White))
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(display, chunks[0]);

        // 按钮区域
        let button_width = 4 * 3 + 1;
        let button_height = 5 * 3 + 1;
        let start_x = (chunks[1].width.saturating_sub(button_width as u16)) / 2;
        let start_y = chunks[1].y + (chunks[1].height.saturating_sub(button_height as u16)) / 2;

        for (row_idx, row) in BUTTONS.iter().enumerate() {
            for (col_idx, &button) in row.iter().enumerate() {
                if button == ' ' {
                    continue;
                }

                let x = start_x + (col_idx as u16 * 3);
                let y = start_y + (row_idx as u16 * 3);

                let is_dark = (row_idx + col_idx) % 2 == 0;
                let bg = if button == '=' {
                    EQUALS_BG
                } else if is_dark {
                    DARK_BG
                } else {
                    LIGHT_BG
                };

                let is_focused = self.focus == (row_idx, col_idx);
                let border_style = if is_focused {
                    Style::default().fg(FOCUS_FG)
                } else {
                    Style::default()
                };

                let button_area = Rect::new(x, y, 3, 3);
                let btn = Paragraph::new(format!(" {} ", button))
                    .style(Style::default().bg(bg).fg(Color::White))
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(border_style),
                    );
                frame.render_widget(btn, button_area);
            }
        }
    }
}

impl Default for Calculator {
    fn default() -> Self {
        Self::new()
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

    #[test]
    fn test_addition() {
        let mut calc = Calculator::new();
        calc.input_digit('5');
        calc.input_operator('+');
        calc.input_digit('3');
        calc.compute();
        assert_eq!(calc.display, "8");
        assert!((calc.current - 8.0).abs() < 0.0001);
    }

    #[test]
    fn test_multiplication() {
        let mut calc = Calculator::new();
        calc.input_digit('6');
        calc.input_operator('×');
        calc.input_digit('7');
        calc.compute();
        assert_eq!(calc.display, "42");
        assert!((calc.current - 42.0).abs() < 0.0001);
    }

    #[test]
    fn test_division() {
        let mut calc = Calculator::new();
        calc.input_digit('1');
        calc.input_digit('0');
        calc.input_operator('÷');
        calc.input_digit('2');
        calc.compute();
        assert_eq!(calc.display, "5");
    }

    #[test]
    fn test_clear() {
        let mut calc = Calculator::new();
        calc.input_digit('5');
        calc.input_operator('+');
        calc.input_digit('3');
        calc.clear();
        assert_eq!(calc.display, "0");
        assert_eq!(calc.current, 0.0);
        assert!(calc.operator.is_none());
        assert!(calc.prev.is_none());
    }

    #[test]
    fn test_backspace() {
        let mut calc = Calculator::new();
        calc.input_digit('1');
        calc.input_digit('2');
        calc.input_digit('3');
        calc.backspace();
        assert_eq!(calc.display, "12");
    }

    #[test]
    fn test_backspace_to_zero() {
        let mut calc = Calculator::new();
        calc.input_digit('5');
        calc.backspace();
        assert_eq!(calc.display, "0");
    }

    #[test]
    fn test_toggle_sign() {
        let mut calc = Calculator::new();
        calc.input_digit('5');
        calc.toggle_sign();
        assert_eq!(calc.display, "-5");
        assert!((calc.current - (-5.0)).abs() < 0.0001);
        calc.toggle_sign();
        assert_eq!(calc.display, "5");
    }
}
