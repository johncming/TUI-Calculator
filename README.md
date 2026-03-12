# TUI Calculator

基于 [ratatui](https://github.com/ratatui-org/ratatui) 的紧凑型按钮式计算器。

## 截图

```
┌─────────────────────────────────┐
│                              42 │  ← 显示区
├─────────────────────────────────┤
│  C   ⌫   ±   ÷  │
│  7   8   9   ×  │
│  4   5   6   -  │              ← 按钮区
│  1   2   3   +  │
│  0   .   =      │
└─────────────────────────────────┘
```

## 特性

- 🖱️ **鼠标支持** — 点击按钮操作
- ⌨️ **键盘支持** — 数字键、运算符、方向键导航
- 📐 **紧凑布局** — 最小仅需 6 行高度
- 🎨 **棋盘配色** — 深浅交替的按钮背景

## 安装

```bash
git clone https://github.com/yourname/tui-calc.git
cd tui-calc
cargo build --release
```

## 使用

```bash
cargo run --release
```

### 快捷键

| 按键 | 功能 |
|------|------|
| `0-9` | 输入数字 |
| `+ - * /` | 运算符 |
| `Enter` / `=` | 计算 |
| `C` | 清除 |
| `Backspace` | 删除 |
| `↑ ↓ ← →` | 移动焦点 |
| `Esc` | 退出 |

### 鼠标

点击对应按钮即可操作。

## 技术栈

- [Rust](https://www.rust-lang.org/) — 系统编程语言
- [ratatui](https://github.com/ratatui-org/ratatui) — 终端 UI 框架
- [crossterm](https://github.com/crossterm-rs/crossterm) — 跨平台终端库

## License

MIT
