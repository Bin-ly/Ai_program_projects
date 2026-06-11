use std::fmt;
use std::path::PathBuf;

/// Size comparison operator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeUnit {
    Bytes,
    Blocks, // 512-byte blocks (POSIX)
    Kilobytes,
    Megabytes,
    Gigabytes,
}

impl SizeUnit {
    pub fn to_bytes(self, n: u64) -> u64 {
        match self {
            Self::Bytes => n,
            Self::Blocks => n * 512,
            Self::Kilobytes => n * 1024,
            Self::Megabytes => n * 1024 * 1024,
            Self::Gigabytes => n * 1024 * 1024 * 1024,
        }
    }
}

impl fmt::Display for SizeUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bytes => write!(f, "B"),
            Self::Blocks => write!(f, "512B"),
            Self::Kilobytes => write!(f, "K"),
            Self::Megabytes => write!(f, "M"),
            Self::Gigabytes => write!(f, "G"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
}

impl fmt::Display for CmpOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Eq => write!(f, "="),
            Self::Ne => write!(f, "!="),
            Self::Gt => write!(f, ">"),
            Self::Ge => write!(f, ">="),
            Self::Lt => write!(f, "<"),
            Self::Le => write!(f, "<="),
        }
    }
}

impl CmpOp {
    pub fn check<T: Ord>(self, lhs: &T, rhs: &T) -> bool {
        match self {
            Self::Eq => lhs == rhs,
            Self::Ne => lhs != rhs,
            Self::Gt => lhs > rhs,
            Self::Ge => lhs >= rhs,
            Self::Lt => lhs < rhs,
            Self::Le => lhs <= rhs,
        }
    }
}

/// Timestamp type for find predicates
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeField {
    Access, // -atime, -amin
    Modify, // -mtime, -mmin
    Change, // -ctime, -cmin
    Birth,  // -Btime (GNU extension, best effort)
}

/// File type for -type predicate
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindFileType {
    File,      // f
    Directory, // d
    Symlink,   // l
    NamedPipe, // p (fifo)
    Socket,    // s
    BlockDev,  // b
    CharDev,   // c
}

impl FindFileType {
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            'f' => Some(Self::File),
            'd' => Some(Self::Directory),
            'l' => Some(Self::Symlink),
            'p' => Some(Self::NamedPipe),
            's' => Some(Self::Socket),
            'b' => Some(Self::BlockDev),
            'c' => Some(Self::CharDev),
            _ => None,
        }
    }
}

impl fmt::Display for FindFileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File => write!(f, "f"),
            Self::Directory => write!(f, "d"),
            Self::Symlink => write!(f, "l"),
            Self::NamedPipe => write!(f, "p"),
            Self::Socket => write!(f, "s"),
            Self::BlockDev => write!(f, "b"),
            Self::CharDev => write!(f, "c"),
        }
    }
}

/// Permission mode for -perm predicate
#[derive(Debug, Clone)]
pub enum PermMode {
    /// Exact match: -perm mode
    Exact(u32),
    /// Any bit set: -perm -mode
    AllBits(u32),
    /// Any bit set: -perm /mode (POSIX: -perm +mode deprecated)
    AnyBit(u32),
    /// Symbolic: -perm u=rwx,g=rx
    Symbolic(String),
}

impl PermMode {
    /// Parse a numeric permission string like "644", "0755"
    pub fn parse_octal(s: &str) -> Result<Self, String> {
        let trimmed = s.trim_start_matches('0');
        let val = u32::from_str_radix(trimmed, 8)
            .map_err(|_| format!("invalid octal permission: {s}"))?;
        Ok(Self::Exact(val))
    }

    pub fn check(&self, mode: u32) -> bool {
        let actual = mode & 0o7777; // strip file type bits
        match self {
            Self::Exact(m) => actual == *m,
            Self::AllBits(m) => (actual & *m) == *m,
            Self::AnyBit(m) => (actual & *m) != 0,
            Self::Symbolic(s) => parse_symbolic_perm(s, actual),
        }
    }
}

fn parse_symbolic_perm(spec: &str, actual: u32) -> bool {
    for clause in spec.split(',') {
        let clause = clause.trim();
        let (who_chars, op, perm_chars) = parse_symbolic_clause(clause);
        let mut mask = 0u32;
        for c in who_chars.chars() {
            match c {
                'u' => mask |= (actual & 0o700) >> 6,
                'g' => mask |= (actual & 0o070) >> 3,
                'o' => mask |= actual & 0o007,
                'a' => mask |= actual & 0o777,
                _ => {}
            }
        }
        let perm_mask = parse_perm_chars(&perm_chars);
        let matches = match op {
            '=' => (mask & perm_mask) == perm_mask,
            '+' => (mask & perm_mask) != 0,
            '-' => (mask & perm_mask) == perm_mask,
            _ => false,
        };
        if !matches {
            return false;
        }
    }
    true
}

fn parse_symbolic_clause(s: &str) -> (String, char, String) {
    let mut who = String::new();
    let mut op = '=';
    let mut perms = String::new();
    let mut past_who = false;

    for c in s.chars() {
        if !past_who && matches!(c, 'u' | 'g' | 'o' | 'a') {
            who.push(c);
        } else if !past_who && matches!(c, '=' | '+' | '-') {
            op = c;
            past_who = true;
        } else if past_who {
            perms.push(c);
        }
    }
    (who, op, perms)
}

fn parse_perm_chars(s: &str) -> u32 {
    let mut mask = 0u32;
    for c in s.chars() {
        match c {
            'r' => mask |= 4,
            'w' => mask |= 2,
            'x' => mask |= 1,
            _ => {}
        }
    }
    mask
}

/// Expression result for short-circuit evaluation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriBool {
    True,
    False,
    Unknown,
}

impl TriBool {
    pub fn is_true(self) -> bool {
        matches!(self, Self::True)
    }
}

/// An entry to process
#[derive(Debug)]
pub struct FindEntry {
    pub path: PathBuf,
    pub metadata: std::fs::Metadata,
    pub depth: usize,
}

impl FindEntry {
    pub fn new(path: PathBuf, metadata: std::fs::Metadata, depth: usize) -> Self {
        Self {
            path,
            metadata,
            depth,
        }
    }

    pub fn file_name_str(&self) -> &str {
        self.path.file_name().and_then(|n| n.to_str()).unwrap_or("")
    }

    pub fn is_dir(&self) -> bool {
        self.metadata.is_dir()
    }

    pub fn is_file(&self) -> bool {
        self.metadata.is_file()
    }

    pub fn is_symlink(&self) -> bool {
        self.metadata.file_type().is_symlink()
    }
}
