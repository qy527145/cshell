//! 终端交互：需要用户拍板的地方（结束占用进程、续传未完成的迁移）。
//!
//! 只在 stdin 与 stderr 都是终端时才发问 —— 被脚本调用、被管道喂数据时
//! 绝不能卡在一个没人看得见的提示上。非交互环境下一律返回 `None`，由调用方
//! 按「用户没同意」处理（或者用户事先给了 `--yes`）。

use std::io::{BufRead, IsTerminal, Write};

/// 当前是否能向用户发问。
pub fn interactive() -> bool {
    std::io::stdin().is_terminal() && std::io::stderr().is_terminal()
}

/// 让用户在几个单字母选项里挑一个。
///
/// `choices` 里每项是 `(字母, 说明)`；直接回车选 `default`。
/// 非交互环境、或读 stdin 失败（如 EOF）时返回 `None`。
pub fn choose(question: &str, choices: &[(char, &str)], default: char) -> Option<char> {
    if !interactive() {
        return None;
    }

    let menu: Vec<String> = choices
        .iter()
        .map(|(c, desc)| {
            if *c == default {
                format!("[{}] {}（默认）", c.to_ascii_uppercase(), desc)
            } else {
                format!("[{c}] {desc}")
            }
        })
        .collect();

    let stdin = std::io::stdin();
    loop {
        eprint!("{question}\n  {}\n> ", menu.join("   "));
        std::io::stderr().flush().ok();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) | Err(_) => return None,
            Ok(_) => {}
        }
        let answer = line.trim().to_lowercase();
        if answer.is_empty() {
            return Some(default);
        }
        let first = answer.chars().next().expect("刚判过非空");
        if let Some((c, _)) = choices.iter().find(|(c, _)| *c == first) {
            return Some(*c);
        }
        eprintln!("没看懂「{}」，请输入选项前面的字母。", line.trim());
    }
}

/// 是 / 否。
pub fn confirm(question: &str, default_yes: bool) -> Option<bool> {
    choose(
        question,
        &[('y', "是"), ('n', "否")],
        if default_yes { 'y' } else { 'n' },
    )
    .map(|c| c == 'y')
}
