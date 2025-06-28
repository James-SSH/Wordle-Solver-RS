use std::io::Write;
use std::{collections::HashMap, fs};

fn main() {
    let entropy = precompute_entropy();
    let word_freq: HashMap<String, f32> = get_word_frequency_list();
    let mut valid_words: Vec<String> = fs::read_to_string("wordle.list")
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    //MainWindow::new().unwrap().run().unwrap();
    let mut correct = [
        "\\w".to_string(),
        "\\w".to_string(),
        "\\w".to_string(),
        "\\w".to_string(),
        "\\w".to_string(),
    ];
    let mut incorrect = [const { String::new() }; 5];
    let mut nullified = String::from("[]");

    for it in 0..5 {
        let info = get_word_info();
        for idx in 0..info.len() {
            match info.get(idx) {
                None => panic!("Wot"),
                Some(wl) => match wl.state {
                    LetterState::CorrectPlace => {
                        let brw = &mut correct[idx];
                        let mut buf: [u8; 4] = [0; 4];
                        *brw = wl.c.encode_utf8(&mut buf).to_string();
                    }
                    LetterState::Nullified => {
                        let brw = &mut nullified;
                        if incorrect.join("").contains(wl.c)
                            || correct.iter().any(|e| e == wl.c.to_string().as_str())
                        {
                            continue;
                        }
                        brw.insert(1, wl.c);
                    }
                    LetterState::IncorrectPlace => {
                        let brw = &mut incorrect[idx];
                        brw.insert(0, wl.c);
                    }
                },
            }
        }
        let correct_regex = Regex::new(&correct.join("")).unwrap();
        let nullified_regex = Regex::new(&nullified).unwrap();
        valid_words.retain(|e| {
            correct_regex.find(e).is_some()
                && nullified_regex.find(e).is_none()
                && e.chars().enumerate().all(|(i, val)| {
                    if !incorrect[i].is_empty() {
                        return !incorrect[i].chars().any(|c| c == val);
                    }
                    true
                })
                && incorrect.join("").as_str().chars().all(|c| e.contains(c))
        });
        if valid_words.len() >= 2 {
            let mut display_clone = valid_words.clone();
            display_clone.sort_unstable_by(|a, b| {
                ((entropy.get(a).unwrap() / ((it + 1) as f32 * 0.75)) * (it as f32 * 0.75 * word_freq.get(a).unwrap_or(&0f32))).total_cmp(
                &((entropy.get(b).unwrap() / ((it + 1) as f32 * 0.75))  * (it as f32 * 0.75 * word_freq.get(b).unwrap_or(&0f32))),
                )
            });

            println!("Possible Words:");
            for (idx, word) in display_clone.iter().take(10).enumerate() {
                println!(
                    "{}. {word}, ({:.2})",
                    idx + 1,
                    &entropy.get(word).unwrap_or(&0.00f32)
                )
            }
            drop(display_clone);
        } else {
            if let Some(word) = valid_words.first() {
                println!("FOUND! {word}")
            } else {
                println!("Word list exhausted")
            }
            break;
        }
    }
}

fn get_word_frequency_list() -> HashMap<String, f32> {
    let file = fs::read_to_string("./output.list").unwrap();

    file.lines()
        .map(|str| str.split_once(' ').unwrap())
        .map(|(word, freq)| (word.to_string(), freq.parse().unwrap()))
        .collect()
}

fn get_word_info() -> Vec<WordleLetter> {
    let mut current_word: String = String::new();
    let mut state: String = String::new();
    while current_word.trim_end().len() != 5 {
        current_word.clear();
        print!("Current Guess: ");
        std::io::stdout().flush().expect("Cannot flush STDOUT");
        let _ = std::io::stdin().read_line(&mut current_word);
    }
    current_word.make_ascii_lowercase();
    while state.trim_end().len() != 5
        || state
            .chars()
            .all(|c| matches!(c.to_uppercase().last().unwrap(), 'N' | 'Y' | 'G'))
    {
        state = String::from("");
        println!("Give letter state\n\tN: Grey (No match)\n\tG: Green (Correct Placement)\n\tY: Yellow (Correct letter incorrect placement)");
        let _ = std::io::stdin().read_line(&mut state);
    }
    state.make_ascii_uppercase();
    let mut letter_state: Vec<WordleLetter> = Vec::with_capacity(5);
    state = state.trim_end().to_string();
    current_word = current_word.trim_end().to_string();
    for (l, s) in current_word.chars().zip(state.chars()) {
        letter_state.push(WordleLetter {
            c: l,
            state: match s.to_uppercase().last().unwrap() {
                'N' => LetterState::Nullified,
                'Y' => LetterState::IncorrectPlace,
                'G' => LetterState::CorrectPlace,
                _ => panic!("Incorrect Letter"),
            },
        })
    }

    letter_state
}

fn precompute_entropy() -> HashMap<String, f32> {
    let words = fs::read_to_string("./wordle.list")
        .unwrap()
        .lines()
        .map(String::from)
        .collect::<Vec<String>>();

    let mut letter_count: HashMap<char, usize> = ('a'..'{').map(|c| (c, 0usize)).collect();
    words.iter().for_each(|s| {
        s.chars().for_each(|c| {
            if let Some(value) = letter_count.get_mut(&c) {
                *value += 1;
            }
        })
    });

    let total: usize = letter_count.values().fold(0usize, |acc, v| acc + *v);
    let relative_frequency: HashMap<char, f32> = letter_count
        .into_iter()
        .map(|(c, v)| (c, v as f32 / total as f32))
        .collect();

    words
        .into_iter()
        .map(|str| {
            let ent = -str
                .chars()
                .fold(0f32, |acc, e| acc + relative_frequency.get(&e).unwrap())
                .log2();

            (str, ent)
        })
        .collect()
}

struct WordleLetter {
    pub c: char,
    pub state: LetterState,
}

enum LetterState {
    CorrectPlace,
    Nullified,
    IncorrectPlace,
}
