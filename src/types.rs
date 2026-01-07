//! 文件类型和图标模块
//!
//! 定义文件类型枚举及其对应的图标显示。
//!
//! ## 学习要点
//!
//! - Rust 的 `enum` 可以携带数据，每个变体可以有不同类型的关联数据
//! - `#[derive(Copy, Clone)]` 自动实现 Copy 和 Clone trait
//! - 使用 `Display` trait 可以自定义类型的字符串输出格式
//! - ASCII 艺术图标在不同终端字体中可能有不同的显示效果

use std::fmt;

/// 文件类型枚举
///
/// 使用枚举来表示不同的文件类型，每个变体代表一种类型。
/// 这种方式比使用字符串更类型安全，也便于后续扩展。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    /// 目录
    Directory,
    /// 普通文件
    File,
    /// 符号链接
    Symlink,
    /// 块设备
    BlockDevice,
    /// 字符设备
    CharDevice,
    /// 命名管道 (FIFO)
    Fifo,
    /// 套接字
    Socket,
    /// 未知类型
    Unknown,
}

impl FileType {
    /// 获取文件类型对应的图标
    ///
    /// 返回表示该文件类型的 Unicode 图标字符。
    /// 这些图标使用 Emoji 或特殊字符，在支持 Unicode 的终端中可以显示。
    ///
    /// ## 示例
    /// ```
    /// use exa_lite::FileType;
    ///
    /// assert_eq!(FileType::Directory.icon(), '📁');
    /// assert_eq!(FileType::File.icon(), '📄');
    /// ```
    pub fn icon(self) -> char {
        match self {
            FileType::Directory => '📁',
            FileType::File => '📄',
            FileType::Symlink => '🔗',
            FileType::BlockDevice => '🔲', // 块设备
            FileType::CharDevice => '🔳', // 字符设备
            FileType::Fifo => '📑',       // 管道
            FileType::Socket => '🔌',     // 套接字
            FileType::Unknown => '❓',
        }
    }
}

/// 文件信息结构体
///
/// 包含文件的所有显示相关信息。
/// 使用 `pub(crate)` 限制模块外部的直接访问，通过 getter 方法提供只读访问。
///
/// ## 设计考虑
///
/// - `Box<str>` 相比 `String` 在某些场景下可以减少内存占用
/// - 不可变设计确保数据结构的一致性
#[derive(Debug, Clone)]
pub struct FileInfo {
    /// 文件名
    pub name: Box<str>,
    /// 文件类型
    pub file_type: FileType,
    /// 权限字符串 (如 "rwxr-xr-x")
    pub permissions: Box<str>,
    /// 文件大小（字节）
    pub size: u64,
    /// 格式化后的大小字符串 (如 "4.0 KiB")
    pub size_formatted: Box<str>,
    /// 修改时间
    pub modified: Option<std::time::SystemTime>,
    /// 格式化后的修改时间
    pub modified_formatted: Option<Box<str>>,
    /// 符号链接目标（仅对符号链接有效）
    pub symlink_target: Option<Box<str>>,
}

impl FileInfo {
    /// 创建新的 FileInfo 实例
    ///
    /// 私有构造函数，确保只能通过 Builder 或解析函数创建
    pub(crate) fn new(
        name: Box<str>,
        file_type: FileType,
        permissions: Box<str>,
        size: u64,
        size_formatted: Box<str>,
        modified: Option<std::time::SystemTime>,
        modified_formatted: Option<Box<str>>,
        symlink_target: Option<Box<str>>,
    ) -> Self {
        Self {
            name,
            file_type,
            permissions,
            size,
            size_formatted,
            modified,
            modified_formatted,
            symlink_target,
        }
    }
}

impl fmt::Display for FileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            FileType::Directory => "directory",
            FileType::File => "file",
            FileType::Symlink => "symlink",
            FileType::BlockDevice => "block device",
            FileType::CharDevice => "character device",
            FileType::Fifo => "fifo",
            FileType::Socket => "socket",
            FileType::Unknown => "unknown",
        };
        write!(f, "{s}")
    }
}
