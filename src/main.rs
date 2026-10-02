#![warn(clippy::pedantic, clippy::nursery)]

use std::{fmt::Display, io::stdout};

#[cfg(debug_assertions)]
use std::{fs::File, io::Write};

use card::{Card, Rank, SuitTable, ThemedCard, RANKS, SUITS};
use crossterm::{
    cursor::{MoveDown, MoveLeft, MoveRight, MoveTo},
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    execute,
    style::Print,
    terminal::{
        disable_raw_mode, enable_raw_mode, Clear, ClearType, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use rand::{rng, seq::SliceRandom};
use theme::{Theme, DARK};

pub mod card;
pub mod theme;

struct RawMode;

impl Drop for RawMode {
    fn drop(&mut self) {
        disable_raw_mode().unwrap();
        execute!(stdout(), LeaveAlternateScreen).unwrap();
    }
}

#[allow(clippy::too_many_lines, clippy::cognitive_complexity)]
fn main() {
    #[cfg(debug_assertions)]
    let mut log = File::create("log.txt").unwrap();
    let mut deck: Vec<Card> = core::array::from_fn::<_, 52, _>(|x| Card {
        rank: RANKS[x % 13],
        suit: SUITS[x / 13],
    })
    .to_vec();
    let mut working_piles: [Vec<Card>; 7] = Default::default();
    let mut stack: Vec<Card> = Vec::new();
    let mut suit_piles: SuitTable<Vec<Card>> = SuitTable::default();
    let mut deck_slot: Option<Card> = None;
    let mut updates: Vec<(usize, usize)> = Vec::new();
    let theme: &'static Theme = &DARK;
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
    execute!(stdout(), EnterAlternateScreen).unwrap();
    let raw_mode = RawMode;
    print_state(
        &stack,
        &deck,
        &working_piles,
        &suit_piles,
        cursor_pos,
        selection,
        theme,
    );
    'main: loop {
        for (row, pile) in working_piles.iter_mut().enumerate() {
            let Some(&c) = pile.last() else { continue };
            if c.rank == RANKS[suit_piles[c.suit].len()] {
                suit_piles[c.suit].push(pile.pop().unwrap());
                updates.push((row + 1, pile.len()));
            }
        }
        if let Some(&c) = stack.last() {
            if c.rank == RANKS[suit_piles[c.suit].len()] {
                updates.push((0, stack.len()));
                suit_piles[c.suit].push(stack.pop().unwrap());
            }
        }
        if let Some(c) = deck_slot {
            if c.rank == RANKS[suit_piles[c.suit].len()] {
                suit_piles[c.suit].push(c);
                deck_slot = None;
                updates.push((0, 0));
            }
        }
        if !updates.is_empty() {
            update_state(
                &stack,
                &deck,
                deck_slot,
                &working_piles,
                &suit_piles,
                cursor_pos,
                selection,
                &mut updates,
                theme,
            );
            for s in SUITS {
                if suit_piles[s].len() != 13 {
                    continue 'main;
                }
            }
            drop(raw_mode);
            print_state(
                &stack,
                &deck,
                &working_piles,
                &suit_piles,
                cursor_pos,
                selection,
                theme,
            );
            println!("YIPPEEE!!");
            return;
        }
        'event: loop {
            match event::read().unwrap() {
                Event::Key(KeyEvent {
                    code: KeyCode::Left,
                    kind: KeyEventKind::Press,
                    modifiers,
                    ..
                }) => {
                    if cursor_pos.1 > 0 {
                        updates.push(cursor_pos);
                        if modifiers.is_empty() {
                            cursor_pos.1 -= 1;
                        } else {
                            cursor_pos.1 = 0;
                        }
                        break 'event;
                    }
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Right,
                    kind: KeyEventKind::Press,
                    modifiers,
                    ..
                }) => {
                    if (cursor_pos.0 == 0 && cursor_pos.1 < stack.len())
                        || (cursor_pos.0 != 0
                            && cursor_pos.1 < working_piles[cursor_pos.0 - 1].len())
                    {
                        updates.push(cursor_pos);
                        if modifiers.is_empty() {
                            cursor_pos.1 += 1;
                        } else if cursor_pos.0 == 0 {
                            cursor_pos.1 = stack.len();
                        } else {
                            cursor_pos.1 = working_piles[cursor_pos.0 - 1].len() - 1;
                        }
                        break 'event;
                    }
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Up,
                    kind: KeyEventKind::Press,
                    modifiers,
                    ..
                }) => {
                    if cursor_pos.0 != 0 {
                        updates.push(cursor_pos);
                        if modifiers.is_empty() {
                            cursor_pos.0 -= 1;
                        } else {
                            cursor_pos.0 = 0;
                        }
                        if cursor_pos.0 != 0 && cursor_pos.1 > working_piles[cursor_pos.0 - 1].len()
                        {
                            cursor_pos.1 = working_piles[cursor_pos.0 - 1].len();
                        }
                        break 'event;
                    }
                }
                Event::Key(KeyEvent {
                    code: KeyCode::Down,
                    kind: KeyEventKind::Press,
                    modifiers,
                    ..
                }) => {
                    if cursor_pos.0 < 7 {
                        updates.push(cursor_pos);
                        if modifiers.is_empty() {
                            cursor_pos.0 += 1;
                        } else {
                            cursor_pos.0 = 7;
                        }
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
                            updates.push((0, stack.len()));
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
                        updates.push((r, c));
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
                                if (working_piles[r - 1][i].rank == Rank::King
                                    || RANKS[working_piles[r - 1][i].rank as usize]
                                        != prev_card.rank)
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
                                || base_selection.rank == Rank::King
                                || RANKS[base_selection.rank as usize] != card.rank
                        }) {
                            #[cfg(debug_assertions)]
                            writeln!(
                                log,
                                "Cards can't be moved to location: {base_selection:?} {:?}",
                                working_piles[cursor_pos.0 - 1].last().unwrap()
                            )
                            .unwrap();
                            break 'event;
                        }
                        // move the selection to the cursor
                        if cursor_pos.0 == 0 {
                            deck_slot = Some(base_selection);
                            updates.push((0, 0));
                            if r == 0 {
                                updates.push((0, stack.len()));
                                stack.pop();
                            } else {
                                working_piles[r - 1].pop();
                                updates.push((r, working_piles[r - 1].len()));
                            }
                        } else if r == 0 && c == 0 {
                            updates.push((cursor_pos.0, working_piles[cursor_pos.0 - 1].len()));
                            updates.push((0, 0));
                            working_piles[cursor_pos.0 - 1].push(base_selection);
                            deck_slot = None;
                        } else if r == 0 {
                            updates.push((cursor_pos.0, working_piles[cursor_pos.0 - 1].len()));
                            updates.push((0, stack.len()));
                            working_piles[cursor_pos.0 - 1].push(stack.pop().unwrap());
                        } else {
                            let mut mini = Vec::new();
                            for _ in c..working_piles[r - 1].len() {
                                mini.push(working_piles[r - 1].pop().unwrap());
                                updates.push((r, working_piles[r - 1].len()));
                            }
                            for _ in 0..mini.len() {
                                updates.push((cursor_pos.0, working_piles[cursor_pos.0 - 1].len()));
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

fn print_cursor(c: impl Display, theme: &Theme) {
    print!("{}{c}{}", theme.cursor, theme.reset);
}
fn print_select(c: impl Display, theme: &Theme) {
    print!("{}{c}{}", theme.select, theme.reset);
}

#[allow(
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    clippy::too_many_arguments
)]
fn print_state(
    stack: &[Card],
    deck: &[Card],
    working_piles: &[Vec<Card>],
    suit_piles: &SuitTable<Vec<Card>>,
    cursor_pos: (usize, usize),
    selection: Option<(usize, usize)>,
    theme: &Theme,
) {
    execute!(
        stdout(),
        Clear(ClearType::All),
        MoveTo(0, 0),
        Print(theme.reset)
    )
    .unwrap();
    println!(
        " {}\r",
        format!("{} ", theme.card_top).repeat(stack.len() + 1)
    );
    if cursor_pos == (0, 0) {
        print_cursor('>', theme);
    } else if selection == Some((0, 0)) {
        print_select('>', theme);
    } else {
        print!(" ");
    }
    if deck.is_empty() {
        print!(
            "{}{}  {}{}",
            theme.select, theme.card_left, theme.card_right, theme.reset
        );
    } else {
        print!("{}{:>2}{}", theme.card_left, deck.len(), theme.card_right);
    }
    for (i, c) in stack.iter().enumerate() {
        if cursor_pos.0 == 0 && cursor_pos.1 == i + 1 {
            print_cursor('>', theme);
        } else if cursor_pos.0 == 0 && cursor_pos.1 == i {
            print_cursor('<', theme);
        } else if selection.is_some_and(|(r, c)| r == 0 && c == i + 1) {
            print_select('>', theme);
        } else if selection.is_some_and(|(r, c)| r == 0 && c == i) {
            print_select('<', theme);
        } else {
            print!(" ");
        }
        print!(
            "{}{}{}",
            theme.card_left,
            ThemedCard(*c, theme),
            theme.card_right
        );
    }
    if cursor_pos.0 == 0 && cursor_pos.1 == stack.len() {
        print_cursor('<', theme);
    } else if cursor_pos.0 == 0 && cursor_pos.1 == stack.len() + 1 {
        print_cursor(">    <", theme);
    } else if selection.is_some_and(|(r, col)| r == 0 && col == stack.len()) {
        print_select('<', theme);
    } else if selection.is_some_and(|(r, col)| r == 0 && col == stack.len() + 1) {
        print_select(">    <", theme);
    }
    println!("\r");
    println!(
        " {}\r",
        format!("{} ", theme.card_bottom).repeat(stack.len() + 1)
    );

    println!(" {0} {0} {0} {0}\r", theme.card_top);
    for s in SUITS {
        match suit_piles[s].last() {
            Some(c) => print!(
                " {}{}{}",
                theme.card_left,
                ThemedCard(*c, theme),
                theme.card_right
            ),
            None => print!(
                " {}{} {s}{}{}",
                theme.select, theme.card_left, theme.card_right, theme.reset
            ),
        }
    }
    println!("\r");
    println!(" {0} {0} {0} {0}\r", theme.card_bottom);
    for (i, c) in working_piles.iter().enumerate() {
        println!("      {}\r", format!("{} ", theme.card_top).repeat(c.len()));
        print!("   {}▹", i + 1);
        for (j, c) in c.iter().enumerate() {
            if cursor_pos.0 == i + 1 && cursor_pos.1 == j {
                print_cursor('>', theme);
            } else if cursor_pos.0 == i + 1 && cursor_pos.1 + 1 == j {
                print_cursor('<', theme);
            } else if selection.is_some_and(|(r, c)| r == i + 1 && c == j) {
                print_select('>', theme);
            } else if selection.is_some_and(|(r, c)| r == i + 1 && c + 1 == j) {
                print_select('<', theme);
            } else {
                print!(" ");
            }
            print!(
                "{}{}{}",
                theme.card_left,
                ThemedCard(*c, theme),
                theme.card_right
            );
        }
        if cursor_pos.0 == i + 1 && cursor_pos.1 + 1 == c.len() {
            print_cursor('<', theme);
        } else if cursor_pos.0 == i + 1 && cursor_pos.1 == c.len() {
            print_cursor(">    <", theme);
        } else if selection.is_some_and(|(r, col)| r == i + 1 && col + 1 == c.len()) {
            print_select('<', theme);
        } else if selection.is_some_and(|(r, col)| r == i + 1 && col == c.len()) {
            print_select(">    <", theme);
        }
        println!("\r");
        println!("      {}\r", format!("{} ", theme.card_bottom).repeat(c.len()));
    }
}

#[allow(clippy::too_many_arguments, clippy::cast_possible_truncation)]
fn update_state(
    stack: &[Card],
    deck: &[Card],
    deck_slot: Option<Card>,
    working_piles: &[Vec<Card>],
    suit_piles: &SuitTable<Vec<Card>>,
    cursor_pos: (usize, usize),
    selection: Option<(usize, usize)>,
    update: &mut Vec<(usize, usize)>,
    theme: &Theme,
) {
    go_to(0, 0);
    if deck.is_empty() {
        if deck_slot.is_some() {
            print_card(deck_slot, theme);
        } else {
            execute!(
                stdout(),
                Print(theme.select),
                Print(" "),
                Print(theme.card_top),
                Print(" "),
                MoveDown(1),
                MoveLeft(6),
                Print(" "),
                Print(theme.card_left),
                Print("  "),
                Print(theme.card_right),
                Print(" "),
                MoveDown(1),
                MoveLeft(6),
                Print(" "),
                Print(theme.card_bottom),
                Print(" "),
                Print(theme.reset),
            )
            .unwrap();
        }
    } else {
        execute!(
            stdout(),
            Print(" "),
            Print(theme.card_top),
            Print(" "),
            MoveDown(1),
            MoveLeft(6),
            Print(" "),
            Print(theme.card_left),
            Print(format!("{:>2}", deck.len())),
            Print(theme.card_right),
            Print(" "),
            MoveDown(1),
            MoveLeft(6),
            Print(" "),
            Print(theme.card_bottom),
            Print(" "),
        )
        .unwrap();
    }
    for (r, c) in core::mem::take(update) {
        go_to(r, c);
        match (r, c) {
            (0, 0) => {}
            (0, c) => {
                print_card(stack.get(c - 1).copied(), theme);
            }
            (r, c) => {
                print_card(working_piles[r - 1].get(c).copied(), theme);
            }
        }
    }
    for (i, s) in SUITS.into_iter().enumerate() {
        let Some(&c) = suit_piles[s].last() else {
            continue;
        };
        execute!(stdout(), MoveTo(5 * i as u16, 3)).unwrap();
        print_card(Some(c), theme);
    }
    if let Some((r, c)) = selection {
        go_to(r, c);
        execute!(stdout(), MoveDown(1)).unwrap();
        print_select('>', theme);
        execute!(stdout(), MoveRight(4)).unwrap();
        print_select('<', theme);
    }
    let (r, c) = cursor_pos;
    go_to(r, c);
    execute!(stdout(), MoveDown(1)).unwrap();
    print_cursor('>', theme);
    execute!(stdout(), MoveRight(4)).unwrap();
    print_cursor('<', theme);
    go_to(8, 0);
}

#[allow(clippy::cast_possible_truncation)]
fn go_to(mut r: usize, mut c: usize) {
    if r != 0 {
        r += 1;
        c += 1;
    }
    execute!(stdout(), MoveTo(5 * c as u16, 3 * r as u16)).unwrap();
}

fn print_card(c: Option<Card>, theme: &Theme) {
    if let Some(c) = c {
        execute!(
            stdout(),
            Print(" "),
            Print(theme.card_top),
            Print(" "),
            MoveDown(1),
            MoveLeft(6),
            Print(" "),
            Print(theme.card_left),
            Print(ThemedCard(c, theme)),
            Print(theme.card_right),
            Print(" "),
            MoveDown(1),
            MoveLeft(6),
            Print(" "),
            Print(theme.card_bottom),
            Print(" "),
        )
        .unwrap();
    } else {
        execute!(
            stdout(),
            Print("      "),
            MoveDown(1),
            MoveLeft(6),
            Print("      "),
            MoveDown(1),
            MoveLeft(6),
            Print("      ")
        )
        .unwrap();
    }
}
