//! Places as Windows games give them, in left-handed coordinates (Miles'
//! 3D samples, DirectSound3D), for a renderer's right-handed ones.

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: [f32; 3]) -> [f32; 3] {
    let length = dot(a, a).sqrt().max(1e-6);
    a.map(|value| value / length)
}

/// The listener's right: up × forward. Its length is that of the two.
pub fn right_of(forward: [f32; 3], up: [f32; 3]) -> [f32; 3] {
    let (f, u) = (forward, up);
    [u[1] * f[2] - u[2] * f[1], u[2] * f[0] - u[0] * f[2], u[0] * f[1] - u[1] * f[0]]
}

/// The direction of `to`, a place seen from a listener looking along
/// `forward`, in a renderer's axes: x to the right, y up, -z ahead. Straight
/// ahead for a place where the listener is.
pub fn direction(to: [f32; 3], forward: [f32; 3], up: [f32; 3]) -> [f32; 3] {
    if dot(to, to) <= 1e-6 {
        return [0.0, 0.0, -1.0];
    }
    let to = unit(to);
    [dot(to, unit(right_of(forward, up))), dot(to, unit(up)), -dot(to, unit(forward))]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_direction_is_in_the_renderers_axes() {
        // Here +z ahead, +y up and +x to the right.
        let from = |to| direction(to, [0.0, 0.0, 2.0], [0.0, 1.0, 0.0]);
        assert_eq!(from([0.0, 0.0, 5.0]), [0.0, 0.0, -1.0]);
        assert_eq!(from([0.0, 0.0, -5.0]), [0.0, 0.0, 1.0]);
        assert_eq!(from([3.0, 0.0, 0.0]), [1.0, 0.0, 0.0]);
        assert_eq!(from([0.0, 2.0, 0.0]), [0.0, 1.0, 0.0]);
        assert_eq!(from([0.0, 0.0, 0.0]), [0.0, 0.0, -1.0]);
    }
}
