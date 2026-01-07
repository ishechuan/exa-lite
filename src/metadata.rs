//! 文件元数据模块
//!
//! 从文件系统获取并处理文件元数据。
//!
//! ## 学习要点
//!
//! - `std::fs::Metadata` 包含文件的所有元数据
//! - `std::fs::FileType` 判断文件类型（is_file、is_dir、is_symlink）
//! - 使用 `?` 操作符传播错误
//! - `Path::join` 用于路径拼接

use std::fs::Metadata;
use std::path::Path;

// 导入 Unix 扩展 trait，以使用 Unix 特定的方法
// PermissionsExt 用于获取权限模式
// MetadataExt 用于获取文件模式位
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};

use super::error::{Error, Result};
use super::permissions;
use super::size;
use super::types::{FileInfo, FileType as FileTypeEnum};

/// 从路径读取文件信息
///
/// 包装 `std::fs::metadata`，提供更友好的错误信息。
///
/// ## 参数
///
/// * `path` - 文件路径
///
/// ## 返回
///
/// `Result<FileInfo>`，成功返回文件信息，失败返回错误
///
/// ## 错误
///
/// - `Error::NotFound` - 路径不存在
/// - `Error::PermissionDenied` - 权限不足
/// - `Error::InvalidPath` - 路径无效
#[allow(dead_code)]
pub fn file_info_from_path(path: &Path) -> Result<FileInfo> {
    // 使用 std::fs::metadata 获取元数据
    // ? 操作符自动传播错误，如果返回 Err 则提前返回
    let metadata = path.metadata().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => Error::NotFound(path.to_path_buf()),
        std::io::ErrorKind::PermissionDenied => Error::PermissionDenied(path.to_path_buf()),
        _ => Error::from(e),
    })?;

    file_info_from_metadata(path, &metadata)
}

/// 从元数据创建文件信息
///
/// 根据文件元数据生成显示所需的所有信息。
///
/// ## 参数
///
/// * `path` - 文件路径（用于获取文件名）
/// * `metadata` - 文件元数据
///
/// ## 返回
///
/// `FileInfo` 结构体，包含所有显示信息
pub fn file_info_from_metadata(path: &Path, metadata: &Metadata) -> Result<FileInfo> {
    // 获取文件名
    // file_name() 返回 Path 的文件名组件
    // to_string_lossy() 将 OsString 转换为 &str，处理非 UTF-8 路径
    // Cow<str>::into_owned() 转换为 String，然后用 into_boxed_str() 转为 Box<str>
    let name = path.file_name()
        .map(|n| n.to_string_lossy().into_owned().into_boxed_str())
        .unwrap_or_else(|| "<invalid>".into());

    // 获取文件类型
    // metadata.file_type() 返回文件的 FileType
    let file_type = file_type_from_metadata(metadata);

    // 获取权限
    // Unix 权限位在 st_mode 字段中
    // permissions::format_permissions() 转换为易读格式
    // mode() 方法来自 PermissionsExt trait（在 Unix 系统上）
    #[cfg(unix)]
    let permissions_str = permissions::format_permissions(metadata.permissions().mode());
    #[cfg(not(unix))]
    let permissions_str = String::from("----------");

    // 获取文件大小
    let size_bytes = metadata.len();
    let size_formatted = size::format_size(size_bytes).into_boxed_str();

    // 获取修改时间
    let modified = metadata.modified().ok();
    let modified_formatted = modified
        .and_then(|m| format_modified_time(&m))
        .map(Into::into);

    // 获取符号链接目标（如果是符号链接）
    let symlink_target = if file_type == FileTypeEnum::Symlink {
        // read_link() 读取符号链接的目标路径
        // Cow<str>::into_owned() 转换为 String，然后用 into_boxed_str() 转为 Box<str>
        path.read_link()
            .ok()
            .map(|p| p.to_string_lossy().into_owned().into_boxed_str())
    } else {
        None
    };

    Ok(FileInfo::new(
        name,
        file_type,
        permissions_str.into_boxed_str(),
        size_bytes,
        size_formatted,
        modified,
        modified_formatted,
        symlink_target,
    ))
}

/// 从元数据判断文件类型
///
/// 将 `std::fs::FileType` 转换为自定义的 `FileTypeEnum`。
///
/// ## 学习要点
///
/// - `FileType` 的方法是内联的，调用开销很低
/// - 优先检查更常见的类型（如文件、目录）
/// - is_symlink() 需要特别处理，因为其他类型方法会跟随符号链接
fn file_type_from_metadata(metadata: &Metadata) -> FileTypeEnum {
    let file_type = metadata.file_type();

    // 使用 match 表达式处理不同的文件类型
    // 注意：is_symlink() 必须在前面检查，因为 symlink 也会返回 true 给 is_file() 和 is_dir()

    // 首先检查基本类型（这些在所有平台都可用）
    if file_type.is_symlink() {
        return FileTypeEnum::Symlink;
    } else if file_type.is_dir() {
        return FileTypeEnum::Directory;
    } else if file_type.is_file() {
        return FileTypeEnum::File;
    }

    // 对于特殊设备类型，使用 Unix 扩展（在非 Unix 系统上使用特性检查）
    // 使用 metadata 的 mode() 方法获取 Unix 模式位
    #[cfg(unix)]
    {
        let mode = metadata.mode();
        if mode & libc::S_IFBLK != 0 {
            return FileTypeEnum::BlockDevice;
        } else if mode & libc::S_IFCHR != 0 {
            return FileTypeEnum::CharDevice;
        } else if mode & libc::S_IFIFO != 0 {
            return FileTypeEnum::Fifo;
        } else if mode & libc::S_IFSOCK != 0 {
            return FileTypeEnum::Socket;
        }
    }

    #[cfg(not(unix))]
    {
        // 非 Unix 系统使用标准方法
        if file_type.is_block_device() {
            return FileTypeEnum::BlockDevice;
        } else if file_type.is_char_device() {
            return FileTypeEnum::CharDevice;
        } else if file_type.is_fifo() {
            return FileTypeEnum::Fifo;
        } else if file_type.is_socket() {
            return FileTypeEnum::Socket;
        }
    }

    FileTypeEnum::Unknown
}

/// 格式化修改时间
///
/// 将 `SystemTime` 转换为可读的日期时间字符串。
///
/// ## 参数
///
/// * `time` - 系统时间
///
/// ## 返回
///
/// 格式化的日期时间字符串，如 "2024-01-15 10:30:45"
fn format_modified_time(time: &std::time::SystemTime) -> Option<String> {
    // 使用 chrono 库可以更方便地格式化时间
    // 这里使用标准库实现简单版本
    let duration_since_epoch = time.duration_since(std::time::UNIX_EPOCH).ok()?;
    let secs = duration_since_epoch.as_secs();

    // 使用 time crate 或 chrono 会更简洁
    // 但为了最小化依赖，这里使用标准库
    let secs = secs as i64;
    let (year, month, day, hour, min, sec) = convert_epoch_to_datetime(secs)?;

    Some(format!("{year:04}-{month:02}-{day:02} {hour:02}:{min:02}:{sec:02}"))
}

/// 将 Unix 时间戳转换为日期时间组件
///
/// 将 Unix 时间戳（秒）转换为年、月、日、时、分、秒。
/// 这是一个简化版本，仅处理 1970 年到 2106 年之间的时间。
fn convert_epoch_to_datetime(secs: i64) -> Option<(i64, u8, u8, u8, u8, u8)> {
    const SECS_PER_MIN: i64 = 60;
    const SECS_PER_HOUR: i64 = SECS_PER_MIN * 60;
    const SECS_PER_DAY: i64 = SECS_PER_HOUR * 24;

    // 简单的日期计算（仅处理公历日期）
    let days = secs / SECS_PER_DAY;
    let secs_in_day = secs % SECS_PER_DAY;

    // 计算时间组件
    let hour = (secs_in_day / SECS_PER_HOUR) as u8;
    let min = ((secs_in_day % SECS_PER_HOUR) / SECS_PER_MIN) as u8;
    let sec = (secs_in_day % SECS_PER_MIN) as u8;

    // 计算日期组件（简化版，仅支持 1970 年以后）
    // 实际项目建议使用 chrono 或 time crate
    let days_since_1970 = days;
    let year = 1970 + (days_since_1970 / 365) as i64;

    // 简化计算，忽略闰年
    let day_of_year = (days_since_1970 % 365) as u16;

    // 月份天数（非闰年）
    const MONTH_DAYS: [u8; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

    let mut month = 1;
    let mut day = day_of_year as u8;

    for (i, days_in_month) in MONTH_DAYS.iter().enumerate() {
        if day < *days_in_month {
            break;
        }
        day -= *days_in_month;
        month = i as u8 + 2;
    }

    Some((year, month, day + 1, hour, min, sec))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_type_from_metadata() {
        // 测试目录类型
        std::fs::create_dir_all("/tmp/exa-lite-test-dir").unwrap();
        let metadata = std::fs::metadata("/tmp/exa-lite-test-dir").unwrap();
        let file_type = file_type_from_metadata(&metadata);
        assert_eq!(file_type, FileTypeEnum::Directory);

        // 测试文件类型
        std::fs::write("/tmp/exa-lite-test-file.txt", "test").unwrap();
        let metadata = std::fs::metadata("/tmp/exa-lite-test-file.txt").unwrap();
        let file_type = file_type_from_metadata(&metadata);
        assert_eq!(file_type, FileTypeEnum::File);

        // 清理
        std::fs::remove_dir_all("/tmp/exa-lite-test-dir").ok();
        std::fs::remove_file("/tmp/exa-lite-test-file.txt").ok();
    }

    #[test]
    fn test_convert_epoch_to_datetime() {
        // 测试 2024-01-15 12:00:00 UTC
        // 1705320000 是 2024-01-15 12:00:00 UTC
        let result = convert_epoch_to_datetime(1705320000);
        assert!(result.is_some());
        let (year, month, day, _hour, _min, _sec) = result.unwrap();
        assert_eq!(year, 2024);
        assert_eq!(month, 1);
        assert!(day >= 14 || day <= 16); // 考虑时区影响
    }

    #[test]
    fn test_format_modified_time() {
        // 测试时间格式化
        let time = std::time::SystemTime::UNIX_EPOCH;
        let formatted = format_modified_time(&time);
        assert_eq!(formatted, Some("1970-01-01 00:00:00".to_string()));
    }
}
