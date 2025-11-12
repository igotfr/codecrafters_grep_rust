# Stages
## Scaffold
```rust
use std::env;
use std::io;
use std::process;

fn match_pattern(input_line: &str, pattern: &str) -> bool {
    if pattern.chars().count() == 1 {
        return input_line.contains(pattern);
    } else {
        panic!("Unhandled pattern: {}", pattern)
    }
}

// Usage: echo <input_text> | your_program.sh -E <pattern>
fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    if env::args().nth(1).unwrap() != "-E" {
        println!("Expected first argument to be '-E'");
        process::exit(1);
    }

    let pattern = env::args().nth(2).unwrap();
    let mut input_line = String::new();

    io::stdin().read_line(&mut input_line).unwrap();

    // Uncomment this block to pass the first stage
    if match_pattern(&input_line, &pattern) {
        process::exit(0)
    } else {
        process::exit(1)
    }
}
```

## Match a literal character [Very Easy]
### Your task
In this stage, we'll handle the simplest regex possible: a single character.

**Example**: `a` should match "apple", but not "dog".

Your program will be executed like this:

`$ echo -n "apple" | ./your_program.sh -E "a"`

The `-E` flag instructs `grep` to interpret patterns as extended regular expressions (with support for metacharacters like `+`, `?` etc.). We'll use this flag in all stages.

Your program must `exit` with 0 if the character is found, and 1 if not.

#### Notes
- To learn how Regexes work under the hood, you'll build your own regex implementation from scratch instead of using Rust's built-in regex features.

## Match digits [Very Easy]
### Your task
In this stage, we'll implement support for the digit (`\d`) [character class](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Regular_expressions/Character_classes).

`\d` matches any digit.

**Example**: `\d` should match "3", but not "c".

Your program will be executed like this:

`$ echo -n "apple123" | ./your_program.sh -E "\d"`

Your program must exit with 0 if a digit is found in the string, and 1 if not.

#### Notes
- To learn how Regexes work under the hood, you'll build your own regex implementation from scratch instead of using Rust's built-in regex features.

## Match word characters [Very Easy]
### Your task
In this stage, we'll implement support for the word (`\w`) [character class](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Regular_expressions/Character_classes).

`\w` matches any alphanumeric character (`a-z`, `A-Z`, `0-9`) and underscore `_`.

**Example**: `\w` should match "foo101", but not "$!?".

Your program will be executed like this:

`$ echo -n "alpha_num3ric" | ./your_program.sh -E "\w"`

Your program must exit with 0 if a word character is found in the string, and 1 if not.

#### Notes
- Underscore `_` is included as it is considered part of a word in programming identifiers (e.g., variable and function names).

## Positive Character Groups [Medium]
### Your task
In this stage, we'll add support for [positive character groups](https://learn.microsoft.com/en-us/dotnet/standard/base-types/character-classes-in-regular-expressions#positive-character-group--).

Positive character groups match any character that is present within a pair of square brackets.

**Example**: `[abc]` should match "apple", but not "dog".

Your program will be executed like this:

`$ echo -n "apple" | ./your_program.sh -E "[abc]"`

Your program must exit with 0 if an any of the characters are found in the string, and 1 if not.

## Negative Character Groups [Medium]
### Your task
In this stage, we'll add support for [negative character groups](https://learn.microsoft.com/en-us/dotnet/standard/base-types/character-classes-in-regular-expressions#negative-character-group-).

Negative character groups match any character that is not present within a pair of square brackets.

**Examples**:

- `[^abc]` should match "cat", since "t" is not in the set "a", "b", or "c".
- `[^abc]` should not match "cab", since all characters are in the set.
Your program will be executed like this:

`$ echo -n "apple" | ./your_program.sh -E "[^abc]"`

Your program must exit with 0 (match) if the input contains any character not in the negative character group; otherwise, it must exit with 1 (no match).

## Combining Character Classes [Medium]
### Your task
In this stage, we'll add support for patterns that combine the character classes we've seen so far.

This is where your regex matcher will start to *feel* useful.

Keep in mind that this stage is harder than the previous ones. You'll likely need to rework your implementation to process user input character-by-character instead of the whole line at once.

We recommend taking a look at the example code in ["A Regular Expression Matcher"](https://www.cs.princeton.edu/courses/archive/spr09/cos333/beautiful.html) by Rob Pike to guide your implementation.

**Examples:**

- `\d apple` should match "1 apple", but not "1 orange".
- `\d\d\d apple` should match "100 apples", but not "1 apple".
- `\d \w\w\ws` should match "3 dogs" and "4 cats" but not "1 dog" (because the "s" is not present at the end).

Your program will be executed like this:

`$ echo -n "1 apple" | ./your_program.sh -E "\d apple"`

Your program must exit with 0 if the pattern matches the input, and 1 if not.

## Start of string anchor [Medium]
### Your task
In this stage, we'll add support for `^`, the [Start of String or Line anchor](https://learn.microsoft.com/en-us/dotnet/standard/base-types/anchors-in-regular-expressions#start-of-string-or-line-).

`^` doesn't match a character, it matches the start of a line.

**Example**: `^log` should match "log", but not "slog".

Your program will be executed like this:

`$ echo -n "log" | ./your_program.sh -E "^log"`

Your program must exit with 0 if the input starts with the given pattern, and 1 if not.

## End of string anchor [Medium]
### Your task
In this stage, we'll add support for `$`, the [End of String or Line anchor](https://learn.microsoft.com/en-us/dotnet/standard/base-types/anchors-in-regular-expressions#end-of-string-or-line-).

`$` doesn't match a character, it matches the end of a line.

**Example**: `dog$` should match "dog", but not "dogs".

Your program will be executed like this:

`$ echo -n "dog" | ./your_program.sh -E "dog$"`

Your program must exit with 0 if the input matches the given pattern, and 1 if not.

## Match one or more times [Hard]
### Your task
In this stage, we'll add support for `+`, the [one or more](https://learn.microsoft.com/en-us/dotnet/standard/base-types/quantifiers-in-regular-expressions#match-one-or-more-times-) quantifier.

**Example**: `a+` should match "apple" and "SaaS", but not "dog".

Your program will be executed like this:

`$ echo -n "caats" | ./your_program.sh -E "ca+ts"`

Your program must exit with 0 if the input matches the given pattern, and 1 if not.

## Match zero or one times [Hard]
### Your task
In this stage, we'll add support for `?`, the [zero or one](https://learn.microsoft.com/en-us/dotnet/standard/base-types/quantifiers-in-regular-expressions#match-zero-or-one-time-) quantifier (also known as the "optional" quantifier).

**Example**: `dogs?` should match "dogs" and "dog", but not "cat".

Your program will be executed like this:

`$ echo -n "dogs" | ./your_program.sh -E "dogs?"`

Your program must exit with 0 if the input matches the given pattern, and 1 if not.

## Wildcard [Medium]
### Your task
In this stage, we'll add support for `.`, which matches any character.

**Example**: `d.g` should match "dog", but not "cog".

Your program will be executed like this:

`$ echo -n "dog" | ./your_program.sh -E "d.g"`

Your program must exit with 0 if the input matches the given pattern, and 1 if not.

## Alternation [Hard]
### Your task
In this stage, we'll add support for the `|` keyword, which allows combining multiple patterns in an either/or fashion.

**Example**: `(cat|dog)` should match "dog" and "cat", but not "apple".

Your program will be executed like this:

`$ echo -n "cat" | ./your_program.sh -E "(cat|dog)"`

Your program must exit with 0 if the input matches the given pattern, and 1 if not.

# File Search
## Search a single-line file [Medium]
### Your task
In this stage, you'll add support for searching the contents of a file with a single line.

#### File Search
When `grep` is given a file as an argument, it searches through the lines in the file and prints out matching lines. Example usage:

```bash
# This prints any lines that match search_pattern
$ grep -E "search_pattern" any_file.txt
This is a line that matches search_pattern
```

Matching lines are printed to stdout.

If any matching lines were found, grep exits with status code 0 (i.e. "success"). If no matching lines were found, grep exits with status code 1.

In this stage, we'll test searching through a file that contains a single line. We'll get to handling multi-line files in later stages.

#### Tests
The tester will create some test files and then execute multiple commands to find matches in those files. For example:

```bash
# Create test file
$ echo "apple" > fruits.txt

# This must print the matched line to stdout and exit with code 0
$ ./your_program.sh -E "appl.*" fruits.txt
apple

# This must print nothing to stdout and exit with code 1
$ ./your_program.sh -E "carrot" fruits.txt
```

The tester will verify that all matching lines are printed to stdout. It'll also verify that the exit code is 0 if there are matching lines, and 1 if there aren't.

#### Notes
- The file is guaranteed to exist and contain a single line
- Output should contain the full line that matches the pattern

## Search a multi-line file [Medium]
### Your task
In this stage, you'll add support for searching the contents of a file with multiple lines.

#### Multiple matches within a file
When searching through a multi-line file, `grep` processes each line individually and prints all matching lines to stdout, each on its own line. Example usage:

```bash
# This prints any lines that match search_pattern
$ grep -E "search_pattern" multi_line_file.txt
This is a line that matches search_pattern
This is another line that matches search_pattern
```

All matching lines are printed to stdout.

If any matching lines were found, grep exits with status code 0 (i.e. "success"). If no matching lines were found, grep exits with status code 1.

#### Tests
The tester will create some test files and then execute multiple commands to find matches in those files. For example:

```bash
# Create test file
$ echo "banana" > fruits.txt
$ echo "grape" >> fruits.txt
$ echo "blackberry" >> fruits.txt
$ echo "blueberry" >> fruits.txt

# This must print the matched lines to stdout and exit with code 0
$ ./your_program.sh -E ".*berry" fruits.txt
blackberry
blueberry

# This must print nothing to stdout and exit with code 1
$ ./your_program.sh -E "carrot" fruits.txt
```

The tester will verify that all matching lines are printed to stdout. It'll also verify that the exit code is 0 if there are matching lines, and 1 if there aren't.

#### Notes
- The file is guaranteed to exist and contain multiple lines
- Output should contain the full lines that match the pattern

## Search multiple files [Medium]
### Your task
In this stage, you'll add support for searching the contents of multiple files.

#### Searching multiple files
When searching multiple files, `grep` processes each file individually and prints all matching lines to stdout with a `<filename>:` prefix. Example usage:

```bash
# This prints any lines that match search_pattern from multiple files
$ grep -E "search_pattern" file1.txt file2.txt
file1.txt:This is a line that matches search_pattern
file2.txt:Another line that matches search_pattern
```

Matching lines are printed to stdout with filename prefixes.

If any matching lines were found, grep exits with status code 0 (i.e. "success"). If no matching lines were found, grep exits with status code 1.

#### Tests
The tester will create some test files and then execute multiple commands to find matches in those files. For example:

```bash
# Create test files
$ echo "banana" > fruits.txt
$ echo "blueberry" >> fruits.txt
$ echo "broccoli" >> vegetables.txt
$ echo "carrot" >> vegetables.txt

# This must print the matched lines to stdout and exit with code 0
$ ./your_program.sh -E "b.*$" fruits.txt vegetables.txt
fruits.txt:banana
fruits.txt:blueberry
vegetables.txt:broccoli

# This must print nothing to stdout and exit with code 1
$ ./your_program.sh -E "missing_fruit" fruits.txt vegetables.txt
```

The tester will verify that all matching lines are printed to stdout. It'll also verify that the exit code is 0 if there are matching lines, and 1 if there aren't.

## Recursive search [Hard]
### Your task
In this stage, you'll add support for searching through files in a given directory and its subdirectories recursively with the `-r` flag.

#### Recursive search
When `grep` is passed the `-r` flag, it searches through the given directory and its subdirectories recursively. It processes each file line by line and prints all matching lines to stdout with a `<filename>:` prefix. Example usage:

```bash
# This prints any lines that match search_pattern from multiple files
$ grep -r -E "search_pattern" directory/
directory/file1.txt:This is a line that matches search_pattern
directory/file2.txt:Another line that matches search_pattern
```

Matching lines are printed to stdout with filename prefixes.

If any matching lines were found, grep exits with status code 0 (i.e. "success"). If no matching lines were found, grep exits with status code 1.

#### Tests
The tester will create some test files and then multiple commands to find matches in those files. For example:

```bash
# Create test files
$ mkdir -p dir/subdir
$ echo "pear" > dir/fruits.txt
$ echo "strawberry" >> dir/fruits.txt
$ echo "celery" > dir/subdir/vegetables.txt
$ echo "carrot" >> dir/subdir/vegetables.txt
$ echo "cucumber" > dir/vegetables.txt
$ echo "corn" >> dir/vegetables.txt

# This must print the matched lines to stdout and exit with code 0
$ ./your_program.sh -r -E ".*er" dir/
dir/fruits.txt:strawberry
dir/subdir/vegetables.txt:celery
dir/vegetables.txt:cucumber

# This must print the matched lines to stdout and exit with code 0
$ ./your_program.sh -r -E ".*ar" dir/
dir/fruits.txt:pear
dir/subdir/vegetables.txt:carrot

# This must print nothing to stdout and exit with code 1
$ ./your_program.sh -r -E "missing_fruit" dir/
```

The tester will verify that all matching lines are printed to stdout. It'll also verify that the exit code is 0 if there are matching lines, and 1 if there aren't.

#### Notes
- GNU grep doesn't guarantee the sorting order of output; it processes files in filesystem order. Your `grep` can output matching lines in any order.
- The filepath prefix is relative to the directory passed as an argument to the `-r` flag

# Backreferences
## Single Backreference [Hard]
### Your task
In this stage, we'll add support for backreferences.

A backreference lets you reuse a captured group in a regular expression. It is denoted by `\` followed by a number, indicating the position of the captured group.

**Examples**:

- `(cat) and \1` should match "cat and cat", but not "cat and dog".
    - `\1` refers to the first captured group, which is `(cat)`.
- `(\w+) and \1` should match "cat and cat" and "dog and dog", but not "cat and dog".
    - `\1` refers to the first captured group, which is `(\w+)`.

Your program will be executed like this:

`$ echo -n "<input>" | ./your_program.sh -E "<pattern>"`

Your program must exit with 0 if the input matches the given pattern, and 1 if not.

**Note**: You only need to focus on one backreference and one capturing group in this stage. We'll get to handling multiple backreferences in the next stage.

## Multiple Backreferences [Medium]
### Your task
In this stage, we'll add support for multiple backreferences.

Multiple backreferences allow you to refer to several different captured groups within the same regex pattern.

**Example**: `(\d+) (\w+) squares and \1 \2 circles` should match "3 red squares and 3 red circles" but should not match "3 red squares and 4 red circles".

Your program will be executed like this:

`$ echo -n "<input>" | ./your_program.sh -E "<pattern>"`

Your program must exit with 0 if the input matches the given pattern, and 1 if not.

## Nested Backreferences [Hard]
### Your task
In this stage, we'll add support for nested backreferences. This means that a backreference is part of a larger capturing group, which itself is referenced again.

**Example**: `('(cat) and \2') is the same as \1` should match "'cat and cat' is the same as 'cat and cat'".

Your program will be executed like this:

`$ echo -n "<input>" | ./your_program.sh -E "<pattern>"`

Your program must exit with 0 if the input matches the given pattern, and 1 if not.
