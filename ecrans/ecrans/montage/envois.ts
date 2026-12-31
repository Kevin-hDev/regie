// Ce que la personne a posé reste à l'écran jusqu'à ce que le moteur l'ait enregistré : une relecture arrivée entre-temps rend
// un état d'avant ses derniers gestes. Hors de l'écran : quitter le montage n'abandonne rien.
import { aSonTour } from '../../donnees/envois.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { MontageVu } from '../../plateforme/contrat/MontageVu.ts';

type Enregistre = { revision: number; modifie_le: string };
type Suite = { vu: MontageVu; restants: number };

const suites = new Map<Id, Suite>();
const ecoutes = new Set<() => void>();
const poser = (video: Id, suite: Suite | null): void => {
	if (suite === null) suites.delete(video);
	else suites.set(video, suite);
	for (const quand of ecoutes) quand();
};

export const suivre = (quand: () => void) => { ecoutes.add(quand); return () => { ecoutes.delete(quand); }; };
/** null : rien n'attend, ce qu'on lit fait foi. */
export const attendu = (video: Id): MontageVu | null => suites.get(video)?.vu ?? null;

export const enregistrer = (vu: MontageVu, { revision, modifie_le }: Enregistre): MontageVu => ({ ...vu, montage: { ...vu.montage, revision, modifie_le } });

/** `apres` : ce que l'écran montre déjà. `acquis` reçoit chaque état accepté, et si c'était le dernier. Rend null quand un envoi d'avant a été refusé : celui-ci en était la suite. */
export function envoyer<T extends Enregistre>(video: Id, apres: MontageVu, agir: (revision: number) => Promise<T>, acquis: (vu: MontageVu, dernier: boolean) => void): Promise<T | null> {
	const suite = suites.get(video) ?? { vu: apres, restants: 0 };
	suite.vu = apres;
	suite.restants += 1;
	poser(video, suite);
	return aSonTour(video, async () => {
		if (suites.get(video) !== suite) return null;
		try {
			const fait = await agir(suite.vu.montage.revision);
			suite.vu = enregistrer(suite.vu, fait);
			suite.restants -= 1;
			const dernier = suite.restants === 0;
			acquis(enregistrer(apres, fait), dernier);
			poser(video, dernier ? null : suite);
			return fait;
		} catch (cause) {
			poser(video, null);
			throw cause;
		}
	});
}
