//! Characters and hats that players choose from, most of them have to be earned with stars

pub struct Character {
    pub id: &'static str,
    /// How many are needed
    pub stars: u32,
    pub calm: &'static [u8],
    pub excited: &'static [u8],
    /// The same, but without anything on the head
    pub bare: [&'static [u8]; 2],
    /// Center of a hat, its bottom, and size of the hat. Relative to the size of the picture
    head: [f32; 3],
}

pub struct Hat {
    pub id: &'static str,
    pub stars: u32,
    pub image: &'static [u8],
}

macro_rules! art {
    ($($name:tt)+) => {
        include_bytes!(concat!("../../assets/party/", $($name)+, ".png"))
    };
}
macro_rules! character {
    ($id:literal, $stars:literal, $head:expr) => {
        character!($id, $id, $stars, $head)
    };
    ($id:literal, $bare:literal, $stars:literal, $head:expr) => {
        Character {
            id: $id,
            stars: $stars,
            calm: art!(concat!($id, "_idle")),
            excited: art!(concat!($id, "_cheer")),
            bare: [
                art!(concat!($bare, "_idle")),
                art!(concat!($bare, "_cheer")),
            ],
            head: $head,
        }
    };
}

pub static CHARACTERS: [Character; 6] = [
    character!("zipek", "zipek_bare", 0, [0.523, 0.265, 0.58]),
    character!("bum", "bum_bare", 0, [0.5, 0.25, 0.66]),
    character!("nutka", "nutka_bare", 0, [0.5, 0.27, 0.72]),
    character!("kotek", 6, [0.5, 0.25, 0.60]),
    character!("bit", 20, [0.5, 0.23, 0.66]),
    character!("dino", 40, [0.512, 0.235, 0.62]),
];

pub static HATS: [Hat; 6] = [
    Hat {
        id: "party",
        stars: 3,
        image: art!("hat_party"),
    },
    Hat {
        id: "cap",
        stars: 10,
        image: art!("hat_cap"),
    },
    Hat {
        id: "cowboy",
        stars: 15,
        image: art!("hat_cowboy"),
    },
    Hat {
        id: "wizard",
        stars: 28,
        image: art!("hat_wizard"),
    },
    Hat {
        id: "crown",
        stars: 50,
        image: art!("hat_crown"),
    },
    Hat {
        id: "cosmo",
        stars: 75,
        image: art!("hat_cosmo"),
    },
];

/// The first one if there is no such character
pub fn character(id: &str) -> &'static Character {
    CHARACTERS
        .iter()
        .find(|c| c.id == id)
        .unwrap_or(&CHARACTERS[0])
}

pub fn hat(id: &str) -> Option<&'static Hat> {
    HATS.iter().find(|h| h.id == id)
}

impl Character {
    pub fn image(&self, excited: bool, has_hat: bool) -> &'static [u8] {
        match (has_hat, excited) {
            (true, _) => self.bare[usize::from(excited)],
            (false, false) => self.calm,
            (false, true) => self.excited,
        }
    }

    /// Position and size of the hat, for a picture of the character that is there
    pub fn hat_rect(&self, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
        // The bottom of every hat is there in its own picture
        const HAT: [f32; 2] = [0.5, 400.0 / 512.0];
        let [head_x, head_y, size] = self.head;
        [
            x + w * (head_x - HAT[0] * size),
            y + h * (head_y - HAT[1] * size),
            w * size,
            h * size,
        ]
    }
}

/// Ids of everything that comes with these stars
pub fn rewards(before: u32, after: u32) -> Vec<&'static str> {
    let characters = CHARACTERS.iter().map(|c| (c.stars, c.id));
    let hats = HATS.iter().map(|h| (h.stars, h.id));
    let mut new: Vec<_> = characters
        .chain(hats)
        .filter(|(stars, _)| (before + 1..=after).contains(stars))
        .collect();
    new.sort();
    new.into_iter().map(|(_, id)| id).collect()
}

/// Stars missing to the closest reward
pub fn next_reward(stars: u32) -> Option<u32> {
    let characters = CHARACTERS.iter().map(|c| c.stars);
    characters
        .chain(HATS.iter().map(|h| h.stars))
        .filter(|needed| *needed > stars)
        .min()
        .map(|needed| needed - stars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewards_come_once() {
        assert_eq!(rewards(0, 2), Vec::<&str>::new());
        assert_eq!(rewards(2, 6), ["party", "kotek"]);
        assert_eq!(rewards(6, 9), Vec::<&str>::new());
        assert_eq!(next_reward(0), Some(3));
        assert_eq!(next_reward(6), Some(4));
        assert_eq!(next_reward(1000), None);
    }
}
