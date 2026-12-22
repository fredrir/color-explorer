use color::{DynamicColor, parse_color, parse_color_prefix};

use crate::channel::CHROMA_MAX;
use crate::space::Oklch;

pub fn parse(input: &str) -> Option<Oklch> {
    let input = input.trim();
    parse_whole(input).or_else(|| first_token(input))
}

fn parse_whole(input: &str) -> Option<Oklch> {
    parse_color(input)
        .or_else(|_| parse_color(&format!("#{input}")))
        .ok()
        .and_then(to_oklch)
}

fn first_token(input: &str) -> Option<Oklch> {
    token_starts(input).find_map(|start| {
        let token = &input[start..];
        let (length, color) = parse_color_prefix(token).ok()?;
        let ends_cleanly = !token[length..].starts_with(is_word) || token[..length].ends_with(')');
        ends_cleanly.then(|| to_oklch(color)).flatten()
    })
}

fn token_starts(input: &str) -> impl Iterator<Item = usize> {
    let mut previous = None;
    input.char_indices().filter_map(move |(index, current)| {
        let starts_word = !previous.is_some_and(|before| is_word(before) || before == '#');
        previous = Some(current);
        (current == '#' || (starts_word && current.is_ascii_alphabetic())).then_some(index)
    })
}

fn is_word(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '-' | '_')
}

fn to_oklch(color: DynamicColor) -> Option<Oklch> {
    if color.flags.color_name() == Some("transparent") {
        return None;
    }
    let Oklch { l, c, h } =
        Oklch::from_color(color.to_alpha_color::<color::Oklch>().discard_alpha());
    [l, c, h]
        .iter()
        .all(|component| component.is_finite())
        .then(|| Oklch::new(l.clamp(0.0, 1.0), c.min(CHROMA_MAX), h))
}
