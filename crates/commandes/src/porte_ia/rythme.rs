//! Combien d'écritures une IA a faites depuis une heure : l'historique ne garde que cent actions, et les siennes en chassent d'autres.
use regie_formats::bornes::IA_ECRITURES_HEURE;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const HEURE: Duration = Duration::from_secs(3600);

/// Jamais plus long que la limite : `compter` ne suit qu'un `plein` qui a dit non.
#[derive(Default)]
pub(super) struct Rythme(VecDeque<Instant>);

impl Rythme {
    pub(super) fn plein(&mut self, maintenant: Instant) -> bool {
        while self.0.front().is_some_and(|&faite| maintenant.duration_since(faite) >= HEURE) {
            self.0.pop_front();
        }
        self.0.len() >= IA_ECRITURES_HEURE
    }

    pub(super) fn compter(&mut self, maintenant: Instant) {
        self.0.push_back(maintenant);
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn la_soixante_et_unieme_attend_que_la_premiere_ait_une_heure() {
        let (mut rythme, debut) = (Rythme::default(), Instant::now());
        for rang in 0..IA_ECRITURES_HEURE as u64 {
            let instant = debut + Duration::from_secs(rang);
            assert!(!rythme.plein(instant), "écriture {rang}");
            rythme.compter(instant);
        }
        assert!(rythme.plein(debut + HEURE - Duration::from_secs(1)));
        assert!(!rythme.plein(debut + HEURE));
        rythme.compter(debut + HEURE);
        assert!(rythme.plein(debut + HEURE), "une seule place s'est libérée");
    }
}
