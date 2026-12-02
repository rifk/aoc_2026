use anyhow::Result;
use anyhow::anyhow;

#[derive(Copy, Clone, Debug)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = anyhow::Error;

    fn try_from(value: char) -> std::result::Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(anyhow!("unexpected char {value}")),
        }
    }
}

impl Waypoint {
    fn distance_to(&self, to: Waypoint) -> u64 {
        let s = *self as usize;
        let t = to as usize;
        let d = (t + 6 - s) % 6;
        if d == 0 { 6 } else { d as u64 }
    }
}

fn total_distance(waypoints: Vec<Waypoint>) -> u64 {
    waypoints
        .into_iter()
        .fold((Waypoint::Red, 0), |(pos, dist), next| {
            (next, dist + pos.distance_to(next))
        })
        .1
}

pub fn solve_one(input: &str) -> Result<String> {
    let waypoints = input
        .trim()
        .chars()
        .map(Waypoint::try_from)
        .collect::<Result<Vec<Waypoint>>>()?;

    Ok(total_distance(waypoints).to_string())
}

pub fn solve_two(input: &str) -> Result<String> {
    let mut waypoints = input
        .trim()
        .chars()
        .map(Waypoint::try_from)
        .collect::<Result<Vec<Waypoint>>>()?;

    waypoints.sort_by_key(|&w| {
        let v = w as usize;
        if v == 0 { v } else { 6 - v }
    });

    Ok(total_distance(waypoints).to_string())
}
