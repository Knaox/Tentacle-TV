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
