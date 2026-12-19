<div align="center">

```
__        ___            ____               _
\ \      / / |__  _   _ / ___|_ __ __ _ ___| |__
 \ \ /\ / /| '_ \| | | | |   | '__/ _` / __| '_ \
  \ V  V / | | | | |_| | |___| | | (_| \__ \ | | |
   \_/\_/  |_| |_|\__, |\____|_|  \__,_|___/_| |_|
                  |___/
```

### 电脑为什么崩溃？

WhyCrash 读取 Windows 事件日志和崩溃转储，用通俗的语言解释蓝屏、意外关机、死机和程序崩溃，并给出清晰的解决步骤。

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · **简体中文**

[![CI](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml/badge.svg)](https://github.com/hhasanguclu/whycrash/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/hhasanguclu/whycrash)](https://github.com/hhasanguclu/whycrash/releases/latest) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](../LICENSE)

**[下载 Windows 版](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [网站](https://hhasanguclu.github.io/whycrash/?lang=zh)

<img src="../assets/en-overview.svg" alt="WhyCrash" width="900">

</div>

## 它能发现什么

- **读懂蓝屏.** 每个停止代码（例如 VIDEO_TDR_FAILURE 或 IRQL_NOT_LESS_OR_EQUAL）都会用通俗的话解释，并给出可能原因和解决办法。
- **意外关机与死机.** 区分停电和被长按电源键关闭的死机，并指出常见原因。
- **显卡驱动问题.** 把显卡驱动重置、图形相关蓝屏和游戏崩溃归为同一个发现，并指出厂商：NVIDIA、AMD 或 Intel。
- **反复出现的程序崩溃.** 按程序和出错模块归类崩溃，并发现多个程序在同一处崩溃的情况，这是系统级问题的信号。
- **提前发现硬件隐患.** 在硬件错误（WHEA）和磁盘错误演变成崩溃或文件丢失之前就把它们显示出来。
- **可分享的报告.** 保存或复制一份整洁的文本报告，发给朋友、论坛或维修店。脚本可使用 JSON 输出。

## 工作原理

1. **下载并运行.** 下载 whycrash.exe 并双击运行，或在 Windows Terminal 中运行。无需安装。
2. **只读取，从不修改.** WhyCrash 读取“系统”和“应用程序”事件日志以及崩溃转储文件头。它不修改任何内容，也不发送任何数据。
3. **查看发现.** 最严重的问题排在最前面。打开一项即可看到发生了什么、可能原因以及带编号的解决步骤。

## 下载

下载适用于 64 位 Windows 10 或 11 的最新 whycrash.exe。 **[whycrash.exe](https://github.com/hhasanguclu/whycrash/releases/latest/download/whycrash.exe)** · [全部版本](https://github.com/hhasanguclu/whycrash/releases)

> Windows SmartScreen 可能会对未签名的新程序发出警告。点击“更多信息”，然后点击“仍要运行”。源代码完全公开，每个版本都由 GitHub Actions 构建。

## 用法

```bat
whycrash                          :: 打开交互界面
whycrash --demo                   :: 使用示例数据试用
whycrash report --days 90 --lang tr  :: 输出最近 90 天的报告（土耳其语）
whycrash report --json --out r.json
whycrash --ascii --no-color       :: JSON 供脚本使用，纯 ASCII 适合旧控制台
```

## 按键

| | |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> · <kbd>j</kbd> <kbd>k</kbd> | 在列表中移动 |
| <kbd>Enter</kbd> | 打开详情 |
| <kbd>Tab</kbd> · <kbd>1</kbd> <kbd>2</kbd> <kbd>3</kbd> | 切换页面 |
| <kbd>P</kbd> | 时间段：7、30、90、365 天 |
| <kbd>←</kbd> <kbd>→</kbd> · <kbd>F</kbd> | 筛选事件 |
| <kbd>/</kbd> | 搜索 |
| <kbd>E</kbd> · <kbd>C</kbd> | 保存或复制报告 |
| <kbd>L</kbd> | 语言 |
| <kbd>?</kbd> · <kbd>Q</kbd> | 帮助 · 退出 |

## 截图

<table><tr><td><img src="../assets/en-events.svg" alt="事件"></td><td><img src="../assets/en-detail.svg" alt="详情"></td></tr></table>

## 读取哪些内容

- **系统日志：**蓝屏（Kernel-Power 41、BugCheck 1001）、意外关机、显卡驱动重置（4101）、硬件错误（WHEA-Logger）、磁盘和文件系统错误。
- **应用程序日志：**程序崩溃（1000）、.NET 崩溃（1026）和无响应的程序（1002）。
- **崩溃转储：**只读取 `C:\Windows\Minidump` 中文件的文件头（停止代码和参数）。读取它们需要管理员权限；其他功能无需管理员权限。

## 隐私

WhyCrash 完全离线运行。它从不联网、从不修改系统，也从不收集数据。只有按下 E 时才会保存报告。

## 常见问题

<details><summary><b>运行它安全吗？</b></summary>

安全。WhyCrash 只读取日志。它不会安装驱动、修改设置、清理注册表，也不会联网。

</details>

<details><summary><b>需要管理员权限吗？</b></summary>

不需要。没有管理员权限也能读取事件日志。以管理员身份运行时，还能读取崩溃转储文件以获得更多细节。

</details>

<details><summary><b>它会修好我的电脑吗？</b></summary>

它会一步步告诉你哪里出了问题以及该怎么做。每一项更改都由你决定。

</details>

<details><summary><b>支持哪些语言？</b></summary>

English、Türkçe、Deutsch、Español、Français、Português、Русский 和 简体中文。WhyCrash 默认使用 Windows 的语言；按 L 可切换。

</details>

<details><summary><b>窗口显示错乱怎么办？</b></summary>

建议使用 Windows Terminal。在旧控制台或字体下，请使用 --ascii 启动。

</details>

## 从源代码构建

需要 [Rust](https://rustup.rs) 1.88 或更新版本。

```sh
git clone https://github.com/hhasanguclu/whycrash
cd whycrash
cargo test
cargo run --release -- --demo
```

测试和演示可在任何系统上运行；读取真实日志需要 Windows。 `cargo install --git https://github.com/hhasanguclu/whycrash`

## 帮助翻译

所有文本都按语言保存在 [`locales/`](../locales) 中，每种语言一个文件。复制 `en.toml`，翻译其中的值，把语言加入 `src/i18n.rs` 的 `LANGS`，然后运行 `cargo test`：测试会检查每个键和占位符是否齐全。

## 许可证

MIT。见 [LICENSE](../LICENSE)。

<sub>WhyCrash 是独立项目，与 Microsoft 无关。</sub>
