# RustFind 设计文档

## 项目概述

RustFind 是 POSIX `find` 命令的 Rust 实现，旨在在保持与标准 find 语义兼容的同时，充分利用 Rust 语言特性实现高质量、高性能、安全的文件系统查找工具。

## 架构设计

### 模块划分

```
src/
├── main.rs      # 入口点、CLI 参数解析、表达式构建
├── types.rs     # 共享类型定义（比较运算符、文件类型、权限模式等）
├── ast.rs       # 表达式 AST（抽象语法树）及谓词求值逻辑
├── parser.rs    # 表达式解析器（将命令行参数转换为 AST）
└── engine.rs    # 目录遍历引擎、动作执行器、输出格式化
```

**为什么这样划分？**

1. **关注点分离**：每个模块只负责一个核心职责。`types.rs` 定义数据结构，`parser.rs` 负责语法解析，`ast.rs` 负责语义求值，`engine.rs` 负责 I/O 和遍历。这种分离使得修改任何一个模块时不会影响其他模块。

2. **类型驱动开发**：将类型定义独立到 `types.rs`，让 `parser.rs`、`ast.rs`、`engine.rs` 都依赖它，避免循环依赖，同时让类型系统充当模块间的契约。

3. **AST 与求值分离**：`ast.rs` 既定义了表达式树的结构，也包含了所有谓词的求值逻辑。这是有意为之——谓词的求值语义与 AST 结构紧密耦合，分离它们会导致大量跨模块引用。

---

## 核心设计决策

### 1. 表达式 AST（`ast.rs`）

```rust
pub enum Expr {
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Predicate(Predicate),
    Action(Action),
    AlwaysTrue,
}
```

**为什么用 `Box<Expr>` 而不是 `&Expr`？**

- **所有权语义**：`Box` 拥有数据，表达式树的所有权清晰。不需要担心生命周期问题，表达式可以自由传递、克隆、组合。
- **递归类型**：Rust 的 enum 不能直接递归引用自身（大小不确定），`Box` 使大小固定为一个指针。
- **构建期灵活性**：解析器在构建 AST 时需要动态组合节点，`Box` 允许在堆上分配子表达式。

**为什么用 `TriBool` 而不是 `bool`？**

```rust
pub enum TriBool {
    True,
    False,
    Unknown,
}
```

`TriBool` 支持三值逻辑，用于处理 `-newerXY` 等无法确定比较结果的谓词。AND/OR/NOT 的短路求值在 `TriBool` 下也能正确工作：

- `True AND Unknown` → `Unknown`（不能确定）
- `True OR Unknown` → `True`（已确定）
- `NOT Unknown` → `Unknown`

这与 POSIX find 的行为一致——当某些元数据不可用时，谓词应返回"未知"而非"假"。

**`AlwaysTrue` 变体的用途：**

当用户没有指定任何谓词时（如 `find .`），默认行为等价于 `find . -print`。`AlwaysTrue` 作为占位符使得表达式构建逻辑更简洁——不需要特殊处理空表达式。

---

### 2. 表达式解析器（`parser.rs`）

**为什么不用 `clap` 或 `structopt`？**

`find` 的命令行语法与常规 CLI 工具截然不同：

```bash
find . -name "*.rs" -size +10k -exec rm {} \;
#     ^路径  ^谓词  ^谓词      ^动作
```

- 路径和谓词的位置是任意的（`find . -name x` 和 `find -name x .` 等价）
- `-exec` 的参数以 `\;` 或 `+` 结束（不是正常的参数边界）
- `-printf` 的格式字符串包含 `%` 转义
- 操作符优先级需要自定义（`-a` > `-o`，`-not` 最高）

**自建递归下降解析器**是最佳选择，因为它：
- 能精确控制词法和语义规则
- 不需要额外依赖
- 代码量可控（~200 行核心逻辑）

**操作符优先级设计：**

```
最低优先级: -or / -o          （逻辑或）
            隐式 -and          （逻辑与，相邻谓词自动结合）
            -not / !           （逻辑非）
最高优先级: ( ... )            （分组）
```

这与 POSIX find 的语义完全一致。解析器使用经典的递归下降技术：

```
parse_or   → parse_and (('-o'|'-or') parse_and)*
parse_and  → parse_not (implicit_and | '-a' | '-and' parse_not)*
parse_not  → '!' | '-' parse_primary
parse_primary → '(' parse_or ')' | token
```

**路径收集策略：**

解析器首先扫描参数列表，收集所有不以 `-` 开头的前导参数作为搜索路径。遇到任何已知谓词或选项时停止。这模拟了 find 的"路径在前、表达式在后"的惯例，同时兼容 `find -name x .` 这种路径在后的写法。

---

### 3. 谓词求值（`ast.rs`）

**每个谓词都是 `Predicate` 枚举的一个变体：**

```rust
pub enum Predicate {
    Name { pattern: String, case_insensitive: bool },
    Type(FindFileType),
    Size { op: CmpOp, amount: u64, unit: SizeUnit },
    Perm(PermMode),
    // ... 30+ 变体
}
```

**为什么用 enum 而不是 trait object？**

- **性能**：enum 的 `match` 分发是编译时确定的，没有虚函数调用开销
- **内存布局**：enum 是连续内存，缓存友好
- **穷尽性**：`match` 强制处理所有变体，新增谓词时编译器会提醒
- **可克隆**：`#[derive(Clone)]` 对 enum 自动生效

**谓词分组：**

谓词按功能分为几类：

| 类别 | 谓词 | 说明 |
|------|------|------|
| 名称匹配 | `-name`, `-iname`, `-path`, `-ipath`, `-regex`, `-iregex`, `-lname`, `-ilname` | glob/regex 匹配 |
| 文件属性 | `-type`, `-xtype`, `-size`, `-empty`, `-perm` | 文件元数据 |
| 时间相关 | `-mtime`, `-atime`, `-ctime`, `-mmin`, `-amin`, `-cmin`, `-newer`, `-newerXY` | 时间戳比较 |
| 所有权 | `-user`, `-group`, `-uid`, `-gid`, `-nouser`, `-nogroup` | 用户/组 |
| 访问控制 | `-readable`, `-writable`, `-executable` | 权限测试 |
| 遍历控制 | `-maxdepth`, `-mindepth`, `-depth`, `-daystart`, `-follow`, `-noleaf`, `-xdev` | 影响遍历行为 |
| 动作 | `-print`, `-print0`, `-printf`, `-ls`, `-exec`, `-execdir`, `-ok`, `-okdir`, `-delete`, `-quit` | 副作用操作 |

---

### 4. 目录遍历引擎（`engine.rs`）

**同步递归 vs 异步 vs Rayon 并行：**

选择同步递归遍历的原因：

1. **find 的语义是顺序的**：输出顺序（尤其是 `-depth` 模式）要求按特定顺序处理条目
2. **I/O 是瓶颈**：文件系统操作是阻塞的，async 不能带来性能提升
3. **Rayon 的开销不值得**：对于大多数查找任务（<10万文件），并行化的线程创建/同步开销超过收益
4. **`-exec` 和 `-delete` 有顺序依赖**：某些动作必须在特定顺序下执行

**`BufWriter` 缓冲输出：**

```rust
stdout: BufWriter<io::StdoutLock<'static>>,
```

- `StdoutLock` 避免每次 `write!` 都获取锁
- `BufWriter` 批量刷新，减少系统调用次数
- 这对于 `-print0` 和 `-printf` 高频输出场景尤为重要

**`FindResult` 枚举：**

```rust
pub enum FindResult {
    Ok,
    Error(String),
    Quit,
}
```

替代传统的 `Result<(), Error>` + 退出码。原因：

- `Quit` 表示 `-quit` 动作的正常终止（不是错误）
- `Error` 携带描述信息但不终止遍历（与 find 的"继续处理其他文件"语义一致）
- 递归遍历中可以通过 `?` 快速传播错误

---

### 5. 类型系统设计（`types.rs`）

**`CmpOp` 通用比较运算符：**

```rust
pub enum CmpOp { Eq, Ne, Gt, Ge, Lt, Le }

impl CmpOp {
    pub fn check<T: Ord>(self, lhs: &T, rhs: &T) -> bool { ... }
}
```

泛型 `check` 方法允许同一个运算符用于比较 `u64`（size）、`i64`（time）、`u32`（uid/gid）等不同类型，避免为每种类型重复实现比较逻辑。

**`PermMode` 多模式权限匹配：**

```rust
pub enum PermMode {
    Exact(u32),      // -perm 644
    AllBits(u32),    // -perm -644（所有位都必须设置）
    AnyBit(u32),     // -perm /644（任一位设置即可）
    Symbolic(String), // -perm u=rwx,g=rx
}
```

POSIX find 的 `-perm` 有三种语义（精确匹配、所有位、任一位），加上符号表示法，用 enum 变体分别处理比用标志位更清晰。

**`FindFileType` 文件类型：**

```rust
pub enum FindFileType {
    File, Directory, Symlink, NamedPipe, Socket, BlockDev, CharDev,
}
```

每个变体对应一个字符（`f`, `d`, `l`, `p`, `s`, `b`, `c`），`from_char` 方法直接映射，无需额外的查找表。

---

## 依赖选择

| 依赖 | 用途 | 为什么选它 |
|------|------|-----------|
| `glob` | `-name`/`-path` 的 glob 匹配 | 标准库，POSIX 兼容的模式匹配 |
| `regex` | `-regex`/`-iregex` 的正则匹配 | 高性能正则引擎，支持大小写不敏感 |
| `nix` | Unix 系统调用（uid/gid 解析） | 安全的 Rust 封装，避免 `unsafe` |
| `chrono` | 时间比较（`-mtime`, `-newer`） | 成熟的日期时间库 |
| `thiserror` | 错误类型派生 | 减少样板代码 |
| `anyhow` | 顶层错误处理 | 便捷的错误链 |

**未使用的依赖（`thiserror`, `anyhow`）：**

当前代码使用 `String` 作为错误类型。引入 `thiserror`/`anyhow` 是为后续扩展预留——当需要更精细的错误类型时可以无缝迁移。

---

## 性能优化

### 1. 路径构建优化

```rust
let child_path = dir_entry.path();  // 直接使用 DirEntry::path()
```

`DirEntry::path()` 直接基于父目录路径和文件名构建，比 `entry.path().join(name)` 更高效。

### 2. 排序保证确定性输出

```rust
entries.sort_by_key(|a| a.file_name());
```

GNU find 不保证输出顺序。我们选择排序是为了：
- **可测试性**：确定性输出使测试更简单
- **可重现性**：脚本可以依赖输出顺序
- **代价可接受**：排序开销远小于 I/O 开销

### 3. `-exec {} +` 批处理

```rust
ExecArgEnd::Plus => self.exec_plus(entry, command, in_dir)
```

`-exec cmd {} +` 尽可能多地将文件名拼接到一次命令调用中，减少进程创建开销。

### 4. 单次 `stat` 调用

```rust
let metadata = if self.config.follow && !path.is_symlink() {
    fs::metadata(path)      // follow=true: stat (跟随符号链接)
} else {
    fs::symlink_metadata(path)  // follow=false: lstat (不跟随)
};
```

根据 `-L` 选项决定使用 `stat` 还是 `lstat`，避免重复系统调用。

---

## 安全性设计

### 1. 无 `unsafe` 代码

整个代码库不使用 `unsafe`。所有系统调用通过以下安全封装：

- `std::fs` — 文件操作
- `nix` — Unix 特定操作（uid/gid 解析）
- `std::process::Command` — 进程执行

### 2. 路径安全

- 使用 `PathBuf` 而非 `String` 表示路径，自动处理平台差异
- `to_string_lossy()` 处理非 UTF-8 路径（不 panic）
- `-delete` 操作有目录保护（先检查是否为目录）

### 3. 命令执行安全

- `-exec` 的 `{}` 替换使用完整路径，避免路径注入
- `Stdio::null()` 防止子进程继承 stdin
- `-ok` 提供交互式确认，防止误操作

### 4. 符号链接处理

```rust
let metadata = if self.config.follow && !path.is_symlink() {
    fs::metadata(path)
} else {
    fs::symlink_metadata(path)
};
```

正确区分 `stat` 和 `lstat`，避免：
- 无限循环（`-follow` 时不递归跟随已跟随的链接）
- 环形链接检测（通过 `-xdev` 限制设备边界）

---

## 与 GNU find 的差异

| 特性 | GNU find | RustFind |
|------|----------|----------|
| 输出顺序 | 未定义（通常 inode 顺序） | 字母排序（确定性） |
| `-printf` 格式符 | 40+ | 核心子集（`%p`, `%f`, `%s`, `%m`, `%t` 等） |
| `-newerXY` 的 `t` 参数 | 支持 | 简化（返回 Unknown） |
| `-fstype` | 完整文件系统类型检查 | 简化（总是 True） |
| 并行遍历 | 单线程 | 单线程（设计上可扩展） |
| 错误处理 | 跳过并继续 | 跳过并继续，stderr 输出 |
| 退出码 | 0/1/2 | 0/1 |

---

## 未来扩展方向

1. **并行遍历**：使用 Rayon 对 `process_children` 进行并行化
2. **`-printf` 完整实现**：支持所有 GNU find 格式符
3. **`-fstype` 完整支持**：通过 `statfs` 获取文件系统类型
4. **错误类型系统**：使用 `thiserror` 定义结构化错误
5. **`-newerXY` 的 `t` 参数**：支持时间字符串解析
6. **跨平台支持**：Windows 上的文件类型检测和权限模型
7. **性能监控**：内置 `-D` 调试选项，输出遍历统计

---

## 代码统计

| 模块 | 行数 | 职责 |
|------|------|------|
| `main.rs` | ~220 | CLI 解析、表达式构建 |
| `types.rs` | ~260 | 共享类型、权限解析 |
| `ast.rs` | ~975 | AST 定义、30+ 谓词求值 |
| `parser.rs` | ~620 | 表达式解析、操作符优先级 |
| `engine.rs` | ~615 | 遍历引擎、动作执行、格式化 |
| **总计** | **~2690** | |

依赖数量：5 个直接依赖（`glob`, `regex`, `nix`, `chrono`, `thiserror`），其中 `thiserror` 和 `anyhow` 为预留。
