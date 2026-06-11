# RustFind 使用说明

## 目录

- [安装](#安装)
- [快速开始](#快速开始)
- [命令语法](#命令语法)
- [遍历选项](#遍历选项)
- [谓词（测试条件）](#谓词测试条件)
  - [名称匹配](#名称匹配)
  - [文件类型](#文件类型)
  - [文件大小](#文件大小)
  - [时间相关](#时间相关)
  - [权限](#权限)
  - [所有权](#所有权)
  - [文件状态](#文件状态)
  - [inode 和链接](#inode-和链接)
- [逻辑运算符](#逻辑运算符)
- [动作](#动作)
  - [输出动作](#输出动作)
  - [执行动作](#执行动作)
  - [文件操作动作](#文件操作动作)
- [-printf 格式符](#-printf-格式符)
- [实用示例](#实用示例)
- [与 GNU find 的兼容性](#与-gnu-find-的兼容性)
- [常见问题](#常见问题)

---

## 安装

### 从源码编译

```bash
cd rustfind
cargo build --release
```

编译完成后，可执行文件位于 `target/release/rustfind`。

可选：将其安装到系统路径：

```bash
cargo install --path .
# 安装到 ~/.cargo/bin/rustfind
```

### 编译选项

`Cargo.toml` 已配置发布优化：

```toml
[profile.release]
opt-level = 3    # 最高级别优化
lto = true       # 链接时优化
codegen-units = 1  # 单编译单元（更好的优化）
strip = true     # 去除调试符号
```

---

## 快速开始

```bash
# 列出当前目录下所有文件
rustfind .

# 查找所有 .rs 文件
rustfind . -name "*.rs"

# 查找大于 1MB 的文件
rustfind . -size +1M

# 查找最近 7 天修改过的文件
rustfind . -mtime -7

# 删除空文件
rustfind . -type f -empty -delete
```

---

## 命令语法

```
rustfind [选项] [路径...] [表达式]
```

### 基本规则

1. **路径在前，表达式在后**（惯例，非强制）：
   ```bash
   rustfind /var/log -name "*.log"
   #            ^路径    ^表达式
   ```

2. **没有指定路径时，默认当前目录**：
   ```bash
   rustfind -name "*.txt"
   # 等价于
   rustfind . -name "*.txt"
   ```

3. **没有指定表达式时，默认 `-print`**：
   ```bash
   rustfind /tmp
   # 等价于
   rustfind /tmp -print
   ```

4. **多个路径**：
   ```bash
   rustfind /var/log /tmp -name "*.log"
   # 在 /var/log 和 /tmp 中查找
   ```

5. **`--` 分隔符**：停止选项解析，后续参数全部视为路径或表达式：
   ```bash
   rustfind -- -mydir -name "*.txt"
   #                          ^表达式
   #      ^路径（以 - 开头）
   ```

---

## 遍历选项

这些选项影响目录遍历行为，必须放在表达式之前。

### `-maxdepth n`

限制向下遍历的最大深度。`n=0` 表示仅搜索起始路径本身。

```bash
rustfind . -maxdepth 1          # 仅当前目录（不递归）
rustfind . -maxdepth 2          # 最多向下 2 层
rustfind / -maxdepth 3 -name "passwd"  # 在 / 下最多 3 层查找 passwd
```

### `-mindepth n`

忽略前 `n` 层的条目。

```bash
rustfind . -mindepth 1          # 跳过起始目录本身
rustfind . -mindepth 2 -maxdepth 3  # 只处理第 2-3 层
```

### `-depth`

深度优先遍历：先处理目录内容，再处理目录本身。用于 `-delete` 删除空目录。

```bash
rustfind . -type d -empty -depth -delete
# 先删除子目录，再删除父目录
```

### `-daystart`

从今天的 00:00 开始计算时间，而不是从当前时刻往前推。

```bash
# 当前时间 15:00
rustfind . -mtime 0
# 修改时间在 24 小时内的文件（00:00 到 15:00）

rustfind . -daystart -mtime 0
# 修改时间在今天（00:00 之后）的文件
```

### `-follow` / `-L`

跟随符号链接。注意：这可能导致循环。

```bash
rustfind / -L -name "config"
# 跟随符号链接查找 config
```

### `-noleaf`

不假设 Unix 目录优化（即不假设 `.` 和 `..` 是目录中仅有的非硬链接条目）。在非 Unix 系统上自动生效。

### `-xdev` / `-mount`

不跨越文件系统边界。例如在 `/` 搜索时不会进入 `/proc`、`/sys` 等。

```bash
rustfind / -xdev -name "*.log"
# 只在根文件系统上搜索
```

### `-H`

仅跟随命令行参数中的符号链接（不影响遍历过程中的链接）。

### `-P`（默认）

从不跟随符号链接。

---

## 谓词（测试条件）

谓词对每个文件/目录进行测试，返回真或假。

### 名称匹配

#### `-name pattern`

按文件名 glob 模式匹配。模式中的 `*`、`?`、`[...]` 有特殊含义。**必须用引号包裹**，防止 shell 展开。

```bash
rustfind . -name "*.rs"              # 所有 .rs 文件
rustfind . -name "Makefile"          # 精确匹配
rustfind . -name "*test*"            # 包含 test 的文件名
rustfind . -name "[A-Z]*"            # 以大写字母开头
rustfind . -name "*.??"              # 扩展名恰好 2 个字符
```

**glob 模式语法：**

| 模式 | 含义 | 示例 |
|------|------|------|
| `*` | 匹配任意字符序列 | `*.txt` 匹配 `a.txt`、`hello.txt` |
| `?` | 匹配任意单个字符 | `?.txt` 匹配 `a.txt`，不匹配 `ab.txt` |
| `[abc]` | 匹配方括号内任一字符 | `[aeiou]` 匹配元音字母 |
| `[!abc]` | 不匹配方括号内字符 | `[!0-9]` 匹配非数字 |
| `\\` | 转义特殊字符 | `\\*` 匹配字面量 `*` |

#### `-iname pattern`

与 `-name` 相同，但忽略大小写。

```bash
rustfind . -iname "*.JPG"           # 匹配 .jpg、.JPG、.Jpg 等
rustfind . -iname "readme*"         # 匹配 README、Readme、readme 等
```

#### `-path pattern`

按完整路径 glob 模式匹配。

```bash
rustfind . -path "*/src/*.rs"       # 路径中包含 src/ 的 .rs 文件
rustfind . -path "./target/*"       # target 目录下的所有文件
```

#### `-ipath pattern`

与 `-path` 相同，但忽略大小写。

#### `-regex pattern`

按完整路径正则表达式匹配（ERE 语法）。

```bash
rustfind . -regex ".*\\.rs$"        # 所有 .rs 文件
rustfind . -regex ".*/src/.*\\.rs"  # src 目录下的 .rs 文件
```

#### `-iregex pattern`

与 `-regex` 相同，但忽略大小写。

#### `-lname pattern`

匹配符号链接目标的 glob 模式。

```bash
rustfind . -lname "*/lib/*"         # 链接目标路径包含 /lib/ 的符号链接
```

#### `-ilname pattern`

与 `-lname` 相同，但忽略大小写。

---

### 文件类型

#### `-type c`

按文件类型匹配。`c` 是以下字符之一：

| 字符 | 类型 | 说明 |
|------|------|------|
| `f` | 普通文件 | |
| `d` | 目录 | |
| `l` | 符号链接 | |
| `p` | 命名管道 (FIFO) | |
| `s` | 套接字 | |
| `b` | 块设备 | |
| `c` | 字符设备 | |

```bash
rustfind . -type f                  # 只查找文件
rustfind . -type d                  # 只查找目录
rustfind . -type l                  # 只查找符号链接
```

#### `-xtype c`

与 `-type` 类似，但对符号链接测试的是**链接目标**的类型（而不是链接本身）。如果未启用 `-L`，则 `-xtype l` 匹配指向非符号链接的链接。

```bash
rustfind . -xtype f                 # 指向普通文件的链接（或非链接的普通文件）
```

---

### 文件大小

#### `-size n[单位]`

按文件大小匹配。

**比较方式：**

| 前缀 | 含义 |
|------|------|
| 无 | 大小**等于** n（以块为单位） |
| `+` | 大于 n |
| `-` | 小于 n |

**单位后缀：**

| 后缀 | 单位 | 示例 |
|------|------|------|
| 无 / `c` | 字节 | `-size 100c` = 100 字节 |
| `w` | 512 字节块 | `-size 1w` = 512 字节 |
| `b` | 512 字节块 | `-size 1b` = 512 字节（同 `w`） |
| `k` / `K` | 千字节 (1024) | `-size 10k` = 10 KB |
| `M` | 兆字节 (1024²) | `-size 1M` = 1 MB |
| `G` | 吉字节 (1024³) | `-size 1G` = 1 GB |

```bash
rustfind . -size +1M                # 大于 1MB 的文件
rustfind . -size -100c              # 空文件（0 字节）
rustfind . -size +10k -size -1M     # 10KB 到 1MB 之间的文件
```

---

### 时间相关

时间谓词使用整数天或分钟，含义如下：

| 值 | 含义 |
|----|------|
| `+n` | 超过 n 天/分钟**之前** |
| `n` | 恰好 n 天/分钟**之前**（即 n 到 n+1 天/分钟之间） |
| `-n` | 最近 n 天/分钟**之内** |

#### `-mtime n`

按修改时间（天）匹配。

```bash
rustfind . -mtime 0                 # 最近 24 小时内修改的文件
rustfind . -mtime +30               # 30 天前修改的文件
rustfind . -mtime -7                # 最近 7 天内修改的文件
rustfind . -mtime 1                 # 昨天修改的文件
```

#### `-atime n`

按访问时间（天）匹配。

```bash
rustfind . -atime -1                # 最近被访问过的文件
```

#### `-ctime n`

按状态改变时间（天）匹配。

```bash
rustfind . -ctime -1                # 最近状态改变的文件
```

#### `-mmin n`

按修改时间（分钟）匹配。

```bash
rustfind . -mmin -30                # 最近 30 分钟内修改的文件
rustfind . -mmin +60                # 60 分钟前修改的文件
rustfind . -mmin 120                # 120 分钟前修改的文件
```

#### `-amin n`

按访问时间（分钟）匹配。

#### `-cmin n`

按状态改变时间（分钟）匹配。

#### `-newer file`

比参考文件更新的文件。

```bash
touch /tmp/reference
# ... 过一段时间 ...
rustfind . -newer /tmp/reference    # 比 reference 更新的文件
```

---

### 权限

#### `-mode mode`

按权限位匹配。

**八进制模式：**

| 写法 | 含义 |
|------|------|
| `644` | 权限恰好为 644 |
| `-644` | 所有指定的位都必须设置（AND） |
| `/644` | 任一指定的位已设置即可（OR） |
| `+644` | 同 `/644`（POSIX 兼容） |

```bash
rustfind . -perm 644                # 权限恰好是 rw-r--r--
rustfind . -perm -u+x              # 所有者有执行权限
rustfind . -perm /o+w              # 其他用户有写权限
rustfind . -perm -664              # 所有者和组有读写，其他有读
```

**符号模式：**

```bash
rustfind . -perm u=rwx             # 所有者有 rwx
rustfind . -perm g=rx,o=r          # 组 rx，其他 r
rustfind . -perm u=rwx,g=rx,o=     # 所有者 rwx，组 rx，其他无
```

**符号模式语法：**

| 字符 | 作用域 |
|------|--------|
| `u` | 所有者 (user) |
| `g` | 组 (group) |
| `o` | 其他 (other) |
| `a` | 所有 (all) |

| 操作符 | 含义 |
|--------|------|
| `=` | 精确设置 |
| `+` | 添加权限 |
| `-` | 移除权限 |

---

### 所有权

#### `-user name`

按所有者名称或 UID 匹配。

```bash
rustfind . -user postgres           # postgres 用户拥有的文件
rustfind . -user 1000               # UID 1000 拥有的文件
```

#### `-group name`

按组名称或 GID 匹配。

```bash
rustfind . -group docker            # docker 组的文件
```

#### `-uid n`

按数字用户 ID 匹配。

#### `-gid n`

按数字组 ID 匹配。

#### `-nouser`

没有已知所有者的文件。

#### `-nogroup`

没有已知组的文件。

---

### 文件状态

#### `-empty`

空文件或空目录。

```bash
rustfind . -type f -empty           # 空文件
rustfind . -type d -empty           # 空目录
```

#### `-readable`

当前用户可读的文件。

#### `-writable`

当前用户可写的文件。

#### `-executable`

当前用户可执行的文件。

---

### inode 和链接

#### `-inum n`

按 inode 号匹配。

```bash
# 查找硬链接
INODE=$(stat -c %i myfile)
rustfind . -inum $INODE
```

#### `-links n`

按硬链接数匹配。

```bash
rustfind . -links +1                # 有多个硬链接的文件
rustfind . -links 1                 # 只有一个硬链接的文件
```

#### `-samefile path`

与指定文件具有相同 inode 的文件（即硬链接）。

```bash
rustfind . -samefile important.txt
# 找到 important.txt 的所有硬链接
```

---

## 逻辑运算符

### 隐式 AND

相邻的谓词自动用 AND 连接：

```bash
rustfind . -name "*.rs" -type f
# 等价于
rustfind . -name "*.rs" -a -type f
```

### `-and` / `-a`

显式逻辑与：

```bash
rustfind . -name "*.rs" -and -size +10k
```

### `-or` / `-o`

逻辑或：

```bash
rustfind . -name "*.rs" -o -name "*.toml"
```

### `-not` / `!`

逻辑非：

```bash
rustfind . -not -name "*.rs"        # 非 .rs 文件
rustfind . ! -type f                # 非普通文件
```

### `( expr )`

分组（括号必须转义或引用，防止 shell 解释）：

```bash
rustfind . \( -name "*.rs" -o -name "*.toml" \)
# 查找 .rs 或 .toml 文件

rustfind . \( -type f -size +1M \) -o \( -type d -empty \)
# 大于 1MB 的文件 或 空目录
```

**优先级（从低到高）：**

1. `-or` / `-o`
2. 隐式 AND / `-and` / `-a`
3. `-not` / `!`
4. `( ... )` 分组

---

## 动作

动作产生副作用（输出、执行命令、删除文件等）。如果没有指定任何动作，默认添加 `-print`。

### 输出动作

#### `-print`

输出完整路径，每行一个。

```bash
rustfind . -name "*.rs" -print
# ./src/main.rs
# ./src/lib.rs
```

#### `-print0`

输出完整路径，以 null 字符（`\0`）分隔。用于处理含特殊字符的文件名。

```bash
rustfind . -name "*.log" -print0 | xargs -0 rm
```

#### `-printf format`

按格式输出。详见 [-printf 格式符](#-printf-格式符)。

```bash
rustfind . -printf "%p %s %t\n"
# 输出：路径 大小 修改时间
```

#### `-ls`

以 `ls -dils` 格式输出。

```bash
rustfind . -type f -ls
# 123456 -rw-r--r-- 1 postgres postgres 1234 Jun 11 10:00 ./src/main.rs
```

#### `-fls file`

将 `-ls` 输出追加到文件。

```bash
rustfind . -type f -fls /tmp/results.txt
```

#### `-fprint file`

将 `-print` 输出追加到文件。

```bash
rustfind . -name "*.log" -fprint /tmp/logs.txt
```

#### `-fprintf file format`

将 `-printf` 输出追加到文件。

```bash
rustfind . -fprintf /tmp/report.txt "%p %s\n"
```

---

### 执行动作

#### `-exec cmd \;`

对每个匹配的文件执行命令。`{}` 被替换为文件路径。`\;` 是命令终止符（`;` 必须转义，防止 shell 解释）。

```bash
rustfind . -name "*.bak" -exec rm {} \;
# 对每个 .bak 文件执行 rm

rustfind . -type f -exec file {} \;
# 查看每个文件的类型
```

#### `-exec cmd {} +`

与 `-exec \;` 类似，但尽可能多地将文件名拼接到一次命令调用中（类似 `xargs`）。

```bash
rustfind . -name "*.log" -exec wc -l {} +
# 一次调用 wc -l 处理多个文件，减少进程创建开销
```

**`\;` 与 `+` 的区别：**

| 特性 | `\;` | `+` |
|------|------|-----|
| 执行次数 | 每个文件一次 | 尽可能少 |
| `{}` 替换 | 每个文件一个 `{}` | 所有 `{}` 替换为文件列表 |
| 性能 | 较慢（多次 fork） | 较快（批量处理） |

#### `-execdir cmd \;`

与 `-exec` 类似，但在匹配文件所在的目录中执行命令。

```bash
rustfind . -name "Makefile" -execdir make \;
# 在每个包含 Makefile 的目录中执行 make
```

#### `-ok cmd \;`

与 `-exec` 类似，但每次执行前会提示确认。

```bash
rustfind . -name "*.old" -ok rm {} \;
# 删除前会询问：./foo.old: execute rm ./foo.old? [y/N]
```

#### `-okdir cmd \;`

与 `-execdir` 类似，但每次执行前会提示确认。

---

### 文件操作动作

#### `-delete`

删除匹配的文件。对目录仅在为空时删除。**建议与 `-depth` 配合使用**，确保先删除子内容。

```bash
# 安全删除空目录
rustfind . -type d -empty -depth -delete

# 删除所有 .tmp 文件
rustfind . -type f -name "*.tmp" -delete
```

#### `-quit`

立即退出，不继续遍历。

```bash
rustfind . -type f -print -quit
# 只输出第一个找到的文件
```

---

## -printf 格式符

`-printf` 支持以下格式符：

| 格式符 | 含义 | 示例输出 |
|--------|------|----------|
| `%p` | 完整路径 | `./src/main.rs` |
| `%f` | 文件名（不含路径） | `main.rs` |
| `%P` | 路径（相对于起始目录） | `src/main.rs` |
| `%h` | 父目录路径 | `./src` |
| `%d` | 目录深度 | `2` |
| `%D` | inode 号（八进制） | `123456` |
| `%i` | inode 号（十进制） | `123456` |
| `%m` | 权限位（八进制） | `644` |
| `%s` | 文件大小（字节） | `12345` |
| `%t` | 修改时间（Unix 时间戳） | `1718064000` |
| `%T` | 修改时间（YYYY-MM-DD HH:MM:SS） | `2024-06-11 10:00:00` |
| `%Y` | 修改年份 | `2024` |
| `%%` | 字面量 `%` | `%` |

**转义序列：**

| 序列 | 含义 |
|------|------|
| `\n` | 换行 |
| `\t` | 制表符 |
| `\\` | 字面量 `\` |

**示例：**

```bash
rustfind . -printf "%p\t%s bytes\t%T\n"
# ./src/main.rs    12345 bytes   2024-06-11 10:00:00

rustfind . -type f -printf "%f\n" | sort
# 按文件名排序输出所有文件

rustfind . -printf "%p\0" | xargs -0 ls -l
# 用 null 分隔，安全处理特殊文件名
```

---

## 实用示例

### 日常使用

```bash
# 查找项目中的 Rust 源文件
rustfind . -name "*.rs" -not -path "*/target/*"

# 查找大文件
rustfind / -xdev -size +100M -type f

# 查找最近修改的文件
rustfind . -mmin -30 -type f

# 查找空目录
rustfind . -type d -empty
```

### 代码搜索

```bash
# 查找所有 TODO 注释所在的文件
rustfind . -name "*.rs" -exec grep -l "TODO" {} +

# 查找超过 500 行的源文件
rustfind . -name "*.rs" -exec wc -l {} + | sort -rn | head -20
```

### 清理操作

```bash
# 删除所有 .pyc 文件
rustfind . -name "__pycache__" -type d -exec rm -rf {} +

# 查找并删除空文件
rustfind . -type f -empty -delete

# 查找 30 天前的日志文件
rustfind /var/log -name "*.log" -mtime +30
```

### 权限审计

```bash
# 查找所有可写的系统文件
rustfind / -xdev -type f -perm -o+w

# 查找 SUID 文件
rustfind / -xdev -perm -4000 -type f

# 查找所有者不存在的文件
rustfind / -xdev -nouser
```

### 磁盘分析

```bash
# 查找最大的 10 个文件
rustfind . -type f -printf "%s %p\n" | sort -rn | head -10

# 按扩展名统计文件数量
rustfind . -type f -printf "%f\n" | sed 's/.*\.//' | sort | uniq -c | sort -rn

# 查找所有大于 1GB 的文件
rustfind / -xdev -size +1G -type f -printf "%s %p\n"
```

### 备份和同步

```bash
# 查找最近 24 小时修改的文件，用于增量备份
rustfind . -type f -mtime -1 -print0 | tar --null -T - -czf backup.tar.gz

# 列出符号链接（检查断链）
rustfind . -type l -exec test ! -e {} \; -print
```

### 批量操作

```bash
# 批量重命名：将所有 .txt 改为 .md
rustfind . -name "*.txt" -exec bash -c 'mv "$1" "${1%.txt}.md"' _ {} \;

# 批量修改权限
rustfind . -type f -name "*.sh" -exec chmod +x {} +

# 交互式删除
rustfind . -name "*.old" -ok rm {} \;
```

---

## 与 GNU find 的兼容性

### 完全兼容

- 所有标准 POSIX 谓词
- 操作符优先级和结合性
- `-exec` 的 `\;` 和 `+` 语法
- glob 模式语法
- 八进制和符号权限模式

### 差异

| 特性 | GNU find | RustFind |
|------|----------|----------|
| 输出顺序 | 未定义 | 字母排序 |
| `-printf` 格式符 | 40+ 种 | 核心子集 |
| `-newerXY t` | 支持时间字符串 | 返回 Unknown |
| `-fstype` | 完整检测 | 简化（总是 True） |
| `-w` 单位 | 无 | 支持（等同 `b`） |
| 错误处理 | stderr + 继续 | stderr + 继续 |

---

## 常见问题

### Q: 如何处理含空格的文件名？

使用 `-print0` 配合 `xargs -0`：

```bash
rustfind . -name "*.txt" -print0 | xargs -0 cat
```

### Q: `-size` 的单位是什么？

默认单位是 512 字节块。推荐显式指定单位：

```bash
rustfind . -size +100c    # 100 字节
rustfind . -size +10k     # 10 KB
rustfind . -size +1M      # 1 MB
```

### Q: 为什么 `-exec` 后的 `;` 必须转义？

因为 `;` 在 shell 中是命令分隔符。使用 `\;` 或单引号 `';'` 都可以：

```bash
rustfind . -exec echo {} \;
rustfind . -exec echo {} ';'
```

### Q: 如何查找硬链接？

使用 `-samefile`：

```bash
rustfind . -samefile important.txt
```

或使用 `-links` 查找多个硬链接的文件：

```bash
rustfind . -type f -links +1
```

### Q: `-perm` 的 `-` 和 `/` 有什么区别？

| 写法 | 语义 | 示例 |
|------|------|------|
| `-644` | 所有指定的位都设置 | `-perm -644` = rw-r--r-- 或更多 |
| `/644` | 任一指定的位设置 | `-perm /644` = 任何用户有读或写 |
| `644` | 精确匹配 | `-perm 644` = 恰好 rw-r--r-- |
