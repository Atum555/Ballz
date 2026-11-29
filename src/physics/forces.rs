use crate::math::vec2::Vec2;

const AIR_DENSITY: f32 = 1.225;

pub fn air_drag(
    object_velocity: Vec2,
    wind_velocity: Vec2,
    drag_coefficient: f32,
    area: f32,
) -> Vec2 {
    let relative_velocity = object_velocity - wind_velocity;
    let speed = relative_velocity.length();

    if speed < 1e-8 {
        return Vec2::default();
    }

    -0.5 * AIR_DENSITY * drag_coefficient * area * speed * relative_velocity
}
