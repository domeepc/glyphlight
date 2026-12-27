//! The isometric projection. `shaders/common.glsl` holds the GPU twin of `project`.
use glam::{Vec2, Vec3, vec2};

/// World ground direction that points right on screen.
pub const RIGHT: Vec2 = Vec2::new(std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2);
/// World ground direction that points up (away from the viewer) on screen.
pub const AWAY: Vec2 = Vec2::new(std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2);

/// World units visible from the bottom to the top of the window.
const VIEW_UNITS: f32 = 10.5;
/// The tallest anything standing may be: what is off the window is culled, and mirrored, by this height.
pub const TALL: f32 = 8.0;

#[derive(Clone, Copy)]
pub struct Camera {
    pub target: Vec3,
    pub screen: Vec2,
    /// 1.0 is normal play, 2.0 twice as close.
    pub zoom: f32,
}

impl Camera {
    pub fn pixels_per_unit(&self) -> f32 {
        self.screen.y / VIEW_UNITS * self.zoom
    }

    pub fn world_pixels(&self, p: Vec3) -> Vec2 {
        let ground = p.truncate();
        vec2(ground.dot(RIGHT), ground.dot(AWAY) * 0.5 + p.z * 0.866) * self.pixels_per_unit()
    }

    /// World-pixel position of the window's bottom-left corner, before snapping to a pixel.
    pub fn exact_origin(&self) -> Vec2 {
        self.world_pixels(self.target) - self.screen * 0.5
    }

    /// Whole pixels keep glyphs crisp.
    pub fn origin(&self) -> Vec2 {
        self.exact_origin().round()
    }

    /// Window pixels, y up.
    pub fn project(&self, p: Vec3) -> Vec2 {
        self.world_pixels(p) - self.origin()
    }

    /// Whether anything standing on the ground within `radius` of `p` can reach the window.
    pub fn sees(&self, p: Vec2, radius: f32) -> bool {
        let px = self.project(p.extend(0.0));
        let r = radius * self.pixels_per_unit();
        // Tall trees below the window still reach up into it.
        let tall = TALL * self.pixels_per_unit();
        px.x > -r && px.x < self.screen.x + r && px.y > -r - tall && px.y < self.screen.y + r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_is_centred_and_axes_match_the_screen() {
        let cam = Camera { target: Vec3::new(10.0, 4.0, 0.0), screen: vec2(1280.0, 720.0), zoom: 1.0 };
        let centre = cam.project(cam.target);
        assert!((centre - vec2(640.0, 360.0)).length() < 1.0);
        let right = cam.project(cam.target + RIGHT.extend(0.0)) - centre;
        let away = cam.project(cam.target + AWAY.extend(0.0)) - centre;
        assert!(right.x > 0.0 && right.y.abs() < 1e-2);
        assert!(away.y > 0.0 && away.x.abs() < 1e-2);
        assert!((right.x / away.y - 2.0).abs() < 0.01, "2:1 isometric");
    }
}
