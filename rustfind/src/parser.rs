use crate::ast::*;
use crate::types::*;
use std::path::PathBuf;

/// Parse find arguments into an expression tree.
///
/// Handles operator precedence:
///   1. Primary predicates (lowest precedence)
///   2. Implicit AND (conjunction)
///   3. -or / -o (disjunction)
///   4. -not / ! (negation)
///   5. ( ... ) grouping (highest precedence)
pub fn parse_args(args: &[String]) -> Result<(Vec<PathBuf>, Expr), String> {
    let mut paths = Vec::new();
    let mut start = 0;

    // Collect leading paths (before first predicate/option)
    while start < args.len() {
        match args[start].as_str() {
            // Global options that precede expressions
            "-maxdepth" | "-mindepth" | "-depth" | "-daystart" | "-follow" | "-noleaf"
            | "-xdev" | "-mount" => break,
            // Predicates that precede paths
            "-name" | "-iname" | "-path" | "-ipath" | "-regex" | "-iregex" | "-type" | "-xtype"
            | "-size" | "-mtime" | "-atime" | "-ctime" | "-mmin" | "-amin" | "-cmin" | "-newer"
            | "-perm" | "-user" | "-group" | "-uid" | "-gid" | "-nouser" | "-nogroup"
            | "-empty" | "-readable" | "-writable" | "-executable" | "-inum" | "-links"
            | "-samefile" | "-fstype" | "-lname" | "-ilname" | "-printf" | "-fprintf" | "-fls"
            | "-ls" | "-print" | "-print0" | "-exec" | "-execdir" | "-ok" | "-okdir"
            | "-delete" | "-quit" | "-fprint" | "-not" | "!" | "(" | ")" | "-o" | "-or" | "-a"
            | "-and" => break,
            _ if args[start].starts_with('-') => {
                // Unknown option, might be a path starting with dash on some systems
                break;
            }
            arg => {
                paths.push(PathBuf::from(arg));
                start += 1;
            }
        }
    }

    if args[start..].is_empty() {
        // No expression: default is -print
        return Ok((paths, Expr::Action(Action::Print)));
    }

    let mut parser = ExprParser::new(&args[start..]);
    let expr = parser.parse()?;
    Ok((paths, expr))
}

struct ExprParser<'a> {
    args: &'a [String],
    pos: usize,
}

impl<'a> ExprParser<'a> {
    fn new(args: &'a [String]) -> Self {
        Self { args, pos: 0 }
    }

    fn peek(&self) -> Option<&str> {
        self.args.get(self.pos).map(|s| s.as_str())
    }

    fn advance(&mut self) -> Option<&'a str> {
        let arg = self.args.get(self.pos)?;
        self.pos += 1;
        Some(arg)
    }

    fn expect_arg(&mut self) -> Result<String, String> {
        self.advance()
            .ok_or_else(|| "unexpected end of expression".to_string())
            .map(String::from)
    }

    fn parse(&mut self) -> Result<Expr, String> {
        let expr = self.parse_or()?;
        Ok(expr)
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;

        while let Some(arg) = self.peek() {
            match arg {
                "-o" | "-or" => {
                    self.advance();
                    let right = self.parse_and()?;
                    left = left.or(right);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_not()?;

        while let Some(arg) = self.peek() {
            match arg {
                "-a" | "-and" => {
                    self.advance();
                    let right = self.parse_not()?;
                    left = left.and(right);
                }
                // Implicit AND: next token is a predicate
                _ if is_predicate(arg) || arg == "(" || arg == "!" => {
                    let right = self.parse_not()?;
                    left = left.and(right);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<Expr, String> {
        if let Some("-not" | "!") = self.peek() {
            self.advance();
            let expr = self.parse_primary()?;
            return Ok(expr.not());
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        let arg = self
            .advance()
            .ok_or_else(|| "unexpected end of expression".to_string())?;

        match arg {
            "(" => {
                let expr = self.parse_or()?;
                let close = self.advance().ok_or("missing closing ')'")?;
                if close != ")" {
                    return Err(format!("expected ')', got '{close}'"));
                }
                Ok(expr)
            }
            ")" => Err("unexpected ')'".to_string()),
            _ => self.parse_token(arg),
        }
    }

    fn parse_token(&mut self, arg: &str) -> Result<Expr, String> {
        match arg {
            // ── Logical operators ──
            "-a" | "-and" | "-o" | "-or" | "-not" | "!" | "(" | ")" => {
                Err(format!("unexpected operator '{arg}'"))
            }

            // ── Name patterns ──
            "-name" => {
                let pat = self.expect_arg()?;
                Ok(Expr::Predicate(Predicate::Name {
                    pattern: pat,
                    case_insensitive: false,
                }))
            }
            "-iname" | "-lname" => {
                let pat = self.expect_arg()?;
                Ok(Expr::Predicate(Predicate::Name {
                    pattern: pat,
                    case_insensitive: true,
                }))
            }
            "-path" | "-wholename" => {
                let pat = self.expect_arg()?;
                Ok(Expr::Predicate(Predicate::Path {
                    pattern: pat,
                    case_insensitive: false,
                }))
            }
            "-ipath" => {
                let pat = self.expect_arg()?;
                Ok(Expr::Predicate(Predicate::Path {
                    pattern: pat,
                    case_insensitive: true,
                }))
            }
            "-regex" => {
                let pat = self.expect_arg()?;
                Ok(Expr::Predicate(Predicate::Regex {
                    pattern: pat,
                    case_insensitive: false,
                }))
            }
            "-iregex" => {
                let pat = self.expect_arg()?;
                Ok(Expr::Predicate(Predicate::Regex {
                    pattern: pat,
                    case_insensitive: true,
                }))
            }

            // ── File type ──
            "-type" => {
                let c = self.expect_arg()?;
                let ch = c
                    .chars()
                    .next()
                    .ok_or_else(|| format!("-type requires a type character, got '{c}'"))?;
                let ft = FindFileType::from_char(ch)
                    .ok_or_else(|| format!("unknown file type '{ch}'"))?;
                Ok(Expr::Predicate(Predicate::Type(ft)))
            }
            "-xtype" => {
                let c = self.expect_arg()?;
                let ch = c
                    .chars()
                    .next()
                    .ok_or_else(|| format!("-xtype requires a type character, got '{c}'"))?;
                let ft = FindFileType::from_char(ch)
                    .ok_or_else(|| format!("unknown file type '{ch}'"))?;
                Ok(Expr::Predicate(Predicate::Xtype(ft)))
            }

            // ── Size ──
            "-size" => {
                let spec = self.expect_arg()?;
                let (amount, unit, op) = parse_size_spec(&spec)?;
                Ok(Expr::Predicate(Predicate::Size { op, amount, unit }))
            }

            // ── Time predicates ──
            "-mtime" => {
                let spec = self.expect_arg()?;
                let (op, days) = parse_time_spec(&spec)?;
                Ok(Expr::Predicate(Predicate::Mtime { op, days }))
            }
            "-atime" => {
                let spec = self.expect_arg()?;
                let (op, days) = parse_time_spec(&spec)?;
                Ok(Expr::Predicate(Predicate::Atime { op, days }))
            }
            "-ctime" => {
                let spec = self.expect_arg()?;
                let (op, days) = parse_time_spec(&spec)?;
                Ok(Expr::Predicate(Predicate::Ctime { op, days }))
            }
            "-mmin" => {
                let spec = self.expect_arg()?;
                let (op, mins) = parse_time_spec(&spec)?;
                Ok(Expr::Predicate(Predicate::Mmin { op, minutes: mins }))
            }
            "-amin" => {
                let spec = self.expect_arg()?;
                let (op, mins) = parse_time_spec(&spec)?;
                Ok(Expr::Predicate(Predicate::Amin { op, minutes: mins }))
            }
            "-cmin" => {
                let spec = self.expect_arg()?;
                let (op, mins) = parse_time_spec(&spec)?;
                Ok(Expr::Predicate(Predicate::Cmin { op, minutes: mins }))
            }

            // ── Newer ──
            "-newer" => {
                let ref_path = self.expect_arg()?;
                Ok(Expr::Predicate(Predicate::Newer {
                    reference: PathBuf::from(ref_path),
                }))
            }
            "-newerXY" => {
                let x_str = self.expect_arg()?;
                let y_str = self.expect_arg()?;
                let ref_path = self.expect_arg()?;
                let x = x_str
                    .chars()
                    .next()
                    .ok_or("newerXY: X must be a single character")?;
                let y = y_str
                    .chars()
                    .next()
                    .ok_or("newerXY: Y must be a single character")?;
                Ok(Expr::Predicate(Predicate::NewerXY {
                    x,
                    y,
                    reference: PathBuf::from(ref_path),
                }))
            }

            // ── Permission ──
            "-perm" => {
                let mode_str = self.expect_arg()?;
                let mode = if mode_str.starts_with('-') {
                    PermMode::AllBits(
                        u32::from_str_radix(
                            mode_str.trim_start_matches('-').trim_start_matches('0'),
                            8,
                        )
                        .map_err(|_| format!("invalid octal permission: {mode_str}"))?,
                    )
                } else if mode_str.starts_with('/') || mode_str.starts_with('+') {
                    PermMode::AnyBit(
                        u32::from_str_radix(
                            mode_str
                                .trim_start_matches('/')
                                .trim_start_matches('+')
                                .trim_start_matches('0'),
                            8,
                        )
                        .map_err(|_| format!("invalid octal permission: {mode_str}"))?,
                    )
                } else {
                    PermMode::parse_octal(&mode_str)?
                };
                Ok(Expr::Predicate(Predicate::Perm(mode)))
            }

            // ── Ownership ──
            "-user" => {
                let name = self.expect_arg()?;
                Ok(Expr::Predicate(Predicate::User(name)))
            }
            "-group" => {
                let name = self.expect_arg()?;
                Ok(Expr::Predicate(Predicate::Group(name)))
            }
            "-uid" => {
                let val = self.expect_arg()?;
                let uid = val
                    .parse::<u32>()
                    .map_err(|_| format!("invalid uid: {val}"))?;
                Ok(Expr::Predicate(Predicate::Uid(uid)))
            }
            "-gid" => {
                let val = self.expect_arg()?;
                let gid = val
                    .parse::<u32>()
                    .map_err(|_| format!("invalid gid: {val}"))?;
                Ok(Expr::Predicate(Predicate::Gid(gid)))
            }
            "-nouser" => Ok(Expr::Predicate(Predicate::Nouser)),
            "-nogroup" => Ok(Expr::Predicate(Predicate::Nogroup)),

            // ── Empty ──
            "-empty" => Ok(Expr::Predicate(Predicate::Empty)),

            // ── Access tests ──
            "-readable" => Ok(Expr::Predicate(Predicate::Readable)),
            "-writable" => Ok(Expr::Predicate(Predicate::Writable)),
            "-executable" => Ok(Expr::Predicate(Predicate::Executable)),

            // ── Inode / Links ──
            "-inum" => {
                let val = self.expect_arg()?;
                let ino = val
                    .parse::<u64>()
                    .map_err(|_| format!("invalid inode: {val}"))?;
                Ok(Expr::Predicate(Predicate::Inum(ino)))
            }
            "-links" => {
                let spec = self.expect_arg()?;
                let (op, count) = parse_cmp_spec(&spec)?;
                Ok(Expr::Predicate(Predicate::Links {
                    op,
                    count: count as u64,
                }))
            }
            "-samefile" => {
                let ref_path = self.expect_arg()?;
                Ok(Expr::Predicate(Predicate::Samefile {
                    reference: PathBuf::from(ref_path),
                }))
            }

            // ── Filesystem ──
            "-fstype" => {
                let fs = self.expect_arg()?;
                Ok(Expr::Predicate(Predicate::Fstype(fs)))
            }

            // ── Traversal options ──
            "-maxdepth" => {
                let val = self.expect_arg()?;
                let depth = val
                    .parse::<usize>()
                    .map_err(|_| format!("invalid maxdepth: {val}"))?;
                Ok(Expr::Predicate(Predicate::MaxDepth(depth)))
            }
            "-mindepth" => {
                let val = self.expect_arg()?;
                let depth = val
                    .parse::<usize>()
                    .map_err(|_| format!("invalid mindepth: {val}"))?;
                Ok(Expr::Predicate(Predicate::MinDepth(depth)))
            }
            "-depth" => Ok(Expr::Predicate(Predicate::DepthFirst)),
            "-daystart" => Ok(Expr::Predicate(Predicate::DayStart)),
            "-follow" => Ok(Expr::Predicate(Predicate::DepthFirstGroup)), // handled separately
            "-noleaf" => Ok(Expr::Predicate(Predicate::Noleaf)),
            "-xdev" | "-mount" => Ok(Expr::Predicate(Predicate::Xdev)),

            // ── Actions ──
            "-print" => Ok(Expr::Action(Action::Print)),
            "-print0" => Ok(Expr::Action(Action::Print0)),
            "-printf" => {
                let fmt = self.expect_arg()?;
                Ok(Expr::Action(Action::PrintF(fmt)))
            }
            "-ls" => Ok(Expr::Action(Action::Ls)),
            "-fls" => {
                let path = self.expect_arg()?;
                Ok(Expr::Action(Action::Fls {
                    file: PathBuf::from(path),
                }))
            }
            "-fprint" => {
                let path = self.expect_arg()?;
                Ok(Expr::Action(Action::FPrint {
                    file: PathBuf::from(path),
                }))
            }
            "-fprintf" => {
                let path = self.expect_arg()?;
                let fmt = self.expect_arg()?;
                Ok(Expr::Action(Action::FPrintF {
                    file: PathBuf::from(path),
                    format: fmt,
                }))
            }
            "-delete" => Ok(Expr::Action(Action::Delete)),
            "-quit" => Ok(Expr::Action(Action::Quit)),

            "-exec" => {
                let cmd = self.collect_exec_command()?;
                Ok(Expr::Action(Action::Exec {
                    command: cmd.0,
                    arg_end: cmd.1,
                }))
            }
            "-execdir" => {
                let cmd = self.collect_exec_command()?;
                Ok(Expr::Action(Action::ExecDir {
                    command: cmd.0,
                    arg_end: cmd.1,
                }))
            }
            "-ok" => {
                let cmd = self.collect_exec_command()?;
                Ok(Expr::Action(Action::Ok {
                    command: cmd.0,
                    arg_end: cmd.1,
                }))
            }
            "-okdir" => {
                let cmd = self.collect_exec_command()?;
                Ok(Expr::Action(Action::OkDir {
                    command: cmd.0,
                    arg_end: cmd.1,
                }))
            }

            unknown => Err(format!("unknown predicate: '{unknown}'")),
        }
    }

    /// Collect command tokens until \; or +
    fn collect_exec_command(&mut self) -> Result<(Vec<String>, ExecArgEnd), String> {
        let mut cmd = Vec::new();

        loop {
            let token = self
                .advance()
                .ok_or("missing ';' or '+' to terminate -exec")?;
            match token {
                ";" => {
                    return Ok((cmd, ExecArgEnd::Semi));
                }
                "+" => {
                    return Ok((cmd, ExecArgEnd::Plus));
                }
                _ => cmd.push(token.to_string()),
            }
        }
    }
}

fn is_predicate(arg: &str) -> bool {
    matches!(
        arg,
        "-name"
            | "-iname"
            | "-path"
            | "-ipath"
            | "-wholename"
            | "-regex"
            | "-iregex"
            | "-type"
            | "-xtype"
            | "-size"
            | "-mtime"
            | "-atime"
            | "-ctime"
            | "-mmin"
            | "-amin"
            | "-cmin"
            | "-newer"
            | "-newerXY"
            | "-perm"
            | "-user"
            | "-group"
            | "-uid"
            | "-gid"
            | "-nouser"
            | "-nogroup"
            | "-empty"
            | "-readable"
            | "-writable"
            | "-executable"
            | "-inum"
            | "-links"
            | "-samefile"
            | "-fstype"
            | "-maxdepth"
            | "-mindepth"
            | "-depth"
            | "-daystart"
            | "-follow"
            | "-noleaf"
            | "-xdev"
            | "-mount"
            | "-lname"
            | "-ilname"
            | "-printf"
            | "-fprintf"
            | "-fls"
            | "-ls"
            | "-print"
            | "-print0"
            | "-exec"
            | "-execdir"
            | "-ok"
            | "-okdir"
            | "-delete"
            | "-quit"
            | "-fprint"
    )
}

/// Parse a size specification like "+10M", "-1k", "512", "1G"
fn parse_size_spec(spec: &str) -> Result<(u64, SizeUnit, CmpOp), String> {
    let (op_str, rest) = if let Some(s) = spec.strip_prefix('+') {
        ("+", s)
    } else if let Some(s) = spec.strip_prefix('-') {
        ("-", s)
    } else {
        ("=", spec)
    };

    let (num_str, unit) = if let Some(s) = rest.strip_suffix('c') {
        (s, SizeUnit::Bytes)
    } else if rest.ends_with('w') || rest.ends_with('b') {
        (
            rest.strip_suffix('w')
                .or_else(|| rest.strip_suffix('b'))
                .unwrap_or(rest),
            SizeUnit::Blocks,
        )
    } else if let Some(s) = rest.strip_suffix(['k', 'K']) {
        (s, SizeUnit::Kilobytes)
    } else if let Some(s) = rest.strip_suffix('M') {
        (s, SizeUnit::Megabytes)
    } else if let Some(s) = rest.strip_suffix('G') {
        (s, SizeUnit::Gigabytes)
    } else {
        (rest, SizeUnit::Bytes)
    };

    let amount = num_str
        .parse::<u64>()
        .map_err(|_| format!("invalid size: {spec}"))?;

    let op = match op_str {
        "+" => CmpOp::Gt,
        "-" => CmpOp::Lt,
        _ => CmpOp::Eq,
    };

    // In find, +10M means "greater than 10M", -10M means "less than 10M"
    // We store the op in the predicate
    Ok((amount, unit, op))
}

/// Parse time spec like "+7", "-3", "2", "+7day"
fn parse_time_spec(spec: &str) -> Result<(CmpOp, i64), String> {
    let (op, rest) = if let Some(s) = spec.strip_prefix('+') {
        (CmpOp::Gt, s)
    } else if let Some(s) = spec.strip_prefix('-') {
        (CmpOp::Lt, s)
    } else {
        (CmpOp::Eq, spec)
    };

    let days: i64 = rest
        .parse()
        .map_err(|_| format!("invalid time value: {spec}"))?;

    Ok((op, days))
}

/// Parse comparison spec like "+5", "-3", "1"
fn parse_cmp_spec(spec: &str) -> Result<(CmpOp, i64), String> {
    let (op, rest) = if let Some(s) = spec.strip_prefix('+') {
        (CmpOp::Gt, s)
    } else if let Some(s) = spec.strip_prefix('-') {
        (CmpOp::Lt, s)
    } else {
        (CmpOp::Eq, spec)
    };

    let val: i64 = rest.parse().map_err(|_| format!("invalid value: {spec}"))?;

    Ok((op, val))
}
