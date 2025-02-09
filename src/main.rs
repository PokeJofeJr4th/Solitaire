#![warn(clippy::pedantic, clippy::nursery)]

use std::{
    fmt::Display,
    fs::File,
    io::{stdout, Write},
};

use card::{Card, Number, SuitTable, NUMBERS, SUITS};
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
};
use rand::{rng, seq::SliceRandom};

pub mod card;

struct RawMode;

impl Drop for RawMode {
    fn drop(&mut self) {
        disable_raw_mode().unwrap()
    }
}

#[allow(clippy::too_many_lines, clippy::cognitive_complexity)]
fn main() {
    #[cfg(debug_assertions)]
    let mut log = File::create("log.txt").unwrap();
    let mut deck: Vec<Card> = core::array::from_fn::<_, 52, _>(|x| Card {
        number: NUMBERS[x % 13],
        suit: SUITS[x / 13],
    })
    .to_vec();
    let mut working_piles: [Vec<Card>; 7] = Default::default();
    let mut stack: Vec<Card> = Vec::new();
    let mut suit_piles: SuitTable<Vec<Card>> = SuitTable::default();
    let mut deck_slot: Option<Card> = None;
    // (row, col)
    // Where the user is looking
    let mut cursor_pos: (usize, usize) = (0, 0);
    // (row, col)
    // Where the user has selected, if making one
    let mut selection: Option<(usize, usize)> = None;
    deck.shuffle(&mut rng());
    for (i, p) in working_piles.iter_mut().enumerate() {
        for _ in i..7 {
            p.push(deck.pop().unwrap());
        }
    }
    for _ in 0..3 {
        stack.push(deck.pop().unwrap());
    }
    enable_raw_mode().unwrap();
    let raw_mode = RawMode;
    'main: loop {
        print_state(
            &stack,
            &deck,
            deck_slot,
            &working_piles,
            &suit_piles,
            cursor_pos,
            selection,
        );
        let mut has_updated = false;
        for wp in &mut working_piles {
            let Some(&c) = wp.last() else { continue };
            if c.number == NUMBERS[suit_piles[c.suit].len()] {
                suit_piles[c.suit].push(wp.pop().unwrap());
                has_updated = true;
            }
        }
        if let Some(&c) = stack.last() {
            if c.number == NUMBERS[suit_piles[c.suit].len()] {
                suit_piles[c.suit].push(stack.pop().unwrap());
                has_updated = true;
            }
        }
        if let Some(c) = deck_slot {
            if c.number == NUMBERS[suit_piles[c.suit].len()] {
                suit_piles[c.suit].push(c);
                deck_slot = None;
                has_updated = true;
            }
        }
        if has_updated {
            for s in SUITS {
                if suit_piles[s].len() != 13 {
                    continue 'main;
                }
            }
            print_state(
                &stack,
                &deck,
                deck_slot,
                &working_piles,
                &suit_piles,
                cursor_pos,
                selection,
            );
            println!("YIPPEEE!!");
            return;
        }
        'event: loop {
            match event::read().unwrap() {
                Event::Key(KeyEvent {
                    code: KeyCode::Left,
                    kind: KeyEventKind::Press,
                    ..
                }) => {
                    cursor_pos.1 = cursor_pos.1.saturating_sub(1);
                    break 'event;
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Right,
                    kind: KeyEventKind::Press,
                    ..
                }) => {
                    if (cursor_pos.0 == 0 && cursor_pos.1 < stack.len())
                        || (cursor_pos.0 != 0
                            && cursor_pos.1 < working_piles[cursor_pos.0 - 1].len())
                    {
                        cursor_pos.1 += 1;
                        break 'event;
                    }
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Up,
                    kind: KeyEventKind::Press,
                    ..
                }) => {
                    cursor_pos.0 = cursor_pos.0.saturating_sub(1);
                    if cursor_pos.0 != 0 && cursor_pos.1 > working_piles[cursor_pos.0 - 1].len() {
                        cursor_pos.1 = working_piles[cursor_pos.0 - 1].len();
                    }
                    break 'event;
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Down,
                    kind: KeyEventKind::Press,
                    ..
                }) => {
                    if cursor_pos.0 < 7 {
                        cursor_pos.0 += 1;
                        if cursor_pos.1 > working_piles[cursor_pos.0 - 1].len() {
                            cursor_pos.1 = working_piles[cursor_pos.0 - 1].len();
                        }
                        break 'event;
                    }
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Enter,
                    kind: KeyEventKind::Press,
                    ..
                }) => {
                    if !deck.is_empty() {
                        for _ in 0..3 {
                            stack.push(deck.pop().unwrap());
                        }
                        break 'event;
                    }
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Char(' '),
                    kind: KeyEventKind::Press,
                    ..
                }) => {
                    if let Some((r, c)) = selection {
                        selection = None;
                        // make sure the selection can be grabbed
                        let base_selection: Card;
                        if r == 0 && c == 0 {
                            if let Some(c) = deck_slot {
                                base_selection = c;
                            } else {
                                #[cfg(debug_assertions)]
                                writeln!(log, "Attempt to select empty deck slot").unwrap();
                                break 'event;
                            }
                        } else if r == 0 {
                            if c != stack.len() {
                                #[cfg(debug_assertions)]
                                writeln!(log, "Selection on the stack was in incorrect position")
                                    .unwrap();
                                break 'event;
                            }
                            base_selection = *stack.last().unwrap();
                        } else {
                            if c >= working_piles[r - 1].len() {
                                #[cfg(debug_assertions)]
                                writeln!(log, "Selection on a pile is past the end").unwrap();
                                break 'event;
                            }
                            base_selection = working_piles[r - 1][c];
                            let mut prev_card = base_selection;
                            for i in (c + 1)..working_piles[r - 1].len() {
                                if (working_piles[r - 1][i].number != Number::King
                                    && NUMBERS[working_piles[r - 1][i].number as usize]
                                        != prev_card.number)
                                    || prev_card.suit.is_red()
                                        == working_piles[r - 1][i].suit.is_red()
                                {
                                    #[cfg(debug_assertions)]
                                    writeln!(log, "Selection cannot be moved").unwrap();
                                    break 'event;
                                }
                                prev_card = working_piles[r - 1][i];
                            }
                        }
                        // make sure the selection can be moved to the cursor
                        if cursor_pos == (0, 0) && deck_slot.is_none() {
                            // we can move one card to the deck slot
                            if !deck.is_empty() {
                                #[cfg(debug_assertions)]
                                writeln!(log, "Attempt to move card into occupied deck slot")
                                    .unwrap();
                                break 'event;
                            }
                            if cursor_pos.0 != 0
                                && working_piles[cursor_pos.0 - 1].len() != cursor_pos.1 + 1
                            {
                                #[cfg(debug_assertions)]
                                writeln!(log, "Attempt to move multiple cards to the deck slot")
                                    .unwrap();
                                break 'event;
                            }
                        } else if cursor_pos.0 == 0 {
                            #[cfg(debug_assertions)]
                            writeln!(log, "Attempt to move to the stack").unwrap();
                            break 'event;
                        } else if working_piles[cursor_pos.0 - 1].last().is_some_and(|&card| {
                            card.suit.is_red() == base_selection.suit.is_red()
                                || base_selection.number == Number::King
                                || NUMBERS[base_selection.number as usize] != card.number
                        }) {
                            #[cfg(debug_assertions)]
                            writeln!(
                                log,
                                "Cards can't be moved to location: {base_selection} {}",
                                working_piles[cursor_pos.0 - 1].last().unwrap()
                            )
                            .unwrap();
                            break 'event;
                        }
                        // move the selection to the cursor
                        if cursor_pos.0 == 0 {
                            deck_slot = Some(base_selection);
                            if r == 0 {
                                stack.pop();
                            } else {
                                working_piles[r - 1].pop();
                            }
                        } else if r == 0 && c == 0 {
                            working_piles[cursor_pos.0 - 1].push(base_selection);
                            deck_slot = None;
                        } else if r == 0 {
                            working_piles[cursor_pos.0 - 1].push(stack.pop().unwrap());
                        } else {
                            let mut mini = Vec::new();
                            for _ in c..working_piles[r - 1].len() {
                                mini.push(working_piles[r - 1].pop().unwrap());
                            }
                            for _ in 0..mini.len() {
                                working_piles[cursor_pos.0 - 1].push(mini.pop().unwrap());
                            }
                        }
                    } else {
                        selection = Some(cursor_pos);
                    }
                    break 'event;
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Esc | KeyCode::Char('q'),
                    kind: KeyEventKind::Press,
                    ..
                }) => {
                    drop(raw_mode);
                    return;
                }
                _ => {}
            }
        }
    }
}

fn print_cursor(c: impl Display) {
    print!("\x1b[94m{c}\x1b[0m");
}
fn print_select(c: impl Display) {
    print!("\x1b[90m{c}\x1b[0m");
}

#[allow(clippy::cognitive_complexity)]
fn print_state(
    stack: &[Card],
    deck: &[Card],
    deck_slot: Option<Card>,
    working_piles: &[Vec<Card>],
    suit_piles: &SuitTable<Vec<Card>>,
    cursor_pos: (usize, usize),
    selection: Option<(usize, usize)>,
) {
    execute!(stdout(), Clear(ClearType::All)).unwrap();
    println!(" {}", "╭──╮ ".repeat(stack.len() + 1));
    if cursor_pos == (0, 0) {
        print_cursor('>');
    } else if selection == Some((0, 0)) {
        print_select('>');
    } else {
        print!(" ");
    }
    if !deck.is_empty() {
        print!("│{:>2}│", deck.len());
    } else if let Some(c) = deck_slot {
        print!("│{c}│");
    } else {
        print!("\x1b[90m│  │\x1b[0m");
    }
    for (i, c) in stack.iter().enumerate() {
        if cursor_pos.0 == 0 && cursor_pos.1 == i + 1 {
            print_cursor('>');
        } else if cursor_pos.0 == 0 && cursor_pos.1 == i {
            print_cursor('<');
        } else if selection.is_some_and(|(r, c)| r == 0 && c == i + 1) {
            print_select('>');
        } else if selection.is_some_and(|(r, c)| r == 0 && c == i) {
            print_select('<');
        } else {
            print!(" ");
        }
        print!("│{c}│");
    }
    if cursor_pos.0 == 0 && cursor_pos.1 == stack.len() {
        print_cursor('<');
    } else if cursor_pos.0 == 0 && cursor_pos.1 == stack.len() + 1 {
        print_cursor(">    <");
    } else if selection.is_some_and(|(r, col)| r == 0 && col == stack.len()) {
        print_select('<');
    } else if selection.is_some_and(|(r, col)| r == 0 && col == stack.len() + 1) {
        print_select(">    <");
    }
    println!();
    println!(" {}", "╰──╯ ".repeat(stack.len() + 1));

    println!(" ╭──╮ ╭──╮ ╭──╮ ╭──╮");
    for s in SUITS {
        match suit_piles[s].last() {
            Some(c) => print!(" │{c}│"),
            None => print!(" \x1b[90m│ {s}│\x1b[0m"),
        }
    }
    println!();
    println!(" ╰──╯ ╰──╯ ╰──╯ ╰──╯ ");
    for (i, c) in working_piles.iter().enumerate() {
        println!("   {}", "╭──╮ ".repeat(c.len()));
        print!(" ~");
        for (j, c) in c.iter().enumerate() {
            if cursor_pos.0 == i + 1 && cursor_pos.1 == j {
                print_cursor('>');
            } else if cursor_pos.0 == i + 1 && cursor_pos.1 + 1 == j {
                print_cursor('<');
            } else if selection.is_some_and(|(r, c)| r == i + 1 && c == j) {
                print_select('>');
            } else if selection.is_some_and(|(r, c)| r == i + 1 && c + 1 == j) {
                print_select('<');
            } else {
                print!(" ");
            }
            print!("│{c}│");
        }
        if cursor_pos.0 == i + 1 && cursor_pos.1 + 1 == c.len() {
            print_cursor('<');
        } else if cursor_pos.0 == i + 1 && cursor_pos.1 == c.len() {
            print_cursor(">    <");
        } else if selection.is_some_and(|(r, col)| r == i + 1 && col + 1 == c.len()) {
            print_select('<');
        } else if selection.is_some_and(|(r, col)| r == i + 1 && col == c.len()) {
            print_select(">    <");
        }
        println!();
        println!("   {}", "╰──╯ ".repeat(c.len()));
    }
}
