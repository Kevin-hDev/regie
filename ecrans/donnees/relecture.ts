// Ce que Régie annonce d'elle-même décide de ce qui se relit. Le contenu en place reste affiché pendant ce temps.
import type { Query, QueryClient } from '@tanstack/react-query';
import type { Etape } from '../plateforme/contrat/Etape.ts';
import type { Evenement } from '../plateforme/contrat/Evenement.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { SortieVue } from '../plateforme/contrat/SortieVue.ts';
import type { Travail } from '../plateforme/contrat/Travail.ts';
import type { VideoVue } from '../plateforme/contrat/VideoVue.ts';

const TRAVAUX_MAX = 100;
/** Où sert chaque élément se lit dans les vidéos : elles la relisent aussi. */
const BIBLIOTHEQUE = ['bibliotheque', 'element'];

export const tourne = ({ etat }: Travail): boolean => etat.type === 'en_attente' || etat.type === 'en_cours';

export const ajouterTravail = (travaux: Travail[], travail: Travail): Travail[] =>
	[...travaux.filter(({ id }) => id !== travail.id), travail].slice(-TRAVAUX_MAX);

/** Lancé d'ici : son annonce arrive par un autre chemin, avant ou après cette réponse, et la plus récente est la bonne. */
export const noterTravail = (client: QueryClient, parti: Travail): void => {
	client.setQueryData<Travail[]>(['travaux'], (avant) => (avant?.some(({ id }) => id === parti.id) ? avant : avant && ajouterTravail(avant, parti)));
};

/** Celui qui tourne pour cette vidéo, d'où qu'il ait été lancé. */
export const exportEnCours = (travaux: Travail[] | undefined, video: Id): Travail | undefined => travaux?.find((un) => un.genre === 'export' && un.video === video && tourne(un));

/** Rust vient de confirmer : relire 2 000 vidéos avant de le montrer se sentirait. La relecture suit et fait foi. */
function poser(client: QueryClient, ids: Id[], changer: (video: VideoVue) => VideoVue): void {
	const liste = client.getQueryState(['videos']);
	// Y poser quelque chose effacerait sa marque « à relire ».
	if (liste?.isInvalidated && liste.fetchStatus === 'idle') return;
	const changees = new Set(ids);
	client.setQueryData<VideoVue[]>(['videos'], (avant) => avant?.map((video) => (changees.has(video.id) ? changer(video) : video)));
}
export const poserEtape = (client: QueryClient, ids: Id[], etape: Etape): void => poser(client, ids, (video) => ({ ...video, etape }));
export const poserSorties = (client: QueryClient, id: Id, changer: (sorties: SortieVue[]) => SortieVue[]): void => poser(client, [id], (video) => ({ ...video, sorties: changer(video.sorties) }));

const TIRES_DU_FICHIER = ['onde', 'planche'];

/** Sans clé : tout, sauf ce qui se tire du fichier. Sa clé porte déjà l'adresse du fichier, qui change avec lui : rien d'autre ne le change, et le redemander à un disque parti échouerait. */
function perimer(client: QueryClient, queryKey?: string[]): void {
	const concernee = ({ queryKey: [quoi] }: Query) => !TIRES_DU_FICHIER.includes(String(quoi));
	// La bibliothèque garde la toute première lecture d'une clé, même partie avant le changement annoncé : elle se refait dès qu'elle arrive.
	const premieres = client.getQueryCache().findAll({ queryKey, fetchStatus: 'fetching', predicate: (lecture) => concernee(lecture) && lecture.state.data === undefined });
	void client.invalidateQueries({ queryKey, predicate: concernee });
	// Son échec, lui, se montre déjà avec « Réessayer ».
	for (const lecture of premieres) lecture.promise?.then(() => client.invalidateQueries({ queryKey: lecture.queryKey, exact: true }), () => undefined);
}

/** Sans attendre une annonce : Régie ne surveille pas les dossiers, et un film exporté à nouveau laisserait la réponse d'avant, « Prête » comprise. */
export const relireOuvertes = (client: QueryClient): void => perimer(client, ['video']);

export function relire(client: QueryClient, evenement: Evenement): void {
	const invalider = (...cle: string[]) => perimer(client, cle);
	switch (evenement.type) {
		case 'videos':
			// null : tout a pu changer.
			if (evenement.videos === null) return perimer(client);
			for (const cle of ['videos', 'historique', 'rechercher', 'lecons', 'idees', 'questions', 'chiffres', 'metricool', ...BIBLIOTHEQUE]) invalider(cle);
			for (const id of evenement.videos) invalider('video', id);
			return;
		case 'atelier':
			for (const cle of ['demarrage', 'videos', 'video', 'historique', 'rechercher', 'lecons', 'idees', 'questions', 'chiffres', 'automations', 'metricool', 'lire_polices', ...BIBLIOTHEQUE]) invalider(cle);
			return;
		case 'bibliotheque':
			// La vidéo ouverte montre les titres, les crédits et les alertes de ses morceaux ; la recherche trouve les éléments.
			for (const cle of ['video', 'historique', 'rechercher', ...BIBLIOTHEQUE]) invalider(cle);
			return;
		case 'idees':
			// Une idée se cherche, et ses changements s'annulent.
			for (const cle of ['idees', 'historique', 'rechercher']) invalider(cle);
			return;
		case 'automations':
			for (const cle of ['automations', 'historique']) invalider(cle);
			return;
		case 'metricool':
			for (const cle of ['metricool', 'historique']) invalider(cle);
			return;
		case 'questions':
			for (const cle of ['questions', 'historique']) invalider(cle);
			return;
		case 'outil_ecoute':
			invalider('outil_ecoute');
			return;
		case 'envoi':
			invalider('envoi');
			return;
		case 'porte_ia':
			invalider('porte_ia');
			return;
		case 'version':
			invalider('version');
			return;
		case 'preferences':
			invalider('preferences');
			return;
		case 'sauvegardes':
			// Le démarrage dit si celle du jour a échoué.
			for (const cle of ['sauvegardes', 'demarrage']) invalider(cle);
			return;
		// La page se relit tout entière (langue/choisir.ts).
		case 'langue':
			return;
		// L'avis s'affiche ailleurs ; ce qui a changé s'annonce à part.
		case 'par_ia':
		case 'envoi_par_ia':
		case 'retour_par_ia':
			return;
		case 'travail':
			client.setQueryData<Travail[]>(['travaux'], (avant) => avant && ajouterTravail(avant, evenement.travail));
			// Une lecture partie avant l'annonce rendrait la liste d'avant.
			if (client.isFetching({ queryKey: ['travaux'] }) > 0) invalider('travaux');
			// Ni l'un ni l'autre n'a d'annonce à lui. L'avancée se lit dans les travaux : la relire ici quatre fois par seconde ne dirait rien de plus.
			if (evenement.travail.genre === 'transformation' && evenement.travail.etat.type !== 'en_cours') invalider('transformations');
			// Le fichier neuf est peut-être dans le dossier d'une vidéo ouverte.
			if (evenement.travail.genre === 'transformation' && evenement.travail.etat.type === 'fini') invalider('video');
			if ((evenement.travail.genre === 'menage' || evenement.travail.genre === 'jeter') && !tourne(evenement.travail)) invalider('menage');
	}
}
