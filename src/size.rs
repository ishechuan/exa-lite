//! 大小格式化模块
//!
//! 将字节大小转换为人类可读的格式（如 KiB、MiB、GiB）。
//!
//! ## 学习要点
//!
//! - 使用 1024 作为转换基数（KiB = 1024 bytes，而非 1000）
//! - `format!` 宏中的 `:.1` 指定保留一位小数
//! - 整数除法和浮点数除法的区别
//! - 边界情况处理（0 大小）

/// 字节单位常量
const BYTE: u64 = 1;
const KIB: u64 = 1024;
const MIB: u64 = KIB * 1024;
const GIB: u64 = MIB * 1024;
const TIB: u64 = GIB * 1024;
const PIB: u64 = TIB * 1024;

// 范围边界常量（用于 match 模式匹配）
const KIB_LIMIT: u64 = KIB - 1;      // 0..1023
const MIB_LIMIT: u64 = MIB - 1;      // 1024..1048575
const GIB_LIMIT: u64 = GIB - 1;      // 1048576..1073741823
const TIB_LIMIT: u64 = TIB - 1;      // 1073741824..1099511627775
const PIB_LIMIT: u64 = PIB - 1;      // 1099511627776..1125899906842623

/// 将字节大小转换为人类可读格式
///
/// 将字节数转换为适当单位的大小字符串。
///
/// ## 参数
///
/// * `bytes` - 字节大小
///
/// ## 返回
///
/// 格式化后的大小字符串，如 "4.0 KiB"、"1.25 MiB"
///
/// ## 示例
/// ```
/// use exa_lite::size::format_size;
///
/// assert_eq!(format_size(0), "0 B");
/// assert_eq!(format_size(1023), "1023 B");
/// assert_eq!(format_size(1024), "1.0 KiB");
/// assert_eq!(format_size(1536), "1.5 KiB");
/// ```
pub fn format_size(bytes: u64) -> String {
    // 根据大小选择合适的单位
    // 使用 match 表达式可以处理多个条件分支
    // 注意：Rust 模式匹配需要常量作为边界
    let (divisor, suffix) = match bytes {
        0..=KIB_LIMIT => (BYTE, "B"),
        KIB..=MIB_LIMIT => (KIB, "KiB"),
        MIB..=GIB_LIMIT => (MIB, "MiB"),
        GIB..=TIB_LIMIT => (GIB, "GiB"),
        TIB..=PIB_LIMIT => (TIB, "TiB"),
        _ => (PIB, "PiB"),
    };

    // 计算数值，保留一位小数
    // 使用 f64 进行浮点计算以支持小数
    let value = bytes as f64 / divisor as f64;

    // 根据数值范围决定格式
    // 如果是整数，直接显示整数；否则保留一位小数
    if value.fract() == 0.0 {
        // 避免不必要的 .0 后缀
        // format! 宏的参数可以是表达式
        format!("{value:.0} {suffix}")
    } else {
        format!("{value:.1} {suffix}")
    }
}

/// 将字节大小转换为固定宽度的格式化字符串
///
/// 用于列对齐，确保所有大小显示占用相同的宽度。
///
/// ## 参数
///
/// * `bytes` - 字节大小
/// * `width` - 总宽度（不包括单位）
///
/// ## 返回
///
/// 宽度固定的大小字符串
#[allow(dead_code)]
pub fn format_size_aligned(bytes: u64, width: usize) -> String {
    let formatted = format_size(bytes);
    // 使用 unicode-width 确保中文字符（单位）正确计算宽度
    // 这样可以正确处理像 "KiB" 这样的多字节字符
    let char_width = unicode_width::UnicodeWidthStr::width(formatted.as_str());
    let padding = if char_width > width {
        // 如果实际宽度超过指定宽度，使用实际宽度
        formatted
    } else {
        // 在左边填充空格使总宽度一致
        // repeat() 方法创建指定数量的空格字符串
        " ".repeat(width - char_width) + &formatted
    };
    padding
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_size() {
        // 字节级别
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1), "1 B");
        assert_eq!(format_size(1023), "1023 B");

        // KiB 级别（整数显示不带 .0）
        assert_eq!(format_size(1024), "1 KiB");
        assert_eq!(format_size(1536), "1.5 KiB");
        assert_eq!(format_size(2048), "2 KiB");

        // MiB 级别
        assert_eq!(format_size(KIB * 1024), "1 MiB");
        assert_eq!(format_size(KIB * 1536), "1.5 MiB");

        // GiB 级别
        assert_eq!(format_size(MIB * 1024), "1 GiB");

        // 大数值（整数 KiB 显示不带 .0）
        assert_eq!(format_size(KIB * 500), "500 KiB");
        assert_eq!(format_size(KIB * 1000), "1000 KiB");
    }

    #[test]
    fn test_format_size_aligned() {
        // 测试对齐功能
        let s1 = format_size_aligned(1024, 8); // "1 KiB" (5 chars)
        assert_eq!(s1, "   1 KiB");

        let s2 = format_size_aligned(1023, 8); // "1023 B" (6 chars)
        assert_eq!(s2, "  1023 B");
    }
}
