use anyhow::Error;
use anyhow::Result;
use anyhow::anyhow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Colour {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
impl TryFrom<char> for Colour {
    type Error = Error;

    fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
        match value {
            '?' => Ok(Self::Unknown),
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(anyhow!("unexpected char '{}'", value)),
        }
    }
}

pub fn solve_one(input: &str) -> Result<String> {
    let barcodes = input
        .lines()
        .map(|l| {
            l.chars()
                .map(Colour::try_from)
                .collect::<Result<Vec<Colour>>>()
        })
        .collect::<Result<Vec<Vec<Colour>>>>()?;
    Ok(barcodes
        .into_iter()
        .map(|barcode| {
            (1..barcode.len())
                .take_while(|&ins_len| instructions(&barcode, ins_len).is_none())
                .map(|l| l + 1)
                .last()
                .unwrap_or(1) as u64
        })
        .sum::<u64>()
        .to_string())
}

fn instructions(barcode: &[Colour], ins_len: usize) -> Option<Vec<Colour>> {
    let mut ins = barcode
        .iter()
        .take(ins_len)
        .cloned()
        .collect::<Vec<Colour>>();
    for chunk in barcode.chunks(ins_len) {
        for (i, c) in chunk.iter().enumerate() {
            if ins[i] == Colour::Unknown {
                ins[i] = *c;
            } else if ins[i] != *c && *c != Colour::Unknown {
                return None;
            }
        }
    }
    Some(ins)
}

pub fn solve_two(input: &str) -> Result<String> {
    let barcode = input
        .lines()
        .map(|l| {
            l.chars()
                .map(Colour::try_from)
                .collect::<Result<Vec<Colour>>>()
        })
        .collect::<Result<Vec<Vec<Colour>>>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<Colour>>();
    Ok((1..barcode.len())
        .take_while(|&ins_len| instructions(&barcode, ins_len).is_none())
        .map(|l| l + 1)
        .last()
        .unwrap_or(1)
        .to_string())
}
