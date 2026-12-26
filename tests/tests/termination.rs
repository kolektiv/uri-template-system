use std::{
    sync::{
        mpsc::{
            self,
            RecvTimeoutError,
        },
        Arc,
        Mutex,
        PoisonError,
    },
    thread,
    time::Duration,
};

use uri_template_system_core::{
    Template,
    Value,
    Values,
};

// =============================================================================
// Termination
// =============================================================================

// Input

// Every string of up to `LENGTH` characters drawn from `ALPHABET`, which is
// chosen to reach each part of the grammar: expressions, an operator, both
// modifiers, variable lists, triplets whole and partial, and literals which
// are and are not ASCII.

const ALPHABET: [char; 12] = [
    '{', '}', '%', '4', 'a', 'g', '.', ',', ':', '*', '/', '\u{e9}',
];

const LENGTH: u32 = 5;

fn candidate(mut index: usize, length: u32) -> String {
    (0..length)
        .map(|_| {
            let character = ALPHABET[index % ALPHABET.len()];

            index /= ALPHABET.len();
            character
        })
        .collect()
}

// Values of each shape, under names which the alphabet can spell.

fn values() -> Values {
    Values::default()
        .add("a", Value::item("%41\u{e9}/a b"))
        .add("g", Value::list(["%41", "", "\u{e9}"]))
        .add("4", Value::associative_array([("a", "%41"), ("g", "")]))
        .add("aa", Value::item(""))
}

// -----------------------------------------------------------------------------

// Tests

// Parsing and expansion must return for any input, valid or not: a template is
// often not written by whoever parses it. Every input is parsed, and expanded
// where it parses, on a worker which must finish within `LIMIT` (it takes a
// second or two). A parser which loops fails the test with the input it was
// given, where it would otherwise hang the run.

const LIMIT: Duration = Duration::from_secs(120);

#[test]
fn parse_and_expand_terminate() {
    let current = Arc::new(Mutex::new(String::new()));
    let (sender, receiver) = mpsc::channel();

    let worker = thread::spawn({
        let current = Arc::clone(&current);

        move || {
            let values = values();
            let mut count = 0_usize;

            for length in 0..=LENGTH {
                for index in 0..ALPHABET.len().pow(length) {
                    let candidate = candidate(index, length);

                    current
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .clone_from(&candidate);

                    if let Ok(template) = Template::parse(&candidate) {
                        template.expand(&values).unwrap();
                    }

                    count += 1;
                }
            }

            sender.send(count).unwrap();
        }
    });

    let current = || {
        current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    };

    match receiver.recv_timeout(LIMIT) {
        Ok(count) => {
            let expected: usize = (0..=LENGTH).map(|length| ALPHABET.len().pow(length)).sum();

            assert_eq!(expected, count);
        }
        Err(RecvTimeoutError::Timeout) => {
            panic!("No result within {LIMIT:?}.\nTemplate: {:?}", current())
        }
        Err(RecvTimeoutError::Disconnected) => {
            let template = current();

            worker
                .join()
                .unwrap_or_else(|_| panic!("Panicked.\nTemplate: {template:?}"));
        }
    }
}
