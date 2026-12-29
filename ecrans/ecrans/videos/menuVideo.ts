// Ce que propose un clic droit sur une vidéo, ou sur plusieurs vidéos choisies.
import type { Section } from '../../composants/Menu.tsx';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { MONTER, OUVRIR_MONTAGE } from '../../textes/montage.ts';
import { DUPLIQUER_VIDEO } from '../../textes/dupliquer.ts';
import { OUVRIR_DANS_UN_ONGLET } from '../../textes/onglets.ts';
import { OUVRIR_COURT, RETIRER, choisies, choisirDossier } from '../../textes/videos.ts';
import type { Classement } from './Classer.tsx';
import { sectionsEtapes } from './classement.ts';

type Contexte = {
	listes: ListeEtapes[]; classement: Classement; ouvrir: (id: string, aCote?: boolean) => void; monter: (video: VideoVue) => void; dupliquer: (video: string) => void;
	/** Les vidéos rangées au même endroit que la première. */
	dossier: { voisines: VideoVue[]; choisir: (ids: string[]) => void } | null;
};

export function sectionsMenu(visees: VideoVue[], { listes, classement: { classer, retirer }, ouvrir, monter, dupliquer, dossier }: Contexte): Section[] {
	const ids = visees.map(({ id }) => id);
	const seule = visees.length === 1 ? visees[0] : null;
	const choisir = seule && dossier && dossier.voisines.length > 1 ? [{ cle: 'dossier', texte: choisirDossier(dossier.voisines.length), faire: () => dossier.choisir(dossier.voisines.map(({ id }) => id)) }] : [];
	const premieres = [...(seule ? [{ cle: 'ouvrir', texte: OUVRIR_COURT, faire: () => ouvrir(seule.id) }, { cle: 'onglet', texte: OUVRIR_DANS_UN_ONGLET, faire: () => ouvrir(seule.id, true) }, { cle: 'montage', texte: seule.montage ? OUVRIR_MONTAGE : MONTER, faire: () => monter(seule) }, { cle: 'dupliquer', texte: DUPLIQUER_VIDEO, faire: () => dupliquer(seule.id) }] : []), ...choisir];
	return [
		{ titre: seule ? seule.titre : choisies(visees.length), entrees: premieres },
		...sectionsEtapes(listes, (etape) => void classer(ids, etape), { actuelle: seule?.etape }),
		{ entrees: [{ cle: 'retirer', texte: RETIRER, faire: () => void retirer(ids) }] },
	];
}
