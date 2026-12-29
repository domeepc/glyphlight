//! The isometric projection. `shaders/common.glsl` holds the GPU twin of `project`.
use glam::{Vec2, Vec3, vec2};

/// World ground direction that points right on screen.
pub const RIGHT: Vec2 = Vec2::new(std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2);
/// World ground direction that points up (away from the viewer) on screen.
pub const AWAY: Vec2 = Vec2::new(std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2);

/// World units visible from the bottom to the top of the window.
const VIEW_UNITS: f32 = 10.5;
/// The height that what is off the window is culled, and mirrored, by. A chunk of the world that stands higher is
/// culled by its own.
pub const TALL: f32 = 8.0;

#[derive(Clone, Copy)]
pub struct Camera {
    pub target: Vec3,
    pub screen: Vec2,
    /// 1.0 is normal play, 2.0 twice as close.
    pub zoom: f32,
    /// Radians the view is turned about the vertical, anticlockwise seen from above. 0 is usual.
    pub turn: f32,
}

impl Camera {
    pub fn pixels_per_unit(&self) -> f32 {
        self.screen.y / VIEW_UNITS * self.zoom
    }

    /// World ground direction that points right on screen: `RIGHT`, turned.
    pub fn right(&self) -> Vec2 {
        Vec2::from_angle(self.turn).rotate(RIGHT)
    }

    /// World ground direction that points up (away from the viewer) on screen: `AWAY`, turned.
    pub fn away(&self) -> Vec2 {
        Vec2::from_angle(self.turn).rotate(AWAY)
    }

    pub fn world_pixels(&self, p: Vec3) -> Vec2 {
        let ground = p.truncate();
        vec2(ground.dot(self.right()), ground.dot(self.away()) * 0.5 + p.z * 0.866) * self.pixels_per_unit()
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
        self.sees_up_to(p, radius, (0.0, TALL))
    }

    /// `sees`, for what stands `tall` from the height `low` up.
    pub(crate) fn sees_up_to(&self, p: Vec2, radius: f32, (low, tall): (f32, f32)) -> bool {
        let px = self.project(p.extend(low));
        let r = radius * self.pixels_per_unit();
        // Tall trees below the window still reach up into it.
        let tall = tall * self.pixels_per_unit();
        px.x > -r && px.x < self.screen.x + r && px.y > -r - tall && px.y < self.screen.y + r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_is_centred_and_axes_match_the_screen() {
        let cam = Camera { target: Vec3::new(10.0, 4.0, 0.0), screen: vec2(1280.0, 720.0), zoom: 1.0, turn: 0.0 };
        let centre = cam.project(cam.target);
        assert!((centre - vec2(640.0, 360.0)).length() < 1.0);
        let right = cam.project(cam.target + RIGHT.extend(0.0)) - centre;
        let away = cam.project(cam.target + AWAY.extend(0.0)) - centre;
        assert!(right.x > 0.0 && right.y.abs() < 1e-2);
        assert!(away.y > 0.0 && away.x.abs() < 1e-2);
        assert!((right.x / away.y - 2.0).abs() < 0.01, "2:1 isometric");
    }

    #[test]
    fn a_turned_view_keeps_its_axes_and_leads_back_to_the_same_water() {
        for turn in [0.0, 0.3, 1.6, 3.2, -2.4] {
            let cam = Camera { target: Vec3::new(10.0, 4.0, 0.0), screen: vec2(1280.0, 720.0), zoom: 1.0, turn };
            let centre = cam.project(cam.target);
            assert!((centre - vec2(640.0, 360.0)).length() < 1.0, "{turn}");
            let right = cam.project(cam.target + cam.right().extend(0.0)) - centre;
            let away = cam.project(cam.target + cam.away().extend(0.0)) - centre;
            assert!(right.x > 0.0 && right.y.abs() < 1e-2 && away.y > 0.0 && away.x.abs() < 1e-2, "{turn}");
            // `afloat()` in `common.glsl`, in Rust terms.
            let water = Vec3::new(3.0, -5.0, -0.2);
            let px = cam.world_pixels(water) / cam.pixels_per_unit();
            let back = cam.right() * px.x + cam.away() * 2.0 * (px.y - water.z * 0.866);
            assert!(back.distance(water.truncate()) < 1e-3, "{turn} {back}");
        }
    }
}
