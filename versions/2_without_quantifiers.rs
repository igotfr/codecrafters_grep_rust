/*#[derive(Debug)]
enum Token<'a> {
    Start,             // ^
    End,               // $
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
                    tokens.push(Token::Literal(&pattern[literal_idx..i]));
                }
                tokens.push(Token::End);
                literal_idx = i + 1;
            }
            '\\' => {
                // closes literal pending
                if literal_idx < i {
                    tokens.push(Token::Literal(&pattern[literal_idx..i]));
                }

                if let Some((j, next)) = chars.next() {
                    match next {
                        'd' => tokens.push(Token::Digit),
                        'w' => tokens.push(Token::Word),
                        _ => tokens.push(Token::Literal(&pattern[i..=j])),
                    }
                    literal_idx = j + next.len_utf8();
                }
            }
            '[' => {
                // closes literal pending
                if literal_idx < i {
                    tokens.push(Token::Literal(&pattern[literal_idx..i]));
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
                        tokens.push(Token::NegGroup(&group[1..]));
                    } else {
                        tokens.push(Token::Group(group));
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
        }
    }

    // closes literal end, if left
    if literal_idx < pattern.len() {
        tokens.push(Token::Literal(&pattern[literal_idx..]));
    }

    return tokens;
}

fn match_from_pos(mut input: &str, tokens: &[Token], anchored: bool) -> bool {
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
            Token::Digit => {
                if let Some(c) = input.chars().next() {
                    if c.is_ascii_digit() {
                        input = &input[c.len_utf8()..];
                    } else {
                        return false;
                    }
                } else {
                    return false;
                }
            }
            Token::Word => {
                if let Some(c) = input.chars().next() {
                    if c.is_alphanumeric() || c == '_' {
                        input = &input[c.len_utf8()..];
                    } else {
                        return false;
                    }
                } else {
                    return false;
                }
            }
            Token::Group(g) => {
                if let Some(c) = input.chars().next() {
                    if g.contains(c) {
                        input = &input[c.len_utf8()..];
                    } else {
                        return false;
                    }
                } else {
                    return false;
                }
            }
            Token::NegGroup(g) => {
                if let Some(c) = input.chars().next() {
                    if !g.contains(c) {
                        input = &input[c.len_utf8()..];
                    } else {
                        return false;
                    }
                } else {
                    return false;
                }
            }
            Token::Literal(lit) => {
                if input.starts_with(lit) {
                    input = &input[lit.len()..];
                } else {
                    return false;
                }
            }
        }
    }
    return true;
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
