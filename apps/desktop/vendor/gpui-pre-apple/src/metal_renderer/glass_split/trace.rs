//! TENTACLE (retouche n° 1) — banc de D-29 : quand chaque image du verre ARRIVE à l'écran.
//!
//! `TENTACLE_GLASS_TRACE=<fichier>` : une ligne par image découpée (`F <n> <cadres changés 0|1>
//! <synchronisée 0|1> <instant du dessin>`), puis une par image Metal présentée, avec l'instant RÉEL de sa présentation
//! donné par le système (`P <n> page|o<niveau> <presentedTime>`, secondes de l'horloge de l'hôte).
//! Synchronisées, la page et les couches « dessus » d'une même image arrivent à la même trame ; la
//! couche dont le cadre change arrive avec lui. Sans la variable : rien (aucun coût).
use std::fs::OpenOptions;
use std::io::Write;
use std::ptr::NonNull;
use std::sync::{Arc, Mutex, OnceLock};

use block2::RcBlock;
use objc2::runtime::ProtocolObject;
use objc2_metal::MTLDrawable;

unsafe extern "C" {
    fn CACurrentMediaTime() -> f64;
}

struct Trace {
    path: String,
    lines: Arc<Mutex<Vec<String>>>,
}

fn trace() -> Option<&'static Trace> {
    static TRACE: OnceLock<Option<Trace>> = OnceLock::new();
    TRACE
        .get_or_init(|| {
            std::env::var("TENTACLE_GLASS_TRACE").ok().filter(|p| !p.is_empty()).map(|path| Trace {
                path,
                lines: Arc::default(),
            })
        })
        .as_ref()
}

pub(crate) fn on() -> bool {
    trace().is_some()
}

/// Une image découpée : son numéro, ses cadres changés, sa présentation synchronisée.
pub(crate) fn frame(n: u64, changed: bool, sync: bool) {
    if let Some(trace) = trace() {
        // SAFETY : fonction C de QuartzCore (déjà lié), sans argument.
        let now = unsafe { CACurrentMediaTime() };
        push(&trace.lines, format!("F {n} {} {} {now:.6}", u8::from(changed), u8::from(sync)));
        flush(trace);
    }
}

/// Une ligne libre du banc (le détail d'une image : verres retenus, couches « dessus »).
pub(crate) fn detail(line: String) {
    if let Some(trace) = trace() {
        push(&trace.lines, line);
    }
}

/// L'attente d'une image libre (`nextDrawable`) : `W <n> <couche> <ms>`, au-delà de 0,3 ms seulement.
pub(crate) fn wait(n: u64, what: &str, waited: std::time::Duration) {
    let ms = waited.as_secs_f64() * 1000.0;
    if ms > 0.3 {
        detail(format!("W {n} {what} {ms:.2}"));
    }
}

/// Banc de I-3 : les couches « dessus » dont le cadre posé n'est pas encore VALIDÉ (sa couche de
/// présentation ne l'a pas) — relu après chaque `nextDrawable` : un cadre validé entre-temps l'a été
/// PAR cet appel (`X <n> <après quoi> o<niveau>`), avant que son image ne soit présentée.
pub(crate) struct FlushProbe(Vec<(usize, objc2::rc::Retained<objc2_quartz_core::CAMetalLayer>)>);

fn committed(layer: &objc2_quartz_core::CALayer) -> bool {
    // SAFETY : `presentationLayer`, propriété publique de CALayer, lue sur le fil principal.
    unsafe { layer.presentationLayer() }.is_some_and(|shown| shown.frame() == layer.frame() && shown.bounds() == layer.bounds())
}

impl FlushProbe {
    pub(crate) fn arm(layers: &[super::OverlayLayer]) -> Option<Self> {
        on().then(|| {
            Self(
                layers
                    .iter()
                    .enumerate()
                    .filter(|(_, l)| !committed(&l.layer))
                    .map(|(i, l)| (i, l.layer.clone()))
                    .collect(),
            )
        })
    }

    pub(crate) fn check(&mut self, n: u64, after: &str) {
        self.0.retain(|(i, layer)| {
            let done = committed(layer);
            if done {
                detail(format!("X {n} {after} o{}", i + 1));
            }
            !done
        });
    }
}

/// Le cadre d'une couche qui vient de changer est-il DÉJÀ validé, avant que son image ne soit présentée ? (`X <n> pose
/// o<niveau>`) : la pose elle-même aurait vidé la transaction.
pub(crate) fn flushed<T>(n: u64, layers: &[super::OverlayLayer], shown: &[Option<(gpui::Scene, gpui::Bounds<gpui::ScaledPixels>, T)>]) {
    if !on() {
        return;
    }
    for (i, (layer, shown)) in layers.iter().zip(shown).enumerate() {
        let moved = shown.as_ref().is_none_or(|(_, at, _)| *at != layer.frame);
        if moved && committed(&layer.layer) {
            detail(format!("X {n} pose o{}", i + 1));
        }
    }
}

/// Retient l'instant où `drawable` (la page ou une couche) arrive à l'écran.
pub(crate) fn watch(n: u64, what: &str, drawable: &ProtocolObject<dyn MTLDrawable>) {
    let Some(trace) = trace() else {
        return;
    };
    let lines = trace.lines.clone();
    let what = what.to_owned();
    let block = RcBlock::new(move |presented: NonNull<ProtocolObject<dyn MTLDrawable>>| {
        // SAFETY : Metal passe le drawable présenté, vivant pendant l'appel ; `presentedTime` est une
        // propriété publique de MTLDrawable (un double). Par message : la méthode générée n'existe
        // qu'avec une fonction d'`objc2-metal` que tous les profils n'unifient pas.
        let at: f64 = unsafe { objc2::msg_send![presented.as_ref(), presentedTime] };
        push(&lines, format!("P {n} {what} {at:.6}"));
    });
    // SAFETY : le bloc est retenu (copié) par Metal jusqu'à son appel.
    unsafe { drawable.addPresentedHandler(RcBlock::as_ptr(&block)) };
}

fn push(lines: &Mutex<Vec<String>>, line: String) {
    if let Ok(mut lines) = lines.lock() {
        lines.push(line);
    }
}

fn flush(trace: &Trace) {
    let taken = trace.lines.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default();
    if taken.is_empty() {
        return;
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&trace.path) {
        let _ = writeln!(file, "{}", taken.join("\n"));
    }
}
