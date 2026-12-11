//! Generate macOS input methods for Lesshand.
//!
//! The format is the one used by Andrej Bauer's [LaTeX input method][bauer],
//! but in UTF-8 rather than UTF-16 so that it's readable in version control.
//! Users convert it when installing, see `doc/macos.md`.
//!
//! [bauer]: https://github.com/andrejbauer/LaTeX-input-MacOS

use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    error::Error,
    fmt::Write as _,
    fs,
    path::PathBuf,
};

use lesshand::{abbrev::ABBREVS, latex::LATEX};

/// Generate the macOS input methods in `macos/`
#[derive(Debug, clap::Args)]
pub(crate) struct Config {}

/// Separates candidates for the same input.
///
/// Bauer uses `,`, but Lesshand needs `,` in both inputs and outputs.
const DELIMITER: char = '`';

struct Plugin {
    file: &'static str,
    prompt: &'static str,
    strict: bool,
}

const PLUGINS: &[Plugin] = &[
    Plugin {
        file: "Lesshand.txt",
        prompt: "Lesshand",
        strict: false,
    },
    Plugin {
        file: "LesshandStrict.txt",
        prompt: "LesshandStrict",
        strict: true,
    },
];

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../macos")
}

fn cap(s: &str) -> String {
    let (f, r) = s.split_at(1);
    format!("{}{r}", f.to_ascii_uppercase())
}

/// Map from input to candidate outputs.
type Table = BTreeMap<String, Vec<String>>;

fn add(table: &mut Table, input: String, output: String) {
    let outputs = table.entry(input).or_default();
    if !outputs.contains(&output) {
        outputs.push(output);
    }
}

fn table(strict: bool) -> Table {
    let mut table = Table::new();
    // Pressing space selects an expansion without typing a space. Words are
    // usually followed by a space, so include one. Symbols often aren't (e.g.,
    // `x²`), so don't.
    for (long, short, _) in ABBREVS {
        add(&mut table, short.to_string(), format!("{long} "));
        // Capitalization, see `lesshand::enc::add_caps`
        add(&mut table, format!(";{short}"), format!("{} ", cap(long)));
    }
    for (sym, short) in LATEX {
        add(&mut table, short.to_string(), sym.to_string());
    }
    if strict {
        // In strict mode, typing a word that has an abbreviation produces an
        // error. Input methods ignore case, so `the` also covers `The`, and
        // `I` is indistinguishable from its abbreviation `i`.
        let abbrevs = table
            .keys()
            .map(|k| k.to_lowercase())
            .collect::<HashSet<_>>();
        for (long, short, _) in ABBREVS {
            // Phrases can't be typed as a single input
            if !long.bytes().all(|b| b.is_ascii_alphabetic() || b == b'\'') {
                continue;
            }
            if abbrevs.contains(&long.to_lowercase()) {
                continue;
            }
            add(&mut table, long.to_string(), format!("ERR[{short}]"));
        }
    }
    add_punctuation(&mut table);
    table
}

/// Punctuation that may directly follow an abbreviation
const PUNCTUATION: &[char] = &['!', ',', '.', ':', ';', '?'];

/// Duplicate each entry with punctuation, e.g., `u.` for "you. ".
///
/// Without these, the punctuation would come after the trailing space. The
/// punctuation is followed by a space, like a word.
fn add_punctuation(table: &mut Table) {
    let keys = table
        .keys()
        .map(|k| k.to_lowercase())
        .collect::<HashSet<_>>();
    let mut punctuated = Table::new();
    for (input, outputs) in table.iter() {
        for p in PUNCTUATION {
            let input = format!("{input}{p}");
            assert!(
                !keys.contains(&input.to_lowercase()),
                "{input} is ambiguous"
            );
            let outputs = outputs
                .iter()
                .map(|o| format!("{}{p} ", o.trim_end_matches(' ')))
                .collect();
            punctuated.insert(input, outputs);
        }
    }
    // Punctuation is now part of the input, so it needs its own entries
    for p in PUNCTUATION {
        assert!(!keys.contains(&p.to_string()));
        punctuated.insert(p.to_string(), vec![format!("{p} ")]);
    }
    table.extend(punctuated);
}

fn render(prompt: &str, table: &Table) -> String {
    let keys = table
        .keys()
        .flat_map(|k| k.chars())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<String>();
    let mut s = String::new();
    // Trailing spaces are as in Bauer's file
    s.push_str("# \n");
    s.push_str("METHOD: TABLE\n");
    s.push_str("ENCODE: Unicode\n");
    writeln!(s, "PROMPT: {prompt}").unwrap();
    s.push_str("VERSION: 1.0\n");
    writeln!(s, "DELIMITER: {DELIMITER}").unwrap();
    writeln!(s, "VALIDINPUTKEY: {keys}").unwrap();
    s.push_str("TERMINPUTKEY: \n");
    s.push_str("BEGINCHARACTER\n");
    for (input, outputs) in table {
        assert!(!input.contains(char::is_whitespace), "{input:?}");
        assert!(!input.contains(DELIMITER), "{input:?}");
        for output in outputs {
            assert!(
                !output.contains(['\t', '\n', DELIMITER]),
                "{input:?}: {output:?}"
            );
        }
        writeln!(s, "{input}\t{}", outputs.join(&DELIMITER.to_string())).unwrap();
    }
    s.push_str("ENDCHARACTER\n");
    s
}

fn generate(plugin: &Plugin) -> String {
    render(plugin.prompt, &table(plugin.strict))
}

pub(crate) fn go(_conf: Config) -> Result<(), Box<dyn Error>> {
    let dir = dir();
    fs::create_dir_all(&dir)?;
    for plugin in PLUGINS {
        fs::write(dir.join(plugin.file), generate(plugin))?;
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use std::{collections::HashSet, fs};

    use super::{PLUGINS, dir, generate, table};

    fn get(strict: bool, input: &str) -> Option<Vec<String>> {
        table(strict).get(input).cloned()
    }

    #[test]
    fn up_to_date() {
        for plugin in PLUGINS {
            let path = dir().join(plugin.file);
            let on_disk = fs::read_to_string(&path).unwrap_or_default();
            assert!(
                on_disk == generate(plugin),
                "{} is out of date, run `./x inputplugin`",
                path.display()
            );
        }
    }

    #[test]
    fn case_insensitive() {
        for strict in [false, true] {
            let mut seen = HashSet::new();
            for input in table(strict).keys() {
                assert!(seen.insert(input.to_lowercase()), "{input}");
            }
        }
    }

    #[test]
    fn normal() {
        assert_eq!(get(false, "l"), Some(vec!["the ".to_string()]));
        assert_eq!(get(false, ";l"), Some(vec!["The ".to_string()]));
        assert_eq!(get(false, ",ty"), Some(vec!["thank you ".to_string()]));
        assert_eq!(get(false, "x,alpha"), Some(vec!["α".to_string()]));
        assert_eq!(
            get(false, "x,^a"),
            Some(vec!["ᵃ".to_string(), "ᴬ".to_string()])
        );
        assert_eq!(get(false, "the"), None);
    }

    #[test]
    fn punctuation() {
        assert_eq!(get(false, "u."), Some(vec!["you. ".to_string()]));
        assert_eq!(get(false, ";l?"), Some(vec!["The? ".to_string()]));
        assert_eq!(get(false, ",ty!"), Some(vec!["thank you! ".to_string()]));
        assert_eq!(get(false, "x,"), Some(vec!["not, ".to_string()]));
        assert_eq!(get(false, "c,us"), Some(vec!["United States ".to_string()]));
        assert_eq!(get(false, "x,alpha:"), Some(vec!["α: ".to_string()]));
        assert_eq!(get(false, "."), Some(vec![". ".to_string()]));
        assert_eq!(get(false, "u.."), None);
        assert_eq!(get(true, "the;"), Some(vec!["ERR[l]; ".to_string()]));
    }

    #[test]
    fn strict() {
        assert_eq!(get(true, "l"), Some(vec!["the ".to_string()]));
        assert_eq!(get(true, "the"), Some(vec!["ERR[l]".to_string()]));
        assert_eq!(get(true, "The"), None);
        assert_eq!(get(true, "i"), Some(vec!["I ".to_string()]));
        assert_eq!(get(true, "I"), None);
        assert_eq!(get(true, "isn't"), Some(vec!["ERR[s']".to_string()]));
        assert_eq!(get(true, "Monday"), Some(vec!["ERR[mond]".to_string()]));
        assert_eq!(get(true, "thank"), None);
    }
}
