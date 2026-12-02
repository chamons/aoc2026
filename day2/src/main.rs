use std::collections::HashMap;

use eyre::OptionExt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    pub fn parse(value: char) -> eyre::Result<Self> {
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

    pub fn as_char(&self) -> char {
        match self {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        }
    }

    pub fn optimal_colors(&self) -> [Color; 6] {
        match self {
            Color::Red => [
                Color::Red,
                Color::Violet,
                Color::Blue,
                Color::Green,
                Color::Yellow,
                Color::Orange,
            ],
            Color::Orange => [
                Color::Orange,
                Color::Red,
                Color::Violet,
                Color::Blue,
                Color::Green,
                Color::Yellow,
            ],
            Color::Yellow => [
                Color::Yellow,
                Color::Orange,
                Color::Red,
                Color::Violet,
                Color::Blue,
                Color::Green,
            ],
            Color::Green => [
                Color::Green,
                Color::Yellow,
                Color::Orange,
                Color::Red,
                Color::Violet,
                Color::Blue,
            ],
            Color::Blue => [
                Color::Blue,
                Color::Green,
                Color::Yellow,
                Color::Orange,
                Color::Red,
                Color::Violet,
            ],
            Color::Violet => [
                Color::Violet,
                Color::Blue,
                Color::Green,
                Color::Yellow,
                Color::Orange,
                Color::Red,
            ],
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

#[derive(Debug)]
struct ColorBag {
    counts: HashMap<Color, u32>,
    total: usize,
}

impl ColorBag {
    pub fn new(input: &str) -> eyre::Result<ColorBag> {
        let mut counts = HashMap::new();
        for char in input.chars() {
            let color = Color::parse(char)?;
            *counts.entry(color).or_default() += 1;
        }

        Ok(ColorBag {
            counts,
            total: input.len(),
        })
    }

    pub fn remove_optimal_color(&mut self, color: Color) -> eyre::Result<Color> {
        for best_color in color.optimal_colors() {
            if self.contains(best_color) {
                self.remove(best_color);
                return Ok(best_color);
            }
        }
        Err(eyre::eyre!("No color found"))
    }

    pub fn contains(&mut self, color: Color) -> bool {
        *self.counts.entry(color).or_default() > 0
    }

    pub fn remove(&mut self, color: Color) {
        *self.counts.entry(color).or_default() -= 1;
        self.total -= 1;
    }

    pub fn is_empty(&self) -> bool {
        self.total == 0
    }
}

fn optimize_path(input: &str) -> eyre::Result<String> {
    let mut bag = ColorBag::new(input)?;

    let mut path = String::new();

    let mut current = Color::Red;

    while !bag.is_empty() {
        let next = bag.remove_optimal_color(current)?;
        path.push(next.as_char());
        current = next;
    }

    Ok(path)
}

fn optimal_distance_traveled(input: &str) -> eyre::Result<u32> {
    let path = optimize_path(input)?;
    distance_traveled(&path)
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

    let distance = optimal_distance_traveled(&line)?;

    println!("{distance}");

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::{Color, distance_traveled, optimal_distance_traveled, optimize_path};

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
    fn test_path_distance() {
        assert_eq!(16, distance_traveled("obbvb").unwrap());
        assert_eq!(11, distance_traveled("roygbv").unwrap());
        assert_eq!(30, distance_traveled("vbgyor").unwrap());
        assert_eq!(35, distance_traveled("vvvvvv").unwrap());
    }

    #[test]
    fn test_optimal_path_distance() {
        assert_eq!(33, optimal_distance_traveled("vrvbvg").unwrap());
        assert_eq!(55, optimal_distance_traveled("groovyyoyo").unwrap());
        assert_eq!(
            103,
            optimal_distance_traveled("roygbvroygbvroygbv").unwrap()
        );
    }

    #[test]
    fn test_optimize() {
        assert_eq!("rrbbyy", optimize_path("rybryb").unwrap());
        assert_eq!("rvvvbg", optimize_path("vrvbvg").unwrap());
    }
}
