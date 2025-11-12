use std::env;
use std::fs;
use std::io;
use std::io::Read;
use std::process;

use codecrafters_grep_rust::match_pattern;
use std::path::Path;

// Processes a single file, searching for pattern matches line by line.
fn process_file(path: &Path, pattern: &str, found_any_match: &mut bool, add_prefix: bool) {
    match fs::read_to_string(path) {
        Ok(contents) => {
            for line in contents.lines() {
                if match_pattern(line, pattern) {
                    *found_any_match = true;
                    if add_prefix {
                        println!("{}:{line}", path.display());
                    } else {
                        println!("{line}");
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("Error reading file {}: {e}", path.display());
        }
    }
}

// Recursively searches a directory for files and processes them.
fn recursive_search(dir_path: &Path, pattern: &str, found_any_match: &mut bool) {
    match fs::read_dir(dir_path) {
        Ok(entries) => {
            for entry in entries {
                if let Ok(entry) = entry {
                    let path = entry.path();
                    if path.is_dir() {
                        recursive_search(&path, pattern, found_any_match);
                    } else {
                        // Prefix is always true in recursive mode
                        process_file(&path, pattern, found_any_match, true);
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("Error reading directory {}: {e}", dir_path.display());
        }
    }
}

// Usage: echo <input_text> | your_program.sh -E <pattern>
fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    let args: Vec<String> = env::args().collect();
    let is_recursive = args.contains(&"-r".to_string());

    let pattern_idx_opt = args.iter().position(|r| r == "-E").map(|i| i + 1);
    if pattern_idx_opt.is_none() || pattern_idx_opt.unwrap() >= args.len() {
        eprintln!("Usage: {} [-r] -E <pattern> [path1] [path2] ...", args[0]);
        process::exit(2);
    }
    let pattern_idx = pattern_idx_opt.unwrap();
    let pattern = &args[pattern_idx];

    let mut paths = Vec::new();
    for (i, arg) in args.iter().enumerate().skip(1) {
        // skip program name
        if arg == "-r" || arg == "-E" || i == pattern_idx {
            continue;
        }
        paths.push(arg.clone());
    }

    let mut found_any_match = false;

    if is_recursive {
        if paths.is_empty() {
            paths.push(".".to_string()); // Default to current directory
        }
        for path_str in paths {
            let path = Path::new(&path_str);
            if path.is_dir() {
                recursive_search(path, pattern, &mut found_any_match);
            } else {
                process_file(path, pattern, &mut found_any_match, true);
            }
        }
    } else {
        if paths.is_empty() {
            // Read from stdin if no files are provided
            use std::io::Read;
            let mut buffer = String::new();
            io::stdin()
                .read_to_string(&mut buffer)
                .expect("Error reading from stdin");
            for line in buffer.lines() {
                if match_pattern(line, pattern) {
                    println!("{line}");
                    found_any_match = true;
                }
            }
        } else {
            // Read from one or more files
            let add_prefix = paths.len() > 1;
            for path_str in paths {
                process_file(
                    Path::new(&path_str),
                    pattern,
                    &mut found_any_match,
                    add_prefix,
                );
            }
        }
    }

    if found_any_match {
        process::exit(0);
    } else {
        process::exit(1);
    }
}
