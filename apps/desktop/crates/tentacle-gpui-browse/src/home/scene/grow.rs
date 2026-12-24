//! D'où part un décor qui SORT de sa vignette (« Ou bien ») : la scène entière, montrée à la taille de la vignette.
use gpui::{Bounds, Pixels};
use tentacle_gpui_kit::motion::mover::Pose;

/// La scène `scene`, montrée dans la vignette `from`, rognée à ses bords. PUR.
pub(super) fn out_of(from: Bounds<Pixels>, scene: Bounds<Pixels>) -> Option<Pose> {
    let share = |a: Pixels, b: Pixels| f32::from(a) / f32::from(b).max(1.0);
    let (across, down) = (
        share(from.size.width, scene.size.width),
        share(from.size.height, scene.size.height),
    );
    let scale = across.max(down);
    if scale <= 0.0 || scene.size.width <= Pixels::ZERO {
        return None;
    }
    let (sides, ends) = ((1.0 - across / scale) / 2.0, (1.0 - down / scale) / 2.0);
    let (from, scene) = (from.center(), scene.center());
    Some(Pose {
        x: f32::from(from.x - scene.x),
        y: f32::from(from.y - scene.y),
        scale,
        hidden: [ends, sides, ends, sides],
        ..Pose::REST
    })
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size};

    use super::*;

    #[test]
    fn a_scene_starts_inside_its_thumbnail() {
        let at = |x: f32, y: f32, w: f32, h: f32| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        let (thumb, scene) = (at(1000.0, 600.0, 160.0, 90.0), at(0.0, 0.0, 1600.0, 800.0));
        let pose = out_of(thumb, scene).expect("une place");
        assert_eq!((pose.x, pose.y), (1080.0 - 800.0, 645.0 - 400.0));
        assert!((pose.scale - 0.1125).abs() < 1e-6, "elle le couvre");
        // Rognée à ses côtés : la vignette, ni plus ni moins.
        let seen = 1600.0 * pose.scale * (1.0 - pose.hidden[1] - pose.hidden[3]);
        assert!((seen - 160.0).abs() < 0.01 && pose.hidden[0].abs() < 1e-6);
        assert!(out_of(thumb, Bounds::default()).is_none());
    }
}
