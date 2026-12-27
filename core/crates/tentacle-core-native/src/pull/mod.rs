//! Le TIREUR des médias gardés : un flux HTTP écrit dans un `.part`, sur un fil à lui — jamais celui du
//! moteur, qu'un disque lent figerait avec toute l'app.
//!
//! Il ne décide de rien : ni relance, ni statut, ni taille attendue. Ses quelques règles (que faire du
//! corps d'une réponse, quand rapporter) sont pures, dans `plan`.

mod plan;
mod run;
#[cfg(test)]
mod tests;

use std::cell::OnceCell;
use std::pin::Pin;

use async_trait::async_trait;
use tentacle_core::host::{MediaPuller, PullEnd, PullFailure, PullNews, PullRequest, PullStop, PullSwitch};
use tokio::sync::{mpsc, watch};

type Job = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Ce que le fil des tirages renvoie au fil du moteur.
enum Word {
    News(PullNews),
    End(PullEnd),
}

/// Le fil des tirages et son client, bâtis au premier transfert : qui ne garde rien ne paie rien.
struct Tools {
    jobs: mpsc::UnboundedSender<Job>,
    client: reqwest::Client,
}

#[derive(Default)]
pub struct ReqwestPuller {
    tools: OnceCell<Option<Tools>>,
}

impl ReqwestPuller {
    fn tools(&self) -> Option<&Tools> {
        self.tools.get_or_init(build).as_ref()
    }
}

fn build() -> Option<Tools> {
    let client = run::client()?;
    let (jobs, mut inbox) = mpsc::unbounded_channel::<Job>();
    std::thread::Builder::new()
        .name("tentacle-pull".to_owned())
        .spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread().enable_all().build() else {
                return;
            };
            // Le fil s'éteint avec le tireur, une fois ses tirages finis d'être servis.
            runtime.block_on(async move {
                while let Some(job) = inbox.recv().await {
                    tokio::spawn(job);
                }
            });
        })
        .ok()?;
    Some(Tools { jobs, client })
}

#[async_trait(?Send)]
impl MediaPuller for ReqwestPuller {
    async fn pull(&self, request: PullRequest, switch: PullSwitch, news: &dyn Fn(PullNews)) -> PullEnd {
        let lost = PullEnd::Failed {
            failure: PullFailure::Network,
            bytes: request.resume_from.max(0),
        };
        let Some(tools) = self.tools() else {
            return lost;
        };
        let (asked, stop) = watch::channel(PullStop::default());
        switch.follow(move |now| {
            // Le tirage est fini : plus personne ne regarde.
            let _ = asked.send(now);
        });
        let (words, mut inbox) = mpsc::unbounded_channel();
        let client = tools.client.clone();
        let job = async move {
            let said = words.clone();
            let end = run::run(&client, &request, stop, &move |news| {
                let _ = said.send(Word::News(news));
            })
            .await;
            let _ = words.send(Word::End(end));
        };
        if tools.jobs.send(Box::pin(job)).is_err() {
            return lost;
        }
        while let Some(word) = inbox.recv().await {
            match word {
                Word::News(said) => news(said),
                Word::End(end) => return end,
            }
        }
        lost
    }
}
