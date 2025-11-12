/*#[derive(Debug)]
enum Token<'a> {
    Start,
    End,
    Atom(Atom<'a>, bool), // bool = one_or_more (+)
}

#[derive(Debug)]
enum Atom<'a> {
    Digit,
    Word,
    Group(&'a str),
    NegGroup(&'a str),
    Literal(&'a str),
}

fn tokenize(pattern: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let mut chars = pattern.char_indices().peekable();

    while let Some((i, c)) = chars.next() {
        match c {
            '^' if i == 0 => {
                tokens.push(Token::Start);
            }

            '$' if i == pattern.len() - 1 => {
                tokens.push(Token::End);
            }

            '\\' => {
                if let Some((j, next)) = chars.next() {
                    let mut one_or_more = false;
                    if let Some(&(_, '+')) = chars.peek() {
                        one_or_more = true;
                        chars.next();
                    }

                    let atom = match next {
                        'd' => Atom::Digit,
                        'w' => Atom::Word,
                        _ => {
                            let end = j + next.len_utf8();
                            Atom::Literal(&pattern[j..end])
                        }
                    };

                    tokens.push(Token::Atom(atom, one_or_more));
                } else {
                    // barra solta no fim → literal "\"
                    let end = i + c.len_utf8();
                    tokens.push(Token::Atom(Atom::Literal(&pattern[i..end]), false));
                }
            }

            '[' => {
                if let Some(rel) = pattern[i + 1..].find(']') {
                    let end_idx = i + 1 + rel;
                    let inside = &pattern[i + 1..end_idx];

                    // avançar chars até o ']'
                    while let Some(&(j, _)) = chars.peek() {
                        if j <= end_idx {
                            chars.next();
                        } else {
                            break;
                        }
                    }

                    let mut one_or_more = false;
                    if let Some(&(_, '+')) = chars.peek() {
                        one_or_more = true;
                        chars.next();
                    }

                    let atom = if inside.starts_with('^') {
                        Atom::NegGroup(&inside[1..])
                    } else {
                        Atom::Group(inside)
                    };

                    tokens.push(Token::Atom(atom, one_or_more));
                } else {
                    tokens.push(Token::Atom(Atom::Literal(&pattern[i..]), false));
                    break;
                }
            }

            '+' => {
                // aplica ao token anterior
                if let Some(last) = tokens.last_mut() {
                    match last {
                        Token::Atom(_, flag) => *flag = true,
                        Token::Start | Token::End => {
                            tokens.push(Token::Atom(Atom::Literal("+"), false));
                        }
                    }
                } else {
                    tokens.push(Token::Atom(Atom::Literal("+"), false));
                }
            }

            _ => {
                // sequência literal
                let start = i;
                let mut end = i + c.len_utf8();

                while let Some(&(j, nc)) = chars.peek() {
                    if nc == '^' || nc == '$' || nc == '\\' || nc == '[' || nc == '+' {
                        break;
                    }
                    chars.next();
                    end = j + nc.len_utf8();
                }

                let mut one_or_more = false;
                if let Some(&(_, '+')) = chars.peek() {
                    one_or_more = true;
                    chars.next();
                }

                tokens.push(Token::Atom(
                    Atom::Literal(&pattern[start..end]),
                    one_or_more,
                ));
            }
        }
    }

    return tokens;
}*/
