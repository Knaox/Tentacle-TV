//! UNE COURSE DATÉE sans rien reconstruire : ce qui porte une clé (`mover`) se montre, à chaque image, là où une courbe
//! le veut depuis un instant donné ; à la fin, sa vue est prévenue une fois. Pour un mouvement au temps et à la courbe
//! écrits (un fondu de 220 ms, une cascade) ; ce qui suit la main, ou s'interrompt, prend un ressort (`mover`).
//!
//! ⚠️ La même animation par `with_animation` ou `request_animation_frame` redessine sa vue ET toute la page qui la porte à
//! chaque image de l'écran : dix affiches qui arrivent pendant qu'on défile coûtaient 7 à 10 ms de processeur par image.
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, EntityId, Global, SceneMove, Window, WindowId};

/// Où se montre ce qui porte la clé, tant de temps après le départ.
pub type Pose = Rc<dyn Fn(Duration) -> SceneMove>;

/// Les courses en route, et leur départ.
#[derive(Default)]
struct Running(HashMap<(WindowId, u64), Instant>);

impl Global for Running {}

struct Course {
    id: (WindowId, u64),
    lasts: Duration,
    poses: Vec<(u64, Pose)>,
    /// Prévenue à l'arrivée.
    view: EntityId,
}

/// Au rendu : la course `id`, partie à `since`, mène ces clés pendant `lasts`. Redemandée en route, elle continue ; un
/// autre départ la reprend de là.
pub fn play(id: u64, since: Instant, lasts: Duration, poses: Vec<(u64, Pose)>, window: &mut Window, cx: &mut App) {
    show(&poses, since.elapsed(), window);
    let id = (window.window_handle().window_id(), id);
    if cx.default_global::<Running>().0.insert(id, since).is_some() {
        return;
    }
    let course = Course {
        id,
        lasts,
        poses,
        view: window.current_view(),
    };
    window.on_next_frame(move |window, cx| step(course, window, cx));
}

fn show(poses: &[(u64, Pose)], after: Duration, window: &mut Window) {
    for (key, pose) in poses {
        window.set_scene_move(*key, Some(pose(after)));
    }
}

fn step(course: Course, window: &mut Window, cx: &mut App) {
    let running = &mut cx.default_global::<Running>().0;
    let after = running.get(&course.id).map(Instant::elapsed);
    if let Some(after) = after.filter(|after| *after < course.lasts) {
        show(&course.poses, after, window);
        window.redraw_scene();
        window.on_next_frame(move |window, cx| step(course, window, cx));
        return;
    }
    running.remove(&course.id);
    for (key, _) in &course.poses {
        window.set_scene_move(*key, None);
    }
    cx.notify(course.view);
}

#[cfg(test)]
#[path = "timed_tests.rs"]
mod tests;
