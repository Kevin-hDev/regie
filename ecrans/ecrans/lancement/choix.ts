// Ce qu'on garde et ce qu'on laisse dehors parmi les vidéos trouvées, dossier par dossier.
import type { Proposition } from '../../plateforme/contrat/Proposition.ts';
import type { VideoProposee } from '../../plateforme/contrat/VideoProposee.ts';
import { cheminDe, estDans, sousDossiers } from '../videos/dossiers.ts';

export const RACINE = '.';

/** `dossier` : ce qui la désigne dans le dossier ajouté, son dossier ou son fichier selon la façon de lire. */
export type Trouvee = { source: string; dossier: string; video: VideoProposee };

export const trouveesDe = ({ videos, decoupe }: Pick<Proposition, 'videos' | 'decoupe'>): Trouvee[] =>
	videos.map((video) => ({ source: RACINE, dossier: decoupe === 'dossier' ? video.dossier : (video.pieces.regarder ?? video.dossier), video }));

/** Le plus proche des `lieux` qui contient cette vidéo, ou qui est la vidéo. */
function porteur({ dossier }: Trouvee, lieux: { has: (chemin: string) => boolean }): string | null {
	for (let chemin = dossier; ; chemin = chemin.slice(0, chemin.lastIndexOf('/'))) {
		if (lieux.has(chemin)) return chemin;
		if (!chemin.includes('/')) return null;
	}
}

export const estDehors = (trouvee: Trouvee, ignores: ReadonlySet<string>): boolean => porteur(trouvee, ignores) !== null;

export type Etage = { dossiers: { lieu: string; dedans: Trouvee[] }[]; seules: Trouvee[] };

/** Les dossiers juste sous `ici` avec leurs vidéos, puis les vidéos posées sans dossier à montrer. */
export function etage(trouvees: Trouvee[], ici: string): Etage {
	const groupes = new Map<string, Trouvee[]>(sousDossiers(trouvees, ici).map(({ lieu }) => [cheminDe(lieu), []]));
	const seules: Trouvee[] = [];
	for (const trouvee of trouvees) {
		if (!estDans(trouvee, ici)) continue;
		const chemin = porteur(trouvee, groupes);
		(chemin === null ? seules : groupes.get(chemin)!).push(trouvee);
	}
	return { dossiers: [...groupes].map(([chemin, dedans]) => ({ lieu: `${RACINE}/${chemin}`, dedans })), seules };
}

/** Le plus court : un dossier entièrement laissé dehors s'écrit une fois, et ce qui s'y ajoutera plus tard reste dehors aussi. */
export function aIgnorer(trouvees: Trouvee[], sort: (trouvee: Trouvee) => boolean, ici: string = RACINE): string[] {
	if (!trouvees.some(sort)) return [];
	const { dossiers, seules } = etage(trouvees, ici);
	return [
		...dossiers.flatMap(({ lieu, dedans }) => (dedans.every(sort) ? [cheminDe(lieu)] : aIgnorer(dedans, sort, lieu))),
		...seules.filter(sort).map(({ dossier }) => dossier),
	];
}
