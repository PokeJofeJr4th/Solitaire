use std::fmt::Display;
use strum::EnumTable;

use crate::theme::Theme;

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
pub enum Rank {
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

pub const RANKS: [Rank; 13] = [
    Rank::Ace,
    Rank::Two,
    Rank::Three,
    Rank::Four,
    Rank::Five,
    Rank::Six,
    Rank::Seven,
    Rank::Eight,
    Rank::Nine,
    Rank::Ten,
    Rank::Jack,
    Rank::Queen,
    Rank::King,
];

impl Display for Rank {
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
    pub rank: Rank,
    pub suit: Suit,
}

pub struct ThemedCard<'a>(pub Card, pub &'a Theme);

impl Display for ThemedCard<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}{}{}{}",
            if self.0.suit.is_red() {
                self.1.red
            } else {
                self.1.black
            },
            self.0.rank,
            self.0.suit,
            self.1.reset
        )
    }
}
