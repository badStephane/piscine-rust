use rand::Rng;

#[derive(Debug, Eq, PartialEq, Clone)]
pub enum Suit {
    Heart,
    Diamond,
    Spade,
    Club,
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub enum Rank {
    Ace,
    King,
    Queen,
    Jack,
    Number(u8),
}

impl Suit {
    pub fn random() -> Suit {
        let mut rng = rand::thread_rng();
        let n = rng.gen_range(1, 5);
        Self::translate(n)  
    }

    pub fn translate(value: u8) -> Suit {
        match value {
            1 => Suit::Heart,
            2 => Suit::Diamond,
            3 => Suit::Spade,
            4 => Suit::Club,
            _ => panic!("{} is invalid for a Suit", value),
        }
    }
}


impl Rank {
     pub fn random() -> Rank {
        let mut rng = rand::thread_rng();
        let n = rng.gen_range(1, 14);
        Self::translate(n)  
    }

    pub fn translate(value: u8) -> Rank {
        match value {
            1 => Rank::Ace,
            2..=10 => Rank::Number(value),
            11 => Rank::Jack,
            12 => Rank::Queen,
            13 => Rank::King,
            _ => panic!("{} is invalid fo a Rank", value),
        }
    }
}

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

pub fn winner_card(card: &Card) -> bool {
    if let Rank::Ace = card.rank {
        if let Suit::Spade = card.suit {
            return true;
        };
    };
    false
}

