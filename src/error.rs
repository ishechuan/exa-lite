//! 错误处理模块
//!
//! 本模块定义了 exa-lite 项目中所有可能的错误类型。
//! 使用 `thiserror` 库来简化错误类型的定义，这是 Rust 中处理自定义错误的最佳实践。
//!
//! ## 学习要点
//!
//! - `thiserror` 通过 `#[derive(Error, Debug)]` 自动实现 `std::error::Error` trait
//! - `#[error(transparent)]` 将内部错误类型透明地传递给包装错误
//! - 使用 `From` trait 实现错误转换，便于使用 `?` 操作符

use std::io;
use std::path::PathBuf;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// I/O 错误，包装标准库的 io::Error
    #[error(transparent)]
    Io(#[from] io::Error),

    /// 路径解析错误
    #[error("Invalid path: {0}")]
    InvalidPath(PathBuf),

    /// 目录不存在
    #[error("Directory not found: {0}")]
    NotFound(PathBuf),

    /// 权限不足
    #[error("Permission denied: {0}")]
    PermissionDenied(PathBuf),

    /// 非目录路径（期望是目录）
    #[error("Not a directory: {0}")]
    NotDirectory(PathBuf),
}

/// Result 类型的别名，用于简化错误处理代码
///
/// 在整个项目中使用 `Result<T, Error>` 而不是直接写完整的错误类型
/// 可以使代码更简洁，并且便于后续修改错误类型
pub type Result<T> = std::result::Result<T, Error>;
