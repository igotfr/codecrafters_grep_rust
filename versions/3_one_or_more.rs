/*#[derive(Debug)]
enum Token<'a> {
    Start,                // ^
    End,                  // $
    Atom(Atom<'a>, bool), // bool = one_or_more
}

#[derive(Debug)]
enum Atom<'a> {
    Digit,             // \d
    Word,              // \w
    Group(&'a str),    // [abc]
    NegGroup(&'a str), // [^abc]
    Literal(&'a str),  // literal sequence
}

fn tokenize(pattern: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let mut chars = pattern.char_indices().peekable();
    let mut literal_idx = 0; // start of next literal pending literal

    while let Some((i, c)) = chars.next() {
        if i < literal_idx {
            continue; // already processed as part of a literal
        }

        match c {
            '^' if i == 0 => {
                tokens.push(Token::Start);
                literal_idx = i + 1;
            }
            '$' if i == pattern.len() - 1 => {
                if literal_idx < i {
                    tokens.push(Token::Atom(Atom::Literal(&pattern[literal_idx..i]), false));
                }
                tokens.push(Token::End);
                literal_idx = i + 1;
            }
            '\\' => {
                // closes literal pending
                if literal_idx < i {
                    tokens.push(Token::Atom(Atom::Literal(&pattern[literal_idx..i]), false));
                }
                if let Some((j, next)) = chars.next() {
                    let atom = match next {
                        'd' => Atom::Digit,
                        'w' => Atom::Word,
                        _ => Atom::Literal(&pattern[i..=j]),
                    };
                    tokens.push(Token::Atom(atom, false));
                    literal_idx = j + next.len_utf8();
                }
            }
            '[' => {
                // closes literal pending
                if literal_idx < i {
                    tokens.push(Token::Atom(Atom::Literal(&pattern[literal_idx..i]), false));
                }

                // look for the ']'
                let mut end = None;
                while let Some((j, nc)) = chars.next() {
                    if nc == ']' {
                        end = Some(j);
                        break;
                    }
                }
                if let Some(end_idx) = end {
                    let group = &pattern[i + 1..end_idx];
                    if group.starts_with('^') {
                        tokens.push(Token::Atom(Atom::NegGroup(&group[1..]), false));
                    } else {
                        tokens.push(Token::Atom(Atom::Group(group), false));
                    }
                    literal_idx = end_idx + 1;
                } else {
                    // didn't find ']', treat as literal
                    literal_idx = i;
                    // idk if this break is needed, if the ']' don't closes, it treat
                    // the rest of pattern as literal, same without the break
                    break;
                }
            }
            '+' => {
                // flush of pending literal BEFORE '+'
                if literal_idx < i {
                    tokens.push(Token::Atom(Atom::Literal(&pattern[literal_idx..i]), false));
                }

                if let Some(last) = tokens.pop() {
                    match last {
                        Token::Atom(Atom::Literal(lit), false) if lit.len() > 1 => {
                            let split_idx = lit.len() - 1;
                            let head = &lit[..split_idx];
                            let tail = &lit[split_idx..];
                            if !head.is_empty() {
                                tokens.push(Token::Atom(Atom::Literal(head), false));
                            }
                            tokens.push(Token::Atom(Atom::Literal(tail), true));
                        }
                        Token::Atom(atom, false) => {
                            tokens.push(Token::Atom(atom, true));
                        }
                        other => tokens.push(other),
                    }
                }

                literal_idx = i + 1;
            }
            _ => {
                // just continue, flush will be made at the end, or before of the special token
            }
        }
    }

    // closes literal end, if left
    if literal_idx < pattern.len() {
        tokens.push(Token::Atom(Atom::Literal(&pattern[literal_idx..]), false));
    }

    return tokens;
}

/*fn match_from_pos<'a>(mut input: &'a str, tokens: &[Token<'a>], anchored: bool) -> bool {
    for token in tokens {
        match token {
            Token::Start => {
                // Only matches if we are at the very beginning
                if !anchored {
                    return false;
                }
            }
            Token::End => {
                // Only matches if we are at the very end
                if !input.is_empty() {
                    return false;
                }
            }
            Token::Atom(atom, one_or_more) => {
                if *one_or_more {
                    // consumes repeatedly until run out
                    let mut count = 0;
                    while let Some(rest) = match_atom(input, atom) {
                        count += 1;
                        input = rest;
                    }
                    if count == 0 {
                        return false;
                    }
                } else {
                    // consumes only once
                    if let Some(rest) = match_atom(input, atom) {
                        input = rest;
                    } else {
                        return false;
                    }
                }
            }
        }
    }
    return true;
}*/

fn match_from_pos<'a>(input: &'a str, tokens: &[Token<'a>], anchored: bool) -> bool {
    if tokens.is_empty() {
        return true;
    }

    match &tokens[0] {
        Token::Atom(atom, true) => {
            let mut count = 0;
            let mut rest = input;
            while let Some(next) = match_atom(rest, atom) {
                count += 1;
                rest = next;
            }

            for i in (1..=count).rev() {
                let mut rest2 = input;
                for _ in 0..i {
                    rest2 = match_atom(rest2, atom).unwrap();
                }
                if match_from_pos(rest2, &tokens[1..], anchored) {
                    return true;
                }
            }
            return false;
        }
        Token::Atom(atom, false) => {
            if let Some(rest) = match_atom(input, atom) {
                return match_from_pos(rest, &tokens[1..], anchored);
            } else {
                return false;
            }
        }
        Token::Start => {
            if anchored {
                return match_from_pos(input, &tokens[1..], anchored);
            } else {
                return false;
            }
        }
        Token::End => input.is_empty(),
    }
}

fn match_atom<'a>(input: &'a str, atom: &Atom) -> Option<&'a str> {
    match atom {
        Atom::Digit => {
            let c = input.chars().next()?;
            if c.is_ascii_digit() {
                return Some(&input[c.len_utf8()..]);
            } else {
                return None;
            }
        }
        Atom::Word => {
            let c = input.chars().next()?;
            if c.is_alphanumeric() || c == '_' {
                return Some(&input[c.len_utf8()..]);
            } else {
                return None;
            }
        }
        Atom::Group(g) => {
            let c = input.chars().next()?;
            if g.contains(c) {
                return Some(&input[c.len_utf8()..]);
            } else {
                return None;
            }
        }
        Atom::NegGroup(g) => {
            let c = input.chars().next()?;
            if !g.contains(c) {
                return Some(&input[c.len_utf8()..]);
            } else {
                return None;
            }
        }
        Atom::Literal(lit) => {
            if input.starts_with(lit) {
                return Some(&input[lit.len()..]);
            } else {
                return None;
            }
        }
    }
}

fn match_pattern(input_line: &str, pattern: &str) -> bool {
    let tokens = tokenize(pattern);

    // If the first token is Start, only try at the beginning
    if matches!(tokens.first(), Some(Token::Start)) {
        return match_from_pos(input_line, &tokens, true);
    }

    // Otherwise, try from every position
    for (i, _) in input_line.char_indices() {
        if match_from_pos(&input_line[i..], &tokens, i == 0) {
            return true;
        }
    }
    return false;
}
*/
