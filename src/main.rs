use dialoguer::Input;
use std::collections::HashSet;
use std::process::exit;
use std::{collections::HashMap, fs, io, path::Path, sync::LazyLock};

static LETTER_MAP: LazyLock<HashMap<(char, usize), usize>> = LazyLock::new(|| {
    HashMap::from_iter(
        ('a'..='z').flat_map(|c| (0..5usize).into_iter().map(move |idx| ((c, idx), 0usize))),
    )
});

// it might be worth looking into a global letter state and deciding the percentage based on that

fn main() {
    let mut previous_guesses: Vec<WordleWord> = Vec::with_capacity(5);
    let legal_words = load_wordlist(Path::new("./wordle.list")).unwrap();
    let top_file = fs::read_to_string("./wiki-100k.txt").expect("File should exist");

    let top_words: HashSet<String> = top_file
        .lines()
        .filter(|s| s.is_ascii())
        .map(|str| str.to_lowercase())
        .collect::<HashSet<String>>();

    for _ in 0..5 {
        let current_guess = loop {
            let c_word = get_word_input();
            if let Ok(str) = c_word {
                break str;
            } else {
                eprintln!("{c_word:?}")
            }
        };

        let status_str = loop {
            let s_text = get_status_input(&current_guess);
            if let Ok(str) = s_text {
                break str;
            } else {
                eprintln!("{s_text:?}")
            }
        };

        previous_guesses.push(WordleWord::new(&current_guess, &status_str));

        let mut possible_words = simulate_wordle(&legal_words, &previous_guesses);
        let entropy = calculate_entropy(&possible_words);
        let mut max_entropy = 0.0f32;
        entropy.values().copied().for_each(|v| {
            if max_entropy <= v {
                max_entropy = v;
            }
        });
        if max_entropy <= 1.5 {
            let words: Vec<(usize, &String)> =
                rank_by_likeliest(&previous_guesses, &top_words).collect();
            if 1 == words.len() {
                println!("Found word: {w}", w = words.first().unwrap().1);
                return;
            } else if words.is_empty() {
                eprintln!("Exhausted wordlist");
                exit(1)
            }

            for (idx, word) in words.into_iter() {
                println!("{i}. {w}", i = idx + 1, w = word)
            }
        } else {
            possible_words
                .sort_unstable_by(|a, b| entropy.get(a).partial_cmp(&entropy.get(b)).unwrap());
            for (idx, word) in possible_words.iter().enumerate().take(10) {
                println!("{idx}. {word}", idx = idx + 1);
            }
        }
    }
}

fn get_status_input(current_guess: &str) -> Result<String, dialoguer::Error> {
    Input::new().with_prompt(format!("What is the result for the word {current_guess}?\n\tg\tLetter is in the correct place\n\ty\tLetter is in word but not here\n\tn\tLetter is not in word\n")).allow_empty(false).validate_with(|input: &String| {
        if input.len() != 5 {
            return Err("String is less than 5 char");
        }
        if input.chars().all(|c| ['y', 'n', 'g'].contains(&c)) {
            Ok(())
        } else {
            Err("Value does not contain only status chars")
        }
    })
      .interact_text()
}

fn get_word_input() -> Result<String, dialoguer::Error> {
    Input::new()
        .with_prompt("Current Guess")
        .allow_empty(false)
        .validate_with(|input: &String| {
            if input.len() != 5 {
                Err("Word is not 5 chars")
            } else {
                Ok(())
            }
        })
        .interact_text()
}

fn simulate_wordle<'a>(words: &'a [String], guesses: &[WordleWord]) -> Vec<&'a str> {
    words
        .iter()
        .filter(|w| guesses.iter().all(|g| g.is_possible(w)))
        .map(String::as_str)
        .collect()
}

fn load_wordlist(f_path: &Path) -> io::Result<Vec<String>> {
    Ok(fs::read_to_string(f_path)?
        .lines()
        .map(String::from)
        .collect())
}

fn rank_by_likeliest<'a>(
    prev_guesses: &[WordleWord],
    top_words: &'a HashSet<String>,
) -> impl Iterator<Item = (usize, &'a String)> {
    top_words
        .iter()
        .filter(|l| l.len() == 5)
        .filter(|w| prev_guesses.iter().all(|ww| ww.is_possible(w)))
        .take(5)
        .enumerate()
}

#[derive(Debug, PartialEq)]
struct WordleWord {
    is_in: Vec<(usize, char)>,
    isnt_in: Vec<(usize, char)>,
    has: HashMap<char, (usize, Option<usize>)>,
}

type Count = usize;
type Pos = Vec<usize>;

impl WordleWord {
    fn is_possible(&self, word: &str) -> bool {
        assert_eq!(word.len(), 5);

        let mut word_letters: HashMap<char, (Pos, Count)> = HashMap::new();
        for (idx, c) in word.char_indices() {
            let ent = word_letters.entry(c).or_insert((Pos::new(), 0usize));
            ent.0.push(idx);
            ent.1 += 1;
        }

        // if word == "sneap" {
        //     breakpoint();
        // }

        if !self.is_in.iter().all(|(idx, c)| {
            word_letters
                .get(c)
                .is_some_and(|(pos, _)| pos.contains(idx))
        }) || self.isnt_in.iter().any(|(idx, c)| {
            word_letters
                .get(c)
                .is_some_and(|(pos, _)| pos.contains(idx))
        }) {
            return false;
        }

        // Check at least has
        if !self
            .has
            .iter()
            .filter(|(_, (lower, _))| *lower > 0)
            .map(|(c, _)| c)
            .all(|c| word.contains(*c))
        {
            return false;
        }

        for (c, (lower, upper)) in self.has.iter() {
            if *lower == 0 && word_letters.contains_key(c) {
                return false;
            } else if let Some((_, cnt)) = word_letters.get(c) {
                if lower < cnt {
                    return false;
                }

                if let Some(up) = upper
                    && up > cnt
                {
                    return false;
                }
            }
        }

        true
    }

    fn new(word: &str, states: &str) -> WordleWord {
        let mut letters = Vec::<WordleChar>::with_capacity(5);

        for (c, s) in word.chars().zip(states.chars()) {
            match s {
                'g' => {
                    letters.push(WordleChar {
                        inner: c,
                        state: CharState::Correct,
                    });
                }
                'y' => {
                    letters.push(WordleChar {
                        inner: c,
                        state: CharState::WrongPlace,
                    });
                }
                'n' => {
                    letters.push(WordleChar {
                        inner: c,
                        state: CharState::NotInWord,
                    });
                }
                c => panic!("Invalid state char: {c}"),
            };
        }

        let is_in: Vec<_> = letters
            .iter()
            .enumerate()
            .filter(|(_, wc)| wc.state == CharState::Correct)
            .map(|(idx, wc)| (idx, wc.inner))
            .collect();
        let isnt_in: Vec<_> = letters
            .iter()
            .enumerate()
            .filter(|(_, wc)| wc.state == CharState::WrongPlace)
            .map(|(idx, wc)| (idx, wc.inner))
            .collect();
        let mut has: HashMap<char, (usize, Option<usize>)> =
            is_in.iter().map(|(_, c)| (*c, (1, None))).collect();
        for (_, c) in isnt_in.iter() {
            let ent = has.entry(*c).or_insert((0, None));
            ent.0 += 1;
        }

        for c in letters
            .into_iter()
            .filter(|wc| wc.state == CharState::NotInWord)
            .map(|wc| wc.inner)
        {
            let ent = has.entry(c).or_insert((0, None));
            ent.1 = Some(ent.0);
        }

        WordleWord {
            is_in,
            isnt_in,
            has,
        }
    }
}

fn calculate_entropy<'a>(current_words: &[&'a str]) -> HashMap<&'a str, f32> {
    let mut letter_map = (*LETTER_MAP).clone();
    for word in current_words {
        for ((idx, c), v) in word.char_indices().fold(HashMap::new(), |mut acc, c| {
            *acc.entry(c).or_insert(0usize) += 1;
            acc
        }) {
            letter_map.entry((c, idx)).and_modify(|acc| *acc += v);
        }
    }

    let total_letter_count: f32 = letter_map.values().map(|v| *v as f32).sum();

    current_words.iter().fold(HashMap::new(), |mut acc, w| {
        let _ = acc.insert(
            w,
            -w.char_indices()
                .map(|(idx, c)| *letter_map.get(&(c, idx)).unwrap() as f32 / total_letter_count)
                .sum::<f32>()
                .log2(),
        );
        acc
    })
}

#[derive(Debug)]
struct WordleChar {
    inner: char,
    state: CharState,
}

#[derive(PartialEq, Debug)]
enum CharState {
    Correct,
    WrongPlace,
    NotInWord,
}

#[cfg(test)]
mod circumstance {
    use crate::WordleWord;

    #[test]
    fn should_be_okay() {
        let okay = ["nates"];
        let guess_states = "nnyyy";
        let guess = "crane";

        let wordle_guess = WordleWord::new(guess, guess_states);
        assert!(wordle_guess.is_possible(okay[0]));
    }

    #[test]
    fn is_not_okay() {
        let not_okay = ["aahai"];
        let guess_states = "nnyyy";
        let guess = "crane";
        let wordle_guess = WordleWord::new(guess, guess_states);
        assert!(!wordle_guess.is_possible(not_okay[0]));
    }

    #[test]
    fn not_allowed() {
        let not_okay = ["polly"];
        let guess = "nates";
        let states = "yynyy";
        let wordle_guess = WordleWord::new(guess, states);
        assert!(!wordle_guess.is_possible(not_okay[0]))
    }
}

#[cfg(test)]
mod construction {
    use crate::WordleWord;
    use std::collections::HashMap;

    #[test]
    fn nates() {
        let word = "nates";
        let states = "yynyy";
        let wordle_word = WordleWord::new(word, states);

        assert_eq!(
            wordle_word,
            WordleWord {
                is_in: vec![],
                isnt_in: vec![(0, 'n'), (1, 'a'), (3, 'e'), (4, 's')],
                has: HashMap::from([
                    ('n', (1, None)),
                    ('a', (1, None)),
                    ('t', (0, Some(0))),
                    ('e', (1, None)),
                    ('s', (1, None))
                ]),
            }
        )
    }
}
