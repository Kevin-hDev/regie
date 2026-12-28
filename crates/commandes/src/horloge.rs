//! L'heure et les identifiants.
use regie_formats::Id;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;
use time::format_description::well_known::Rfc3339;
use time::{Date, OffsetDateTime, UtcOffset};

#[cfg(test)]
thread_local! { pub(crate) static AVANCE_MS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }

pub(crate) fn millis() -> u64 {
    let maintenant = (OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000).max(0) as u64;
    #[cfg(test)]
    let maintenant = maintenant + AVANCE_MS.get();
    maintenant
}

pub(crate) fn date(millis: u64) -> String {
    let instant = OffsetDateTime::from_unix_timestamp((millis / 1000) as i64).unwrap_or(OffsetDateTime::UNIX_EPOCH);
    // Ne peut échouer que hors des années 0 à 9999.
    instant.format(&Rfc3339).unwrap_or_default()
}

pub(crate) fn maintenant() -> String {
    date(millis())
}

/// L'instant d'une date écrite par `date` ; `None` si elle a été retouchée à la main.
pub(crate) fn instant(date: &str) -> Option<SystemTime> {
    OffsetDateTime::parse(date, &Rfc3339).ok().map(SystemTime::from)
}

/// Une date retouchée à la main, écrite comme `date` les écrit ; `None` si elle n'existe pas.
pub(crate) fn relue(le: &str) -> Option<String> {
    let instant = OffsetDateTime::parse(le, &Rfc3339).ok()?.checked_to_offset(UtcOffset::UTC)?;
    instant.replace_nanosecond(0).ok()?.format(&Rfc3339).ok()
}

/// Le jour où tombe une date écrite par `date`, là où l'heure est décalée d'autant de secondes.
pub(crate) fn jour(le: &str, decalage_s: i32) -> Option<Date> {
    let ici = UtcOffset::from_whole_seconds(decalage_s).unwrap_or(UtcOffset::UTC);
    Some(OffsetDateTime::parse(le, &Rfc3339).ok()?.checked_to_offset(ici)?.date())
}

pub(crate) fn date_de(instant: SystemTime) -> String {
    // La date vient du disque : avant 1970 elle vaut 0, hors des années qu'on sait écrire `date` donne son repli.
    date(instant.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX)))
}

fn en_id(texte: String) -> Id {
    // Des chiffres hexadécimaux et des tirets, 32 caractères au plus : toujours un `Id` valide.
    match Id::try_from(texte) {
        Ok(id) => id,
        Err(_) => unreachable!("identifiant fabriqué invalide"),
    }
}

pub(crate) fn nouvel_id() -> Id {
    en_id(uuid::Uuid::new_v4().simple().to_string())
}

/// Un identifiant qui se range dans l'ordre du temps : l'historique et les versions en dépendent.
pub(crate) fn id_date() -> Id {
    static DERNIER: AtomicU64 = AtomicU64::new(0);
    let voulu = millis() * 1000;
    let precedent = DERNIER.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |d| Some(voulu.max(d + 1)));
    let rang = voulu.max(precedent.map_or(0, |d| d + 1));
    let hasard = uuid::Uuid::new_v4().as_u128() as u32;
    en_id(format!("{rang:016x}-{hasard:08x}"))
}

pub(crate) fn millis_de(id: &Id) -> u64 {
    id.as_str().get(..16).and_then(|h| u64::from_str_radix(h, 16).ok()).map_or(0, |rang| rang / 1000)
}

#[cfg(test)]
mod essais {
    use super::*;
    use std::time::Duration;

    /// La date d'un fichier vient du disque : n'importe laquelle doit se lire.
    #[test]
    fn une_date_de_fichier_impossible_donne_le_repli() {
        let loin = SystemTime::UNIX_EPOCH + Duration::from_secs(1 << 50);
        for instant in [loin, SystemTime::UNIX_EPOCH - Duration::from_secs(10)] {
            assert_eq!(date_de(instant), "1970-01-01T00:00:00Z");
        }
    }
}
