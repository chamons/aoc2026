use eyre::OptionExt;

#[derive(Debug, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

const LAST_COLOR_OFFSET: u32 = 5;

impl Color {
    fn parse(value: char) -> eyre::Result<Self> {
        match value {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err(eyre::eyre!("Invalid Color")),
        }
    }

    fn offset(&self) -> u32 {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }

    pub fn distance(&self, next: Color) -> u32 {
        let current = self.offset();
        let next = next.offset();
        if next > current {
            next - current
        } else {
            (LAST_COLOR_OFFSET - current) + next + 1
        }
    }
}

fn distance_traveled(input: &str) -> eyre::Result<u32> {
    let mut distance = 0;
    let mut current = Color::Red;
    for char in input.chars() {
        let next = Color::parse(char)?;
        let next_distance = current.distance(next);

        distance += next_distance;
        current = next;
    }
    Ok(distance)
}

fn main() -> eyre::Result<()> {
    let line = std::io::stdin()
        .lines()
        .next()
        .ok_or_eyre("Unable to read line")?
        .unwrap_or_default();

    let distance = distance_traveled(&line)?;

    println!("{distance}");

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::{Color, distance_traveled};

    #[test]
    fn color_distance() {
        assert_eq!(2, Color::Green.distance(Color::Violet));
        assert_eq!(1, Color::Red.distance(Color::Orange));
        assert_eq!(5, Color::Red.distance(Color::Violet));
        assert_eq!(6, Color::Red.distance(Color::Red));
        assert_eq!(5, Color::Orange.distance(Color::Red));
        assert_eq!(5, Color::Green.distance(Color::Yellow));
        assert_eq!(4, Color::Green.distance(Color::Orange));
    }

    #[test]
    fn path_distance() {
        assert_eq!(16, distance_traveled("obbvb").unwrap());
        assert_eq!(11, distance_traveled("roygbv").unwrap());
        assert_eq!(30, distance_traveled("vbgyor").unwrap());
        assert_eq!(35, distance_traveled("vvvvvv").unwrap());
    }
}
