// Où est rangée une vidéo : le dossier ajouté à Régie, puis le chemin dedans. Un lieu s'écrit « source/chemin ».
import { lieu } from '../../langue/dire.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';

type Rangee = Pick<VideoVue, 'source' | 'dossier'>;
export const lieuDe = ({ source, dossier }: Rangee): string => (dossier === '' ? source : `${source}/${dossier}`);
export const estSous = (lieu: string, autre: string): boolean => `${lieu}/`.startsWith(`${autre}/`);
export const estDans = (video: Rangee, lieu: string): boolean => estSous(lieuDe(video), lieu);
/** Le chemin d'un lieu, sans sa source. */
export const cheminDe = (lieu: string): string => lieu.split('/').slice(1).join('/');

/** Les deux derniers dossiers suffisent pour s'y retrouver dans une ligne. */
export function finDuChemin(chemin: string): string {
	const morceaux = chemin.split('/');
	return morceaux.length <= 2 ? chemin : `…/${morceaux.slice(-2).join('/')}`;
}

export type SousDossier = { lieu: string; nombre: number };

/** Les dossiers juste sous `ici` qui portent au moins deux vidéos. Un dossier qui n'en contient qu'un autre laisse sa place à celui-ci. */
export function sousDossiers(videos: Rangee[], ici: string): SousDossier[] {
	const groupes = new Map<string, string[][]>();
	const debut = ici.split('/').length;
	for (const video of videos) {
		const morceaux = lieuDe(video).split('/');
		if (!estDans(video, ici) || morceaux.length === debut) continue;
		const groupe = groupes.get(morceaux[debut]);
		if (groupe) groupe.push(morceaux);
		else groupes.set(morceaux[debut], [morceaux]);
	}
	const dedans = [...groupes.values()].filter((groupe) => groupe.length > 1).map((groupe) => {
		const [premier] = groupe;
		let commun = debut + 1;
		while (commun < premier.length && groupe.every((morceaux) => morceaux[commun] === premier[commun])) commun += 1;
		return { lieu: premier.slice(0, commun).join('/'), nombre: groupe.length };
	});
	// Un seul dossier, qui porte tout : le proposer ne changerait rien, on descend dedans.
	if (dedans.length === 1 && dedans[0].nombre === videos.filter((video) => estDans(video, ici)).length) return sousDossiers(videos, dedans[0].lieu);
	return dedans.sort((a, b) => a.lieu.localeCompare(b.lieu, lieu(), { numeric: true }));
}

/** Les dossiers au-dessus de `lieu`, du plus haut au plus proche, sans ceux qui montreraient les mêmes vidéos que le suivant. */
export function parents(videos: Rangee[], lieu: string): string[] {
	const compter = (dedans: string) => videos.filter((video) => estDans(video, dedans)).length;
	const morceaux = lieu.split('/');
	const chaine = morceaux.map((_, rang) => morceaux.slice(0, rang + 1).join('/'));
	return chaine.slice(0, -1).filter((dedans, rang) => compter(dedans) !== compter(chaine[rang + 1]));
}
