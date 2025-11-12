/*#[derive(Debug, Clone, Copy)]
enum Quantifier {
    One,        // exactly 1 (default)
    OneOrMore,  // +
    ZeroOrOne,  // ?
    ZeroOrMore, // *
}

#[derive(Debug)]
enum Atom<'a> {
    Digit,             // \d
    Word,              // \w
    Group(&'a str),    // [abc]
    NegGroup(&'a str), // [^abc]
    Literal(&'a str),  // literal sequence
    Dot,               // . (any character)
}

#[derive(Debug)]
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
    return upto
}

fn tokenize<'a>(pattern: &'a str) -> Vec<Token<'a>> {
    let mut tokens = Vec::new();
    let mut chars = pattern.char_indices().peekable();
    let mut literal_start_idx = 0; // start of next literal pending literal

    while let Some((i, c)) = chars.next() {
        match c {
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
                        other => Atom::Literal(&pattern[j..j + other.len_utf8()]),
                        // or, to consider the '\' and the next char as literal
                        // _ => Atom::Literal(&pattern[i..=j])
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
                    tokens.push(Token::Atom(Atom::Literal("["), Quantifier::One));
                    literal_start_idx = i + 1;
                }
            }
            '+' | '*' | '?' => {
                literal_start_idx = flush_literal(pattern, literal_start_idx, i, &mut tokens);

                if let Some(Token::Atom(atom, _)) = tokens.pop() {
                    match atom {
                        Atom::Literal(s) if s.len() > 1 => {
                            let last_char_idx = s.char_indices().last().unwrap().0;
                            let (head, last_char) = s.split_at(last_char_idx);
                            if !head.is_empty() {
                                tokens.push(Token::Atom(Atom::Literal(head), Quantifier::One));
                            }
                            let quant = match c {
                                '+' => Quantifier::OneOrMore,
                                '*' => Quantifier::ZeroOrMore,
                                '?' => Quantifier::ZeroOrOne,
                                _ => Quantifier::One,
                            };
                            tokens.push(Token::Atom(Atom::Literal(last_char), quant));
                        }
                        _ => {
                            let quant = match c {
                                '+' => Quantifier::OneOrMore,
                                '*' => Quantifier::ZeroOrMore,
                                '?' => Quantifier::ZeroOrOne,
                                _ => Quantifier::One,
                            };
                            tokens.push(Token::Atom(atom, quant));
                        }
                    }
                }
                literal_start_idx = i + c.len_utf8();
            }
            _ => {
                // continues accumulating literal
            }
        }
    }

    // closes literal end, if left
    literal_start_idx = flush_literal(pattern, literal_start_idx, pattern.len(), &mut tokens);
    return tokens;
}

fn match_from_pos<'a>(input: &'a str, tokens: &[Token<'a>], anchored: bool) -> bool {
    if tokens.is_empty() {
        return true;
    }

    match &tokens[0] {
        Token::Atom(atom, quantifier) => {
            match quantifier {
                Quantifier::One => {
                    if let Some(rest) = match_atom(input, atom) {
                        return match_from_pos(rest, &tokens[1..], anchored);
                    }
                    return false;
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
                            if match_from_pos(match_rest, &tokens[1..], anchored) {
                                return true;
                            }
                        }
                    }
                    return false;
                }
                Quantifier::ZeroOrMore => {
                    // It can match zero times, so first try without consuming
                    if match_from_pos(input, &tokens[1..], anchored) {
                        return true;
                    }

                    // Then try multiple matches
                    let mut rest = input;
                    while let Some(next) = match_atom(rest, atom) {
                        rest = next;
                        if match_from_pos(rest, &tokens[1..], anchored) {
                            return true;
                        }
                    }
                    return false;
                }
                Quantifier::ZeroOrOne => {
                    // First try without consuming (zero)
                    if match_from_pos(input, &tokens[1..], anchored) {
                        return true;
                    }

                    // Then try consuming it once
                    if let Some(rest) = match_atom(input, atom) {
                        return match_from_pos(rest, &tokens[1..], anchored);
                    }
                    return false;
                }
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
        Atom::Dot => {
            let c = input.chars().next()?;
            return Some(&input[c.len_utf8()..]);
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
}*/
