use std::fmt::Display;
use strum::EnumTable;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, EnumTable)]
pub enum Suit {
    Club,
    Spade,
    Heart,
    Diamond,
}

pub const SUITS: [Suit; 4] = [Suit::Club, Suit::Spade, Suit::Heart, Suit::Diamond];

impl Suit {
    #[must_use]
    pub const fn is_red(self) -> bool {
        match self {
            Self::Heart | Self::Diamond => true,
            Self::Club | Self::Spade => false,
        }
    }
}

impl Display for Suit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Club => '♣',
                Self::Spade => '♠',
                Self::Heart => '♥',
                Self::Diamond => '♦',
            }
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Number {
    Ace = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    Seven = 7,
    Eight = 8,
    Nine = 9,
    Ten = 10,
    Jack = 11,
    Queen = 12,
    King = 13,
}

pub const NUMBERS: [Number; 13] = [
    Number::Ace,
    Number::Two,
    Number::Three,
    Number::Four,
    Number::Five,
    Number::Six,
    Number::Seven,
    Number::Eight,
    Number::Nine,
    Number::Ten,
    Number::Jack,
    Number::Queen,
    Number::King,
];

impl Display for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Ace => 'A',
                Self::Two => '2',
                Self::Three => '3',
                Self::Four => '4',
                Self::Five => '5',
                Self::Six => '6',
                Self::Seven => '7',
                Self::Eight => '8',
                Self::Nine => '9',
                Self::Ten => '⏨',
                Self::Jack => 'J',
                Self::Queen => 'Q',
                Self::King => 'K',
            }
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Card {
    pub number: Number,
    pub suit: Suit,
}

impl Display for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}{}{}\x1b[0m",
            if self.suit.is_red() { "\x1b[31m" } else { "" },
            self.number,
            self.suit
        )
    }
}
