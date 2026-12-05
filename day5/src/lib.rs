use std::collections::HashSet;

use anyhow::Error;
use anyhow::Result;
use anyhow::anyhow;

#[derive(Debug, Clone)]
enum Button {
    Append(u64),
    Mult(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Backspace,
}
impl TryFrom<&str> for Button {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let value = value.trim_prefix('[').trim_suffix(']');
        if let Some(mult) = value.strip_prefix('*') {
            mult.parse::<u64>().map(Self::Mult)
        } else if let Some(div) = value.strip_prefix('/') {
            div.parse::<u64>().map(Self::Div)
        } else if let Some((from, to)) = value.split_once("->") {
            from.parse::<u64>()
                .and_then(|from| to.parse::<u64>().map(|to| Self::Replace(from, to)))
        } else if value == "oct" {
            Ok(Self::Oct)
        } else if value == "bksp" {
            Ok(Self::Backspace)
        } else {
            value.trim_prefix('*').parse::<u64>().map(Self::Append)
        }
        .map_err(|err| anyhow!(err))
    }
}
impl Button {
    fn press(&self, mut value: u64) -> u64 {
        match self {
            Button::Append(app) => (value * 10) + app,
            Button::Mult(mult) => value * mult,
            Button::Div(div) => value / div,
            Button::Replace(from, to) => {
                let mut digits = vec![];
                if *from == 0 && value == 0 {
                    digits.push(*to);
                }
                while value > 0 {
                    let d = value % 10;
                    value /= 10;
                    digits.push(if d == *from { *to } else { d })
                }
                digits.reverse();
                digits.into_iter().fold(0, |cur, d| (cur * 10) + d)
            }
            Button::Oct => {
                let mut digits = vec![];
                while value > 0 {
                    digits.push(value % 8);
                    value /= 8;
                }
                digits.reverse();
                digits.into_iter().fold(0, |cur, d| (cur * 10) + d)
            }
            Button::Backspace => value / 10,
        }
    }
}

fn press_all(buttons: &[Button], mut values: HashSet<u64>) -> HashSet<u64> {
    let next_values = buttons
        .iter()
        .flat_map(|button| {
            values.iter().filter_map(|&value| {
                let v = button.press(value);
                if v < 10_000 { Some(v) } else { None }
            })
        })
        .collect::<HashSet<u64>>();
    next_values.into_iter().for_each(|v| {
        values.insert(v);
    });
    values
}

pub fn solve_one(input: &str) -> Result<String> {
    let buttons = input
        .trim()
        .split(' ')
        .map(Button::try_from)
        .collect::<Result<Vec<Button>>>()?;

    let mut values = HashSet::new();
    values.insert(0);

    values = press_all(&buttons, values);
    values = press_all(&buttons, values);
    values = press_all(&buttons, values);

    Ok(values.into_iter().sum::<u64>().to_string())
}

pub fn solve_two(input: &str) -> Result<String> {
    let buttons = input
        .trim()
        .split(' ')
        .map(Button::try_from)
        .collect::<Result<Vec<Button>>>()?;

    let mut values = HashSet::new();
    values.insert(0);

    let mut last_len = 0;
    while last_len != values.len() {
        last_len = values.len();
        values = press_all(&buttons, values);
    }

    Ok(values.into_iter().sum::<u64>().to_string())
}
