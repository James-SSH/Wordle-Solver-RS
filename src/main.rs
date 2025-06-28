use std::io::Write;
use std::{collections::HashMap, fs};
use std::collections::HashSet;
use tracing::Level;

fn main() {
    #[cfg(debug_assertions)]
    // let trace = tracing::span!(Level::DEBUG, "MAIN");
    // #[cfg(not(debug_assertions))]
    // let trace = tracing::span!(Level::INFO, "MAIN");
    // let _guard = trace.enter();
    // tracing::event!(Level::DEBUG, "Entropy Computation BEGIN");
    let entropy = precompute_entropy();
    // tracing::event!(Level::DEBUG, "Entropy Computation END");
    // drop(_guard);
    let word_freq: HashMap<String, f32> = get_word_frequency_list();
    let mut valid_words: Vec<String> = fs::read_to_string("./wordle.list")
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    //MainWindow::new().unwrap().run().unwrap();
    let mut slots: [Option<WordleSlot>; 5] =  [const { None }; 5];

    for it in 0..5 {
        let info = get_word_info();
        {
            let slot_ptr = &mut slots;
            for idx in 0..info.len() {
                let slot = slot_ptr.get_mut(idx).unwrap();
                match info.get(idx) {
                    None => panic!("Wot"),
                    Some(wl) => match wl.state {
                        LetterState::CorrectPlace => {
                            *slot = Some(WordleSlot::Allowed(wl.c))
                        }
                        LetterState::Nullified => {
                            for sl in slot_ptr.iter_mut() {
                                match sl {
                                    None => {
                                        *sl = Some(WordleSlot::NotAllowed(vec![wl.c]))
                                    }
                                    Some(ws) => {
                                        if let WordleSlot::NotAllowed(vec) = ws {
                                            vec.push(wl.c)
                                        }
                                    }
                                }
                            }
                        }
                        LetterState::IncorrectPlace => {
                            match slot {
                                None => {
                                    *slot = Some(WordleSlot::NotAllowed(vec![wl.c]))
                                }
                                Some(sl) => {
                                    match sl {
                                        WordleSlot::Allowed(_) => {
                                            eprintln!("[WARN]: Incorrect place put in already allowed slot, ignoring.")
                                        }
                                        WordleSlot::NotAllowed(vec) => {
                                            vec.push(wl.c)
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
            }
        }

        valid_words.retain(|e| {
            if e.len() != 5 {
                return false
            }
            
            for (w, s) in e.chars().zip(slots.iter()) {
                if let Some(ws) = s {
                    match ws {
                        WordleSlot::Allowed(c) => {
                            if w != *c {
                                return false
                            }
                        }
                        WordleSlot::NotAllowed(vec) => {
                            if vec.contains(&w) {
                                return false
                            }
                        }
                    }
                } else {
                    panic!("Wordle slot is None")
                }
            }
            
            true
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

enum WordleSlot {
    Allowed(char),
    NotAllowed(Vec<char>)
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
    // let _guard = tracing::span!(Level::DEBUG, "Entropy Computation");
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
                .collect::<HashSet<char>>()
                .into_iter()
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
