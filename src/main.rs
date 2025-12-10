use std::{collections::HashMap, hash::Hash, io, vec};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Rank {
    Ace,
    King,
    Queen,
    Jack,
    Ten,
    Nine,
    Eight,
    Seven,
    Six,
    Five,
    Four,
    Three,
    Two,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Suit {
    Heart,
    Diamond,
    Spade,
    Club,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Card {
    suit: Suit,
    rank: Rank,
}

impl Card {
    fn from_code(code: &str) -> Option<Self> {
        let code_parts: Vec<_> = code.split("-").collect();
        if code_parts.len() != 2 {
            return None;
        }
        let suit = match code_parts[0] {
            "H" => Suit::Heart,
            "D" => Suit::Diamond,
            "S" => Suit::Spade,
            "C" => Suit::Club,
            _ => return None,
        };
        let rank = match code_parts[1] {
            "A" => Rank::Ace,
            "K" => Rank::King,
            "Q" => Rank::Queen,
            "J" => Rank::Jack,
            "10" => Rank::Ten,
            "9" => Rank::Nine,
            "8" => Rank::Eight,
            "7" => Rank::Seven,
            "6" => Rank::Six,
            "5" => Rank::Five,
            "4" => Rank::Four,
            "3" => Rank::Three,
            "2" => Rank::Two,
            _ => return None,
        };
        Some(Self { suit, rank })
    }

    fn to_code(&self) -> String {
        let rank = match self.rank {
            Rank::Ace => "A",
            Rank::King => "K",
            Rank::Queen => "Q",
            Rank::Jack => "J",
            Rank::Ten => "10",
            Rank::Nine => "9",
            Rank::Eight => "8",
            Rank::Seven => "7",
            Rank::Six => "6",
            Rank::Five => "5",
            Rank::Four => "4",
            Rank::Three => "3",
            Rank::Two => "2",
        };
        let suit = match self.suit {
            Suit::Heart => "♥️",
            Suit::Diamond => "♦️",
            Suit::Spade => "♠️",
            Suit::Club => "♣️",
        };
        format!("{suit} - {rank}")
    }

    fn get_pip_layout(&self) -> Vec<String> {
        let suit = match self.suit {
            Suit::Heart => "♥️",
            Suit::Diamond => "♦️",
            Suit::Spade => "♠️",
            Suit::Club => "♣️",
        };

        match self.rank {
            Rank::Ace => vec![
                "         ".to_string(),
                format!("    {}    ", suit),
                "         ".to_string(),
            ],
            Rank::Two => vec![
                format!("    {}    ", suit),
                "         ".to_string(),
                format!("    {}    ", suit),
            ],
            Rank::Three => vec![
                format!("    {}    ", suit),
                format!("    {}    ", suit),
                format!("    {}    ", suit),
            ],
            Rank::Four => vec![
                format!(" {}     {} ", suit, suit),
                "         ".to_string(),
                format!(" {}     {} ", suit, suit),
            ],
            Rank::Five => vec![
                format!(" {}     {} ", suit, suit),
                format!("    {}    ", suit),
                format!(" {}     {} ", suit, suit),
            ],
            Rank::Six => vec![
                format!(" {}     {} ", suit, suit),
                format!(" {}     {} ", suit, suit),
                format!(" {}     {} ", suit, suit),
            ],
            Rank::Seven => vec![
                format!(" {}     {} ", suit, suit),
                format!(" {}  {}  {} ", suit, suit, suit),
                format!(" {}     {} ", suit, suit),
            ],
            Rank::Eight => vec![
                format!(" {}  {}  {} ", suit, suit, suit),
                format!(" {}     {} ", suit, suit),
                format!(" {}  {}  {} ", suit, suit, suit),
            ],
            Rank::Nine => vec![
                format!(" {}  {}  {} ", suit, suit, suit),
                format!(" {}  {}  {} ", suit, suit, suit),
                format!(" {}  {}  {} ", suit, suit, suit),
            ],
            Rank::Ten => vec![
                format!(" {}  {}  {} ", suit, suit, suit),
                format!(" {} {} {} {} ", suit, suit, suit, suit),
                format!(" {}  {}  {} ", suit, suit, suit),
            ],
            Rank::Jack => vec![
                "         ".to_string(),
                format!("    {}    ", suit),
                "         ".to_string(),
            ],
            Rank::Queen => vec![
                "         ".to_string(),
                format!("    {}    ", suit),
                "         ".to_string(),
            ],
            Rank::King => vec![
                "         ".to_string(),
                format!("    {}    ", suit),
                "         ".to_string(),
            ],
        }
    }
}


#[derive(Debug, Clone, PartialEq, Eq)]
struct RummyHand {
    cards: Vec<Card>,
    stats : HashMap<Rank, u16>,
    
}

impl RummyHand {
    fn new(cards_code: &str) -> Result<Self, String> {
        let codes: Vec<_> = cards_code.split(",").collect();
        if codes.len() != 13 {
            return Err(String::from("need to be 13 codes for valid rummy hand"));
        }
        let mut __rummy_set__: Vec<Card> = vec![];
        for code in codes.iter() {
            let card = Card::from_code(code.trim()).expect("Failed to convert to card from code");
            __rummy_set__.push(card);
        }
        __rummy_set__.sort();

        let mut __stats__:HashMap<Rank, u16> = HashMap::new();

        for rank in [
        Rank::Ace, Rank::King, Rank::Queen, Rank::Jack,
        Rank::Ten, Rank::Nine, Rank::Eight, Rank::Seven,
        Rank::Six, Rank::Five, Rank::Four, Rank::Three, Rank::Two,
    ] {
        __stats__.insert(rank, 0);
    }

        for card in __rummy_set__.iter() {
            *__stats__.entry(card.rank).or_insert(0) += 1;
        }
        

        Ok(RummyHand { cards: __rummy_set__, stats: __stats__ })
    }

}

impl RummyHand {
    fn display_cards(&self) {
        let cards_data: Vec<_> = self.cards.iter().map(|c| c.get_card_lines()).collect();
        
        // Print all cards horizontally
        for line_idx in 0..6 {
            for card_lines in &cards_data {
                print!("{} ", card_lines[line_idx]);
            }
            println!();
        }
    }
}

impl Card {
    fn get_card_lines(&self) -> Vec<String> {
        let rank_str = match self.rank {
            Rank::Ace => "A ",
            Rank::King => "K ",
            Rank::Queen => "Q ",
            Rank::Jack => "J ",
            Rank::Ten => "10",
            Rank::Nine => "9 ",
            Rank::Eight => "8 ",
            Rank::Seven => "7 ",
            Rank::Six => "6 ",
            Rank::Five => "5 ",
            Rank::Four => "4 ",
            Rank::Three => "3 ",
            Rank::Two => "2 ",
        };

        let color = match self.suit {
            Suit::Heart | Suit::Diamond => "\x1b[91m",
            Suit::Spade | Suit::Club => "\x1b[90m",
        };
        let reset = "\x1b[0m";
        let white_bg = "\x1b[47m";
        let bold = "\x1b[1m";

        let pips = self.get_pip_layout();

        vec![
            format!("{white_bg}{bold}┌─────────┐{reset}"),
            format!("{white_bg}│{color}{rank_str}{reset}{white_bg}       │{reset}"),
            format!("{white_bg}│{color}{}{reset}{white_bg}│{reset}", pips[0]),
            format!("{white_bg}│{color}{}{reset}{white_bg}│{reset}", pips[1]),
            format!("{white_bg}│{color}{}{reset}{white_bg}│{reset}", pips[2]),
            format!("{white_bg}│{color}       {rank_str}{reset}{white_bg}│{reset}"),
            format!("{white_bg}{bold}└─────────┘{reset}"),
        ]
    }
}

fn main() {
    let mut __user_input__ = String::new();
    __user_input__ = "C-Q, S-2, S-K, S-6, S-8, C-7, D-Q, C-A, D-9, C-3, D-K, S-Q, D-7".to_string();
    //__user_input__ = "D-5, C-K, D-10, H-5, S-7, D-2, S-4, D-6, H-9, C-9, S-5, S-J, D-A".to_string();

    // io::stdin()
    //     .read_line(&mut __user_input__)
    //     .expect("Failed to read line");
    
    let rummy_set =
        RummyHand::new(__user_input__.as_str()).expect("Failed to create rummy set from user input");
    rummy_set.display_cards();
}