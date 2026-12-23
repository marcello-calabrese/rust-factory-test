# wordcount: spec

A command-line tool that counts lines, words and characters in one text file.

Usage: `wordcount <FILE>`

## Behaviour

1. Prints exactly one line to stdout: `lines: L, words: W, chars: C`.
2. Lines: number of lines of text. A last line without a newline still counts.
3. Words: runs of non-whitespace characters.
4. Chars: Unicode characters, not bytes (`é` typed as one character counts as 1). Newlines count.
5. An empty file gives `lines: 0, words: 0, chars: 0`.

## Errors

Errors go to stderr, with nothing on stdout.

6. Missing or unreadable file, or a file that is not valid UTF-8: message naming the file, exit code 1.
7. Not exactly one argument: usage message, exit code 2.

## Constraints

- Standard library only.
- Every numbered rule has at least one test.
- `./check.ps1` passes.
