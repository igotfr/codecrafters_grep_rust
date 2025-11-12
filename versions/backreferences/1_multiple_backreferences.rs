use std::env;
use std::fs;
use std::io;
use std::io::Read;
use std::process;

#[derive(Debug, Clone, Copy)]
enum Quantifier {
    One,        // exactly 1 (default)
    OneOrMore,  // +
    ZeroOrOne,  // ?
    ZeroOrMore, // *
}

#[derive(Debug, Clone)]
enum Atom<'a> {
    Digit,                            // \d
    Word,                             // \w
    Group(&'a str),                   // [abc]
    NegGroup(&'a str),                // [^abc]
    Literal(&'a str),                 // literal sequence
    Dot,                              // . (any character)
    Alternation(Vec<Vec<Token<'a>>>), // (a|b|c) - non-capturing
    CaptureGroup(Vec<Token<'a>>),     // (abc) - capturing group
    Backreference(usize),             // \1, \2, etc.
}

#[derive(Debug, Clone)]
enum Token<'a> {
    Start, // ^
    End,   // $
    Atom(Atom<'a>, Quantifier),
}

// Function to close pending literal and return new literal_start_idx
fn flush_literal<'a>(
    pattern: &'a str,
    literal_start_idx: usize,
    upto: usize,
    tokens: &mut Vec<Token<'a>>,
) -> usize {
    if literal_start_idx < upto {
        tokens.push(Token::Atom(
            Atom::Literal(&pattern[literal_start_idx..upto]),
            Quantifier::One,
        ));
    }
    return upto;
}

fn tokenize<'a>(pattern: &'a str) -> Vec<Token<'a>> {
    let mut tokens = Vec::new();
    let mut chars = pattern.char_indices().peekable();
    let mut literal_start_idx = 0; // start of next literal pending literal

    while let Some((i, c)) = chars.next() {
        match c {
            '(' => {
                literal_start_idx = flush_literal(pattern, literal_start_idx, i, &mut tokens);

                let group_start_idx = i + 1;
                let mut balance = 1;
                let mut group_end_idx = None;

                // Clone the iterator to find the end of the group without consuming the main one yet
                let mut temp_chars = chars.clone();
                while let Some((j, ch)) = temp_chars.next() {
                    if ch == '(' {
                        balance += 1;
                    } else if ch == ')' {
                        balance -= 1;
                        if balance == 0 {
                            group_end_idx = Some(j);
                            break;
                        }
                    }
                }

                if let Some(end_idx) = group_end_idx {
                    let inner_pattern = &pattern[group_start_idx..end_idx];

                    // Check if this is an alternation group (contains | at top level)
                    let mut has_alternation = false;
                    let mut balance = 0;
                    for ch in inner_pattern.chars() {
                        if ch == '(' {
                            balance += 1;
                        } else if ch == ')' {
                            balance -= 1;
                        } else if ch == '|' && balance == 0 {
                            has_alternation = true;
                            break;
                        }
                    }

                    if has_alternation {
                        // Handle as capturing alternation group
                        let mut alternatives = Vec::new();
                        let mut last_split = 0;
                        let mut balance = 0;

                        for (k, ch) in inner_pattern.char_indices() {
                            if ch == '(' {
                                balance += 1;
                            } else if ch == ')' {
                                balance -= 1;
                            } else if ch == '|' && balance == 0 {
                                alternatives.push(tokenize(&inner_pattern[last_split..k]));
                                last_split = k + 1;
                            }
                        }
                        alternatives.push(tokenize(&inner_pattern[last_split..]));

                        tokens.push(Token::Atom(
                            Atom::CaptureGroup(vec![Token::Atom(
                                Atom::Alternation(alternatives),
                                Quantifier::One,
                            )]),
                            Quantifier::One,
                        ));
                    } else {
                        // Handle as capturing group
                        let inner_tokens = tokenize(inner_pattern);
                        tokens.push(Token::Atom(
                            Atom::CaptureGroup(inner_tokens),
                            Quantifier::One,
                        ));
                    }

                    // Advance main iterator past the parsed group
                    chars.nth(end_idx - (i + 1)).unwrap();
                    literal_start_idx = end_idx + 1;
                } else {
                    // Unclosed '(', treat as literal
                }
            }
            '^' if i == 0 => {
                literal_start_idx = flush_literal(pattern, literal_start_idx, i, &mut tokens);
                tokens.push(Token::Start);
                literal_start_idx = i + c.len_utf8();
            }
            '$' if i + c.len_utf8() == pattern.len() => {
                literal_start_idx = flush_literal(pattern, literal_start_idx, i, &mut tokens);
                tokens.push(Token::End);
                literal_start_idx = i + c.len_utf8();
            }
            '.' => {
                literal_start_idx = flush_literal(pattern, literal_start_idx, i, &mut tokens);
                tokens.push(Token::Atom(Atom::Dot, Quantifier::One));
                literal_start_idx = i + c.len_utf8();
            }
            '\\' => {
                literal_start_idx = flush_literal(pattern, literal_start_idx, i, &mut tokens);

                if let Some((j, next)) = chars.next() {
                    let atom = match next {
                        'd' => Atom::Digit,
                        'w' => Atom::Word,
                        '1'..='9' => {
                            let digit = next.to_digit(10).unwrap() as usize;
                            Atom::Backreference(digit)
                        }
                        other => Atom::Literal(&pattern[j..j + other.len_utf8()]),
                    };
                    tokens.push(Token::Atom(atom, Quantifier::One));
                    literal_start_idx = j + next.len_utf8();
                } else {
                    // '\' at the end, treat as literal
                    tokens.push(Token::Atom(
                        Atom::Literal(&pattern[i..i + c.len_utf8()]),
                        Quantifier::One,
                    ));
                    literal_start_idx = i + c.len_utf8();
                }
            }
            '[' => {
                literal_start_idx = flush_literal(pattern, literal_start_idx, i, &mut tokens);

                let mut neg = false;
                let mut group_start = i + 1;
                if let Some((_, '^')) = chars.peek() {
                    neg = true;
                    chars.next();
                    group_start += 1;
                }

                // look for the ']'
                let mut end = None;
                while let Some((j, ch)) = chars.next() {
                    if ch == ']' {
                        end = Some(j);
                        break;
                    }
                }

                if let Some(end_idx) = end {
                    let inside = &pattern[group_start..end_idx];
                    if neg {
                        tokens.push(Token::Atom(Atom::NegGroup(inside), Quantifier::One));
                    } else {
                        tokens.push(Token::Atom(Atom::Group(inside), Quantifier::One));
                    }
                    literal_start_idx = end_idx + 1;
                } else {
                    // Without closing, treat as literal
                }
            }
            '+' | '*' | '?' => {
                literal_start_idx = flush_literal(pattern, literal_start_idx, i, &mut tokens);

                if let Some(Token::Atom(mut atom, _)) = tokens.pop() {
                    if let Atom::Literal(s) = atom {
                        if s.len() > 1 {
                            let last_char_idx = s.char_indices().last().unwrap().0;
                            let (head, last_char) = s.split_at(last_char_idx);
                            tokens.push(Token::Atom(Atom::Literal(head), Quantifier::One));
                            atom = Atom::Literal(last_char);
                        }
                    }
                    let quant = match c {
                        '+' => Quantifier::OneOrMore,
                        '*' => Quantifier::ZeroOrMore,
                        '?' => Quantifier::ZeroOrOne,
                        _ => unreachable!(),
                    };
                    tokens.push(Token::Atom(atom, quant));
                } else {
                    // Quantifier without atom, treat as literal
                }
                literal_start_idx = i + c.len_utf8();
            }
            _ => {
                // continues accumulating literal
            }
        }
    }

    // closes literal end, if left
    flush_literal(pattern, literal_start_idx, pattern.len(), &mut tokens);
    return tokens;
}

// Structure to hold captured groups during matching
#[derive(Debug, Clone)]
struct CaptureState<'a> {
    captures: Vec<Option<&'a str>>,
}

impl<'a> CaptureState<'a> {
    fn new() -> Self {
        CaptureState {
            captures: Vec::new(),
        }
    }

    fn set_capture(&mut self, group_num: usize, value: &'a str) {
        // Ensure the vector is large enough
        while self.captures.len() <= group_num {
            self.captures.push(None);
        }
        self.captures[group_num] = Some(value);
    }

    fn get_capture(&self, group_num: usize) -> Option<&'a str> {
        self.captures.get(group_num).and_then(|opt| *opt)
    }
}

fn match_from_pos_with_captures<'a>(
    input: &'a str,
    tokens: &[Token<'a>],
    anchored: bool,
    captures: &mut CaptureState<'a>,
    capture_counter: &mut usize,
) -> Option<&'a str> {
    if tokens.is_empty() {
        return Some(input);
    }

    match &tokens[0] {
        Token::Atom(Atom::Alternation(alternatives), Quantifier::One) => {
            for alt_tokens in alternatives {
                let mut new_tokens = alt_tokens.clone();
                new_tokens.extend_from_slice(&tokens[1..]);
                let mut alt_captures = captures.clone();
                let mut alt_counter = *capture_counter;
                if let Some(result) = match_from_pos_with_captures(
                    input,
                    &new_tokens,
                    anchored,
                    &mut alt_captures,
                    &mut alt_counter,
                ) {
                    *captures = alt_captures;
                    *capture_counter = alt_counter;
                    return Some(result);
                }
            }
            return None;
        }
        Token::Atom(Atom::CaptureGroup(group_tokens), quantifier) => {
            let current_group_num = *capture_counter;
            *capture_counter += 1;

            match quantifier {
                Quantifier::One => {
                    // Special handling for alternation inside capture group
                    if group_tokens.len() == 1 {
                        if let Token::Atom(Atom::Alternation(alternatives), Quantifier::One) =
                            &group_tokens[0]
                        {
                            // This is a capturing alternation group
                            for alt_tokens in alternatives {
                                let mut group_captures = captures.clone();
                                let mut group_counter = *capture_counter;

                                if let Some(after_group) = match_from_pos_with_captures(
                                    input,
                                    alt_tokens,
                                    anchored,
                                    &mut group_captures,
                                    &mut group_counter,
                                ) {
                                    // Calculate how much was consumed by this alternative
                                    let consumed_len = input.len() - after_group.len();
                                    let captured_text = &input[..consumed_len];
                                    group_captures.set_capture(current_group_num, captured_text);

                                    if let Some(final_result) = match_from_pos_with_captures(
                                        after_group,
                                        &tokens[1..],
                                        anchored,
                                        &mut group_captures,
                                        &mut group_counter,
                                    ) {
                                        *captures = group_captures;
                                        *capture_counter = group_counter;
                                        return Some(final_result);
                                    }
                                }
                            }
                            return None;
                        }
                    }

                    // Regular capture group handling
                    let mut group_captures = captures.clone();
                    let mut group_counter = *capture_counter;

                    if let Some(after_group) = match_from_pos_with_captures(
                        input,
                        group_tokens,
                        anchored,
                        &mut group_captures,
                        &mut group_counter,
                    ) {
                        // Calculate how much was consumed by the group
                        let consumed_len = input.len() - after_group.len();
                        let captured_text = &input[..consumed_len];
                        group_captures.set_capture(current_group_num, captured_text);

                        if let Some(final_result) = match_from_pos_with_captures(
                            after_group,
                            &tokens[1..],
                            anchored,
                            &mut group_captures,
                            &mut group_counter,
                        ) {
                            *captures = group_captures;
                            *capture_counter = group_counter;
                            return Some(final_result);
                        }
                    }
                    return None;
                }
                _ => {
                    // For now, only handle Quantifier::One for capture groups
                    return None;
                }
            }
        }
        Token::Atom(Atom::Backreference(group_num), Quantifier::One) => {
            if let Some(captured_text) = captures.get_capture(*group_num) {
                if input.starts_with(captured_text) {
                    let rest = &input[captured_text.len()..];
                    return match_from_pos_with_captures(
                        rest,
                        &tokens[1..],
                        anchored,
                        captures,
                        capture_counter,
                    );
                }
            }
            return None;
        }
        Token::Atom(atom, quantifier) => {
            match quantifier {
                Quantifier::One => {
                    if let Some(rest) = match_atom(input, atom) {
                        return match_from_pos_with_captures(
                            rest,
                            &tokens[1..],
                            anchored,
                            captures,
                            capture_counter,
                        );
                    }
                    return None;
                }
                Quantifier::OneOrMore => {
                    // Should match at least once
                    if let Some(mut rest) = match_atom(input, atom) {
                        // Collects all possible matches
                        let mut matches = vec![rest];
                        while let Some(next) = match_atom(rest, atom) {
                            rest = next;
                            matches.push(rest);
                        }

                        // Try from last to first (greedy)
                        for match_rest in matches.iter().rev() {
                            let mut test_captures = captures.clone();
                            let mut test_counter = *capture_counter;
                            if let Some(result) = match_from_pos_with_captures(
                                match_rest,
                                &tokens[1..],
                                anchored,
                                &mut test_captures,
                                &mut test_counter,
                            ) {
                                *captures = test_captures;
                                *capture_counter = test_counter;
                                return Some(result);
                            }
                        }
                    }
                    return None;
                }
                Quantifier::ZeroOrMore => {
                    // Collect all possible matches (greedy)
                    let mut matches = vec![input]; // Start with zero matches
                    let mut current_input = input;
                    while let Some(next) = match_atom(current_input, atom) {
                        matches.push(next);
                        current_input = next;
                        if current_input.is_empty() {
                            break;
                        }
                    }

                    // Try from last to first (greedy)
                    for match_rest in matches.iter().rev() {
                        let mut test_captures = captures.clone();
                        let mut test_counter = *capture_counter;
                        if let Some(result) = match_from_pos_with_captures(
                            match_rest,
                            &tokens[1..],
                            anchored,
                            &mut test_captures,
                            &mut test_counter,
                        ) {
                            *captures = test_captures;
                            *capture_counter = test_counter;
                            return Some(result);
                        }
                    }
                    return None;
                }
                Quantifier::ZeroOrOne => {
                    // First try without consuming (zero)
                    let mut test_captures = captures.clone();
                    let mut test_counter = *capture_counter;
                    if let Some(result) = match_from_pos_with_captures(
                        input,
                        &tokens[1..],
                        anchored,
                        &mut test_captures,
                        &mut test_counter,
                    ) {
                        *captures = test_captures;
                        *capture_counter = test_counter;
                        return Some(result);
                    }

                    // Then try consuming it once
                    if let Some(rest) = match_atom(input, atom) {
                        return match_from_pos_with_captures(
                            rest,
                            &tokens[1..],
                            anchored,
                            captures,
                            capture_counter,
                        );
                    }
                    return None;
                }
            }
        }
        Token::Start => {
            if anchored {
                return match_from_pos_with_captures(
                    input,
                    &tokens[1..],
                    anchored,
                    captures,
                    capture_counter,
                );
            } else {
                return None;
            }
        }
        Token::End => {
            if input.is_empty() {
                Some(input)
            } else {
                None
            }
        }
    }
}

fn match_from_pos<'a>(input: &'a str, tokens: &[Token<'a>], anchored: bool) -> bool {
    let mut captures = CaptureState::new();
    let mut capture_counter = 1; // Start from 1 as \1 is the first capture group
    match_from_pos_with_captures(input, tokens, anchored, &mut captures, &mut capture_counter)
        .is_some()
}

fn match_atom<'a>(input: &'a str, atom: &Atom) -> Option<&'a str> {
    match atom {
        Atom::Alternation(_) => {
            // This is handled in match_from_pos, should not be reached here
            unimplemented!("Alternation should be handled by match_from_pos");
        }
        Atom::CaptureGroup(_) => {
            // This is handled in match_from_pos, should not be reached here
            unimplemented!("CaptureGroup should be handled by match_from_pos");
        }
        Atom::Backreference(_) => {
            // This is handled in match_from_pos, should not be reached here
            unimplemented!("Backreference should be handled by match_from_pos");
        }
        Atom::Digit => {
            let c = input.chars().next()?;
            if c.is_ascii_digit() {
                return Some(&input[c.len_utf8()..]);
            }
            return None;
        }
        Atom::Word => {
            let c = input.chars().next()?;
            if c.is_alphanumeric() || c == '_' {
                return Some(&input[c.len_utf8()..]);
            }
            return None;
        }
        Atom::Group(g) => {
            let c = input.chars().next()?;
            if g.contains(c) {
                return Some(&input[c.len_utf8()..]);
            }
            return None;
        }
        Atom::NegGroup(g) => {
            let c = input.chars().next()?;
            if !g.contains(c) {
                return Some(&input[c.len_utf8()..]);
            }
            return None;
        }
        Atom::Literal(lit) => {
            if input.starts_with(lit) {
                return Some(&input[lit.len()..]);
            }
            return None;
        }
        Atom::Dot => {
            let c = input.chars().next()?;
            return Some(&input[c.len_utf8()..]);
        }
    }
}

fn match_pattern(input_line: &str, pattern: &str) -> bool {
    let tokens = tokenize(pattern);

    if tokens.is_empty() {
        return true; // Empty pattern matches everything
    }

    // If the first token is Start, only try at the beginning
    if let Some(Token::Start) = tokens.first() {
        return match_from_pos(input_line, &tokens, true);
    }

    if match_from_pos(input_line, &tokens, true) {
        return true;
    }

    // Otherwise, try from every position
    for (i, _) in input_line.char_indices() {
        if match_from_pos(&input_line[i..], &tokens, i == 0) {
            return true;
        }
    }
    return false;
}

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
