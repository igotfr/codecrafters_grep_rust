// Handle only one pattern at a time
/*fn match_pattern(input_line: &str, pattern: &str) -> bool {
    if pattern.chars().count() == 1 {
        return input_line.contains(pattern);
    } else if pattern.contains("\\d") {
        return input_line.chars().any(|c| c.is_ascii_digit());
    } else if pattern.contains("\\w") {
        return input_line.chars().any(|c| c.is_alphanumeric() || c == '_');
    } else if let Some(start) = pattern.find('[') {
        if let Some(end_rel) = pattern[start + 1..].find(']') {
            let end = start + 1 + end_rel;
            let before = &pattern[..start];
            let group = &pattern[start + 1..end];
            let after = &pattern[end + 1..];

            let is_negative = group.starts_with('^');
            let group_chars = if is_negative { &group[1..] } else { group };

            // runs through input_line trying match before + [group] + after
            for i in 0..input_line.len() {
                let subs = i + before.len();

                if subs + 1 + after.len() > input_line.len() {
                    break;
                }

                if &input_line[i..subs] == before {
                    if let Some(c) = &input_line[subs..].chars().next() {
                        let in_group = group_chars.contains(*c);
                        let ok = if is_negative { !in_group } else { in_group };
                        if ok {
                            let after_start = subs + c.len_utf8();
                            if &input_line[after_start..after_start + after.len()] == after {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        return false;
    /*} else if let Some((before, rest)) = pattern.split_once('[') {
    if let Some((group, after)) = rest.split_once(']') {
        // if pattern is "jkl[abce]pp" and input_line is "ijklapple123"
        // before = "jkl"
        // rest = "abce]gh"
        // group = "abce"
        // after = "gh"*/
    } else {
        panic!("Unhandled pattern: {}", pattern)
    }
}*/
