//! Une donnée demandée au moteur, dans une vue : en attente, prête, ou refusée.
use std::future::Future;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Context, Task};
use tentacle_client::{Client, Refused};

use super::cache::{self, QueryKey};
use super::flight;

/// L'état d'une donnée : les TROIS états que tout écran rend (plus « vide », lu dans la valeur).
#[derive(Clone, Debug)]
pub enum Loadable<T> {
    Loading,
    Ready(T),
    /// Le refus du moteur : un CODE (`refused.code()`), jamais un message.
    Failed(Refused),
}

/// Une donnée du moteur gardée par une vue. La tâche de la demande vit ici : la vue qui disparaît
/// (ou une nouvelle demande) l'ANNULE.
pub struct Resource<T> {
    state: Loadable<T>,
    _task: Option<Task<()>>,
    /// Où chaque valeur que cette donnée prend se range (`remembered`).
    remember: Option<Remember<T>>,
}

/// Écrit une réponse au miroir du lancement.
type ToMirror<T> = Rc<dyn Fn(&mut App, &T)>;

/// Où se range chaque valeur d'une donnée (posé par qui sait la cloner).
struct Remember<T> {
    key: QueryKey,
    keep: Rc<dyn Fn(&T)>,
    /// Une réponse du moteur se garde aussi au miroir du lancement (`mirrored`).
    mirror: Option<ToMirror<T>>,
}

impl<T: 'static> Resource<T> {
    /// Rien n'est demandé (une demande qui dépend d'un geste).
    pub fn idle() -> Self {
        Self {
            state: Loadable::Loading,
            _task: None,
            remember: None,
        }
    }

    /// Une valeur déjà là.
    pub fn ready(value: T) -> Self {
        Self {
            state: Loadable::Ready(value),
            _task: None,
            remember: None,
        }
    }

    /// Demande au moteur. `field` désigne où la vue garde cette donnée ; à la réponse, la valeur
    /// y est rangée et la vue se redessine.
    pub fn load<V: 'static, Fut>(
        cx: &mut Context<V>,
        field: fn(&mut V) -> &mut Resource<T>,
        ask: impl FnOnce(Client) -> Fut + 'static,
    ) -> Self
    where
        Fut: Future<Output = Result<T, Refused>> + 'static,
    {
        let client = super::client(cx);
        Self {
            state: Loadable::Loading,
            _task: Some(spawn(cx, field, dated(ask(client)), true)),
            remember: None,
        }
    }

    /// Redemande en GARDANT la valeur affichée (pas de retour au squelette) jusqu'à la réponse.
    pub fn reload<V: 'static, Fut>(
        &mut self,
        cx: &mut Context<V>,
        field: fn(&mut V) -> &mut Resource<T>,
        ask: impl FnOnce(Client) -> Fut + 'static,
    ) where
        Fut: Future<Output = Result<T, Refused>> + 'static,
    {
        let first = !matches!(self.state, Loadable::Ready(_));
        let client = super::client(cx);
        self._task = Some(spawn(cx, field, dated(ask(client)), first));
    }

    pub fn state(&self) -> &Loadable<T> {
        &self.state
    }

    pub fn get(&self) -> Option<&T> {
        match &self.state {
            Loadable::Ready(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_loading(&self) -> bool {
        matches!(self.state, Loadable::Loading)
    }

    pub fn refusal(&self) -> Option<&Refused> {
        match &self.state {
            Loadable::Failed(refused) => Some(refused),
            _ => None,
        }
    }

    /// Ce qui se savait déjà (gardé d'un lancement à l'autre), montré en attendant la réponse en vol : elle le
    /// remplacera. Rien si elle est arrivée.
    pub fn show(&mut self, known: T) {
        if !matches!(self.state, Loadable::Ready(_)) {
            self.state = Loadable::Ready(known);
        }
    }

    /// Pose une valeur à la main (une réponse optimiste, un geste déjà appliqué).
    pub fn set(&mut self, value: T) {
        if let Some(remember) = &self.remember {
            // Une relecture encore en vol date d'avant ce geste : elle le déferait.
            flight::forget(|known| *known == remember.key);
            self._task = None;
        }
        self.take(value);
    }

    fn take(&mut self, value: T) {
        if let Some(remember) = &self.remember {
            (remember.keep)(&value);
        }
        self.state = Loadable::Ready(value);
    }
}

impl<T: Clone + 'static> Resource<T> {
    /// Comme `load`, avec le CACHE : une réponse de moins de `fresh` sert sans rien demander ;
    /// une réponse plus ancienne s'affiche tout de suite et se rafraîchit derrière (le
    /// `staleTime` du web). `key` nomme la demande (`QueryKey::new("library.cards", &id)`).
    pub fn cached<V: 'static, Fut>(
        cx: &mut Context<V>,
        key: QueryKey,
        fresh: Duration,
        field: fn(&mut V) -> &mut Resource<T>,
        ask: impl FnOnce(Client) -> Fut + 'static,
    ) -> Self
    where
        Fut: Future<Output = Result<T, Refused>> + 'static,
    {
        let known = cache::read::<T>(&key);
        if let Some((value, age)) = &known
            && *age <= fresh
        {
            return Self::ready(value.clone());
        }
        // Une réponse plus ancienne se MONTRE : son rafraîchissement ne retient pas l'arrivée.
        Self::shown_then_asked(cx, key, known.map(|(value, _)| value), field, ask)
    }

    /// Ce qui se sait déjà se montre ; la demande (celle déjà en vol, s'il y en a une) le remplace.
    fn shown_then_asked<V: 'static, Fut>(
        cx: &mut Context<V>,
        key: QueryKey,
        known: Option<T>,
        field: fn(&mut V) -> &mut Resource<T>,
        ask: impl FnOnce(Client) -> Fut + 'static,
    ) -> Self
    where
        Fut: Future<Output = Result<T, Refused>> + 'static,
    {
        let answer = flight::join(cx, &key, ask);
        let first = known.is_none();
        Self {
            state: known.map_or(Loadable::Loading, Loadable::Ready),
            _task: Some(spawn(cx, field, answer, first)),
            remember: None,
        }
    }

    /// Une donnée que l'écran RÈGLE (un document du compte, un droit) : à chaque visite, elle se montre
    /// d'abord telle qu'on l'a laissée — réponse du moteur ou valeur posée par un geste (`set`) —, puis
    /// se redemande derrière. Lue ou posée il y a moins de `JUST_NOW`, elle ne se redemande pas : la page
    /// se remonte sur une autre rubrique, ou son geste n'a pas encore fini de s'écrire.
    pub fn remembered<V: 'static, Fut>(
        cx: &mut Context<V>,
        key: QueryKey,
        field: fn(&mut V) -> &mut Resource<T>,
        ask: impl FnOnce(Client) -> Fut + 'static,
    ) -> Self
    where
        Fut: Future<Output = Result<T, Refused>> + 'static,
    {
        Self::cached(cx, key.clone(), JUST_NOW, field, ask).remembering(key)
    }

    /// Chaque valeur que cette donnée prendra ensuite (`reload`, `set`) entre aussi au cache, sous `key` :
    /// la page remontée retrouve ce qu'elle montrait. À ne poser que si `reload` redemande la MÊME chose.
    pub fn remembering(mut self, key: QueryKey) -> Self {
        let kept = key.clone();
        self.remember = Some(Remember {
            key,
            keep: Rc::new(move |value: &T| cache::write(&kept, value.clone())),
            mirror: None,
        });
        self
    }
}

/// `remembered` : une valeur plus jeune que ceci ne se redemande pas.
const JUST_NOW: Duration = Duration::from_secs(3);

impl<T: Clone + 'static> Resource<T> {
    /// Comme `cached`, avec le MIROIR DU LANCEMENT (L-7) : à la première visite de l'app, quand le cache
    /// est encore vide, le dernier contenu connu de cette demande (gardé par le moteur au lancement
    /// d'avant) s'affiche D'UN TRAIT — aucun squelette — et la réponse fraîche le remplace ; chaque
    /// réponse fraîche est gardée pour le prochain lancement. Le rafraîchissement ne retient pas
    /// l'arrivée de la page (ce n'est pas un premier chargement).
    ///
    /// Une relecture (`reload`) s'y garde comme la première : au lancement, la séance vide le cache et
    /// l'accueil se relit ainsi — il ne retenait rien, et le premier retour le redemandait en entier.
    pub fn mirrored<V: 'static, Fut>(
        cx: &mut Context<V>,
        key: QueryKey,
        mirror: super::mirror::Mirror<T>,
        fresh: Duration,
        field: fn(&mut V) -> &mut Resource<T>,
        ask: impl FnOnce(Client) -> Fut + 'static,
    ) -> Self
    where
        Fut: Future<Output = Result<T, Refused>> + 'static,
    {
        let (slot, encode, kept) = (mirror.slot.clone(), mirror.encode, key.clone());
        let remembering = move |mut found: Self| {
            found = found.remembering(kept);
            if let Some(remember) = &mut found.remember {
                remember.mirror = Some(Rc::new(move |cx, value| super::mirror::write(cx, &slot, encode, value)));
            }
            found
        };
        let known = cache::read::<T>(&key);
        if let Some((value, age)) = &known
            && *age <= fresh
        {
            return remembering(Self::ready(value.clone()));
        }
        let shown = match known {
            Some((value, _)) => Some(value),
            None => super::mirror::read(cx, &mirror),
        };
        remembering(Self::shown_then_asked(cx, key, shown, field, ask))
    }
}

/// Une demande hors de tout vol partagé : sa réponse ne vaut que pour le compte qui l'a demandée.
async fn dated<T>(asked: impl Future<Output = Result<T, Refused>>) -> flight::Answer<T> {
    let epoch = cache::epoch();
    let answer = asked.await;
    (answer, cache::epoch() == epoch)
}

fn spawn<V: 'static, T: 'static>(
    cx: &mut Context<V>,
    field: fn(&mut V) -> &mut Resource<T>,
    answer: impl Future<Output = flight::Answer<T>> + 'static,
    first: bool,
) -> Task<()> {
    // Un premier chargement retient l'arrivée de sa page (`activity::page_first_loads`) ; un
    // rafraîchissement d'une valeur déjà montrée, non.
    let busy = if first {
        (Some(crate::activity::first_load()), None)
    } else {
        (None, Some(crate::activity::track()))
    };
    cx.spawn(async move |view, cx| {
        let (answer, current) = answer.await;
        drop(busy);
        let _ = view.update(cx, |view, cx| {
            let slot = field(view);
            match answer {
                Ok(value) if current => {
                    let mirror = slot.remember.as_ref().and_then(|remember| remember.mirror.clone());
                    if let Some(mirror) = mirror {
                        mirror(cx, &value);
                    }
                    slot.take(value);
                }
                // Rendue fausse pendant qu'elle volait (un geste, un autre compte) : montrée, jamais gardée.
                Ok(value) => slot.state = Loadable::Ready(value),
                // Un rafraîchissement refusé garde la valeur affichée.
                Err(refused) if !matches!(slot.state, Loadable::Ready(_)) => slot.state = Loadable::Failed(refused),
                Err(_) => {}
            }
            cx.notify();
        });
    })
}
