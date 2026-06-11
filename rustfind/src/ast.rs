use crate::types::*;
use std::path::{Path, PathBuf};

/// The core expression tree for find's predicate language.
///
/// Expressions are composed of predicates, actions, and logical operators.
/// The tree is evaluated against each filesystem entry during traversal.
#[derive(Debug, Clone)]
pub enum Expr {
    /// Logical AND: both operands must be true
    And(Box<Expr>, Box<Expr>),
    /// Logical OR: at least one operand must be true
    Or(Box<Expr>, Box<Expr>),
    /// Logical NOT: negate the operand
    Not(Box<Expr>),
    /// A leaf predicate (test condition)
    Predicate(Predicate),
    /// An action (print, exec, delete, etc.)
    Action(Action),
    /// Always evaluates to true (used as default action)
    AlwaysTrue,
}

impl Expr {
    pub fn and(self, other: Expr) -> Self {
        match (&self, &other) {
            (Self::AlwaysTrue, _) => other,
            (_, Self::AlwaysTrue) => self,
            _ => Self::And(Box::new(self), Box::new(other)),
        }
    }

    pub fn or(self, other: Expr) -> Self {
        Self::Or(Box::new(self), Box::new(other))
    }

    pub fn not(self) -> Self {
        Self::Not(Box::new(self))
    }

    pub fn is_always_true(&self) -> bool {
        matches!(self, Self::AlwaysTrue)
    }

    /// Collect all actions in the expression tree
    pub fn collect_actions(&self, actions: &mut Vec<Action>) {
        match self {
            Self::And(l, r) | Self::Or(l, r) => {
                l.collect_actions(actions);
                r.collect_actions(actions);
            }
            Self::Not(e) => e.collect_actions(actions),
            Self::Action(a) => actions.push(a.clone()),
            Self::Predicate(_) | Self::AlwaysTrue => {}
        }
    }

    /// Check if the expression tree contains any actions
    pub fn has_actions(&self) -> bool {
        match self {
            Self::And(l, r) | Self::Or(l, r) => l.has_actions() || r.has_actions(),
            Self::Not(e) => e.has_actions(),
            Self::Action(_) => true,
            Self::Predicate(_) | Self::AlwaysTrue => false,
        }
    }

    /// Evaluate the expression against an entry
    pub fn eval(&self, entry: &FindEntry, ctx: &EvalCtx) -> TriBool {
        match self {
            Self::And(l, r) => {
                let lv = l.eval(entry, ctx);
                if lv == TriBool::False {
                    return TriBool::False;
                }
                let rv = r.eval(entry, ctx);
                if lv == TriBool::True && rv == TriBool::True {
                    TriBool::True
                } else if lv == TriBool::False || rv == TriBool::False {
                    TriBool::False
                } else {
                    TriBool::Unknown
                }
            }
            Self::Or(l, r) => {
                let lv = l.eval(entry, ctx);
                if lv == TriBool::True {
                    return TriBool::True;
                }
                let rv = r.eval(entry, ctx);
                if lv == TriBool::True || rv == TriBool::True {
                    TriBool::True
                } else if lv == TriBool::Unknown || rv == TriBool::Unknown {
                    TriBool::Unknown
                } else {
                    TriBool::False
                }
            }
            Self::Not(e) => match e.eval(entry, ctx) {
                TriBool::True => TriBool::False,
                TriBool::False => TriBool::True,
                TriBool::Unknown => TriBool::Unknown,
            },
            Self::Predicate(p) => p.eval(entry, ctx),
            Self::Action(_) => TriBool::True, // actions always "match"
            Self::AlwaysTrue => TriBool::True,
        }
    }
}

/// Evaluation context (current time, etc.)
#[derive(Debug)]
pub struct EvalCtx {
    pub now: chrono::DateTime<chrono::Local>,
    pub follow: bool,
}

impl Default for EvalCtx {
    fn default() -> Self {
        Self {
            now: chrono::Local::now(),
            follow: false,
        }
    }
}

/// Predicate: a test condition applied to each entry
#[derive(Debug, Clone)]
pub enum Predicate {
    /// -name pattern: match by filename glob
    Name {
        pattern: String,
        case_insensitive: bool,
    },
    /// -path pattern / -wholename pattern: match by full path glob
    Path {
        pattern: String,
        case_insensitive: bool,
    },
    /// -regex pattern: match by full path regex
    Regex {
        pattern: String,
        case_insensitive: bool,
    },
    /// -ipath pattern: case-insensitive path glob
    Ipath {
        pattern: String,
    },
    /// -iregex pattern: case-insensitive regex
    Iregex {
        pattern: String,
    },

    /// -type c: match by file type
    Type(FindFileType),
    /// -xtype c: match by type of symlink target (or symlink itself if not following)
    Xtype(FindFileType),

    /// -size n[bcwkMG]: file size comparison
    Size {
        op: CmpOp,
        amount: u64,
        unit: SizeUnit,
    },

    /// -mtime n: modification time in days
    Mtime {
        op: CmpOp,
        days: i64,
    },
    /// -atime n: access time in days
    Atime {
        op: CmpOp,
        days: i64,
    },
    /// -ctime n: change time in days
    Ctime {
        op: CmpOp,
        days: i64,
    },

    /// -mmin n: modification time in minutes
    Mmin {
        op: CmpOp,
        minutes: i64,
    },
    /// -amin n: access time in minutes
    Amin {
        op: CmpOp,
        minutes: i64,
    },
    /// -cmin n: change time in minutes
    Cmin {
        op: CmpOp,
        minutes: i64,
    },

    /// -newer ref: newer than reference file
    Newer {
        reference: PathBuf,
    },
    /// -newerXY t: compare timestamps (GNU extension)
    NewerXY {
        x: char,
        y: char,
        reference: PathBuf,
    },

    /// -perm mode: permission match
    Perm(PermMode),

    /// -user name: match owner by name
    User(String),
    /// -group name: match group by name
    Group(String),
    /// -uid n: match by numeric user ID
    Uid(u32),
    /// -gid n: match by numeric group ID
    Gid(u32),

    /// -nouser: no known user
    Nouser,
    /// -nogroup: no known group
    Nogroup,

    /// -empty: empty file or directory
    Empty,

    /// -readable: test if file is readable
    Readable,
    /// -writable: test if file is writable
    Writable,
    /// -executable: test if file is executable
    Executable,

    /// -inum n: match by inode number
    Inum(u64),
    /// -links n: match by hard link count
    Links {
        op: CmpOp,
        count: u64,
    },

    /// -samefile name: same inode as reference file
    Samefile {
        reference: PathBuf,
    },

    /// -fstype type: filesystem type
    Fstype(String),

    /// -maxdepth n: limit traversal depth
    MaxDepth(usize),
    /// -mindepth n: minimum traversal depth
    MinDepth(usize),

    /// -daystart: measure time from start of today
    DayStart,
    /// -mount / -xdev: don't cross filesystem boundaries
    Xdev,
    /// -noleaf: don't assume Unix directory optimization
    Noleaf,
    /// -depth: process directory contents before the directory itself
    DepthFirst,

    /// -lname pattern: match symlink target by glob
    Lname {
        pattern: String,
    },
    /// -ilname pattern: case-insensitive symlink target glob
    Ilname {
        pattern: String,
    },

    /// -printf format: printf-style output (not yet implemented)
    Printf(String),

    /// -fprintf file format: fprintf to file (not yet implemented)
    Fprintf {
        file: PathBuf,
        format: String,
    },

    /// -fls file: ls output to file (not yet implemented)
    Fls {
        file: PathBuf,
    },

    /// -ls: ls-style output
    Ls,

    /// Group reference for depth-first processing
    DepthFirstGroup,
    MaxDepthGroup,
    MinDepthGroup,
}

impl Predicate {
    pub fn eval(&self, entry: &FindEntry, ctx: &EvalCtx) -> TriBool {
        match self {
            Self::Name {
                pattern,
                case_insensitive,
            } => eval_name(entry, pattern, *case_insensitive),
            Self::Path {
                pattern,
                case_insensitive,
            } => eval_path(entry, pattern, *case_insensitive),
            Self::Regex {
                pattern,
                case_insensitive,
            } => eval_regex(entry, pattern, *case_insensitive),
            Self::Ipath { pattern } => eval_path(entry, pattern, true),
            Self::Iregex { pattern } => eval_regex(entry, pattern, true),

            Self::Type(ft) => eval_type(entry, *ft),
            Self::Xtype(ft) => eval_xtype(entry, *ft, ctx.follow),

            Self::Size { op, amount, unit } => eval_size(entry, *op, *amount, *unit),

            Self::Mtime { op, days } => eval_time(entry, TimeField::Modify, *op, *days, ctx),
            Self::Atime { op, days } => eval_time(entry, TimeField::Access, *op, *days, ctx),
            Self::Ctime { op, days } => eval_time(entry, TimeField::Change, *op, *days, ctx),

            Self::Mmin { op, minutes } => {
                eval_minutes(entry, TimeField::Modify, *op, *minutes, ctx)
            }
            Self::Amin { op, minutes } => {
                eval_minutes(entry, TimeField::Access, *op, *minutes, ctx)
            }
            Self::Cmin { op, minutes } => {
                eval_minutes(entry, TimeField::Change, *op, *minutes, ctx)
            }

            Self::Newer { reference } => eval_newer(entry, reference),
            Self::NewerXY { x, y, reference } => eval_newer_xy(entry, *x, *y, reference, ctx),

            Self::Perm(mode) => eval_perm(entry, mode),
            Self::User(name) => eval_user(entry, name),
            Self::Group(name) => eval_group(entry, name),
            Self::Uid(uid) => eval_uid(entry, *uid),
            Self::Gid(gid) => eval_gid(entry, *gid),

            Self::Nouser => eval_nouser(entry),
            Self::Nogroup => eval_nogroup(entry),

            Self::Empty => eval_empty(entry),
            Self::Readable => eval_readable(entry),
            Self::Writable => eval_writable(entry),
            Self::Executable => eval_executable(entry),

            Self::Inum(ino) => eval_inum(entry, *ino),
            Self::Links { op, count } => eval_links(entry, *op, *count),

            Self::Samefile { reference } => eval_samefile(entry, reference),

            Self::Lname { pattern } => eval_lname(entry, pattern, false),
            Self::Ilname { pattern } => eval_lname(entry, pattern, true),

            // These are traversal options, not per-entry predicates
            Self::MaxDepth(_)
            | Self::MinDepth(_)
            | Self::DepthFirst
            | Self::DayStart
            | Self::Xdev
            | Self::Noleaf
            | Self::DepthFirstGroup
            | Self::MaxDepthGroup
            | Self::MinDepthGroup => TriBool::True,

            Self::Fstype(_) => TriBool::True, // simplified

            // Actions treated as predicates that always match
            Self::Ls | Self::Printf(_) | Self::Fprintf { .. } | Self::Fls { .. } => TriBool::True,
        }
    }
}

/// Action: side-effect operations on matching entries
#[derive(Debug, Clone)]
pub enum Action {
    /// -print: print path with newline
    Print,
    /// -print0: print path with null terminator
    Print0,
    /// -print format: printf-style output
    PrintF(String),
    /// -exec cmd {} \;: execute command
    Exec {
        command: Vec<String>,
        arg_end: ExecArgEnd,
    },
    /// -execdir cmd {} \;: execute command in entry's directory
    ExecDir {
        command: Vec<String>,
        arg_end: ExecArgEnd,
    },
    /// -ok cmd \;: interactive exec
    Ok {
        command: Vec<String>,
        arg_end: ExecArgEnd,
    },
    /// -okdir cmd \;: interactive execdir
    OkDir {
        command: Vec<String>,
        arg_end: ExecArgEnd,
    },
    /// -delete: remove the file
    Delete,
    /// -fls file: ls output to file
    Fls { file: PathBuf },
    /// -fprint file: print to file
    FPrint { file: PathBuf },
    /// -fprintf file format: fprintf to file
    FPrintF { file: PathBuf, format: String },
    /// -quit: exit immediately
    Quit,
    /// -ls: ls-style output
    Ls,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecArgEnd {
    /// {} \; — each file individually
    Semi,
    /// {} + — batch files
    Plus,
}

// ───────────────────────────── Predicate evaluation helpers ──────────────────

fn eval_name(entry: &FindEntry, pattern: &str, case_insensitive: bool) -> TriBool {
    let name = entry.file_name_str();
    if glob_match(pattern, name, case_insensitive) {
        TriBool::True
    } else {
        TriBool::False
    }
}

fn eval_path(entry: &FindEntry, pattern: &str, case_insensitive: bool) -> TriBool {
    let path_str = entry.path.to_string_lossy();
    if glob_match(pattern, &path_str, case_insensitive) {
        TriBool::True
    } else {
        TriBool::False
    }
}

fn eval_regex(entry: &FindEntry, pattern: &str, case_insensitive: bool) -> TriBool {
    let path_str = entry.path.to_string_lossy();
    let result = if case_insensitive {
        regex::RegexBuilder::new(pattern)
            .case_insensitive(true)
            .build()
    } else {
        regex::Regex::new(pattern)
    };
    match result {
        Ok(re) => {
            if re.is_match(&path_str) {
                TriBool::True
            } else {
                TriBool::False
            }
        }
        Err(_) => TriBool::False, // invalid regex → no match
    }
}

fn eval_type(entry: &FindEntry, expected: FindFileType) -> TriBool {
    let ft = entry.metadata.file_type();
    let matches = match expected {
        FindFileType::File => ft.is_file(),
        FindFileType::Directory => ft.is_dir(),
        FindFileType::Symlink => ft.is_symlink(),
        FindFileType::NamedPipe => is_named_pipe(ft),
        FindFileType::Socket => is_socket(ft),
        FindFileType::BlockDev => is_block_dev(ft),
        FindFileType::CharDev => is_char_dev(ft),
    };
    if matches {
        TriBool::True
    } else {
        TriBool::False
    }
}

fn eval_xtype(entry: &FindEntry, expected: FindFileType, follow: bool) -> TriBool {
    if follow || !entry.is_symlink() {
        return eval_type(entry, expected);
    }
    // When not following, xtype checks the target's type via stat
    match std::fs::metadata(&entry.path) {
        Ok(meta) => {
            let ft = meta.file_type();
            let matches = match expected {
                FindFileType::File => ft.is_file(),
                FindFileType::Directory => ft.is_dir(),
                FindFileType::Symlink => false, // stat follows symlinks
                _ => false,
            };
            if matches {
                TriBool::True
            } else {
                TriBool::False
            }
        }
        Err(_) => TriBool::False,
    }
}

fn eval_size(entry: &FindEntry, op: CmpOp, amount: u64, unit: SizeUnit) -> TriBool {
    if !entry.metadata.is_file() {
        return TriBool::False;
    }
    let size = entry.metadata.len();
    let threshold = unit.to_bytes(amount);
    if op.check(&size, &threshold) {
        TriBool::True
    } else {
        TriBool::False
    }
}

fn eval_time(entry: &FindEntry, field: TimeField, op: CmpOp, days: i64, ctx: &EvalCtx) -> TriBool {
    let entry_time = get_time_field(entry, field);
    if let Some(t) = entry_time {
        let now = ctx.now;
        let diff = now.signed_duration_since(t);
        let days_diff = diff.num_days();
        if op.check(&days_diff, &days) {
            TriBool::True
        } else {
            TriBool::False
        }
    } else {
        TriBool::False
    }
}

fn eval_minutes(
    entry: &FindEntry,
    field: TimeField,
    op: CmpOp,
    minutes: i64,
    ctx: &EvalCtx,
) -> TriBool {
    let entry_time = get_time_field(entry, field);
    if let Some(t) = entry_time {
        let now = ctx.now;
        let diff = now.signed_duration_since(t);
        let mins_diff = diff.num_minutes();
        if op.check(&mins_diff, &minutes) {
            TriBool::True
        } else {
            TriBool::False
        }
    } else {
        TriBool::False
    }
}

fn eval_newer(entry: &FindEntry, reference: &Path) -> TriBool {
    if let Ok(ref_meta) = std::fs::metadata(reference) {
        if let (Some(entry_time), Some(ref_time)) =
            (entry.metadata.modified().ok(), ref_meta.modified().ok())
        {
            return if entry_time > ref_time {
                TriBool::True
            } else {
                TriBool::False
            };
        }
    }
    TriBool::False
}

fn eval_newer_xy(entry: &FindEntry, x: char, y: char, reference: &Path, _ctx: &EvalCtx) -> TriBool {
    let entry_time = match x {
        'a' => entry.metadata.accessed().ok(),
        'm' => entry.metadata.modified().ok(),
        'c' => entry
            .metadata
            .created()
            .ok()
            .or_else(|| entry.metadata.modified().ok()),
        'B' => entry.metadata.created().ok(),
        't' => {
            // 't' means reference is a time string, not a file
            return TriBool::False; // simplified
        }
        _ => None,
    };

    let ref_time = match y {
        'a' | 'm' | 'c' | 'B' => std::fs::metadata(reference).ok().and_then(|m| match y {
            'a' => m.accessed().ok(),
            'm' => m.modified().ok(),
            'c' | 'B' => m.created().ok().or_else(|| m.modified().ok()),
            _ => None,
        }),
        't' => None, // time string, simplified
        _ => None,
    };

    match (entry_time, ref_time) {
        (Some(e), Some(r)) => {
            if e > r {
                TriBool::True
            } else {
                TriBool::False
            }
        }
        _ => TriBool::False,
    }
}

fn eval_perm(entry: &FindEntry, mode: &PermMode) -> TriBool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perm_bits = entry.metadata.permissions().mode();
        if mode.check(perm_bits) {
            TriBool::True
        } else {
            TriBool::False
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (entry, mode);
        TriBool::True
    }
}

fn eval_user(entry: &FindEntry, name: &str) -> TriBool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let uid = entry.metadata.uid();
        // Try to resolve by name first
        if let Ok(Some(u)) = nix::unistd::User::from_name(name) {
            return if u.uid.as_raw() == uid {
                TriBool::True
            } else {
                TriBool::False
            };
        }
        // Fall back to numeric parse
        if let Ok(numeric_uid) = name.parse::<u32>() {
            return if numeric_uid == uid {
                TriBool::True
            } else {
                TriBool::False
            };
        }
        TriBool::False
    }
    #[cfg(not(unix))]
    {
        let _ = (entry, name);
        TriBool::True
    }
}

fn eval_group(entry: &FindEntry, name: &str) -> TriBool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let gid = entry.metadata.gid();
        if let Ok(Some(g)) = nix::unistd::Group::from_name(name) {
            return if g.gid.as_raw() == gid {
                TriBool::True
            } else {
                TriBool::False
            };
        }
        if let Ok(numeric_gid) = name.parse::<u32>() {
            return if numeric_gid == gid {
                TriBool::True
            } else {
                TriBool::False
            };
        }
        TriBool::False
    }
    #[cfg(not(unix))]
    {
        let _ = (entry, name);
        TriBool::True
    }
}

fn eval_uid(entry: &FindEntry, uid: u32) -> TriBool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if entry.metadata.uid() == uid {
            TriBool::True
        } else {
            TriBool::False
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (entry, uid);
        TriBool::True
    }
}

fn eval_gid(entry: &FindEntry, gid: u32) -> TriBool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if entry.metadata.gid() == gid {
            TriBool::True
        } else {
            TriBool::False
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (entry, gid);
        TriBool::True
    }
}

fn eval_nouser(entry: &FindEntry) -> TriBool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let uid = entry.metadata.uid();
        if nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(uid))
            .ok()
            .flatten()
            .is_none()
        {
            TriBool::True
        } else {
            TriBool::False
        }
    }
    #[cfg(not(unix))]
    {
        let _ = entry;
        TriBool::False
    }
}

fn eval_nogroup(entry: &FindEntry) -> TriBool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let gid = entry.metadata.gid();
        if nix::unistd::Group::from_gid(nix::unistd::Gid::from_raw(gid))
            .ok()
            .flatten()
            .is_none()
        {
            TriBool::True
        } else {
            TriBool::False
        }
    }
    #[cfg(not(unix))]
    {
        let _ = entry;
        TriBool::False
    }
}

fn eval_empty(entry: &FindEntry) -> TriBool {
    if entry.metadata.is_dir() {
        match std::fs::read_dir(&entry.path) {
            Ok(mut rd) => {
                if rd.next().is_none() {
                    TriBool::True
                } else {
                    TriBool::False
                }
            }
            Err(_) => TriBool::False,
        }
    } else if entry.metadata.is_file() {
        if entry.metadata.len() == 0 {
            TriBool::True
        } else {
            TriBool::False
        }
    } else {
        TriBool::False
    }
}

fn eval_readable(entry: &FindEntry) -> TriBool {
    use std::fs::OpenOptions;
    match OpenOptions::new().read(true).open(&entry.path) {
        Ok(_) => TriBool::True,
        Err(_) => TriBool::False,
    }
}

fn eval_writable(entry: &FindEntry) -> TriBool {
    use std::fs::OpenOptions;
    match OpenOptions::new().write(true).open(&entry.path) {
        Ok(_) => TriBool::True,
        Err(_) => TriBool::False,
    }
}

fn eval_executable(entry: &FindEntry) -> TriBool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = entry.metadata.permissions().mode();
        if mode & 0o111 != 0 {
            TriBool::True
        } else {
            TriBool::False
        }
    }
    #[cfg(not(unix))]
    {
        let _ = entry;
        TriBool::False
    }
}

fn eval_inum(entry: &FindEntry, ino: u64) -> TriBool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if entry.metadata.ino() == ino {
            TriBool::True
        } else {
            TriBool::False
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (entry, ino);
        TriBool::False
    }
}

fn eval_links(entry: &FindEntry, op: CmpOp, count: u64) -> TriBool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let links = entry.metadata.nlink();
        if op.check(&links, &count) {
            TriBool::True
        } else {
            TriBool::False
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (entry, op, count);
        TriBool::False
    }
}

fn eval_samefile(entry: &FindEntry, reference: &Path) -> TriBool {
    match std::fs::metadata(reference) {
        Ok(ref_meta) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if ref_meta.dev() == entry.metadata.dev() && ref_meta.ino() == entry.metadata.ino()
                {
                    TriBool::True
                } else {
                    TriBool::False
                }
            }
            #[cfg(not(unix))]
            {
                let _ = ref_meta;
                TriBool::False
            }
        }
        Err(_) => TriBool::False,
    }
}

fn eval_lname(entry: &FindEntry, pattern: &str, case_insensitive: bool) -> TriBool {
    #[cfg(unix)]
    {
        if !entry.metadata.file_type().is_symlink() {
            return TriBool::False;
        }
        if let Ok(target) = std::fs::read_link(&entry.path) {
            let target_str = target.to_string_lossy();
            if glob_match(pattern, &target_str, case_insensitive) {
                return TriBool::True;
            }
        }
        TriBool::False
    }
    #[cfg(not(unix))]
    {
        let _ = (entry, pattern, case_insensitive);
        TriBool::False
    }
}

/// Glob pattern matching (simplified: supports *, ?, [...])
fn glob_match(pattern: &str, text: &str, case_insensitive: bool) -> bool {
    let opts = glob::MatchOptions {
        case_sensitive: !case_insensitive,
        require_literal_separator: false,
        require_literal_leading_dot: false,
    };
    glob::Pattern::new(pattern)
        .map(|p| p.matches_with(text, opts))
        .unwrap_or(false)
}

fn get_time_field(entry: &FindEntry, field: TimeField) -> Option<chrono::DateTime<chrono::Local>> {
    let std_time = match field {
        TimeField::Access => entry.metadata.accessed().ok()?,
        TimeField::Modify => entry.metadata.modified().ok()?,
        TimeField::Change => entry
            .metadata
            .created()
            .ok()
            .or_else(|| entry.metadata.modified().ok())?,
        TimeField::Birth => entry.metadata.created().ok()?,
    };
    let local: chrono::DateTime<chrono::Local> = std_time.into();
    Some(local)
}

// Platform-specific file type checks
fn is_named_pipe(_ft: std::fs::FileType) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileTypeExt;
        _ft.is_fifo()
    }
    #[cfg(not(unix))]
    false
}

fn is_socket(_ft: std::fs::FileType) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileTypeExt;
        _ft.is_socket()
    }
    #[cfg(not(unix))]
    false
}

fn is_block_dev(_ft: std::fs::FileType) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileTypeExt;
        _ft.is_block_device()
    }
    #[cfg(not(unix))]
    false
}

fn is_char_dev(_ft: std::fs::FileType) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileTypeExt;
        _ft.is_char_device()
    }
    #[cfg(not(unix))]
    false
}
