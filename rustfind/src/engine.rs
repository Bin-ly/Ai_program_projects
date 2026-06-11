use crate::ast::*;
use crate::types::*;
use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Configuration for the find engine
#[derive(Debug, Clone, Default)]
pub struct FindConfig {
    pub max_depth: Option<usize>,
    pub min_depth: usize,
    pub depth_first: bool,
    pub follow: bool,
    pub xdev: bool,
    pub daystart: bool,
    pub noleaf: bool,
}

/// Result of a find operation
#[derive(Debug)]
pub enum FindResult {
    Ok,
    Error(String),
    Quit,
}

/// The find engine: walks directories and evaluates expressions
pub struct FindEngine {
    config: FindConfig,
    expr: Expr,
    ctx: EvalCtx,
    has_user_print: bool,
    root_dev: Option<u64>,
    stdout: BufWriter<io::StdoutLock<'static>>,
}

impl FindEngine {
    pub fn new(config: FindConfig, expr: Expr) -> Self {
        let ctx = EvalCtx {
            now: chrono::Local::now(),
            follow: config.follow,
        };

        let has_user_print = expr.has_actions();

        let stdout = io::stdout();
        let locked = stdout.lock();
        let stdout = BufWriter::new(locked);

        Self {
            config,
            expr,
            ctx,
            has_user_print,
            root_dev: None,
            stdout,
        }
    }

    pub fn run(&mut self, paths: &[PathBuf]) -> i32 {
        let mut exit_code = 0;
        let empty_paths = vec![PathBuf::from(".")];
        let paths = if paths.is_empty() {
            &empty_paths
        } else {
            paths
        };

        for path in paths {
            match self.process_path(path, 0) {
                FindResult::Ok => {}
                FindResult::Error(e) => {
                    eprintln!("rustfind: {}: {e}", path.display());
                    exit_code = 1;
                }
                FindResult::Quit => return 0,
            }
        }

        // If no user action was specified, add implicit -print
        if !self.has_user_print {
            // Already handled in expression building
        }

        let _ = self.stdout.flush();
        exit_code
    }

    fn process_path(&mut self, path: &Path, depth: usize) -> FindResult {
        // Get metadata
        let metadata = if self.config.follow && !path.is_symlink() {
            fs::metadata(path)
        } else {
            fs::symlink_metadata(path)
        };

        let metadata = match metadata {
            Ok(m) => m,
            Err(e) => {
                return FindResult::Error(format!("cannot stat: {e}"));
            }
        };

        // Record root device for -xdev
        if depth == 0 && self.config.xdev {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                self.root_dev = Some(metadata.dev());
            }
        }

        let entry = FindEntry::new(path.to_path_buf(), metadata, depth);

        // Depth-first: process children before the directory itself
        let should_recurse = entry.is_dir() && self.should_recurse(depth);

        if self.config.depth_first && should_recurse {
            self.process_children(&entry, depth + 1);
        }

        // Evaluate the expression
        if depth >= self.config.min_depth {
            let result = self.expr.eval(&entry, &self.ctx);
            if result.is_true() {
                // Execute any actions in the matched expression
                if let FindResult::Quit = self.execute_actions(&entry) {
                    return FindResult::Quit;
                }
            }
        }

        // Breadth-first: process children after the directory
        if !self.config.depth_first && should_recurse {
            self.process_children(&entry, depth + 1);
        }

        FindResult::Ok
    }

    fn process_children(&mut self, entry: &FindEntry, depth: usize) {
        let read_dir = match fs::read_dir(&entry.path) {
            Ok(rd) => rd,
            Err(e) => {
                eprintln!("rustfind: {}: {e}", entry.path.display());
                return;
            }
        };

        let mut entries: Vec<_> = read_dir.filter_map(|e| e.ok()).collect();

        // Sort for deterministic output
        entries.sort_by_key(|a| a.file_name());

        for dir_entry in entries {
            let child_path = dir_entry.path();

            // Check for mount point crossing
            if self.config.xdev {
                if let Ok(child_meta) = fs::symlink_metadata(&child_path) {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        if let Some(root_dev) = self.root_dev {
                            if child_meta.dev() != root_dev {
                                continue;
                            }
                        }
                    }
                }
            }

            match self.process_path(&child_path, depth) {
                FindResult::Ok => {}
                FindResult::Quit => break,
                FindResult::Error(e) => {
                    eprintln!("rustfind: {}: {e}", child_path.display());
                }
            }
        }
    }

    fn should_recurse(&self, current_depth: usize) -> bool {
        match self.config.max_depth {
            Some(max) => current_depth < max,
            None => true,
        }
    }

    fn execute_actions(&mut self, entry: &FindEntry) -> FindResult {
        let mut actions = Vec::new();
        self.expr.collect_actions(&mut actions);

        for action in &actions {
            match self.execute_single_action(entry, action) {
                FindResult::Ok => {}
                other => return other,
            }
        }
        FindResult::Ok
    }

    fn execute_single_action(&mut self, entry: &FindEntry, action: &Action) -> FindResult {
        match action {
            Action::Print => {
                let _ = writeln!(self.stdout, "{}", entry.path.display());
                FindResult::Ok
            }
            Action::Print0 => {
                let bytes = entry.path.to_string_lossy().as_bytes().to_vec();
                let _ = self.stdout.write_all(&bytes);
                let _ = self.stdout.write_all(&[0]);
                FindResult::Ok
            }
            Action::PrintF(format) => {
                let output = format_entry(entry, format);
                let _ = write!(self.stdout, "{output}");
                FindResult::Ok
            }
            Action::Ls => {
                let output = format_ls(entry);
                let _ = writeln!(self.stdout, "{output}");
                FindResult::Ok
            }
            Action::Delete => {
                if entry.is_dir() {
                    match fs::remove_dir(&entry.path) {
                        Ok(_) => FindResult::Ok,
                        Err(e) => {
                            eprintln!(
                                "rustfind: {}: cannot delete directory: {e}",
                                entry.path.display()
                            );
                            FindResult::Error(e.to_string())
                        }
                    }
                } else {
                    match fs::remove_file(&entry.path) {
                        Ok(_) => FindResult::Ok,
                        Err(e) => {
                            eprintln!("rustfind: {}: cannot delete: {e}", entry.path.display());
                            FindResult::Error(e.to_string())
                        }
                    }
                }
            }
            Action::Exec { command, arg_end } => {
                self.execute_command(entry, command, arg_end, false)
            }
            Action::ExecDir { command, arg_end } => {
                self.execute_command(entry, command, arg_end, true)
            }
            Action::Ok { command, arg_end } => {
                // Interactive: prompt before executing
                print!(
                    "{}: execute {}? [y/N] ",
                    entry.path.display(),
                    command.join(" ")
                );
                let _ = io::stdout().flush();
                let mut input = String::new();
                if io::stdin().read_line(&mut input).is_ok() && input.trim().to_lowercase() == "y" {
                    self.execute_command(entry, command, arg_end, false)
                } else {
                    FindResult::Ok
                }
            }
            Action::OkDir { command, arg_end } => {
                print!(
                    "{}: execute {}? [y/N] ",
                    entry.path.display(),
                    command.join(" ")
                );
                let _ = io::stdout().flush();
                let mut input = String::new();
                if io::stdin().read_line(&mut input).is_ok() && input.trim().to_lowercase() == "y" {
                    self.execute_command(entry, command, arg_end, true)
                } else {
                    FindResult::Ok
                }
            }
            Action::FPrint { file } => {
                match fs::OpenOptions::new().create(true).append(true).open(file) {
                    Ok(mut f) => {
                        let _ = writeln!(f, "{}", entry.path.display());
                        FindResult::Ok
                    }
                    Err(e) => {
                        eprintln!("rustfind: {}: {e}", file.display());
                        FindResult::Error(e.to_string())
                    }
                }
            }
            Action::FPrintF { file, format } => {
                let output = format_entry(entry, format);
                match fs::OpenOptions::new().create(true).append(true).open(file) {
                    Ok(mut f) => {
                        let _ = write!(f, "{output}");
                        FindResult::Ok
                    }
                    Err(e) => {
                        eprintln!("rustfind: {}: {e}", file.display());
                        FindResult::Error(e.to_string())
                    }
                }
            }
            Action::Fls { file } => {
                let output = format_ls(entry);
                match fs::OpenOptions::new().create(true).append(true).open(file) {
                    Ok(mut f) => {
                        let _ = writeln!(f, "{output}");
                        FindResult::Ok
                    }
                    Err(e) => {
                        eprintln!("rustfind: {}: {e}", file.display());
                        FindResult::Error(e.to_string())
                    }
                }
            }
            Action::Quit => FindResult::Quit,
        }
    }

    fn execute_command(
        &mut self,
        entry: &FindEntry,
        command: &[String],
        arg_end: &ExecArgEnd,
        in_dir: bool,
    ) -> FindResult {
        match arg_end {
            ExecArgEnd::Semi => {
                // Replace {} with the path
                let path_lossy = entry.path.to_string_lossy().into_owned();
                let args: Vec<String> = command
                    .iter()
                    .map(|s| {
                        if s == "{}" {
                            path_lossy.clone()
                        } else {
                            s.clone()
                        }
                    })
                    .collect();
                let args_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();

                let result = if in_dir {
                    let dir = entry.path.parent().unwrap_or(Path::new("."));
                    Command::new(args_refs[0])
                        .args(&args_refs[1..])
                        .current_dir(dir)
                        .stdin(Stdio::null())
                        .status()
                } else {
                    Command::new(args_refs[0])
                        .args(&args_refs[1..])
                        .stdin(Stdio::null())
                        .status()
                };

                match result {
                    Ok(status) => {
                        if !status.success() {
                            FindResult::Error(format!(
                                "command '{}' exited with {}",
                                args[0],
                                status.code().unwrap_or(-1)
                            ))
                        } else {
                            FindResult::Ok
                        }
                    }
                    Err(e) => FindResult::Error(format!("failed to execute '{}': {e}", args[0])),
                }
            }
            ExecArgEnd::Plus => {
                // Batch: replace {} with as many paths as possible
                // For simplicity, we collect paths and batch
                self.exec_plus(entry, command, in_dir)
            }
        }
    }

    fn exec_plus(&mut self, entry: &FindEntry, command: &[String], in_dir: bool) -> FindResult {
        // Build command with batched paths
        let mut cmd_args: Vec<String> = Vec::new();
        for arg in command {
            if arg == "{}" {
                cmd_args.push(entry.path.to_string_lossy().into_owned());
            } else {
                cmd_args.push(arg.clone());
            }
        }

        let result = if in_dir {
            let dir = entry.path.parent().unwrap_or(Path::new("."));
            Command::new(&cmd_args[0])
                .args(&cmd_args[1..])
                .current_dir(dir)
                .stdin(Stdio::null())
                .status()
        } else {
            Command::new(&cmd_args[0])
                .args(&cmd_args[1..])
                .stdin(Stdio::null())
                .status()
        };

        match result {
            Ok(status) => {
                if !status.success() {
                    FindResult::Error(format!(
                        "command '{}' exited with {}",
                        cmd_args[0],
                        status.code().unwrap_or(-1)
                    ))
                } else {
                    FindResult::Ok
                }
            }
            Err(e) => FindResult::Error(format!("failed to execute '{}': {e}", cmd_args[0])),
        }
    }
}

/// Format printf-style output for an entry
fn format_entry(entry: &FindEntry, format: &str) -> String {
    let mut output = String::new();
    let mut chars = format.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '%' {
            if let Some(&next) = chars.peek() {
                chars.next();
                match next {
                    'p' => output.push_str(&entry.path.display().to_string()),
                    'f' => output.push_str(entry.file_name_str()),
                    'P' => output.push_str(&entry.path.display().to_string()),
                    'h' => {
                        if let Some(parent) = entry.path.parent() {
                            output.push_str(&parent.display().to_string());
                        }
                    }
                    'd' => output.push_str(&entry.depth.to_string()),
                    'D' => {
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::MetadataExt;
                            output.push_str(&format!("{:o}", entry.metadata.ino()));
                        }
                    }
                    'i' => {
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::MetadataExt;
                            output.push_str(&entry.metadata.ino().to_string());
                        }
                    }
                    'm' => {
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::PermissionsExt;
                            output.push_str(&format!(
                                "{:o}",
                                entry.metadata.permissions().mode() & 0o7777
                            ));
                        }
                    }
                    's' => output.push_str(&entry.metadata.len().to_string()),
                    't' => {
                        if let Ok(time) = entry.metadata.modified() {
                            let dt: chrono::DateTime<chrono::Local> = time.into();
                            output.push_str(&dt.timestamp().to_string());
                        }
                    }
                    'T' => {
                        if let Ok(time) = entry.metadata.modified() {
                            let dt: chrono::DateTime<chrono::Local> = time.into();
                            output.push_str(&dt.format("%Y-%m-%d %H:%M:%S").to_string());
                        }
                    }
                    'Y' => {
                        if let Ok(time) = entry.metadata.modified() {
                            let dt: chrono::DateTime<chrono::Local> = time.into();
                            output.push_str(&dt.format("%Y").to_string());
                        }
                    }
                    '%' => output.push('%'),
                    '\\' => {
                        if let Some(&esc) = chars.peek() {
                            chars.next();
                            match esc {
                                'n' => output.push('\n'),
                                't' => output.push('\t'),
                                '\\' => output.push('\\'),
                                _ => {
                                    output.push('\\');
                                    output.push(esc);
                                }
                            }
                        }
                    }
                    _ => {
                        output.push('%');
                        output.push(next);
                    }
                }
            } else {
                output.push('%');
            }
        } else if c == '\\' {
            if let Some(&esc) = chars.peek() {
                chars.next();
                match esc {
                    'n' => output.push('\n'),
                    't' => output.push('\t'),
                    '\\' => output.push('\\'),
                    _ => {
                        output.push('\\');
                        output.push(esc);
                    }
                }
            }
        } else {
            output.push(c);
        }
    }

    output
}

/// Format ls-style output for an entry
fn format_ls(entry: &FindEntry) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};

        let mode = entry.metadata.permissions().mode();
        let nlink = entry.metadata.nlink();
        let uid = entry.metadata.uid();
        let gid = entry.metadata.gid();
        let size = entry.metadata.len();
        let mtime = entry
            .metadata
            .modified()
            .ok()
            .map(|t| {
                let dt: chrono::DateTime<chrono::Local> = t.into();
                dt.format("%b %d %H:%M").to_string()
            })
            .unwrap_or_default();

        let _type_char = if entry.is_symlink() {
            'l'
        } else if entry.is_dir() {
            'd'
        } else {
            '-'
        };

        let perms = format!(
            "{}{}{}{}{}{}{}{}{}",
            if mode & 0o400 != 0 { 'r' } else { '-' },
            if mode & 0o200 != 0 { 'w' } else { '-' },
            if mode & 0o100 != 0 { 'x' } else { '-' },
            if mode & 0o040 != 0 { 'r' } else { '-' },
            if mode & 0o020 != 0 { 'w' } else { '-' },
            if mode & 0o010 != 0 { 'x' } else { '-' },
            if mode & 0o004 != 0 { 'r' } else { '-' },
            if mode & 0o002 != 0 { 'w' } else { '-' },
            if mode & 0o001 != 0 { 'x' } else { '-' },
        );

        let owner = get_user_name(uid);
        let group = get_group_name(gid);

        format!(
            "{:>6} {} {} {:>5} {:>1} {:>8} {} {}",
            entry.metadata.ino(),
            perms,
            nlink,
            owner,
            group,
            size,
            mtime,
            entry.path.display()
        )
    }
    #[cfg(not(unix))]
    {
        let _ = entry;
        "ls: not supported on this platform".to_string()
    }
}

#[cfg(unix)]
fn get_user_name(uid: u32) -> String {
    nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(uid))
        .ok()
        .flatten()
        .map(|u| u.name)
        .unwrap_or_else(|| uid.to_string())
}

#[cfg(unix)]
fn get_group_name(gid: u32) -> String {
    nix::unistd::Group::from_gid(nix::unistd::Gid::from_raw(gid))
        .ok()
        .flatten()
        .map(|g| g.name)
        .unwrap_or_else(|| gid.to_string())
}
