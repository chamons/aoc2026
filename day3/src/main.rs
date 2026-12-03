use std::{
    fmt::{Display, Write},
    io::stdin,
};

#[derive(Debug)]
struct Map {
    trees: Vec<Vec<bool>>,
}

impl Display for Map {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for line in &self.trees {
            for i in line {
                if *i {
                    f.write_char('#')?;
                } else {
                    f.write_char('.')?;
                }
            }
            f.write_str("\n")?;
        }

        Ok(())
    }
}

impl Map {
    pub fn new(size: usize) -> Self {
        let mut trees = vec![];
        for _ in 0..size {
            trees.push(vec![false; size]);
        }
        Map { trees }
    }

    pub fn size(&self) -> usize {
        self.trees.len()
    }

    pub fn is_tree(&self, x: usize, y: usize) -> bool {
        if x >= self.size() || y >= self.size() {
            return false;
        }

        self.trees[y][x] == true
    }

    pub fn set(&mut self, x: usize, y: usize) {
        self.trees[y][x] = true;
    }

    fn search(&self, x: usize, y: usize) -> u32 {
        let mut count = 0;

        let size = self.size();
        let end = (size as i32 - x as i32 - 2).max(size as i32) as usize;
        for i in 1..end {
            if self.is_tree(x, y)
                && self.is_tree(x + i, y)
                && self.is_tree(x, y + i)
                && self.is_tree(x + i, y + i)
            {
                count += 1;
            }
        }
        count
    }

    pub fn count(&self) -> u32 {
        let mut total = 0;
        for y in 0..self.size() {
            for x in 0..self.size() {
                if self.is_tree(x, y) {
                    total += self.search(x, y);
                }
            }
        }

        total
    }
}

fn tree_count(input: Vec<String>) -> u32 {
    let mut map = Map::new(input.len());
    for (x, line) in input.iter().enumerate() {
        for (y, c) in line.chars().enumerate() {
            if c == '#' {
                map.set(x, y);
            }
        }
    }

    map.count()
}

fn main() -> eyre::Result<()> {
    let lines = stdin().lines().map(|l| l.unwrap()).collect();

    let count = tree_count(lines);
    println!("{count}");
    Ok(())
}

#[cfg(test)]
mod test {
    use crate::tree_count;

    fn test_text(line: &str, expected: u32) {
        let lines: Vec<_> = line.lines().map(|l| l.to_string()).collect();
        assert_eq!(expected, tree_count(lines));
    }

    #[test]
    fn one() {
        for map in [
            include_str!("../data/1.txt"),
            include_str!("../data/2.txt"),
            include_str!("../data/3.txt"),
            include_str!("../data/4.txt"),
        ] {
            test_text(map, 1);
        }
    }

    #[test]
    fn two() {
        for map in [
            include_str!("../data/5.txt"),
            include_str!("../data/6.txt"),
            include_str!("../data/7.txt"),
            include_str!("../data/8.txt"),
        ] {
            test_text(map, 2);
        }
    }

    #[test]
    fn five() {
        let map = include_str!("../data/9.txt");
        test_text(map, 5);
    }

    #[test]
    fn thirty() {
        let map = include_str!("../data/10.txt");
        test_text(map, 30);
    }
}
