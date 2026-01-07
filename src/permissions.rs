//! 权限格式化模块
//!
//! 将 Unix 文件权限转换为可读字符串格式。
//!
//! ## 学习要点
//!
//! - Unix 文件权限由 9 个权限位组成：用户(u)、组(g)、其他(o) 各 3 位
//! - 每 3 位表示：读(r)、写(w)、执行(x) 权限
//! - 使用位运算提取权限位：`mode & bitmask`
//! - `format!` 宏用于格式化字符串，避免手动拼接字符串的错误

/// Unix 文件权限位掩码
const MODE_MASK: u32 = 0o777;

/// 用户读权限位
const USER_READ: u32 = 0o400;
/// 用户写权限位
const USER_WRITE: u32 = 0o200;
/// 用户执行权限位
const USER_EXEC: u32 = 0o100;

/// 组读权限位
const GROUP_READ: u32 = 0o040;
/// 组写权限位
const GROUP_WRITE: u32 = 0o020;
/// 组执行权限位
const GROUP_EXEC: u32 = 0o010;

/// 其他读权限位
const OTHER_READ: u32 = 0o004;
/// 其他写权限位
const OTHER_WRITE: u32 = 0o002;
/// 其他执行权限位
const OTHER_EXEC: u32 = 0o001;

/// 将文件模式转换为权限字符串
///
/// 将 Unix 文件模式（如 0o755）转换为易读的权限字符串（如 "rwxr-xr-x"）。
///
/// ## 参数
///
/// * `mode` - Unix 文件模式（仅低 9 位有效）
///
/// ## 返回
///
/// 格式化的权限字符串，如 "rwxr-xr-x"
///
/// ## 示例
/// ```
/// use exa_lite::permissions::format_permissions;
///
/// assert_eq!(format_permissions(0o755), "rwxr-xr-x");
/// assert_eq!(format_permissions(0o644), "rw-r--r--");
/// assert_eq!(format_permissions(0o777), "rwxrwxrwx");
/// ```
pub fn format_permissions(mode: u32) -> String {
    // 保存原始模式用于检查特殊位
    let original_mode = mode;

    // 只保留权限位，忽略其他模式位（如文件类型）
    let mode = mode & MODE_MASK;

    // 检查特殊权限位（需要在剥离前检查）
    let has_setuid = original_mode & 0o4000 != 0;
    let has_setgid = original_mode & 0o2000 != 0;
    let has_sticky = original_mode & 0o1000 != 0;

    // 构建字符串，避免重复的 String 分配
    // 使用 format! 宏生成权限字符串
    format!(
        "{}{}{}{}{}{}{}{}{}",
        if mode & USER_READ != 0 { 'r' } else { '-' },
        if mode & USER_WRITE != 0 { 'w' } else { '-' },
        if mode & USER_EXEC != 0 {
            if has_setuid { 's' } else { 'x' }
        } else {
            if has_setuid { 'S' } else { '-' }
        },
        if mode & GROUP_READ != 0 { 'r' } else { '-' },
        if mode & GROUP_WRITE != 0 { 'w' } else { '-' },
        if mode & GROUP_EXEC != 0 {
            if has_setgid { 's' } else { 'x' }
        } else {
            if has_setgid { 'S' } else { '-' }
        },
        if mode & OTHER_READ != 0 { 'r' } else { '-' },
        if mode & OTHER_WRITE != 0 { 'w' } else { '-' },
        if mode & OTHER_EXEC != 0 {
            if has_sticky { 't' } else { 'x' }
        } else {
            if has_sticky { 'T' } else { '-' }
        }
    )
}

/// 获取文件类型的模式位
///
/// 根据文件类型返回对应的模式位（如目录的 0o40000）。
///
/// ## 参数
///
/// * `file_type` - 文件类型
///
/// ## 返回
///
/// Unix 模式中的文件类型位
#[allow(dead_code)]
pub fn get_file_type_mode(file_type: &super::types::FileType) -> u32 {
    match file_type {
        super::types::FileType::Directory => 0o040000,
        super::types::FileType::Symlink => 0o120000,
        super::types::FileType::BlockDevice => 0o060000,
        super::types::FileType::CharDevice => 0o020000,
        super::types::FileType::Fifo => 0o010000,
        super::types::FileType::Socket => 0o140000,
        super::types::FileType::File | super::types::FileType::Unknown => 0o100000,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_permissions() {
        // 典型权限
        assert_eq!(format_permissions(0o755), "rwxr-xr-x");
        assert_eq!(format_permissions(0o644), "rw-r--r--");
        assert_eq!(format_permissions(0o777), "rwxrwxrwx");

        // 限制权限
        assert_eq!(format_permissions(0o000), "---------");
        assert_eq!(format_permissions(0o400), "r--------");

        // 带特殊权限
        assert_eq!(format_permissions(0o4755), "rwsr-xr-x"); // setuid
        assert_eq!(format_permissions(0o2755), "rwxr-sr-x"); // setgid
        assert_eq!(format_permissions(0o1777), "rwxrwxrwt"); // sticky bit

        // 带 sticky bit 的普通权限
        assert_eq!(format_permissions(0o1755), "rwxr-xr-t");
    }
}
