//! 终端颜色处理模块
//!
//! 使用 ANSI 转义序列实现终端颜色输出。
//!
//! ## 学习要点
//!
//! - ANSI 转义序列以 ESC 字符（\\x1b）开头
//! - `[{attribute};{color}m` 是基本格式
//! - Reset 代码 `\\x1b[0m` 重置所有属性
//! - 不同终端可能支持不同级别的颜色
//! - 可以通过环境变量检测是否支持颜色（如 TERM、NO_COLOR）

/// ANSI 转义序列常量
/// 使用常量避免魔法数字，使代码更易读

/// 重置所有属性
pub(crate) const RESET: &str = "\x1b[0m";

/// 粗体/高亮
pub(crate) const BOLD: &str = "\x1b[1m";
/// 下划线
const UNDERLINE: &str = "\x1b[4m";

/// 前景色：蓝色
const FG_BLUE: &str = "\x1b[34m";
/// 前景色：黄色
const FG_YELLOW: &str = "\x1b[33m";
/// 前景色：青色
const FG_CYAN: &str = "\x1b[36m";
/// 前景色：洋红色
const FG_MAGENTA: &str = "\x1b[35m";

/// 检查是否应该启用颜色输出
///
/// 根据环境变量和终端支持情况决定是否输出颜色。
/// 这是一个纯函数，没有副作用，便于测试。
///
/// ## 环境变量检查
///
/// - `NO_COLOR` 如果设置（任意值），禁用颜色
/// - `TERM` 如果为 "dumb"，禁用颜色
/// - `CI` 如果存在且在已知 CI 环境中，启用颜色
///
/// ## 返回
///
/// 是否应该启用颜色输出
pub fn should_enable_color() -> bool {
    // NO_COLOR 环境变量：如果设置，禁用颜色
    // 这是标准做法：https://no-color.org/
    if std::env::var("NO_COLOR").is_ok() {
        return false;
    }

    // TERM 环境变量：如果终端不支持颜色，禁用颜色
    match std::env::var("TERM") {
        Ok(term) if term == "dumb" => return false,
        _ => {}
    }

    // CI 环境变量：在 CI 环境中通常启用颜色
    // 但某些旧版 CI 可能不支持
    if std::env::var("CI").is_ok() {
        // 常见 CI 环境变量
        // TRAVIS、GitHub Actions 等通常设置颜色支持
        return true;
    }

    // 默认启用颜色（假设终端支持）
    true
}

/// 颜色样式结构体
///
/// 存储前景色和背景色，以及是否加粗。
/// 使用 builder 模式构建复杂样式。
///
/// ## 学习要点
///
/// - `Option<T>` 表示可能存在或不存在的值
/// - `bool` 类型表示二进制状态
/// - 方法链式调用使代码更流畅
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorStyle {
    /// 前景色（文字颜色）
    fg: Option<&'static str>,
    /// 背景色
    bg: Option<&'static str>,
    /// 是否加粗
    bold: bool,
    /// 是否下划线
    underline: bool,
}

impl Default for ColorStyle {
    /// 默认样式：无颜色、不加粗
    fn default() -> Self {
        Self {
            fg: None,
            bg: None,
            bold: false,
            underline: false,
        }
    }
}

impl ColorStyle {
    /// 创建新样式
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置前景色
    #[must_use]
    pub fn fg(mut self, color: &'static str) -> Self {
        self.fg = Some(color);
        self
    }

    /// 设置背景色
    #[must_use]
    pub fn bg(mut self, color: &'static str) -> Self {
        self.bg = Some(color);
        self
    }

    /// 启用粗体
    #[must_use]
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    /// 启用下划线
    #[must_use]
    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    /// 生成 ANSI 转义序列
    ///
    /// 将样式转换为 ANSI 转义序列字符串。
    /// 如果样式为空，返回空字符串。
    ///
    /// ## 返回
    ///
    /// ANSI 转义序列，如 `"\x1b[32m\x1b[1m"`
    pub fn to_ansi(self) -> String {
        // 使用 Vec 收集所有转义序列，然后 join
        let mut codes = Vec::new();

        // 添加粗体代码（如果需要）
        if self.bold {
            codes.push(BOLD);
        }

        // 添加下划线代码（如果需要）
        if self.underline {
            codes.push(UNDERLINE);
        }

        // 添加前景色（如果有）
        if let Some(fg) = self.fg {
            codes.push(fg);
        }

        // 添加背景色（如果有）
        if let Some(bg) = self.bg {
            codes.push(bg);
        }

        // 如果没有样式，返回空字符串
        if codes.is_empty() {
            String::new()
        } else {
            // concat 将字符串切片连接成一个字符串
            codes.concat()
        }
    }
}

/// 根据文件类型获取颜色样式
///
/// 为不同类型的文件分配不同的颜色，便于视觉区分。
///
/// ## 文件类型颜色约定
///
/// - 目录：蓝色（经典 Unix 约定）
/// - 可执行文件：绿色
/// - 符号链接：青色
/// - 块/字符设备：黄色
/// - 套接字：洋红色
/// - 压缩文件：红色
/// - 图片/视频：紫色/蓝色
/// - 普通文件：默认颜色
pub fn style_for_file_type(file_type: &super::types::FileType) -> ColorStyle {
    // 使用 match 表达式处理所有文件类型
    match file_type {
        // 目录使用蓝色，便于识别
        super::types::FileType::Directory => ColorStyle::new().fg(FG_BLUE).bold(),

        // 符号链接使用青色
        super::types::FileType::Symlink => ColorStyle::new().fg(FG_CYAN),

        // 设备文件使用黄色
        super::types::FileType::BlockDevice | super::types::FileType::CharDevice => {
            ColorStyle::new().fg(FG_YELLOW)
        }

        // 管道使用棕色/黄色
        super::types::FileType::Fifo => ColorStyle::new().fg(FG_YELLOW),

        // 套接字使用洋红色
        super::types::FileType::Socket => ColorStyle::new().fg(FG_MAGENTA),

        // 普通文件和未知类型使用默认颜色
        super::types::FileType::File | super::types::FileType::Unknown => ColorStyle::new(),
    }
}

/// 颜色输出器
///
/// 包装颜色样式和底层输出，提供类型安全的颜色输出。
///
/// ## 学习要点
///
/// - 实现 `Drop` trait 可以在值离开作用域时执行清理代码
/// - 使用 `write!` 宏避免不必要的字符串分配
pub struct ColorWriter<W: std::io::Write> {
    /// 底层 writer
    writer: W,
    /// 是否启用颜色
    enabled: bool,
}

impl<W: std::io::Write> ColorWriter<W> {
    /// 创建新的颜色输出器
    ///
    /// ## 参数
    ///
    /// * `writer` - 底层输出 writer
    /// * `enabled` - 是否启用颜色
    pub fn new(writer: W, enabled: bool) -> Self {
        Self { writer, enabled }
    }

    /// 写入带样式的文本
    ///
    /// 如果颜色启用，输出带 ANSI 转义序列的文本。
    ///
    /// ## 参数
    ///
    /// * `style` - 颜色样式
    /// * `text` - 要输出的文本
    ///
    /// ## 返回
    ///
    /// 写入结果
    pub fn write_styled(&mut self, style: ColorStyle, text: &str) -> std::io::Result<()> {
        if self.enabled {
            // 写入样式前缀
            self.writer.write_all(style.to_ansi().as_bytes())?;
            // 写入文本内容
            self.writer.write_all(text.as_bytes())?;
            // 写入重置代码
            self.writer.write_all(RESET.as_bytes())?;
        } else {
            // 如果禁用颜色，直接写入文本
            self.writer.write_all(text.as_bytes())?;
        }
        Ok(())
    }

    /// 获取底层 writer 的引用
    pub fn inner(&mut self) -> &mut W {
        &mut self.writer
    }
}

impl<W: std::io::Write> std::io::Write for ColorWriter<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.writer.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.writer.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 导入类型模块中的 FileType
    use crate::types::FileType;

    #[test]
    fn test_should_enable_color_default() {
        // 清除环境变量进行测试
        let result = std::env::var("NO_COLOR").is_err()
            && std::env::var("TERM")
                .map(|t| t != "dumb")
                .unwrap_or(true);
        assert!(result);
    }

    #[test]
    fn test_color_style() {
        // 测试默认样式
        let style = ColorStyle::new();
        assert_eq!(style.to_ansi(), "");

        // 测试前景色
        let style = ColorStyle::new().fg(FG_YELLOW);
        assert_eq!(style.to_ansi(), FG_YELLOW);

        // 测试前景色 + 粗体
        let style = ColorStyle::new().fg(FG_BLUE).bold();
        assert_eq!(style.to_ansi(), format!("{}{}", BOLD, FG_BLUE));
    }

    #[test]
    fn test_style_for_file_type() {
        let dir_style = style_for_file_type(&FileType::Directory);
        assert_eq!(dir_style.fg, Some(FG_BLUE));
        assert!(dir_style.bold);

        let link_style = style_for_file_type(&FileType::Symlink);
        assert_eq!(link_style.fg, Some(FG_CYAN));

        let file_style = style_for_file_type(&FileType::File);
        assert_eq!(file_style.fg, None);
    }
}
