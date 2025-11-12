println!("{}", match_pattern("cat and cat", r"(cat) and \1")); // true
println!("{}", match_pattern("cat and dog", r"(cat) and \1")); // false
println!("{}", match_pattern("abcd is abcd", r"([abcd]+) is \1")); // true
println!("{}", match_pattern("efg", r"[^xyz]+")); // true
println!("{}", match_pattern("bugs here and bugs there", r"(b..s|c..e) here and \1 there")); // true
match_pattern("abc-def is abc-def, not efg, abc, or def", r"(([abc]+)-([def]+)) is \1, not ([^xyz]+), \2, or \3") // true
