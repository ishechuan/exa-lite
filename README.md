# exa-lite

一个用 Rust 编写的极速 `ls` 命令替代品，列出目录文件并显示权限、大小和文件类型图标。

## 功能特性

- 列出目录中的文件和子目录
- 显示文件权限（用户/组/其他权限，支持 setuid/setgid/sticky bit）
- 显示文件大小（人类可读格式，如 1 KiB、2.5 MiB）
- 根据文件类型显示带颜色的图标
- 支持递归遍历目录
- 支持类型过滤（文件/目录/符号链接）
- 彩色终端输出（自动检测终端支持）
- 支持 `--no-color` 禁用颜色

## 学习目标

通过这个项目学习 Rust 的以下核心概念：

- **`std::fs`** - 文件系统操作（读取目录、获取文件元数据）
- **`std::time::SystemTime`** - 获取文件修改时间
- **错误处理** - `Result` 和 `Option` 类型的处理，使用 `thiserror` 定义自定义错误
- **终端颜色处理** - 使用 ANSI 转义序列实现彩色输出
- **模块化设计** - 将功能分离到独立模块，保持代码可维护性
- **命令行解析** - 使用 `clap` 库解析命令行参数
- **跨平台支持** - 使用 `#[cfg(unix)]` 处理 Unix 特定功能

## 安装

```bash
# 克隆项目
git clone <repo-url>
cd exa-lite

# 构建发布版本
cargo build --release

# 运行测试
cargo test
```

## 使用方法

```bash
# 列出当前目录
cargo run

# 列出指定目录
cargo run -- /path/to/directory

# 显示所有文件（包括隐藏文件）
cargo run -- -a
cargo run -- --all

# 长格式显示（详细信息）
cargo run -- -l
cargo run -- --long

# 递归列出子目录
cargo run -- -r
cargo run -- --recursive

# 按类型过滤
cargo run -- --type-filter file      # 只显示文件
cargo run -- --type-filter directory # 只显示目录
cargo run -- --type-filter symlink   # 只显示符号链接

# 禁用颜色输出
cargo run -- --no-color

# 组合使用
cargo run -- -al /path/to/directory
```

## 命令行选项

| 选项 | 说明 |
|------|------|
| `-a, --all` | 显示所有文件，包括隐藏文件 |
| `-l, --long` | 长格式显示详细信息 |
| `-r, --recursive` | 递归列出子目录 |
| `-t, --type-filter <TYPE>` | 按类型过滤（file/directory/symlink） |
| `--no-color` | 禁用颜色输出 |
| `--size` | 以字节为单位显示大小 |
| `-h, --help` | 显示帮助信息 |
| `-V, --version` | 显示版本信息 |

## 输出示例

### 默认格式

```
drwxr-xr-x    📁  src
-rw-r--r--    📄  Cargo.toml
-rwxr-xr-x    ⚙️  target/release/exa-lite
```

### 长格式 (-l)

```
drwxr-xr-x  4 KiB  2024-01-15 10:30:45  📁  src
-rw-r--r--  1 KiB  2024-01-15 10:30:45  📄  Cargo.toml
```

### 文件类型图标

| 文件类型 | 图标 | 颜色 |
|----------|------|------|
| 目录 | 📁 | 蓝色（粗体） |
| 普通文件 | 📄 | 默认 |
| 符号链接 | 🔗 | 青色 |
| 块设备 | 🔲 | 黄色 |
| 字符设备 | 🔳 | 黄色 |
| 管道 | 📑 | 黄色 |
| 套接字 | 🔌 | 洋红色 |
| 未知 | ❓ | 默认 |

## 项目结构

```
exa-lite/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs          # 主程序入口，整合各模块
    ├── args.rs          # 命令行参数解析 (clap)
    ├── color.rs         # 终端颜色处理 (ANSI 转义序列)
    ├── dir.rs           # 目录读取和遍历
    ├── error.rs         # 错误类型定义 (thiserror)
    ├── metadata.rs      # 文件元数据处理
    ├── permissions.rs   # Unix 权限格式化
    ├── size.rs          # 大小格式化 (人类可读)
    └── types.rs         # 文件类型枚举和图标定义
```

## 测试

项目包含全面的单元测试和集成测试：

```bash
# 运行所有测试
cargo test

# 运行特定模块的测试
cargo test --package exa-lite -- dir::tests
```

## 依赖

- `clap` - 命令行参数解析
- `thiserror` - 错误类型定义
- `unicode-width` - Unicode 字符宽度计算

## 许可证

MIT
