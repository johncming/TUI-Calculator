//! UI 快照测试

use ratatui::{backend::TestBackend, Terminal};
use tui_calc::Calculator;

/// 将 Calculator 渲染为字符串（用于快照测试）
fn render_to_string(calc: &Calculator) -> String {
    let backend = TestBackend::new(40, 20);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| calc.render(f)).unwrap();
    format!("{:?}", terminal.backend())
}

#[test]
fn test_initial_ui() {
    let calc = Calculator::new();
    let output = render_to_string(&calc);
    insta::assert_snapshot!(output);
}

#[test]
fn test_after_input_number() {
    let mut calc = Calculator::new();
    calc.input_digit('1');
    calc.input_digit('2');
    calc.input_digit('3');
    let output = render_to_string(&calc);
    insta::assert_snapshot!(output);
}

#[test]
fn test_focus_navigation() {
    let mut calc = Calculator::new();
    calc.focus = (2, 1); // 焦点在 '5' 上
    let output = render_to_string(&calc);
    insta::assert_snapshot!(output);
}

#[test]
fn test_after_calculation() {
    let mut calc = Calculator::new();
    calc.input_digit('4');
    calc.input_digit('2');
    let output = render_to_string(&calc);
    insta::assert_snapshot!(output);
}
