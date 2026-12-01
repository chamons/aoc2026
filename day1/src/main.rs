use std::collections::HashMap;

use eyre::OptionExt;

#[derive(Debug)]
struct Processor {
    largest: bool,
    items: HashMap<String, usize>,
}

impl Processor {
    pub fn new(largest: bool) -> Self {
        Self {
            largest,
            items: HashMap::new(),
        }
    }

    pub fn process(&mut self, line: &str) {
        let line = line.trim();
        *self.items.entry(line.to_string()).or_default() += 1;
    }

    pub fn complete(self) -> eyre::Result<String> {
        let mut items: Vec<_> = self.items.iter().collect();
        items.sort_by_key(|i| *i.1);
        if !self.largest {
            items.reverse();
        }

        let first = items.pop().ok_or_eyre("no first item")?.0;
        let second = items.pop().ok_or_eyre("no first item")?.0;
        let third = items.pop().ok_or_eyre("no first item")?.0;
        Ok((first.parse::<u64>()? * second.parse::<u64>()? * third.parse::<u64>()?).to_string())
    }
}

fn main() -> eyre::Result<()> {
    let mut processor = Processor::new(false);
    for line in std::io::stdin().lines() {
        processor.process(&line?);
    }

    let result = processor.complete()?;
    println!("{result}");

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::Processor;

    const INPUT: &'static str = r#"57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76"#;

    #[test]
    fn test_largest() {
        let mut processor = Processor::new(true);

        for line in INPUT.lines() {
            processor.process(&line);
        }

        let output = processor.complete();
        assert_eq!("186276", output.unwrap());
    }

    #[test]
    fn test_smallest() {
        let mut processor = Processor::new(false);

        for line in INPUT.lines() {
            processor.process(&line);
        }

        let output = processor.complete();
        assert_eq!("193050", output.unwrap());
    }
}
