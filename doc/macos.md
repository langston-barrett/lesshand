# macOS input method

Lesshand provides [input methods][input-method] for macOS that expand Lesshand
abbreviations as you type in any application. They are based on Andrej Bauer's
[LaTeX input method][bauer], and include its symbols as the
[`x` namespace](namespaces.md).

There are two versions:

- [`Lesshand.txt`][normal] expands Lesshand abbreviations.
- [`LesshandStrict.txt`][strict] also turns words that have
  abbreviations into errors, to help you learn the abbreviations. For example,
  typing `the` produces `ERR[l]`.

[input-method]: https://support.apple.com/guide/mac-help/create-and-use-your-own-input-source-on-mac-mchlp2866/mac
[bauer]: https://github.com/andrejbauer/LaTeX-input-MacOS
[normal]: https://github.com/langston-barrett/lesshand/blob/main/macos/Lesshand.txt
[strict]: https://github.com/langston-barrett/lesshand/blob/main/macos/LesshandStrict.txt

## Usage

Switch to the Lesshand input method, type an abbreviation, and press space. For
example, to get "the", type `l` and then space. Pressing space only selects the
expansion, so expansions include a trailing space. Symbols from the `x`
namespace don't. To follow an abbreviation with punctuation, type it before the
space: `u.` and space give "you. ", with the space after the period. This works
for `,`, `.`, `:`, `;`, `?`, and `!`. To type a word that is not an
abbreviation, type it and press enter (space does nothing). To type normally
and have only abbreviations expand, see [Espanso](espanso.md) instead.

When an abbreviation has several expansions (such as `x,^a`, which can be `ᵃ`
or `ᴬ`), the input method offers each of them as a candidate.

The input methods have a few limitations:

- They can only expand whole abbreviations, so [suffixes](suffixes.md) are not
  supported.
- macOS input methods ignore case. You can still capitalize abbreviations with
  `;`, as in `;l` for "The". In the strict version, `the` and `The` both
  produce `ERR[l]`.
- The strict version only checks single words, not phrases like "thank you".

## Installation

These instructions are adapted from Bauer's.

1. Download one of the input methods above using the download button on its
   GitHub page.

2. Run the following commands in a terminal, replacing `Lesshand` with
   `LesshandStrict` if needed:

   ```sh
   cd ~/Downloads
   { printf '\376\377'; iconv -f UTF-8 -t UTF-16BE Lesshand.txt; } > Lesshand.inputplugin
   mkdir -p ~/Library/Input\ Methods
   open Lesshand.inputplugin
   ```

   macOS requires input methods to be encoded in UTF-16. The second command
   converts the file to big-endian UTF-16 with a byte order mark, like Bauer's.
   Don't copy the file to `~/Library/Input Methods` by hand.

3. Log out and log back in.

4. Go to "System Settings → Keyboard → Text Input → Edit…", press `+`, and add
   "Lesshand" (or "LesshandStrict"). It may be listed under "Chinese,
   Simplified".

5. Set up a keyboard shortcut to switch input methods in "System Settings →
   Keyboard → Keyboard Shortcuts → Input Sources".

## Development

The input methods are generated from Lesshand's abbreviations by
`./x inputplugin`, which writes them to `macos/` as UTF-8 text. A test checks that they are up
to date.
