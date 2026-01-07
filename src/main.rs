//! exa-lite: 一个极速的 ls 替代品
//!
//! 本程序列出目录文件，显示权限、大小，并根据文件类型输出带颜色的图标。
//!
//! ## 项目架构
//!
//! 本项目采用模块化设计，将不同功能分离到独立模块中：
//!
//! - `args` - 命令行参数解析
//! - `color` - 终端颜色处理
//! - `dir` - 目录读取和遍历
//! - `error` - 错误类型定义
//! - `metadata` - 文件元数据处理
//! - `permissions` - 权限格式化
//! - `size` - 大小格式化
//! - `types` - 文件类型定义
//!
//! ## Rust 最佳实践
//!
//! 1. **错误处理**: 使用 `Result` 和 `thiserror` 进行错误处理
//! 2. **模块化**: 将功能分离到独立模块，保持代码可维护性
//! 3. **测试覆盖**: 每个模块都有对应的单元测试
//! 4. **文档注释**: 使用 `///` 文档注释，提供清晰的 API 文档
//! 5. **类型安全**: 使用强类型系统避免运行时错误

// 模块声明
// 将各功能模块引入当前作用域
mod args;
mod color;
mod dir;
mod error;
mod metadata;
mod permissions;
mod size;
mod types;

// 使用声明，简化类型引用
use std::io::{self, Write};

// 导入 clap 的 Parser trait 以使用 Args::parse()
use clap::Parser;

// 重新导出常用类型，方便外部使用
pub use args::Args;
pub use color::{ColorStyle, ColorWriter, should_enable_color};
pub use dir::{list_dir, list_file, DirEntry, ListOptions};
pub use error::{Error, Result};
pub use size::format_size;
pub use types::{FileInfo, FileType};

/// 主函数
///
/// 程序入口点，解析参数并执行目录列表操作。
///
/// ## 流程
///
/// 1. 解析命令行参数
/// 2. 获取颜色配置
/// 3. 判断路径类型（文件或目录）
/// 4. 执行列表操作
/// 5. 处理错误并退出
fn main() {
    // 使用 Rust 的早期返回模式处理错误
    // let 绑定 + match 表达式是处理 Result 的常见模式
    if let Err(e) = run() {
        // 使用 eprintln! 输出错误到 stderr
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

/// 程序运行入口
///
/// 包含主要的业务逻辑，便于测试。
fn run() -> Result<()> {
    // 1. 解析命令行参数
    // Args::parse() 使用 clap 自动解析 sys::args()
    let args = Args::parse();

    // 2. 配置输出颜色
    let use_color = args.should_use_color();

    // 3. 获取列表选项
    let options = args.to_list_options();

    // 4. 判断路径类型并执行相应操作
    let path = &args.path;

    if path.is_file() {
        // 如果是单个文件，直接列出该文件
        let entry = list_file(path)?;
        let stdout = io::stdout();
        let mut handle = stdout.lock();

        // 判断是否需要长格式
        if options.long {
            write_long_format(&mut handle, &entry, use_color)?;
        } else {
            write_entry(&mut handle, &entry, use_color)?;
        }
        writeln!(handle)?;
    } else {
        // 如果是目录，列出目录内容
        let entries = list_dir(path, &options)?;

        let stdout = io::stdout();
        let mut handle = stdout.lock();

        // 如果是递归模式，显示目录头
        if options.max_depth.is_some() && options.max_depth != Some(1) {
            writeln!(handle, "{}:", args.path.display())?;
        }

        // 遍历并输出每个条目
        for entry in entries {
            // 应用类型过滤
            if let Some(filter) = args.type_filter {
                match filter {
                    args::FileTypeFilter::File if !matches!(entry.info.file_type, FileType::File) => continue,
                    args::FileTypeFilter::Directory if !matches!(entry.info.file_type, FileType::Directory) => continue,
                    args::FileTypeFilter::Symlink if !matches!(entry.info.file_type, FileType::Symlink) => continue,
                    _ => {}
                }
            }

            // 判断是否需要长格式
            if options.long {
                write_long_format(&mut handle, &entry, use_color)?;
            } else {
                write_entry(&mut handle, &entry, use_color)?;
            }

            // 如果是递归模式，目录后换行
            if options.max_depth.is_some() && entry.info.file_type == FileType::Directory {
                writeln!(handle)?;
            }
        }
    }

    Ok(())
}

/// 写入单个条目（简短格式）
///
/// 输出文件名和图标。
///
/// ## 参数
///
/// * `handle` - 输出 writer
/// * `entry` - 目录条目
/// * `use_color` - 是否使用颜色
fn write_entry<W: Write>(
    handle: &mut W,
    entry: &DirEntry,
    use_color: bool,
) -> Result<()> {
    // 获取文件类型的样式和图标
    let style = color::style_for_file_type(&entry.info.file_type);
    let icon = entry.info.file_type.icon();

    // 获取权限（用于对齐）
    let perms = &entry.info.permissions;

    if use_color {
        // 写入颜色样式、权限、图标、文件名、重置
        // 注意：\t 用于分隔权限和图标
        // 直接写入 ANSI 转义序列，而不是使用 ColorWriter
        // 这样可以避免所有权问题
        write!(
            handle,
            "{}\t{}{}\t{}{}{}",
            color::BOLD,
            perms,
            style.to_ansi(),
            icon,
            entry.info.name,
            color::RESET
        )?;
        writeln!(handle)?;
    } else {
        // 无颜色模式
        writeln!(handle, "{}\t{}\t{}", perms, icon, entry.info.name)?;
    }

    Ok(())
}

/// 写入单个条目（长格式）
///
/// 输出权限、大小、修改时间、图标和文件名。
///
/// ## 参数
///
/// * `handle` - 输出 writer
/// * `entry` - 目录条目
/// * `use_color` - 是否使用颜色
fn write_long_format<W: Write>(
    handle: &mut W,
    entry: &DirEntry,
    use_color: bool,
) -> Result<()> {
    // 获取文件类型的样式和图标
    let style = color::style_for_file_type(&entry.info.file_type);
    let icon = entry.info.file_type.icon();

    // 获取权限和大小
    let perms = &entry.info.permissions;
    let size = &entry.info.size_formatted;

    // 获取修改时间（如果有）
    let modified = entry.info.modified_formatted.as_deref().unwrap_or("");

    // 构建符号链接目标字符串
    let symlink_suffix = entry.info.symlink_target.as_ref().map_or(String::new(), |target| {
        format!(" -> {}", target)
    });

    if use_color {
        // 使用颜色输出
        // 直接写入 ANSI 转义序列，避免 ColorWriter 的所有权问题
        let bold_ansi = ColorStyle::new().bold().to_ansi();

        writeln!(
            handle,
            "{} {} {}{} {} {}{}{}{}",
            perms,
            size,
            modified,
            bold_ansi,
            icon,
            style.to_ansi(),
            entry.info.name,
            symlink_suffix,
            color::RESET
        )?;
    } else {
        // 无颜色模式
        writeln!(
            handle,
            "{} {} {} {} {}{}",
            perms, size, modified, icon, entry.info.name, symlink_suffix
        )?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_size() {
        // 测试大小格式化函数
        use crate::size::format_size;
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1024), "1 KiB");
        assert_eq!(format_size(1536), "1.5 KiB");
    }
}
