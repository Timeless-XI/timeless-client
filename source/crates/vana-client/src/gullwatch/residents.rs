use super::{dat, render};

pub fn idle(ch: &dat::character::Character, clock: f32) -> Vec<render::anim::JobLayer<'_>> {
    let lines: Vec<_> = ch
        .find_animations("idl")
        .into_iter()
        .map(|b| (b, (clock * 30. * b.speed).rem_euclid(b.frames.max(1) as f32)))
        .collect();
    render::anim::plain_layers(ch, &lines)
}
