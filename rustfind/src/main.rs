mod ast;
mod engine;
mod parser;
mod types;

use engine::{FindConfig, FindEngine};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args
        .iter()
        .any(|a| a == "-help" || a == "--help" || a == "-h")
    {
        print_usage();
        process::exit(0);
    }

    if args
        .iter()
        .any(|a| a == "-version" || a == "--version" || a == "-V")
    {
        println!("rustfind 0.1.0");
        process::exit(0);
    }

    if args.is_empty() {
        eprintln!("Usage: rustfind [-H] [-L] [-P] [-maxdepth n] [-mindepth n] [-daystart] [-follow] [-noleaf] [-xdev] [-mount] [path...] [expression]");
        process::exit(1);
    }

    match run(args) {
        Ok(code) => process::exit(code),
        Err(e) => {
            eprintln!("rustfind: {e}");
            process::exit(1);
        }
    }
}

fn run(args: Vec<String>) -> Result<i32, String> {
    let mut config = FindConfig::default();
    let mut filtered_args = Vec::new();
    let mut skip_next = false;

    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if skip_next {
            skip_next = false;
            i += 1;
            continue;
        }

        match arg.as_str() {
            "-H" => {
                i += 1;
            }
            "-L" => {
                config.follow = true;
                i += 1;
            }
            "-P" => {
                i += 1;
            }
            "-maxdepth" => {
                if i + 1 < args.len() {
                    config.max_depth = Some(
                        args[i + 1]
                            .parse::<usize>()
                            .map_err(|_| format!("invalid maxdepth: {}", args[i + 1]))?,
                    );
                    i += 2;
                } else {
                    return Err("-maxdepth requires an argument".to_string());
                }
            }
            "-mindepth" => {
                if i + 1 < args.len() {
                    config.min_depth = args[i + 1]
                        .parse::<usize>()
                        .map_err(|_| format!("invalid mindepth: {}", args[i + 1]))?;
                    i += 2;
                } else {
                    return Err("-mindepth requires an argument".to_string());
                }
            }
            "-depth" => {
                config.depth_first = true;
                i += 1;
            }
            "-daystart" => {
                config.daystart = true;
                i += 1;
            }
            "-follow" => {
                config.follow = true;
                i += 1;
            }
            "-noleaf" => {
                config.noleaf = true;
                i += 1;
            }
            "-xdev" | "-mount" => {
                config.xdev = true;
                i += 1;
            }
            "-D" => {
                skip_next = true;
                i += 2;
            }
            "-O" => {
                skip_next = true;
                i += 2;
            }
            "-d" => {
                skip_next = true;
                i += 2;
            }
            "--" => {
                i += 1;
                while i < args.len() {
                    filtered_args.push(args[i].clone());
                    i += 1;
                }
                break;
            }
            _ => {
                filtered_args.push(args[i].clone());
                i += 1;
            }
        }
    }

    let (paths, expr) = parser::parse_args(&filtered_args)?;

    let final_expr = if expr.is_always_true() || !expr.has_actions() {
        if expr.is_always_true() {
            ast::Expr::Action(ast::Action::Print)
        } else {
            expr.and(ast::Expr::Action(ast::Action::Print))
        }
    } else {
        expr
    };

    let mut engine = FindEngine::new(config, final_expr);
    Ok(engine.run(&paths))
}

fn print_usage() {
    println!("USAGE: rustfind [-H] [-L] [-P] [-maxdepth n] [-mindepth n]");
    println!("       [-daystart] [-follow] [-noleaf] [-xdev] [-mount] [path...] [expression]");
    println!();
    println!("OPTIONS:");
    println!("  -maxdepth n    Descend at most n levels of directories");
    println!("  -mindepth n    Don't act on entries less than n levels from the top");
    println!("  -depth         Process directory contents before the directory itself");
    println!("  -daystart      Measure time from the start of today");
    println!("  -follow        Follow symlinks (also implies -noleaf)");
    println!("  -noleaf        Don't assume Unix directory optimization");
    println!("  -xdev / -mount Don't cross filesystem boundaries");
    println!("  -H             Follow symlinks only on command line");
    println!("  -L             Follow all symlinks");
    println!("  -P             Never follow symlinks (default)");
    println!();
    println!("PREDICATES:");
    println!("  -name pattern      Match filename by glob pattern");
    println!("  -iname pattern     Case-insensitive name match");
    println!("  -path pattern      Match full path by glob pattern");
    println!("  -ipath pattern     Case-insensitive path match");
    println!("  -regex pattern     Match full path by regex");
    println!("  -iregex pattern    Case-insensitive regex match");
    println!("  -type c            File type (f/d/l/p/s/b/c)");
    println!("  -xtype c           Like -type, but for symlink target");
    println!("  -size n[cwbkMG]   File size (+ larger, - smaller)");
    println!("  -mtime n           Modification time in days");
    println!("  -atime n           Access time in days");
    println!("  -ctime n           Change time in days");
    println!("  -mmin n            Modification time in minutes");
    println!("  -amin n            Access time in minutes");
    println!("  -cmin n            Change time in minutes");
    println!("  -newer file        Newer than reference file");
    println!("  -perm mode         Permission match (octal)");
    println!("  -user name         Match owner by name or UID");
    println!("  -group name        Match group by name or GID");
    println!("  -uid n             Match by numeric user ID");
    println!("  -gid n             Match by numeric group ID");
    println!("  -nouser            No known user owner");
    println!("  -nogroup           No known group owner");
    println!("  -empty             Empty file or directory");
    println!("  -readable          Test if file is readable");
    println!("  -writable          Test if file is writable");
    println!("  -executable        Test if file is executable");
    println!("  -inum n            Match by inode number");
    println!("  -links n           Match by hard link count");
    println!("  -samefile path     Same inode as reference file");
    println!();
    println!("ACTIONS:");
    println!("  -print             Print path (default if no action)");
    println!("  -print0            Print path with null terminator");
    println!("  -printf format     Printf-style output");
    println!("  -ls                ls-style output");
    println!("  -exec cmd \\;      Execute command for each file");
    println!("  -exec cmd {{}} +    Execute command with batched files");
    println!("  -execdir cmd \\;   Execute in file's directory");
    println!("  -ok cmd \\;        Like -exec, but prompts first");
    println!("  -delete            Remove the file");
    println!("  -fls file          ls output appended to file");
    println!("  -fprint file       Print output appended to file");
    println!("  -fprintf file fmt  Printf output appended to file");
    println!("  -quit              Exit immediately");
    println!();
    println!("OPERATORS:");
    println!("  -and / -a          Logical AND");
    println!("  -or  / -o          Logical OR");
    println!("  -not / !           Logical NOT");
    println!("  ( expr )           Grouping");
}
