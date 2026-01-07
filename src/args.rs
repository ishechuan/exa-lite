//! 命令行参数解析模块
//!
//! 使用 `clap` 库解析命令行参数。
//!
//! ## 学习要点
//!
//! - `clap` 是 Rust 最流行的命令行参数解析库
//! - `#[derive(Parser)]` 自动从结构体生成参数解析代码
//! - `ArgAction` 定义参数的 action（store_true, action="store_true"）
//! - 使用 `value_name` 和 `help` 提供友好的帮助信息

use std::path::PathBuf;

use clap::{Parser, ValueEnum};

// 重新导出 Parser trait，以便在 main.rs 中使用 Args::parse()
// 注意：Args 结构体本身已经派生自 Parser，
// 所以 Args::parse() 会自动找到 Parser trait 的实现

use super::dir::ListOptions;

/// 文件类型过滤器
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum FileTypeFilter {
    /// 只显示文件
    File,
    /// 只显示目录
    Directory,
    /// 只显示符号链接
    Symlink,
}

/// 命令行参数结构
///
/// 使用 clap 的 derive 功能，从结构体定义自动生成参数解析。
///
/// ## 字段说明
///
/// - `path`: 目标路径，默认为当前目录 "."
/// - `all`: 显示隐藏文件（以 . 开头）
/// - `long`: 长格式显示（详细信息）
/// - `recursive`: 递归列出子目录
/// - `type_filter`: 按文件类型过滤
#[derive(Debug, Parser)]
#[command(name = "exa-lite")]
#[command(author = "exa-lite developers")]
#[command(version = "0.1.0")]
#[command(about = "A fast ls alternative written in Rust", long_about = None)]
pub struct Args {
    /// 目标路径（文件或目录）
    #[arg(value_name = "PATH", default_value = ".")]
    pub path: PathBuf,

    /// 显示所有文件，包括隐藏文件（以 . 开头）
    #[arg(short, long)]
    pub all: bool,

    /// 使用长格式显示详细信息
    #[arg(short, long)]
    pub long: bool,

    /// 递归列出子目录
    #[arg(short, long)]
    pub recursive: bool,

    /// 按类型过滤显示的文件
    #[arg(short, long, value_enum)]
    pub type_filter: Option<FileTypeFilter>,

    /// 不显示颜色输出
    #[arg(long)]
    pub no_color: bool,

    /// 显示文件大小（以字节为单位，不进行单位转换）
    #[arg(long)]
    pub size: bool,
}

impl Args {
    /// 将命令行参数转换为 ListOptions
    ///
    /// 从 Args 结构体中提取与目录列表相关的配置。
    ///
    /// ## 返回
    ///
    /// 配置好的 `ListOptions`
    pub fn to_list_options(&self) -> ListOptions {
        let mut options = ListOptions::new();

        options = options.all(self.all);

        if self.recursive {
            options = options.max_depth(None); // 无限制递归
        }

        options = options.long(self.long);

        options
    }

    /// 获取是否应该启用颜色
    ///
    /// 考虑命令行参数和环境变量。
    ///
    /// ## 返回
    ///
    /// 是否启用颜色
    pub fn should_use_color(&self) -> bool {
        // 命令行参数优先
        if self.no_color {
            return false;
        }

        // 检查环境变量
        !std::env::var("NO_COLOR").is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_default_args() {
        let args = Args::parse_from(["exa-lite"]);

        assert_eq!(args.path, PathBuf::from("."));
        assert!(!args.all);
        assert!(!args.long);
        assert!(!args.recursive);
        assert!(args.type_filter.is_none());
        assert!(!args.no_color);
    }

    #[test]
    fn test_parse_path() {
        let args = Args::parse_from(["exa-lite", "/tmp"]);

        assert_eq!(args.path, PathBuf::from("/tmp"));
    }

    #[test]
    fn test_parse_all_flag() {
        let args = Args::parse_from(["exa-lite", "-a"]);

        assert!(args.all);
    }

    #[test]
    fn test_parse_long_flag() {
        let args = Args::parse_from(["exa-lite", "-l"]);

        assert!(args.long);
    }

    #[test]
    fn test_parse_recursive_flag() {
        let args = Args::parse_from(["exa-lite", "-r"]);

        assert!(args.recursive);
    }

    #[test]
    fn test_parse_type_filter() {
        let args = Args::parse_from(["exa-lite", "--type-filter", "directory"]);

        assert!(matches!(args.type_filter, Some(FileTypeFilter::Directory)));
    }

    #[test]
    fn test_parse_no_color() {
        let args = Args::parse_from(["exa-lite", "--no-color"]);

        assert!(args.no_color);
    }

    #[test]
    fn test_to_list_options() {
        let args = Args::parse_from(["exa-lite", "-a", "-l"]);

        let options = args.to_list_options();

        assert!(options.all);
        assert!(options.long);
    }

    #[test]
    fn test_should_use_color() {
        // 测试默认情况
        let args = Args::parse_from(["exa-lite"]);
        assert!(args.should_use_color());

        // 测试 --no-color
        let args = Args::parse_from(["exa-lite", "--no-color"]);
        assert!(!args.should_use_color());

        // 测试 NO_COLOR 环境变量（需要 unsafe）
        unsafe {
            std::env::set_var("NO_COLOR", "1");
            let args = Args::parse_from(["exa-lite"]);
            assert!(!args.should_use_color());
            std::env::remove_var("NO_COLOR");
        }
    }

    #[test]
    fn test_multiple_flags() {
        let args = Args::parse_from(["exa-lite", "/tmp", "-a", "-l", "-r", "--no-color"]);

        assert_eq!(args.path, PathBuf::from("/tmp"));
        assert!(args.all);
        assert!(args.long);
        assert!(args.recursive);
        assert!(args.no_color);
    }
}
