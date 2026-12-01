use anyhow::Result;
use std::collections::HashMap;

pub fn solve_one(input: &str) -> Result<String> {
    let mut ids = input
        .lines()
        .map(|l| Ok(l.parse::<u32>()?))
        .collect::<Result<Vec<u32>>>()?
        .iter()
        .fold(HashMap::<u32, u64>::new(), |mut map, &id| {
            map.entry(id)
                .and_modify(|counter| *counter += 1)
                .or_insert(1);
            map
        })
        .into_iter()
        .collect::<Vec<(u32, u64)>>();
    ids.sort_by_key(|(_, count)| *count);
    ids.reverse();
    Ok(ids
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .product::<u32>()
        .to_string())
}

pub fn solve_two(input: &str) -> Result<String> {
    let mut ids = input
        .lines()
        .map(|l| Ok(l.parse::<u32>()?))
        .collect::<Result<Vec<u32>>>()?
        .iter()
        .fold(HashMap::<u32, u64>::new(), |mut map, &id| {
            map.entry(id)
                .and_modify(|counter| *counter += 1)
                .or_insert(1);
            map
        })
        .into_iter()
        .collect::<Vec<(u32, u64)>>();
    ids.sort_by_key(|(_, count)| *count);
    Ok(ids
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .product::<u32>()
        .to_string())
}
