//! UI 快照测试

use ratatui::{backend::TestBackend, Terminal};
use tui_calc::Calculator;

/// 将 Calculator 渲染为字符串（用于快照测试）
///
/// 注意：此函数需要在 Calculator 实现 render 方法后才能正常工作
/// 目前仅作为测试框架的占位符
#[allow(dead_code)]
fn render_to_string(calc: &Calculator) -> String {
    let backend = TestBackend::new(40, 20);
    let terminal = Terminal::new(backend).unwrap();
    // TODO: 在 Task 10 后取消注释
    // terminal.draw(|f| calc.render(f)).unwrap();
    // format!("{:?}", terminal.backend())

    // 临时：返回 display 内容作为占位符
    let _ = terminal; // 避免 unused 警告
    format!("Display: {}", calc.display)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_to_string_placeholder() {
        let calc = Calculator::new();
        let output = render_to_string(&calc);
        assert!(output.contains("Display: 0"));
    }
}
