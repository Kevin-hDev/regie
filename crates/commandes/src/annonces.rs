//! Dire aux écrans ce qui a changé, depuis n'importe quel fil. Jamais appelé en tenant un verrou : une oreille peut rappeler `agir`.
use regie_formats::Evenement;
use std::sync::{Arc, Mutex};

type Oreille = Arc<dyn Fn(Evenement) + Send + Sync>;

#[derive(Default)]
pub(crate) struct Annonces(Mutex<Option<Oreille>>);

impl Annonces {
    /// Une seule oreille : la dernière posée.
    pub(crate) fn ecouter(&self, oreille: Box<dyn Fn(Evenement) + Send + Sync>) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::from(oreille));
    }

    pub(crate) fn dire(&self, evenement: Evenement) {
        let oreille = self.0.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(oreille) = oreille {
            oreille(evenement);
        }
    }
}
