// Ce que la personne a posé reste à l'écran pendant que le moteur l'enregistre. Gardé hors de l'écran : quitter la vidéo
// n'abandonne pas un envoi, et la rouvrir aussitôt montre ce qui part encore.
import { aSonTour } from '../../../donnees/envois.ts';
import type { Action } from '../../../plateforme/contrat/Action.ts';
import type { Fait } from '../../../plateforme/contrat/Fait.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Musique } from '../../../plateforme/contrat/Musique.ts';

export type EnvoiMusique = Extract<Action, { type: 'changer_musique' | 'choisir_musique' }>;
/** Un geste, depuis l'état qu'on lui donne : ce qui part, et l'état que ça laisse. Lève une erreur s'il n'y est pas possible. */
export type Geste = (base: Musique) => { envoi: EnvoiMusique; apres: Musique };
export type Moteur = {
	agir: (envoi: EnvoiMusique) => Promise<Fait>; /** Ce que le moteur a en ce moment. */ lire: () => Promise<Musique>;
	/** Se tient quand l'état du moteur, relu, est arrivé à l'écran. */ relire: () => Promise<void>;
};
/** acquise : le dernier état que le moteur a accepté. */
type Suite = { voulue: Musique; acquise: Musique | null; restants: number };

const suites = new Map<Id, Suite>();
const ecoutes = new Set<() => void>();
const poser = (video: Id, suite: Suite | null): void => {
	if (suite === null) suites.delete(video);
	else suites.set(video, suite);
	for (const quand of ecoutes) quand();
};

export const suivre = (quand: () => void) => { ecoutes.add(quand); return () => { ecoutes.delete(quand); }; };
/** null : l'état du moteur fait foi. */
export const voulue = (video: Id): Musique | null => suites.get(video)?.voulue ?? null;

/** montree : ce que l'écran montrait. Rend null quand un envoi d'avant a été refusé : ce geste-ci en était la suite. */
export async function envoyer(video: Id, geste: Geste, montree: Musique, { agir, lire, relire }: Moteur): Promise<Fait | null> {
	const { apres } = geste(montree);
	const suite = suites.get(video) ?? { voulue: apres, acquise: null, restants: 0 };
	suite.voulue = apres;
	suite.restants += 1;
	poser(video, suite);
	const clore = async (finie: Suite) => {
		await relire();
		if (suites.get(video) === finie && finie.restants === 0) poser(video, null);
	};
	return aSonTour(video, async () => {
		if (suites.get(video) !== suite) return null;
		try {
			// Une annulation a pu passer depuis : envoyé tel que l'écran l'a calculé, le geste déferait ce qu'elle a rendu.
			const { envoi, apres: acquise } = geste(await lire());
			const fait = await agir(envoi);
			suite.acquise = acquise;
			suite.restants -= 1;
			if (suite.restants === 0) {
				suite.voulue = acquise;
				poser(video, suite);
				void clore(suite);
			}
			return fait;
		} catch (cause) {
			const rendue = suite.acquise === null ? null : { voulue: suite.acquise, acquise: suite.acquise, restants: 0 };
			poser(video, rendue);
			if (rendue === null) void relire();
			else void clore(rendue);
			throw cause;
		}
	});
}
