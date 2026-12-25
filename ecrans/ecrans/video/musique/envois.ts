// Ce que la personne a posé reste à l'écran pendant que le moteur l'enregistre. Gardé hors de l'écran : quitter la vidéo
// n'abandonne pas un envoi, et la rouvrir aussitôt montre ce qui part encore.
import { aSonTour } from '../../../donnees/envois.ts';
import type { Action } from '../../../plateforme/contrat/Action.ts';
import type { Fait } from '../../../plateforme/contrat/Fait.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Musique } from '../../../plateforme/contrat/Musique.ts';

export type EnvoiMusique = Extract<Action, { type: 'changer_musique' | 'choisir_musique' }>;
export type Moteur = { agir: (envoi: EnvoiMusique) => Promise<Fait>; /** Se tient quand l'état du moteur, relu, est arrivé. */ relire: () => Promise<void> };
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

/** Rend null quand un envoi d'avant a été refusé : celui-ci partait d'un état que le moteur n'a pas. */
export async function envoyer(envoi: EnvoiMusique, apres: Musique, { agir, relire }: Moteur): Promise<Fait | null> {
	const { video } = envoi;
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
			const fait = await agir(envoi);
			suite.acquise = apres;
			suite.restants -= 1;
			if (suite.restants === 0) void clore(suite);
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
