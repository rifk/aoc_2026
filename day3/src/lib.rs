use std::ops::Range;

use anyhow::Result;
use anyhow::anyhow;

pub fn solve_one(input: &str) -> Result<String> {
    let trees = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Ok(true),
                    '.' => Ok(false),
                    _ => Err(anyhow!("unexpected char '{}'", c)),
                })
                .collect::<Result<Vec<bool>>>()
        })
        .collect::<Result<Vec<Vec<bool>>>>()?;
    let trees = &trees;

    Ok(trees
        .iter()
        .take(trees.len() - 1)
        .enumerate()
        .flat_map(|(i, row)| {
            pairs(row).into_iter().filter(move |pair| {
                let end_i = i + pair.end - pair.start;
                if end_i >= trees.len() {
                    false
                } else {
                    trees[end_i][pair.start] && trees[end_i][pair.end]
                }
            })
        })
        .count()
        .to_string())
}

fn pairs(row: &[bool]) -> Vec<Range<usize>> {
    row.iter()
        .enumerate()
        .take(row.len() - 1)
        .filter(|(_, tree)| **tree)
        .flat_map(|(start, _)| {
            row[start + 1..]
                .iter()
                .enumerate()
                .filter(|(_, tree)| **tree)
                .map(move |(len, _)| start..start + len + 1)
        })
        .collect()
}

pub fn solve_two(input: &str) -> Result<String> {
    let trees = input
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line.chars().enumerate().filter_map(move |(j, c)| match c {
                '#' => Some((i as u64, j as u64)),
                _ => None,
            })
        })
        .collect::<Vec<(u64, u64)>>();
    Ok((0..trees.len() - 1)
        .flat_map(|i| (i + 1..trees.len()).map(move |j| (i, j)))
        .filter_map(|(i, j)| {
            if trees[i].0 >= trees[j].0 && trees[i].1 < trees[j].1 {
                Some((i, j))
            } else if trees[j].0 >= trees[i].0 && trees[j].1 < trees[i].1 {
                Some((j, i))
            } else {
                None
            }
        })
        .filter(|(i, j)| {
            let i = trees[*i];
            let j = trees[*j];
            let down = j.1 - i.1;
            let right = i.0 - j.0;
            trees.contains(&(i.0 + down, i.1 + right)) && trees.contains(&(j.0 + down, j.1 + right))
        })
        .count()
        .to_string())
}
