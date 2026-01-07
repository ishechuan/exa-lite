//! 目录处理模块
//!
//! 读取目录内容并生成文件信息列表。
//!
//! ## 学习要点
//!
//! - `std::fs::read_dir` 遍历目录条目
//! - `DirEntry` 包含文件名和元数据
//! - 使用 `filter_map` 过滤和转换迭代器
//! - 保持目录顺序（自然排序）

use std::fs::ReadDir;
use std::path::{Path, PathBuf};

use super::error::{Error, Result};
use super::metadata::file_info_from_metadata;
use super::types::FileInfo;

/// 配置选项
#[derive(Debug, Clone, Default)]
pub struct ListOptions {
    /// 递归深度限制
    /// None 表示无限递归
    pub max_depth: Option<usize>,
    /// 是否显示隐藏文件（以 . 开头）
    pub all: bool,
    /// 是否显示详细模式（包含修改时间）
    pub long: bool,
}

impl ListOptions {
    /// 创建默认选项
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置是否显示隐藏文件
    #[must_use]
    pub fn all(mut self, all: bool) -> Self {
        self.all = all;
        self
    }

    /// 设置递归深度
    #[must_use]
    pub fn max_depth(mut self, depth: Option<usize>) -> Self {
        self.max_depth = depth;
        self
    }

    /// 设置长格式显示
    #[must_use]
    pub fn long(mut self, long: bool) -> Self {
        self.long = long;
        self
    }
}

/// 目录条目及其路径
#[derive(Debug)]
pub struct DirEntry {
    /// 完整路径
    pub path: PathBuf,
    /// 相对路径（相对于父目录）
    pub relative_path: PathBuf,
    /// 文件信息
    pub info: FileInfo,
    /// 当前深度（用于递归显示）
    pub depth: usize,
}

impl DirEntry {
    /// 创建新的目录条目
    pub fn new(path: PathBuf, relative_path: PathBuf, info: FileInfo, depth: usize) -> Self {
        Self {
            path,
            relative_path,
            info,
            depth,
        }
    }
}

/// 列出目录内容
///
/// 读取指定目录中的所有文件和子目录。
///
/// ## 参数
///
/// * `path` - 目录路径
/// * `options` - 列出选项
///
/// ## 返回
///
/// 包含所有文件和目录信息的 `Result<Vec<DirEntry>>`
///
/// ## 错误
///
/// - `Error::NotFound` - 目录不存在
/// - `Error::PermissionDenied` - 权限不足
/// - `Error::NotDirectory` - 路径不是目录
pub fn list_dir(path: &Path, options: &ListOptions) -> Result<Vec<DirEntry>> {
    // 检查路径是否存在且为目录
    if !path.exists() {
        return Err(Error::NotFound(path.to_path_buf()));
    }

    if !path.is_dir() {
        return Err(Error::NotDirectory(path.to_path_buf()));
    }

    // 读取目录
    let entries = path.read_dir().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => Error::NotFound(path.to_path_buf()),
        std::io::ErrorKind::PermissionDenied => Error::PermissionDenied(path.to_path_buf()),
        _ => Error::from(e),
    })?;

    // 收集目录条目
    let mut dir_entries: Vec<DirEntry> = Vec::new();

    // 使用 ? 处理可能的错误
    collect_entries(path, entries, &mut dir_entries, 0, options)?;

    // 按名称排序（自然排序，更符合用户期望）
    dir_entries.sort_by(|a, b| {
        a.info.name
            .cmp(&b.info.name)
            .then_with(|| a.path.cmp(&b.path))
    });

    Ok(dir_entries)
}

/// 递归收集目录条目
///
/// 内部函数，用于递归遍历目录。
///
/// ## 参数
///
/// * `parent_path` - 父目录路径
/// * `entries` - 目录迭代器
/// * `result` - 结果收集向量
/// * `current_depth` - 当前递归深度
/// * `options` - 列出选项
fn collect_entries(
    parent_path: &Path,
    entries: ReadDir,
    result: &mut Vec<DirEntry>,
    current_depth: usize,
    options: &ListOptions,
) -> Result<()> {
    // 检查是否达到最大深度
    if let Some(max) = options.max_depth {
        if current_depth >= max {
            return Ok(());
        }
    }

    // 收集所有条目
    let mut entries_vec: Vec<_> = entries
        .filter_map(|e| e.ok())
        .collect();

    // 先排序（保持一致性）
    entries_vec.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

    for entry in entries_vec {
        let path = entry.path();

        // 获取文件名用于过滤
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();

        // 过滤隐藏文件（除非指定 -a）
        if !options.all && name_str.starts_with('.') {
            continue;
        }

        // 获取元数据
        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue, // 跳过无法访问的文件
        };

        // 创建文件信息
        // 注意：需要克隆 path，因为后面还要用于递归
        let info = file_info_from_metadata(&path, &metadata)?;

        // 计算相对路径
        let relative_path = if current_depth == 0 {
            PathBuf::from(file_name)
        } else {
            parent_path.join(file_name)
        };

        // 添加到结果（克隆 path 以便后续使用）
        result.push(DirEntry::new(
            path.clone(),
            relative_path,
            info,
            current_depth,
        ));

        // 递归处理子目录
        if metadata.is_dir() {
            // 检查是否达到最大深度
            if let Some(max) = options.max_depth {
                if current_depth + 1 >= max {
                    continue;
                }
            }

            // 递归读取子目录
            if let Ok(sub_entries) = path.read_dir() {
                collect_entries(&path, sub_entries, result, current_depth + 1, options)?;
            }
        }
    }

    Ok(())
}

/// 列出单个文件的信息
///
/// 对于命令行中直接指定的文件（非目录），
/// 单独处理该文件的显示。
pub fn list_file(path: &Path) -> Result<DirEntry> {
    let metadata = path.metadata().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => Error::NotFound(path.to_path_buf()),
        std::io::ErrorKind::PermissionDenied => Error::PermissionDenied(path.to_path_buf()),
        _ => Error::from(e),
    })?;

    let info = file_info_from_metadata(path, &metadata)?;

    // 相对路径为文件名
    let relative_path = path.file_name()
        .map(|p| PathBuf::from(p))
        .unwrap_or_else(|| path.to_path_buf());

    Ok(DirEntry::new(
        path.to_path_buf(),
        relative_path,
        info,
        0,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    // 使用计数器生成唯一的测试目录名
    static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);
    static TEST_MUTEX: Mutex<()> = Mutex::new(());

    fn create_test_dir() -> PathBuf {
        let _guard = TEST_MUTEX.lock().unwrap();
        let counter = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = PathBuf::from(format!("/tmp/exa-lite-test-{}", counter));

        // 确保目录不存在
        if path.exists() {
            fs::remove_dir_all(&path).unwrap();
        }
        fs::create_dir_all(&path).unwrap();

        // 创建测试文件
        File::create(&path.join("file1.txt")).unwrap().write_all(b"content1").unwrap();
        File::create(&path.join("file2.txt")).unwrap().write_all(b"content2").unwrap();

        // 创建隐藏文件
        File::create(&path.join(".hidden")).unwrap().write_all(b"hidden").unwrap();

        // 创建子目录
        fs::create_dir_all(&path.join("subdir")).unwrap();
        File::create(&path.join("subdir").join("nested.txt"))
            .unwrap()
            .write_all(b"nested")
            .unwrap();

        path
    }

    #[test]
    fn test_list_dir() {
        let test_dir = create_test_dir();
        let options = ListOptions::new();

        let entries = list_dir(&test_dir, &options).unwrap();

        // 应该包含 file1.txt, file2.txt, subdir
        // 不应该包含 .hidden（除非指定 -a）
        let names: Vec<_> = entries.iter().map(|e| e.info.name.to_string()).collect();
        assert!(names.contains(&"file1.txt".to_string()));
        assert!(names.contains(&"file2.txt".to_string()));
        assert!(names.contains(&"subdir".to_string()));
        assert!(!names.contains(&".hidden".to_string()));
    }

    #[test]
    fn test_list_dir_all() {
        let test_dir = create_test_dir();
        let options = ListOptions::new().all(true);

        let entries = list_dir(&test_dir, &options).unwrap();

        let names: Vec<_> = entries.iter().map(|e| e.info.name.to_string()).collect();
        assert!(names.contains(&".hidden".to_string()));
    }

    #[test]
    fn test_list_dir_recursive() {
        let test_dir = create_test_dir();
        let options = ListOptions::new().max_depth(Some(2));

        let entries = list_dir(&test_dir, &options).unwrap();

        // 应该包含嵌套文件
        let names: Vec<_> = entries.iter().map(|e| e.info.name.to_string()).collect();
        assert!(names.contains(&"nested.txt".to_string()));
    }

    #[test]
    fn test_list_file() {
        let test_dir = create_test_dir();
        let file_path = test_dir.join("file1.txt");

        let entry = list_file(&file_path).unwrap();
        assert_eq!(entry.info.name, "file1.txt".into());
    }

    #[test]
    fn test_nonexistent_path() {
        let path = PathBuf::from("/tmp/exa-lite-nonexistent");
        let result = list_dir(&path, &ListOptions::new());
        assert!(result.is_err());
        if let Err(Error::NotFound(p)) = result {
            assert_eq!(p, path);
        }
    }

    #[test]
    fn test_not_a_directory() {
        let test_dir = create_test_dir();
        let file_path = test_dir.join("file1.txt");

        let result = list_dir(&file_path, &ListOptions::new());
        assert!(result.is_err());
        if let Err(Error::NotDirectory(_)) = result {
            // 期望这个错误
        }
    }

    #[test]
    fn test_sort_order() {
        let test_dir = create_test_dir();
        let options = ListOptions::new();

        let entries = list_dir(&test_dir, &options).unwrap();

        // 检查排序是否正确
        for i in 0..entries.len().saturating_sub(1) {
            assert!(
                entries[i].info.name <= entries[i + 1].info.name,
                "Expected {} <= {}",
                entries[i].info.name,
                entries[i + 1].info.name
            );
        }
    }

    #[test]
    fn test_list_options_builder() {
        let options = ListOptions::new()
            .all(true)
            .max_depth(Some(3))
            .long(true);

        assert!(options.all);
        assert_eq!(options.max_depth, Some(3));
        assert!(options.long);
    }
}
