# Espanso

Lesshand provides match files for [Espanso], an open-source text expander for
macOS, Linux, and Windows. With them, Lesshand abbreviations expand as you type
in any application. For example, typing `u` followed by a space or punctuation
produces "you". Other words are left alone.

There are two versions:

- [`lesshand.yml`][normal] expands Lesshand abbreviations, including the
  [`x` namespace](namespaces.md).
- [`lesshand-strict.yml`][strict] also turns words that have abbreviations into
  errors, to help you learn the abbreviations. For example, typing `the`
  produces `ERR[l]`.

Install only one of them.

[Espanso]: https://espanso.org
[normal]: https://github.com/langston-barrett/lesshand/blob/main/espanso/lesshand.yml
[strict]: https://github.com/langston-barrett/lesshand/blob/main/espanso/lesshand-strict.yml

## Installation

1. [Install Espanso](https://espanso.org/install/). On Linux, Espanso has
   separate builds for X11 and Wayland, and Wayland support is experimental.

2. <!-- def: espanso-separators -->
   Lesshand abbreviations contain `,`, `'`, and `;` (e.g., `c,us`, `u'`, and
   `;l`), so Espanso must not treat these as the end of a word. Run
   `espanso path` to find Espanso's configuration directory, and add the
   following to `config/default.yml` in it:

   ```yaml
   word_separators: [" ", ".", "?", "!", "\r", "\n", "\t", "\"", "\x0c", "(", ")", "[", "]", "{", "}", "<", ">", ":", "\xa0"]
   ```

   This is Espanso's default, minus those three characters. It also affects
   any other Espanso matches you have that use `word: true`.

3. Download one of the match files into the `match` directory in Espanso's
   configuration directory.

## Turning it on and off

Espanso can be turned on and off by double-tapping a key, such as the right Alt
key (Option on a Mac). To set this up, add the following to
`config/default.yml`:

```yaml
toggle_key: RIGHT_ALT
```

Other options include `ALT`, `CTRL`, `SHIFT`, and `META` (Command on a Mac),
each with `LEFT_` and `RIGHT_` variants. Alternatively, bind
`espanso cmd toggle` to a keyboard shortcut in your desktop environment. Either
way, this turns off all of Espanso, not just Lesshand.

## Limitations

- [Suffixes](suffixes.md) are not supported.
- When an abbreviation has several symbols, only the first is used.
- Espanso expands an abbreviation as soon as a separator follows it, so an
  abbreviation can't be followed by a separator in another abbreviation. The
  shorter one is left out. For example, `x,<-` is left out in favor of `x,<->`;
  use `x,gets` instead. This also means that `x` (not) followed by a comma isn't
  expanded.
- The strict version only checks single words, not phrases like "thank you".

## Development

The match files are generated from Lesshand's abbreviations by `./x espanso`,
which writes them to `espanso/`. A test checks that they are up to date.
