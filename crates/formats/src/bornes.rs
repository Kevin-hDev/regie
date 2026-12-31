//! Les limites de l'appli. Une collection nourrie de l'extérieur a toujours la sienne ici.
pub const VIDEOS_MAX: usize = 5_000;
pub const SOURCES_MAX: usize = 50;
/// Au-delà, les plus anciens retraits s'oublient.
pub const IGNORES_MAX: usize = 20_000;
pub const LISTES_MAX: usize = 20;
pub const ETAPES_MIN: usize = 2;
pub const ETAPES_MAX: usize = 12;
pub const RETOURS_MAX: usize = 500;
pub const RETOUR_CARACTERES: usize = 2_000;
pub const NOM_CARACTERES: usize = 200;
pub const CHEMIN_CARACTERES: usize = 4_096;
pub const RECHERCHE_CARACTERES: usize = 200;
pub const TROUVAILLES_MAX: usize = 100;
pub const TEXTE_OCTETS: usize = 20 * 1024 * 1024;
/// 500 retours de 2 000 caractères et leurs réponses tiennent dedans.
pub const FICHE_OCTETS: u64 = 16 * 1024 * 1024;
/// Toutes les fiches ensemble : 5 000 vidéos à cinquante retours chacune en demandent 125 Mo.
pub const FICHES_OCTETS: u64 = 256 * 1024 * 1024;
/// `atelier.json` : quinze dossiers où 20 000 vidéos ont été retirées y tiennent.
pub const ATELIER_OCTETS: u64 = 32 * 1024 * 1024;
/// Une action notée avant d'être faite. Tout ce que Régie écrit dans l'atelier y tient, donc se relit.
/// 5 000 vidéos à cinquante retours chacune en demandent 300 Mo.
pub const ACTION_OCTETS: u64 = 512 * 1024 * 1024;
/// Les valeurs qu'une action lue peut tenir : une valeur vide pèse trois octets sur le disque, et dix fois plus en mémoire.
/// 5 000 vidéos à cinquante retours chacune en demandent moins de la moitié.
pub const ACTION_VALEURS: usize = 10_000_000;
pub const VERSIONS_PAR_TEXTE: usize = 20;
/// Par vidéo, et autant pour ce qui touche plusieurs vidéos, l'atelier ou la bibliothèque.
pub const ACTIONS_ANNULABLES: usize = 100;
/// Un lot d'une IA ne compte que pour une action : ce qu'un dossier garde en tout de chacun, quand elle n'envoie que des lots.
/// Ce qu'elle retire se compte à part, une action à la fois.
pub const ACTIONS_PAR_DOSSIER: usize = 1_000;
/// Les dernières vidéos touchées, qui gardent leur historique. Celles d'un même lot n'en font qu'une.
pub const HISTORIQUES_VIDEOS: usize = 12;
/// Celles où seule une IA a agi, et a retiré quelque chose.
pub const HISTORIQUES_VIDEOS_RETRAITS: usize = 100;
/// Ce que pèsent ensemble les actions montrées, sans compter la plus récente.
pub const HISTORIQUE_OCTETS: u64 = 128 * 1024 * 1024;
pub const DEPOT_FICHIERS: usize = 500;
/// Ce que Régie garde de ce qu'elle sait refaire, en Go.
pub const CACHE_GO: u8 = 5;
pub const CACHE_GO_MIN: u8 = 1;
pub const CACHE_GO_MAX: u8 = 50;
pub const SAUVEGARDES: u8 = 7;
pub const SAUVEGARDES_MIN: u8 = 1;
pub const SAUVEGARDES_MAX: u8 = 60;
/// Ce que Régie écrit pour elle est du texte, et quelques preuves d'achat : au-delà, ce sont des fichiers posés là par quelqu'un.
pub const SAUVEGARDE_OCTETS: u64 = 10 * 1024 * 1024 * 1024;
pub const SAUVEGARDE_FICHIERS: usize = 200_000;
pub const JOURNAL_OCTETS: u64 = 5 * 1024 * 1024;
/// Douze heures : au-delà, une seconde donnée par un écran est une erreur.
pub const INSTANT_MAX_S: f64 = 43_200.0;

pub const ELEMENTS_MAX: usize = 5_000;
/// Les sons des dossiers reliés que Régie retient, tous dossiers ensemble.
pub const SONS_TROUVES_MAX: usize = 5_000;
/// Ceux qu'une page montre, et mesure.
pub const SONS_PAGE: usize = 200;
/// Un son ou une image de la bibliothèque.
pub const ELEMENT_FICHIER_OCTETS: u64 = 2 * 1024 * 1024 * 1024;
/// Sa fiche : cinquante réclamations de 2 000 caractères y tiennent.
pub const ELEMENT_OCTETS: u64 = 1024 * 1024;
/// Toutes les fiches de la bibliothèque ensemble.
pub const ELEMENTS_OCTETS: u64 = 64 * 1024 * 1024;
pub const PREUVES_MAX: usize = 20;
pub const PREUVE_OCTETS: u64 = 50 * 1024 * 1024;
pub const RECLAMATIONS_MAX: usize = 50;
pub const ETIQUETTES_MAX: usize = 20;
pub const ETIQUETTE_CARACTERES: usize = 40;
pub const LIEN_CARACTERES: usize = 2_000;
pub const IDEES_MAX: usize = 5_000;
pub const IDEE_NOTES_CARACTERES: usize = 5_000;
/// Une idée aux notes pleines y tient, même écrite en caractères de quatre octets.
pub const IDEE_OCTETS: u64 = 256 * 1024;
/// Toutes les idées ensemble.
pub const IDEES_OCTETS: u64 = 64 * 1024 * 1024;
pub const QUESTIONS_MAX: usize = 200;
pub const QUESTION_CARACTERES: usize = 1_000;
pub const QUESTION_CHOIX_MAX: usize = 4;
pub const QUESTION_CHOIX_CARACTERES: usize = 80;
pub const QUESTION_OCTETS: u64 = 64 * 1024;
/// Toutes les questions ensemble.
pub const QUESTIONS_OCTETS: u64 = QUESTIONS_MAX as u64 * QUESTION_OCTETS;
pub const AUTOMATIONS_MAX: usize = 500;
pub const AUTOMATION_TEXTE_CARACTERES: usize = 2_000;
pub const DECLENCHEURS_MAX: usize = 10;
/// Par déclencheur.
pub const MOTS_MAX: usize = 50;
pub const REPONSES_MAX: usize = 20;
pub const MESSAGES_MAX: usize = 20;
/// Par message : Instagram en montre treize.
pub const BOUTONS_MAX: usize = 13;
/// Une automation pleine y tient, même écrite en caractères de quatre octets.
pub const AUTOMATION_OCTETS: u64 = 4 * 1024 * 1024;
/// Toutes les automations ensemble.
pub const AUTOMATIONS_OCTETS: u64 = 64 * 1024 * 1024;
/// Par vidéo et par réseau : un par jour pendant six mois.
pub const RELEVES_MAX: usize = 200;
/// Publications gardées de Metricool, les plus récentes : plusieurs années de plusieurs comptes.
pub const PUBLICATIONS_MAX: usize = 5_000;
/// La plus longue légende qu'accepte un réseau tient dedans.
pub const PUBLICATION_CARACTERES: usize = 5_000;
pub const METRICOOL_OCTETS: u64 = 64 * 1024 * 1024;
/// Metricool ne refait ses chiffres qu'une fois par jour ; les dates prévues, elles, bougent dans la journée.
pub const METRICOOL_RELU_S: u64 = 60 * 60;
/// La dernière version de Régie, demandée à GitHub.
pub const VERSION_RELUE_S: u64 = 60 * 60;
/// Mille milliards : au-delà, un chiffre est une faute de frappe.
pub const CHIFFRE_MAX: u64 = 1_000_000_000_000;
/// Une licence qui finit plus tôt que cela est signalée.
pub const EXPIRATION_JOURS: u32 = 30;

pub const PISTES_MAX: usize = 8;
pub const PARTIES_MAX: usize = 60;
pub const PARTIE_MIN_S: f64 = 0.1;
pub const POINTS_VOLUME_MIN: usize = 2;
pub const POINTS_VOLUME_MAX: usize = 20;
pub const VOLUME_MIN_DB: f64 = -40.0;
pub const VOLUME_MAX_DB: f64 = 10.0;
pub const FONDU_MAX_S: f64 = 10.0;
pub const VITESSE_MIN: f64 = 0.7;
pub const VITESSE_MAX: f64 = 1.2;

/// Un montage plein, plans et sons aux volumes pleins de points, y tient, et deux heures de paroles en sous-titres avec lui.
pub const MONTAGE_OCTETS: u64 = 8 * 1024 * 1024;
pub const MONTAGE_MAX_S: f64 = 7_200.0;
pub const PLANS_MAX: usize = 500;
pub const SONS_MONTAGE_MAX: usize = 300;
pub const MEDIAS_MAX: usize = 200;
/// Quatre heures : au-delà, le son décodé dépasserait 4 Go, que son format ne sait pas dire.
pub const MEDIA_MAX_S: f64 = 14_400.0;
/// D'un seul geste.
pub const CHANGEMENTS_MAX: usize = 1_000;
/// Les images par seconde qu'un montage peut avoir.
pub const CADENCES: [u32; 5] = [24, 25, 30, 50, 60];
/// Une photo posée sur la piste Vidéo.
pub const PHOTO_S: f64 = 3.0;
pub const ZOOM_PLAN_MIN: f64 = 0.1;
pub const ZOOM_PLAN_MAX: f64 = 10.0;
/// En cadres, à partir du centre.
pub const DECALAGE_PLAN_MAX: f64 = 2.0;
/// En degrés, dans un sens ou dans l'autre.
pub const ROTATION_PLAN_MAX: f64 = 360.0;
/// Ce qu'on enlève au plus d'un bord, puis de deux bords opposés, en part de l'image.
pub const COUPE_MAX: f64 = 0.9;
pub const COUPES_OPPOSEES_MAX: f64 = 0.95;
pub const VITESSE_PLAN_MIN: f64 = 0.5;
pub const VITESSE_PLAN_MAX: f64 = 2.0;
/// L'image grossit au plus d'autant ; à 1, elle garde sa taille.
pub const MOUVEMENT_MAX: f64 = 2.0;
pub const TRANSITION_MIN_S: f64 = 0.1;
pub const TRANSITION_MAX_S: f64 = 2.0;
/// L'arrivée et le départ d'un texte ou d'une image.
pub const ANIMATION_S: f64 = 0.3;
/// Le petit côté du cadre, en points : l'unité des tailles de texte.
pub const PETIT_COTE: f64 = 1_080.0;
pub const TEXTES_MAX: usize = 500;
/// Images et vidéos sans son posées par-dessus les plans.
pub const IMAGES_DESSUS_MAX: usize = 200;
pub const TEXTE_MONTAGE_CARACTERES: usize = 500;
pub const TAILLE_TEXTE_MIN: f64 = 10.0;
pub const TAILLE_TEXTE_MAX: f64 = 400.0;
/// En part de la taille du texte.
pub const CONTOUR_TEXTE_MAX: f64 = 0.3;
pub const INTERLETTRAGE_MIN: f64 = -0.1;
pub const INTERLETTRAGE_MAX: f64 = 0.5;
/// Le flou d'une ombre, et de combien elle se décale.
pub const OMBRE_TEXTE_MAX: f64 = 0.5;
pub const ARRONDI_FOND: f64 = 0.18;
pub const ARRONDI_FOND_MAX: f64 = 1.0;
pub const MARGE_FOND: f64 = 0.4;
pub const MARGE_FOND_MAX: f64 = 1.0;
/// En part de la largeur du cadre.
pub const LARGEUR_DESSUS_MIN: f64 = 0.02;
pub const LARGEUR_DESSUS_MAX: f64 = 4.0;
/// Tous médias du montage ensemble.
pub const SOUS_TITRES_MAX: usize = 5_000;
pub const SOUS_TITRE_CARACTERES: usize = 300;
/// Des sous-titres montrent toute la phrase, ou de un à autant de mots à la fois.
pub const MOTS_AFFICHES_MAX: u32 = 6;
/// De combien une musique baisse sous la voix.
pub const BAISSE_MIN_DB: f64 = 3.0;
pub const BAISSE_MAX_DB: f64 = 24.0;
pub const BAISSE_DEPART_DB: f64 = 10.0;
/// Celui de toute vidéo que Régie fabrique, en bits par seconde.
pub const DEBIT_SON: u32 = 256_000;
/// Un export en WAV : 48 000 Hz, deux voies de 16 bits.
pub const DEBIT_WAV: u32 = 48_000 * 2 * 16;
/// Les images d'un montage qu'une IA voit d'un coup, et la bande de leur planche où s'écrit l'instant de chacune.
pub const IMAGES_MONTAGE_MAX: usize = 12;
pub const IMAGES_BANDE_PX: u32 = 48;
/// Un morceau de la vidéo que la fenêtre fabrique.
pub const ENVOI_OCTETS: usize = 4 * 1024 * 1024;
/// Ce que la fenêtre dit d'un export raté, pour les traces.
pub const PANNE_CARACTERES: usize = 500;

pub const LEGENDE_CARACTERES: usize = 5_000;
/// Les paroles d'une vidéo : douze heures de parole en demandent 10 Mo.
pub const PAROLES_OCTETS: u64 = 16 * 1024 * 1024;
pub const PHRASES_MAX: usize = 20_000;
pub const PHRASE_CARACTERES: usize = 1_000;
/// Un sous-titre : deux lignes de 42 caractères, l'usage de la télévision.
pub const SOUS_TITRE_LIGNES: usize = 2;
/// Au départ, et au plus.
pub const SOUS_TITRE_LIGNE_CARACTERES: u8 = 42;
pub const SOUS_TITRE_LIGNE_MIN: u8 = 16;
pub const SOUS_TITRE_MIN_S: f64 = 1.0;
pub const SOUS_TITRE_MAX_S: f64 = 7.0;
/// Ce que Régie retient d'un fichier qu'elle a refait plusieurs fois, pour le reconnaître après une annulation.
pub const FABRIQUE_VERSIONS: usize = 100;
pub const COMPTES_MAX: usize = 20;
pub const LECONS_MAX: usize = 200;
/// Chaque point du contrôle une fois, et chaque erreur à regarder.
pub const DECISIONS_MAX: usize = 20 + LECONS_MAX;
/// Les plus longs d'abord : au-delà, la règle du temps ne se lirait plus.
pub const FIGES_MAX: usize = 200;
pub const FIGE_MIN_S: f64 = 0.5;
pub const FIGE_MAX_S: f64 = 10.0;
pub const LUFS_MIN: f64 = -30.0;
pub const LUFS_MAX: f64 = -5.0;
/// Le volume le plus fort que l'outil sait fabriquer : au-dessus, son limiteur ne peut plus suivre.
pub const OUTIL_LUFS_MAX: f64 = -10.0;
pub const LUFS_ECART_MIN: f64 = 0.5;
pub const LUFS_ECART_MAX: f64 = 5.0;
pub const CRETE_MIN_DB: f64 = -10.0;
pub const CRETE_MAX_DB: f64 = 0.0;
pub const COTE_MIN: u32 = 16;
pub const COTE_MAX: u32 = 8_192;
/// Assez pour voir chaque plan d'une vidéo courte sans faire défiler.
pub const PLANCHE_IMAGES: usize = 12;
/// Une onde se voit encore nette quand les pistes sont agrandies.
pub const ONDE_BARRES: usize = 1_000;

/// Fichiers donnés d'un coup à la boîte à outils.
pub const OUTILS_FICHIERS: usize = 50;
/// Les dernières transformations, dont Régie se souvient jusqu'à sa fermeture.
pub const TRANSFORMATIONS_MAX: usize = 100;
/// La plus petite et la plus grande taille qu'on puisse viser.
pub const TAILLE_MIN_OCTETS: u64 = 100_000;
pub const TAILLE_MAX_OCTETS: u64 = 100_000_000_000;
pub const VERTICAL_LARGEUR: u32 = 1_080;
pub const VERTICAL_HAUTEUR: u32 = 1_920;

/// En dessous, un doublon ne vaut pas qu'on s'y arrête.
pub const DOUBLON_OCTETS_MIN: u64 = 1_000_000;
pub const OUBLIE_OCTETS_MIN: u64 = 200_000_000;
pub const OUBLIE_JOURS: u32 = 90;
/// Groupes de doublons, et gros fichiers, montrés chacun.
pub const MENAGE_MAX: usize = 500;
/// Fichiers jetés d'un coup.
pub const JETER_MAX: usize = 1_000;

pub const ENVOI_FICHIERS: usize = 10;
/// Dix minutes : le temps de prendre une grosse vidéo par le Wi-Fi.
pub const ENVOI_S: u64 = 600;

/// Une ligne de la porte des IA, dans chaque sens.
pub const IA_LIGNE_OCTETS: usize = 1_000_000;
/// Le salut et sa preuve, qui viennent avant elle.
pub const IA_SALUT_OCTETS: usize = 200;
pub const IA_VIDEOS_PAGE: usize = 100;
/// Retours ouverts rendus d'un coup.
pub const IA_RETOURS_MAX: usize = 200;
/// Récritures d'affilée d'un même texte par une IA : au-delà, les deux plus anciennes n'en font plus qu'une. Le reste des places est à l'utilisateur.
pub const IA_VERSIONS_PAR_TEXTE: usize = VERSIONS_PAR_TEXTE / 2;
/// Les actions d'un lot : elles tiennent dans ce que l'historique garde d'une IA.
pub const IA_ACTIONS_LOT: usize = ACTIONS_ANNULABLES;
/// Une connexion muette rend la place.
pub const IA_LECTURE_S: u64 = 5;
/// Le temps qu'une IA attend une image ; le relais en laisse le double.
pub const IA_IMAGE_S: u64 = 30;

/// Une prise de voix : trente minutes, et ce que la page envoie en tout.
pub const PRISE_S: u32 = 1_800;
pub const PRISE_OCTETS: u64 = 500 * 1024 * 1024;
/// Les polices de l'utilisateur. Deux fois plus peuvent avoir été retirées, leur fichier restant pour que ça s'annule : toutes
/// ensemble, elles tiennent dans une sauvegarde.
pub const POLICE_OCTETS: u64 = 30 * 1024 * 1024;
pub const POLICES_MAX: usize = 100;
